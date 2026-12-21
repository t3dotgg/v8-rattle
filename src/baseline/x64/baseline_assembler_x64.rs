// Use of this source code is governed by a BSD-style license that can be
// Copyright 2021 the V8 project authors. All rights reserved.
// found in the LICENSE file.
//
// From src/baseline/x64/baseline-assembler-x64-inl.h

use std::marker::PhantomData;
use crate::include::v8_internal::{SMI_SHIFT_SIZE, SMI_TAG, SMI_TAG_MASK, SMI_TAG_SIZE, smi_values_are31_bits};
use crate::src::base::logging::unreachable;
use crate::src::baseline::baseline_assembler::{BaselineAssembler, CompressionMode};
use crate::src::baseline::baseline_compiler::Move;
use crate::src::codegen::assembler::SlotDescriptor;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{BaselineLeaveFrameDescriptor, WriteBarrierDescriptor};
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::macro_assembler::{ReadOnlyCheck, SmiCheck};
use crate::src::codegen::reloc_info::RelocInfoMode;
use crate::src::codegen::x64::assembler_x64::{Assembler, Condition, Immediate, Operand};
use crate::src::codegen::x64::macro_assembler_x64::{MacroAssembler, field_operand, field_operand_tagged_register};
use crate::src::codegen::x64::register_x64::{
    CONTEXT_REGISTER, INTERPRETER_ACCUMULATOR_REGISTER, PTR_COMPR_CAGE_BASE_REGISTER, R11, R12, R15, R8, R9, RBP,
    Register, TaggedRegister,
};
use crate::src::common::globals::{SYSTEM_POINTER_SIZE, SaveFPRegsMode, TAGGED_SIZE};
use crate::src::common::operation::Operation;
use crate::src::execution::frame_constants::{BaselineFrameConstants, StandardFrameConstants, UnoptimizedFrameConstants};
use crate::src::execution::frames::StackFrame;
use crate::src::handles::handles::Handle_2;
use crate::src::interpreter::bytecode_register;
use crate::src::interpreter::bytecode_register::RegisterList;
use crate::src::objects::cell::Cell;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::oddball::{False, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::tagged::{TaggedSmi, TaggedTaggedIndex};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::utils::utils::FeedbackSlot;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{include::v8_internal::smi_values_are32_bits, src::codegen::register::are_aliased};

/// Avoid using SCRATCH_REGISTER(==r10) since the macro-assembler doesn't use
/// this scope and will conflict.
pub static SCRATCH_REGISTERS: rt::Const<[Register; 5]> = rt::Const::new([R8, R9, R11, R12, R15]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScratchRegisterScope {
    pub assembler: Ptr<BaselineAssembler>,
    pub prev_scope: Ptr<ScratchRegisterScope>,
    pub registers_used: i32,
}

impl ScratchRegisterScope {
    #[inline]
    pub unsafe fn construct(&self, assembler: Ptr<BaselineAssembler>) {
        self.m().assembler = assembler;
        self.m().prev_scope = assembler.scratch_register_scope;
        self.m().registers_used = if self.prev_scope.is_null() { 0 } else { self.prev_scope.registers_used };
        self.assembler.m().scratch_register_scope = self.p();
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.assembler.m().scratch_register_scope = self.prev_scope; }

    #[inline]
    pub unsafe fn acquire_scratch(&self) -> Register {
        // DCHECK_LT(registers_used, detail::kNumScratchRegisters);
        let v = self.registers_used;
        self.m().registers_used = v.wrapping_add(1);
        *SCRATCH_REGISTERS.p().cast::<Register>().offset(v as isize)
    }
}

impl rt::Destroy for ScratchRegisterScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScratchRegisterScope) { ScratchRegisterScope::destroy(&*this) }
}

impl BaselineAssembler {
    #[inline]
    pub unsafe fn register_frame_operand(interpreter_register: bytecode_register::Register) -> Operand {
        rt::local!(v = Operand::construct(RBP, interpreter_register.to_operand().wrapping_mul(SYSTEM_POINTER_SIZE)));
        *v
    }

    #[inline]
    pub unsafe fn register_frame_address(&self, interpreter_register: bytecode_register::Register, rscratch: Register) {
        self.masm.leaq(rscratch, {
            rt::local!(
                v = Operand::construct(RBP, interpreter_register.to_operand().wrapping_mul(SYSTEM_POINTER_SIZE))
            );
            *v
        });
    }

    #[inline]
    pub unsafe fn feedback_vector_operand(&self) -> Operand {
        rt::local!(v = Operand::construct(RBP, UnoptimizedFrameConstants::FEEDBACK_VECTOR_FROM_FP));
        *v
    }

    #[inline]
    pub unsafe fn feedback_cell_operand(&self) -> Operand {
        rt::local!(v = Operand::construct(RBP, BaselineFrameConstants::FEEDBACK_CELL_FROM_FP));
        *v
    }

    #[inline]
    pub unsafe fn bind(&self, label: Ptr<Label>) { self.masm.bind(label); }

    /// Marks the current position as a valid jump target on CFI enabled
    /// architectures.
    #[inline]
    pub unsafe fn jump_target(&self) { self.masm.endbr64(); }

    #[inline]
    pub unsafe fn jump(&self, target: Ptr<Label>, distance: LabelDistance) { self.masm.jmp(target, distance); }

    #[inline]
    pub unsafe fn jump_if_root(&self, value: Register, index: RootIndex, target: Ptr<Label>, distance: LabelDistance) {
        self.masm.jump_if_root(value, index, target, distance);
    }

    #[inline]
    pub unsafe fn jump_if_not_root(
        &self,
        value: Register,
        index: RootIndex,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.masm.jump_if_not_root(value, index, target, distance);
    }

    #[inline]
    pub unsafe fn jump_if_smi(&self, value: Register, target: Ptr<Label>, distance: LabelDistance) {
        self.masm.jump_if_smi(value, target, distance);
    }

    #[inline]
    pub unsafe fn jump_if_not_smi(&self, value: Register, target: Ptr<Label>, distance: LabelDistance) {
        self.masm.jump_if_not_smi(value, target, distance);
    }

    #[inline]
    pub unsafe fn test_and_branch(
        &self,
        value: Register,
        mask: i32,
        cc: Condition,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        if (mask & 0xff) == mask {
            self.masm.testb_immediate(value, Immediate::new(mask));
        } else {
            self.masm.testl::<Register, Immediate>(value, Immediate::new(mask));
        }
        self.masm.j(cc, target, distance);
    }

    /// Fast JS_RECEIVER test which assumes to receive either a primitive object or
    /// a js receiver.
    #[inline]
    pub unsafe fn jump_if_js_any_is_primitive(
        &self,
        heap_object: Register,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        rt::object!(temps = ScratchRegisterScope::construct(self.p()));
        let scratch = temps.acquire_scratch();
        self.masm.jump_if_js_any_is_primitive(heap_object, scratch, target, distance);
    }

    /// Might not load the map into the scratch register.
    #[inline]
    pub unsafe fn jump_if_object_type_fast(
        &self,
        cc: Condition,
        object: Register,
        instance_type: InstanceType,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        rt::object!(temps = ScratchRegisterScope::construct(self.p()));
        let scratch = temps.acquire_scratch();
        if matches!(cc, Condition::EQUAL | Condition::NOT_EQUAL) {
            self.masm.is_object_type(object, instance_type, scratch);
        } else {
            self.masm.cmp_object_type(object, instance_type, scratch);
        }
        self.masm.j(cc, target, distance);
    }

    #[inline]
    pub unsafe fn jump_if_object_type(
        &self,
        cc: Condition,
        object: Register,
        instance_type: InstanceType,
        map: Register,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.masm.cmp_object_type(object, instance_type, map);
        self.masm.j(cc, target, distance);
    }

    #[inline]
    pub unsafe fn jump_if_smi_condition(
        &self,
        cc: Condition,
        lhs: Register,
        smi: TaggedSmi,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.masm.smi_compare_smi(lhs, smi);
        self.masm.j(cc, target, distance);
    }

    /// Jumps to |target| unless both |lhs| and |rhs| are Smis, using a single
    /// merged tag test.
    #[inline]
    pub unsafe fn jump_if_not_both_smi(
        &self,
        lhs: Register,
        rhs: Register,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        rt::object!(temps = ScratchRegisterScope::construct(self.p()));
        let tmp = temps.acquire_scratch();
        Assembler::movq::<Register, Register>(&*self.masm, tmp, lhs);
        self.masm.orq_register::<Register>(tmp, rhs);
        self.masm.jump_if_not_smi(tmp, target, distance);
    }

    /// Compares two tagged values without asserting that they are Smis.
    #[inline]
    pub unsafe fn jump_if_tagged(
        &self,
        cc: Condition,
        lhs: Register,
        rhs: Register,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        Assembler::cmp_tagged::<Register, Register>(&*self.masm, lhs, rhs);
        self.masm.j(cc, target, distance);
    }

    /// value := value + Smi(constant). Jumps to |overflow| when the result is not
    /// a valid Smi.
    #[inline]
    pub unsafe fn smi_add_constant_and_jump_if_overflow(
        &self,
        value: Register,
        constant: i32,
        overflow: Ptr<Label>,
        distance: LabelDistance,
    ) {
        // DCHECK(Smi::is_valid(constant));
        rt::object!(scope = ScratchRegisterScope::construct(self.p()));
        let tmp = scope.acquire_scratch();
        if smi_values_are31_bits() {
            self.masm.movl::<Register, Register>(tmp, value);
            self.masm.addl::<Register, Immediate>(tmp, Immediate::from_smi(Smi::from_int(constant)));
            self.masm.j(Condition::OVERFLOW, overflow, distance);
            self.masm.movsxlq(value, tmp);
        } else {
            rt::dcheck!(smi_values_are32_bits());
            self.masm.move_smi(tmp, Smi::from_int(constant));
            self.masm.addq::<Register, Register>(tmp, value);
            self.masm.j(Condition::OVERFLOW, overflow, distance);
            Assembler::movq::<Register, Register>(&*self.masm, value, tmp);
        }
    }

    /// Computes a tagged Smi Add/Sub into |output|. |output| may alias |lhs|.
    /// Jumps to |overflow| without modifying |lhs| when the result is not a Smi.
    #[inline]
    pub unsafe fn smi_add_sub_and_jump_if_overflow(
        &self,
        output: Register,
        lhs: Register,
        rhs: TaggedSmi,
        operation: Operation,
        overflow: Ptr<Label>,
        distance: LabelDistance,
    ) {
        // DCHECK(IsInlineSmiArithmeticBinaryOperationSupported(operation));
        rt::object!(scope = ScratchRegisterScope::construct(self.p()));
        let result = scope.acquire_scratch();
        if smi_values_are31_bits() {
            self.masm.movl::<Register, Register>(result, lhs);
            match operation {
                Operation::Add => {
                    self.masm.addl::<Register, Immediate>(result, Immediate::from_smi(rhs));
                }
                Operation::Subtract => {
                    self.masm.subl::<Register, Immediate>(result, Immediate::from_smi(rhs));
                }
                _ => {
                    unreachable!();
                }
            }
            self.masm.j(Condition::OVERFLOW, overflow, distance);
            self.masm.movl::<Register, Register>(output, result);
        } else {
            rt::dcheck!(smi_values_are32_bits());
            let tmp = scope.acquire_scratch();
            self.masm.move_smi(tmp, rhs);
            Assembler::movq::<Register, Register>(&*self.masm, result, lhs);
            match operation {
                Operation::Add => {
                    self.masm.addq::<Register, Register>(result, tmp);
                }
                Operation::Subtract => {
                    self.masm.subq_ps::<Register, Register>(result, tmp);
                }
                _ => {
                    unreachable!();
                }
            }
            self.masm.j(Condition::OVERFLOW, overflow, distance);
            Assembler::movq::<Register, Register>(&*self.masm, output, result);
        }
    }

    /// Computes BitwiseAnd/BitwiseOr/BitwiseXor/ShiftRight in place.
    /// TODO(yuheng): Add support for ShiftLeft and ShiftRightLogical with overflow
    /// checks. They are currently omitted because their results can exceed the Smi
    /// range.
    #[inline]
    pub unsafe fn smi_bitwise_op(&self, lhs: Register, rhs: TaggedSmi, operation: Operation) {
        // DCHECK(IsInlineSmiBitwiseBinaryOperationSupported(operation));
        if smi_values_are31_bits() {
            match operation {
                Operation::ShiftRight => {
                    let shift = rhs.value() & 31;
                    if shift == 0 {
                        return;
                    }
                    // Shift the tagged value, then clear the bit shifted into the Smi tag.
                    const { assert!(SMI_TAG == 0) };
                    self.masm.sarl_register(lhs, Immediate::new(shift));
                    self.masm.andl_register::<Immediate>(lhs, Immediate::new(!SMI_TAG_MASK as i32));
                }
                Operation::BitwiseAnd => {
                    self.masm.andl_register::<Immediate>(lhs, Immediate::from_smi(rhs));
                }
                Operation::BitwiseOr => {
                    self.masm.orl_register::<Immediate>(lhs, Immediate::from_smi(rhs));
                }
                Operation::BitwiseXor => {
                    self.masm.xorl_register::<Immediate>(lhs, Immediate::from_smi(rhs));
                }
                _ => {
                    unreachable!();
                }
            }
        } else {
            rt::dcheck!(smi_values_are32_bits());
            rt::object!(scope = ScratchRegisterScope::construct(self.p()));
            let tmp = scope.acquire_scratch();
            match operation {
                Operation::ShiftRight => {
                    let shift = rhs.value() & 31;
                    if shift == 0 {
                        return;
                    }
                    // Combine untagging with the shift, then restore the Smi tag and
                    // padding.
                    self.masm.sarq_register(lhs, Immediate::new(SMI_SHIFT_SIZE + SMI_TAG_SIZE + shift));
                    self.masm.shlq_register(lhs, Immediate::new(SMI_SHIFT_SIZE + SMI_TAG_SIZE));
                }
                Operation::BitwiseAnd => {
                    self.masm.move_smi(tmp, rhs);
                    self.masm.andq_register::<Register>(lhs, tmp);
                }
                Operation::BitwiseOr => {
                    self.masm.move_smi(tmp, rhs);
                    self.masm.orq_register::<Register>(lhs, tmp);
                }
                Operation::BitwiseXor => {
                    self.masm.move_smi(tmp, rhs);
                    self.masm.xorq_register::<Register>(lhs, tmp);
                }
                _ => {
                    unreachable!();
                }
            }
        }
    }

    /// cmp_tagged
    #[inline]
    pub unsafe fn jump_if_tagged_operand(
        &self,
        cc: Condition,
        value: Register,
        operand: Operand,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        Assembler::cmp_tagged::<Register, Operand>(&*self.masm, value, operand);
        self.masm.j(cc, target, distance);
    }

    #[inline]
    pub unsafe fn jump_if_tagged_operand_operand(
        &self,
        cc: Condition,
        operand: Operand,
        value: Register,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        Assembler::cmp_tagged::<Operand, Register>(&*self.masm, operand, value);
        self.masm.j(cc, target, distance);
    }

    /// Jumps to the true or false target if the value is a static root known to by
    /// truthy/falsy, fallthrough otherwise.
    #[inline]
    pub unsafe fn jump_if_static_root_to_boolean(
        &self,
        value: Register,
        true_target: Ptr<Label>,
        true_distance: LabelDistance,
        false_target: Ptr<Label>,
        false_distance: LabelDistance,
    ) {
        const {
            assert!(
                crate::static_roots::UndefinedValue as usize + size_of::<Undefined>()
                    == crate::static_roots::NullValue as usize
            )
        };
        const {
            assert!(
                crate::static_roots::FalseValue as usize + size_of::<False>()
                    == crate::static_roots::TrueValue as usize
            )
        };
        // Smi zero is falsey.
        self.masm.cmp_smi(value, Smi::zero());
        self.masm.j(Condition::EQUAL, false_target, false_distance);
        // Other Smis are true.
        self.masm.jump_if_smi(value, true_target, true_distance);
        // The falsey static roots are at the start of the cage, just before the true
        // value.
        Assembler::cmp_tagged::<Register, Immediate>(
            &*self.masm,
            value,
            Immediate::new(crate::static_roots::TrueValue as i32),
        );
        self.masm.j(Condition::UNSIGNED_LESS_THAN, false_target, false_distance);
        self.masm.j(Condition::EQUAL, true_target, true_distance);
        // Fallthrough for more complex cases.
    }

    #[inline]
    pub unsafe fn jump_if_byte(
        &self,
        cc: Condition,
        value: Register,
        byte: i32,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.masm.cmpb(value, byte);
        self.masm.j(cc, target, distance);
    }

    #[inline]
    pub unsafe fn move__3(&self, output: bytecode_register::Register, source: Register) {
        Assembler::movq::<Operand, Register>(&*self.masm, Self::register_frame_operand(output), source);
    }

    #[inline]
    pub unsafe fn move_tagged_index(&self, output: Register, value: TaggedTaggedIndex) {
        self.masm.move_tagged_index(output, value);
    }
}

rt::forward!(BaselineAssembler as Move<TaggedTaggedIndex>: move_(&self, output: Register, value: TaggedTaggedIndex) = Self::move_tagged_index);

impl BaselineAssembler {
    #[inline]
    pub unsafe fn move_operand_operand(&self, output: Operand, source: Register) {
        Assembler::movq::<Operand, Register>(&*self.masm, output, source);
    }

    #[inline]
    pub unsafe fn move_external_reference(&self, output: Register, reference: ExternalReference) {
        self.masm.move_external_reference(output, reference);
    }

    #[inline]
    pub unsafe fn move_heap_object(&self, output: Register, value: Handle_2<HeapObject>) {
        self.masm.move_heap_object(output, value, RelocInfoMode::FULL_EMBEDDED_OBJECT);
    }
}

rt::forward!(BaselineAssembler as Move<Handle_2<HeapObject>>: move_(&self, output: Register, value: Handle_2<HeapObject>) = Self::move_heap_object);

impl BaselineAssembler {
    #[inline]
    pub unsafe fn move_i32(&self, output: Register, value: i32) { self.masm.move_(output, value as isize); }
}

rt::forward!(BaselineAssembler as Move<i32>: move_(&self, output: Register, value: i32) = Self::move_i32);

#[inline]
pub unsafe fn push_single(masm: Ptr<MacroAssembler>, source: RootIndex) { masm.push_root(source); }

rt::forward!(Ptr<MacroAssembler> as PushSingle<RootIndex>: push_single(masm: Self, source: RootIndex) = push_single);

#[inline]
pub unsafe fn push_single_register(masm: Ptr<MacroAssembler>, reg: Register) { masm.push_register(reg); }

rt::forward!(Ptr<MacroAssembler> as PushSingle<Register>: push_single(masm: Self, reg: Register) = push_single_register);

#[inline]
pub unsafe fn push_single_tagged_index(masm: Ptr<MacroAssembler>, value: TaggedTaggedIndex) { masm.push(value); }

rt::forward!(Ptr<MacroAssembler> as PushSingle<TaggedTaggedIndex>: push_single(masm: Self, value: TaggedTaggedIndex) = push_single_tagged_index);

#[inline]
pub unsafe fn push_single_smi(masm: Ptr<MacroAssembler>, value: TaggedSmi) { masm.push_smi(value); }

rt::forward!(Ptr<MacroAssembler> as PushSingle<TaggedSmi>: push_single(masm: Self, value: TaggedSmi) = push_single_smi);

#[inline]
pub unsafe fn push_single_heap_object(masm: Ptr<MacroAssembler>, object: Handle_2<HeapObject>) {
    masm.push_heap_object(object);
}

#[inline]
pub unsafe fn push_single_operand(masm: Ptr<MacroAssembler>, operand: Operand) { masm.push_operand(operand); }

rt::forward!(Ptr<MacroAssembler> as PushSingle<Operand>: push_single(masm: Self, operand: Operand) = push_single_operand);

#[inline]
pub unsafe fn push_single_register_2(masm: Ptr<MacroAssembler>, source: bytecode_register::Register) {
    push_single_operand(masm, BaselineAssembler::register_frame_operand(source));
}

rt::forward!(Ptr<MacroAssembler> as PushSingle<bytecode_register::Register>: push_single(masm: Self, source: bytecode_register::Register) = push_single_register_2);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushHelper<Arg> {
    pub _empty: u8,
    pub _of: PhantomData<Arg>,
}

impl<T: Copy> PushHelper<Handle_2<T>> {
    #[inline]
    pub unsafe fn push_handle(basm: Ptr<BaselineAssembler>, arg: Handle_2<T>) -> i32 {
        push_single_heap_object(basm.masm(), Handle_2::from_handle(arg));
        1
    }
}

impl<Arg: Copy> PushHelper<Arg> {
    #[inline]
    pub unsafe fn push(basm: Ptr<BaselineAssembler>, arg: Arg) -> i32
    where
        Ptr<MacroAssembler>: PushSingle<Arg>,
    {
        <Ptr<MacroAssembler> as PushSingle<Arg>>::push_single(basm.masm(), arg);
        1
    }

    #[inline]
    pub unsafe fn push_reverse(basm: Ptr<BaselineAssembler>, arg: Arg) -> i32
    where
        Ptr<MacroAssembler>: PushSingle<Arg>,
    {
        Self::push(basm, arg)
    }
}

pub trait PushSingle<T>: Sized {
    unsafe fn push_single(masm: Ptr<MacroAssembler>, value: T);
}

impl<T: Copy> Push<Handle_2<T>> for PushHelper<Handle_2<T>> {
    #[inline(always)]
    unsafe fn push(basm: Ptr<BaselineAssembler>, arg: Handle_2<T>) -> i32 {
        PushHelper::<Handle_2<T>>::push_handle(basm, arg)
    }
}

rt::forward!(PushHelper<Operand> as Push<Operand>: push(basm: Ptr<BaselineAssembler>, arg: Operand) -> i32 = Self::push);
rt::forward!(PushHelper<Register> as Push<Register>: push(basm: Ptr<BaselineAssembler>, arg: Register) -> i32 = Self::push);
rt::forward!(PushHelper<RootIndex> as Push<RootIndex>: push(basm: Ptr<BaselineAssembler>, arg: RootIndex) -> i32 = Self::push);
rt::forward!(PushHelper<TaggedSmi> as Push<TaggedSmi>: push(basm: Ptr<BaselineAssembler>, arg: TaggedSmi) -> i32 = Self::push);
rt::forward!(PushHelper<TaggedTaggedIndex> as Push<TaggedTaggedIndex>: push(basm: Ptr<BaselineAssembler>, arg: TaggedTaggedIndex) -> i32 = Self::push);
rt::forward!(PushHelper<bytecode_register::Register> as Push<bytecode_register::Register>: push(basm: Ptr<BaselineAssembler>, arg: bytecode_register::Register) -> i32 = Self::push);

impl<Arg: Copy> PushReverse<Arg> for PushHelper<Arg>
where
    Ptr<MacroAssembler>: PushSingle<Arg>,
{
    #[inline(always)]
    unsafe fn push_reverse(basm: Ptr<BaselineAssembler>, arg: Arg) -> i32 { PushHelper::<Arg>::push_reverse(basm, arg) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushHelperRegisterList {
    pub _empty: u8,
}

impl PushHelperRegisterList {
    #[inline]
    pub unsafe fn push(basm: Ptr<BaselineAssembler>, list: RegisterList) -> i32 {
        for reg_index in 0..list.register_count() {
            push_single_register_2(basm.masm(), list.index(reg_index as usize));
        }
        list.register_count()
    }

    #[inline]
    pub unsafe fn push_reverse(basm: Ptr<BaselineAssembler>, list: RegisterList) -> i32 {
        let mut reg_index = list.register_count().wrapping_sub(1);
        while reg_index >= 0 {
            push_single_register_2(basm.masm(), list.index(reg_index as usize));
            reg_index -= 1;
        }
        list.register_count()
    }
}

rt::forward!(PushHelperRegisterList as Push<RegisterList>: push(basm: Ptr<BaselineAssembler>, list: RegisterList) -> i32 = Self::push);
rt::forward!(PushHelperRegisterList as PushReverse<RegisterList>: push_reverse(basm: Ptr<BaselineAssembler>, list: RegisterList) -> i32 = Self::push_reverse);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper0 {
    pub _empty: u8,
}

impl PushAllHelper0 {
    #[inline]
    pub unsafe fn push(masm: Ptr<BaselineAssembler>) -> i32 { 0 }

    #[inline]
    pub unsafe fn push_reverse(masm: Ptr<BaselineAssembler>) -> i32 { 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper<Args0, Args1> {
    pub _empty: u8,
    pub _of: PhantomData<(Args0, Args1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper1<Args0> {
    pub _empty: u8,
    pub _of: PhantomData<Args0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper3<Args0, Args1, Args2> {
    pub _empty: u8,
    pub _of: PhantomData<(Args0, Args1, Args2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_2<Args1, Args2, Args3> {
    pub _empty: u8,
    pub _of: PhantomData<(Args1, Args2, Args3)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelperSmi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelperRegister {
    pub _empty: u8,
}

impl<Args0: Copy, Args1: Copy> PushAllHelper<Args0, Args1> {
    #[inline]
    pub unsafe fn push<T: Copy>(masm: Ptr<BaselineAssembler>, arg: Args0, args: Args1) -> i32
    where
        PushHelper<Args0>: Push<Args0>,
        T: Push<Args1>,
    {
        let nargs = <PushHelper<Args0> as Push<Args0>>::push(masm, arg);
        nargs.wrapping_add(PushAllHelper1::<Args1>::push::<T>(masm, args))
    }

    #[inline]
    pub unsafe fn push_reverse<T: Copy>(masm: Ptr<BaselineAssembler>, arg: Args0, args: Args1) -> i32
    where
        T: PushReverse<Args1>,
        Ptr<MacroAssembler>: PushSingle<Args0>,
    {
        let nargs = PushAllHelper1::<Args1>::push_reverse::<T>(masm, args);
        nargs.wrapping_add(PushHelper::<Args0>::push_reverse(masm, arg))
    }
}

impl<Args0: Copy> PushAllHelper1<Args0> {
    #[inline]
    pub unsafe fn push<T: Copy>(masm: Ptr<BaselineAssembler>, arg: Args0) -> i32
    where
        T: Push<Args0>,
    {
        let nargs = <T as Push<Args0>>::push(masm, arg);
        nargs.wrapping_add(PushAllHelper0::push(masm))
    }

    #[inline]
    pub unsafe fn push_reverse<T: Copy>(masm: Ptr<BaselineAssembler>, arg: Args0) -> i32
    where
        T: PushReverse<Args0>,
    {
        let nargs = PushAllHelper0::push_reverse(masm);
        nargs.wrapping_add(<T as PushReverse<Args0>>::push_reverse(masm, arg))
    }
}

impl<Args0: Copy, Args1: Copy, Args2: Copy> PushAllHelper3<Args0, Args1, Args2> {
    #[inline]
    pub unsafe fn push(masm: Ptr<BaselineAssembler>, arg: Args0, args: Args1, args_2: Args2) -> i32
    where
        PushHelper<Args0>: Push<Args0>,
        PushHelper<Args1>: Push<Args1>,
        PushHelper<Args2>: Push<Args2>,
    {
        let nargs = <PushHelper<Args0> as Push<Args0>>::push(masm, arg);
        nargs.wrapping_add(PushAllHelper::<Args1, Args2>::push::<PushHelper<Args2>>(masm, args, args_2))
    }
}

impl<Args1: Copy, Args2: Copy, Args3: Copy> PushAllHelper_2<Args1, Args2, Args3> {
    #[inline]
    pub unsafe fn push(masm: Ptr<BaselineAssembler>, arg: Register, args: Args1, args_2: Args2, args_3: Args3) -> i32
    where
        PushHelper<Args1>: Push<Args1>,
        PushHelper<Args2>: Push<Args2>,
        PushHelper<Args3>: Push<Args3>,
    {
        let nargs = PushHelper::push(masm, arg);
        nargs.wrapping_add(PushAllHelper3::<Args1, Args2, Args3>::push(masm, args, args_2, args_3))
    }
}

impl PushAllHelperSmi {
    #[inline]
    pub unsafe fn push(
        masm: Ptr<BaselineAssembler>,
        arg: bytecode_register::Register,
        args: Register,
        args_2: TaggedSmi,
        args_3: Operand,
        args_4: TaggedTaggedIndex,
    ) -> i32 {
        let nargs = PushHelper::push(masm, arg);
        nargs.wrapping_add(PushAllHelper_2::push(masm, args, args_2, args_3, args_4))
    }
}

impl PushAllHelperRegister {
    #[inline]
    pub unsafe fn push(
        masm: Ptr<BaselineAssembler>,
        arg: bytecode_register::Register,
        args: bytecode_register::Register,
        args_2: Register,
        args_3: TaggedSmi,
        args_4: Operand,
        args_5: TaggedTaggedIndex,
    ) -> i32 {
        let nargs = PushHelper::push(masm, arg);
        nargs.wrapping_add(PushAllHelperSmi::push(masm, args, args_2, args_3, args_4, args_5))
    }
}

impl<Args0: Copy> PushAllHelper3<Args0, bytecode_register::Register, bytecode_register::Register> {
    #[inline]
    pub unsafe fn push_reverse(
        masm: Ptr<BaselineAssembler>,
        arg: Args0,
        args: bytecode_register::Register,
        args_2: bytecode_register::Register,
    ) -> i32
    where
        Ptr<MacroAssembler>: PushSingle<Args0>,
    {
        let nargs = PushAllHelper::<bytecode_register::Register, bytecode_register::Register>::push_reverse::<
            PushHelper<bytecode_register::Register>,
        >(masm, args, args_2);
        nargs.wrapping_add(PushHelper::<Args0>::push_reverse(masm, arg))
    }
}

pub trait Push<T>: Sized {
    unsafe fn push(basm: Ptr<BaselineAssembler>, arg: T) -> i32;
}

pub trait PushReverse<T>: Sized {
    unsafe fn push_reverse(basm: Ptr<BaselineAssembler>, arg: T) -> i32;
}

impl BaselineAssembler {
    /// Push the given values, in the given order. If the stack needs alignment
    /// (looking at you Arm64), the stack is padded from the front (i.e. before the
    /// first value is pushed).
    ///
    /// This supports pushing a RegisterList as the last value -- the list is
    /// iterated and each interpreter Register is pushed.
    ///
    /// The total number of values pushed is returned. Note that this might be
    /// different from sizeof(T...), specifically if there was a RegisterList.
    #[inline]
    pub unsafe fn push_2(&self) -> i32 { PushAllHelper0::push(self.p()) }

    #[inline]
    pub unsafe fn push_3<T0: Copy, T1: Copy, T: Copy>(&self, vals: T0, vals_2: T1) -> i32
    where
        PushHelper<T0>: Push<T0>,
        T: Push<T1>,
    {
        PushAllHelper::<T0, T1>::push::<T>(self.p(), vals, vals_2)
    }

    #[inline]
    pub unsafe fn push<T0: Copy, T: Copy>(&self, vals: T0) -> i32
    where
        T: Push<T0>,
    {
        PushAllHelper1::<T0>::push::<T>(self.p(), vals)
    }

    #[inline]
    pub unsafe fn push_register<T0: Copy>(
        &self,
        vals: T0,
        vals_2: bytecode_register::Register,
        vals_3: bytecode_register::Register,
    ) -> i32
    where
        PushHelper<T0>: Push<T0>,
    {
        PushAllHelper3::<T0, bytecode_register::Register, bytecode_register::Register>::push(
            self.p(),
            vals,
            vals_2,
            vals_3,
        )
    }

    /// Like Push(vals...), but pushes in reverse order, to support our reversed
    /// order argument JS calling convention. Doesn't return the number of
    /// arguments pushed though.
    ///
    /// Note that padding is still inserted before the first pushed value (i.e. the
    /// last value).
    #[inline]
    pub unsafe fn push_reverse<T0: Copy, T: Copy>(&self, vals: T0)
    where
        T: PushReverse<T0>,
    {
        PushAllHelper1::<T0>::push_reverse::<T>(self.p(), vals);
    }

    #[inline]
    pub unsafe fn push_reverse_register<T0: Copy>(
        &self,
        vals: T0,
        vals_2: bytecode_register::Register,
        vals_3: bytecode_register::Register,
    ) where
        Ptr<MacroAssembler>: PushSingle<T0>,
    {
        PushAllHelper3::<T0, bytecode_register::Register, bytecode_register::Register>::push_reverse(
            self.p(),
            vals,
            vals_2,
            vals_3,
        );
    }

    #[inline]
    pub unsafe fn push_reverse_2<T0: Copy, T1: Copy, T: Copy>(&self, vals: T0, vals_2: T1)
    where
        T: PushReverse<T1>,
        Ptr<MacroAssembler>: PushSingle<T0>,
    {
        PushAllHelper::<T0, T1>::push_reverse::<T>(self.p(), vals, vals_2);
    }

    #[inline]
    pub unsafe fn push_object_boilerplate_description(
        &self,
        vals: Register,
        vals_2: Handle_2<ObjectBoilerplateDescription>,
        vals_3: Register,
        vals_4: TaggedSmi,
    ) -> i32 {
        PushAllHelper_2::push(self.p(), vals, vals_2, vals_3, vals_4)
    }

    #[inline]
    pub unsafe fn push_register_register(
        &self,
        vals: bytecode_register::Register,
        vals_2: bytecode_register::Register,
        vals_3: Register,
        vals_4: TaggedSmi,
        vals_5: Operand,
        vals_6: TaggedTaggedIndex,
    ) -> i32 {
        PushAllHelperRegister::push(self.p(), vals, vals_2, vals_3, vals_4, vals_5, vals_6)
    }

    /// Pop values off the stack into the given registers.
    ///
    /// Note that this inserts into registers in the given order, i.e. in reverse
    /// order if the registers were pushed. This means that to spill registers,
    /// push and pop have to be in reverse order, e.g.
    ///
    ///     Push(r1, r2, ..., rN);
    ///     ClobberRegisters();
    ///     Pop(rN, ..., r2, r1);
    ///
    /// On stack-alignment architectures, any padding is popped off after the last
    /// register. This the behaviour of Push, which means that the above code still
    /// works even if the number of registers doesn't match stack alignment.
    #[inline]
    pub unsafe fn pop_register(&self, registers: Register, registers_2: Register) {
        self.masm.pop(registers);
        self.masm.pop(registers_2);
    }

    #[inline]
    pub unsafe fn pop(&self, registers: Register) { self.masm.pop(registers); }

    #[inline]
    pub unsafe fn load_tagged_field(&self, output: Register, source: Register, offset: i32) {
        self.masm.load_tagged_field(output, field_operand(source, offset));
    }

    #[inline]
    pub unsafe fn load_tagged_signed_field_and_untag(&self, output: Register, source: Register, offset: i32) {
        self.masm.smi_untag_field(output, field_operand(source, offset));
    }

    #[inline]
    pub unsafe fn load_word8_field(&self, output: Register, source: Register, offset: i32) {
        self.masm.movb(output, field_operand(source, offset));
    }

    #[inline]
    pub unsafe fn store_tagged_signed_field(&self, target: Register, offset: i32, value: TaggedSmi) {
        self.masm.store_tagged_signed_field(field_operand(target, offset), value);
    }

    #[inline]
    pub unsafe fn store_tagged_field_with_write_barrier(&self, target: Register, offset: i32, value: Register) {
        let scratch = WriteBarrierDescriptor::slot_address_register();
        rt::dcheck!(!are_aliased(target, value, scratch));
        self.masm.store_tagged_field_register(field_operand(target, offset), value);
        self.masm.record_write_field(
            target,
            offset,
            value,
            scratch,
            SaveFPRegsMode::Ignore,
            SmiCheck::Inline,
            ReadOnlyCheck::Inline,
            SlotDescriptor::for_direct_pointer_slot(),
        );
    }

    // Loads compressed pointer or loads from compressed pointer. This is because
    // X64 supports complex addressing mode, pointer decompression can be done by
    // [%compressed_base + %r1 + K].

    #[inline]
    pub unsafe fn load_tagged_field_tagged_register(&self, output: TaggedRegister, source: Register, offset: i32) {
        self.masm.load_tagged_field_tagged_register(output, field_operand(source, offset));
    }

    #[inline]
    pub unsafe fn load_tagged_field_2_tagged_registers(
        &self,
        output: TaggedRegister,
        source: TaggedRegister,
        offset: i32,
    ) {
        self.masm.load_tagged_field_tagged_register(output, field_operand_tagged_register(source, offset));
    }

    #[inline]
    pub unsafe fn load_tagged_field_tagged_register_register(
        &self,
        output: Register,
        source: TaggedRegister,
        offset: i32,
    ) {
        self.masm.load_tagged_field(output, field_operand_tagged_register(source, offset));
    }

    #[inline]
    pub unsafe fn load_fixed_array_element_tagged_register(&self, output: Register, array: TaggedRegister, index: i32) {
        self.load_tagged_field_tagged_register_register(
            output,
            array,
            FixedArray::offset_of_data_start_fixed_array().wrapping_add(index.wrapping_mul(TAGGED_SIZE)),
        );
    }

    #[inline]
    pub unsafe fn load_fixed_array_element_2_tagged_registers(
        &self,
        output: TaggedRegister,
        array: TaggedRegister,
        index: i32,
    ) {
        self.load_tagged_field_2_tagged_registers(
            output,
            array,
            FixedArray::offset_of_data_start_fixed_array().wrapping_add(index.wrapping_mul(TAGGED_SIZE)),
        );
    }

    /// Falls through and sets scratch_and_result to 0 on failure, jumps to
    /// on_result on success.
    #[inline]
    pub unsafe fn try_load_optimized_osr_code(
        &self,
        scratch_and_result: Register,
        feedback_vector: Register,
        slot: FeedbackSlot,
        on_result: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.masm.try_load_optimized_osr_code(
            scratch_and_result,
            CodeKind::MAGLEV,
            feedback_vector,
            slot,
            on_result,
            distance,
        );
    }

    /// Loads the feedback cell from the function, and sets flags on add so that
    /// we can compare afterward.
    #[inline]
    pub unsafe fn add_to_interrupt_budget_and_jump_if_not_exceeded(
        &self,
        weight: i32,
        skip_interrupt_label: Ptr<Label>,
    ) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.p()));
        let feedback_cell = scratch_scope.acquire_scratch();
        self.load_feedback_cell(feedback_cell);
        self.masm.addl::<Operand, Immediate>(
            field_operand(feedback_cell, offset_of!(FeedbackCell, interrupt_budget) as i32),
            Immediate::new(weight),
        );
        if !skip_interrupt_label.is_null() {
            rt::dcheck!(weight < 0);
            self.masm.j(Condition::GreaterEqual, skip_interrupt_label, LabelDistance::Far);
        }
    }

    #[inline]
    pub unsafe fn add_to_interrupt_budget_and_jump_if_not_exceeded_register(
        &self,
        weight: Register,
        skip_interrupt_label: Ptr<Label>,
    ) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.p()));
        let feedback_cell = scratch_scope.acquire_scratch();
        self.load_feedback_cell(feedback_cell);
        self.masm.addl::<Operand, Register>(
            field_operand(feedback_cell, offset_of!(FeedbackCell, interrupt_budget) as i32),
            weight,
        );
        if !skip_interrupt_label.is_null() {
            self.masm.j(Condition::GreaterEqual, skip_interrupt_label, LabelDistance::Far);
        }
    }

    #[inline]
    pub unsafe fn lda_context_slot_no_cell(
        &self,
        context: Register,
        index: u32,
        mut depth: u32,
        compression_mode: CompressionMode,
        output: Register,
    ) {
        // [context] is coming from interpreter frame so it is already decompressed
        // when pointer compression is enabled. In order to make use of complex
        // addressing mode, any intermediate context pointer is loaded in compressed
        // form.
        if depth == 0 {
            self.load_tagged_field(output, context, Context::offset_of_element_at(index as i32));
        } else {
            let tagged = TaggedRegister::new(context);
            self.load_tagged_field_tagged_register(tagged, context, Context::PREVIOUS_OFFSET);
            depth -= 1;
            while depth > 0 {
                self.load_tagged_field_2_tagged_registers(tagged, tagged, Context::PREVIOUS_OFFSET);
                depth -= 1;
            }
            self.load_tagged_field_tagged_register_register(
                output,
                tagged,
                Context::offset_of_element_at(index as i32),
            );
            if matches!(compression_mode, CompressionMode::ForceDecompression) {
                self.masm.orq_register::<Register>(tagged.reg(), PTR_COMPR_CAGE_BASE_REGISTER);
            }
        }
    }

    #[inline]
    pub unsafe fn sta_context_slot_no_cell(&self, context: Register, value: Register, index: u32, mut depth: u32) {
        // [context] is coming from interpreter frame so it is already decompressed
        // when pointer compression is enabled. In order to make use of complex
        // addressing mode, any intermediate context pointer is loaded in compressed
        // form.
        if depth > 0 {
            let tagged = TaggedRegister::new(context);
            self.load_tagged_field_tagged_register(tagged, context, Context::PREVIOUS_OFFSET);
            depth -= 1;
            while depth > 0 {
                self.load_tagged_field_2_tagged_registers(tagged, tagged, Context::PREVIOUS_OFFSET);
                depth -= 1;
            }
            // Decompress tagged pointer.
            self.masm.orq_register::<Register>(tagged.reg(), PTR_COMPR_CAGE_BASE_REGISTER);
        }
        self.store_tagged_field_with_write_barrier(context, Context::offset_of_element_at(index as i32), value);
    }

    #[inline]
    pub unsafe fn lda_module_variable(&self, context: Register, mut cell_index: i32, mut depth: u32) {
        // [context] is coming from interpreter frame so it is already decompressed.
        // In order to make use of complex addressing mode when pointer compression is
        // enabled, any intermediate context pointer is loaded in compressed form.
        let tagged = TaggedRegister::new(context);
        if depth == 0 {
            self.load_tagged_field_tagged_register(tagged, context, Context::EXTENSION_OFFSET);
        } else {
            self.load_tagged_field_tagged_register(tagged, context, Context::PREVIOUS_OFFSET);
            depth -= 1;
            while depth > 0 {
                self.load_tagged_field_2_tagged_registers(tagged, tagged, Context::PREVIOUS_OFFSET);
                depth -= 1;
            }
            self.load_tagged_field_2_tagged_registers(tagged, tagged, Context::EXTENSION_OFFSET);
        }
        if cell_index > 0 {
            self.load_tagged_field_2_tagged_registers(
                tagged,
                tagged,
                offset_of!(SourceTextModule, regular_exports) as i32,
            );
            // The actual array index is (cell_index - 1).
            cell_index -= 1;
        } else {
            self.load_tagged_field_2_tagged_registers(
                tagged,
                tagged,
                offset_of!(SourceTextModule, regular_imports) as i32,
            );
            // The actual array index is (-cell_index - 1).
            cell_index = cell_index.wrapping_neg().wrapping_sub(1);
        }
        self.load_fixed_array_element_2_tagged_registers(tagged, tagged, cell_index);
        self.load_tagged_field_tagged_register_register(
            INTERPRETER_ACCUMULATOR_REGISTER,
            tagged,
            offset_of!(Cell, maybe_value) as i32,
        );
    }

    #[inline]
    pub unsafe fn sta_module_variable(&self, context: Register, value: Register, mut cell_index: i32, mut depth: u32) {
        // [context] is coming from interpreter frame so it is already decompressed.
        // In order to make use of complex addressing mode when pointer compression is
        // enabled, any intermediate context pointer is loaded in compressed form.
        let tagged = TaggedRegister::new(context);
        if depth == 0 {
            self.load_tagged_field_tagged_register(tagged, context, Context::EXTENSION_OFFSET);
        } else {
            self.load_tagged_field_tagged_register(tagged, context, Context::PREVIOUS_OFFSET);
            depth -= 1;
            while depth > 0 {
                self.load_tagged_field_2_tagged_registers(tagged, tagged, Context::PREVIOUS_OFFSET);
                depth -= 1;
            }
            self.load_tagged_field_2_tagged_registers(tagged, tagged, Context::EXTENSION_OFFSET);
        }
        self.load_tagged_field_2_tagged_registers(tagged, tagged, offset_of!(SourceTextModule, regular_exports) as i32);
        // The actual array index is (cell_index - 1).
        cell_index = cell_index.wrapping_sub(1);
        self.load_fixed_array_element_tagged_register(context, tagged, cell_index);
        self.store_tagged_field_with_write_barrier(context, offset_of!(Cell, maybe_value) as i32, value);
    }

    #[inline]
    pub unsafe fn increment_smi(&self, lhs: Operand) { self.masm.smi_add_constant(lhs, Smi::from_int(1)); }

    #[inline]
    pub unsafe fn switch(&self, reg: Register, case_value_base: i32, labels: Ptr<Ptr<Label>>, num_labels: i32) {
        rt::object!(scope = ScratchRegisterScope::construct(self.p()));
        self.masm.switch(scope.acquire_scratch(), reg, case_value_base, labels, num_labels);
    }

    #[inline]
    pub unsafe fn emit_return(masm: Ptr<MacroAssembler>) {
        let mut basm = Self::new(masm);
        let weight = BaselineLeaveFrameDescriptor::weight_register();
        let params_size = BaselineLeaveFrameDescriptor::params_size_register();
        let mut skip_interrupt_label = Label::new();
        basm.add_to_interrupt_budget_and_jump_if_not_exceeded_register(weight, skip_interrupt_label.p());
        basm.masm().smi_tag(params_size);
        basm.push_3::<_, _, PushHelper<Register>>(params_size, INTERPRETER_ACCUMULATOR_REGISTER);
        basm.load_context(CONTEXT_REGISTER);
        basm.push::<Operand, PushHelper<Operand>>({
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::FUNCTION_OFFSET));
            *v
        });
        basm.call_runtime(FunctionId::BytecodeBudgetInterrupt_Sparkplug, 1);
        basm.pop_register(INTERPRETER_ACCUMULATOR_REGISTER, params_size);
        basm.masm().smi_untag_unsigned(params_size);
        basm.bind(skip_interrupt_label.p());
        rt::object!(scope = ScratchRegisterScope::construct(basm.p()));
        let scratch = scope.acquire_scratch();
        let actual_params_size = scratch;
        // Compute the size of the actual parameters + receiver.
        Assembler::movq::<Register, Operand>(&*basm.masm(), actual_params_size, {
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::ARG_C_OFFSET));
            *v
        });
        // If actual is bigger than formal, then we should use it to free up the stack
        // arguments.
        Assembler::cmpq::<Register, Register>(&*basm.masm(), params_size, actual_params_size);
        basm.masm().cmovq(Condition::LESS_THAN, params_size, actual_params_size);
        // Leave the frame (also dropping the register file).
        basm.masm().leave_frame(StackFrame::BASELINE);
        // Drop receiver + arguments.
        basm.masm().drop_arguments_with_scratch(params_size, scratch);
        basm.masm().ret();
    }
}
