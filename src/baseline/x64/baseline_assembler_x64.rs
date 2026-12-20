// Use of this source code is governed by a BSD-style license that can be
// Copyright 2021 the V8 project authors. All rights reserved.
// found in the LICENSE file.
//
// From src/baseline/x64/baseline-assembler-x64-inl.h

use crate::include::v8_internal::{SMI_SHIFT_SIZE, SMI_TAG, SMI_TAG_MASK, SMI_TAG_SIZE, smi_values_are31_bits};
use crate::src::base::logging::unreachable;
use crate::src::baseline::baseline_assembler::{BaselineAssembler, CompressionMode, Move};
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
use crate::src::handles::handles::Handle;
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
use crate::src::objects::name::Name;
use crate::src::objects::oddball::{False, Undefined};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::tagged::{TaggedSmi, TaggedTaggedIndex};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::utils::utils::FeedbackSlot;
use rt::offset_of;

/// Avoid using SCRATCH_REGISTER(==r10) since the macro-assembler doesn't use
/// this scope and will conflict.
pub static SCRATCH_REGISTERS: rt::Const<[Register; 5]> = rt::Const::new([R8, R9, R11, R12, R15]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScratchRegisterScope {
    pub assembler: *mut BaselineAssembler,
    pub prev_scope: *mut ScratchRegisterScope,
    pub registers_used: i32,
}

impl ScratchRegisterScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, assembler: *mut BaselineAssembler) {
        (*this).assembler = assembler;
        (*this).prev_scope = (*assembler).scratch_register_scope;
        (*this).registers_used = if (*this).prev_scope.is_null() { 0 } else { (*(*this).prev_scope).registers_used };
        (*(*this).assembler).scratch_register_scope = this;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).assembler).scratch_register_scope = (*this).prev_scope; }

    #[inline]
    pub unsafe fn acquire_scratch(this: *mut Self) -> Register {
        let v = (*this).registers_used;
        (*this).registers_used = v.wrapping_add(1);
        *(SCRATCH_REGISTERS.p() as *const Register).offset(v as isize)
    }
}

impl rt::Destroy for ScratchRegisterScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScratchRegisterScope) { ScratchRegisterScope::destroy(this) }
}

impl BaselineAssembler {
    #[inline]
    pub unsafe fn register_frame_operand(interpreter_register: bytecode_register::Register) -> Operand {
        rt::local!(v = Operand::construct(RBP, interpreter_register.to_operand().wrapping_mul(SYSTEM_POINTER_SIZE)));
        *v
    }

    #[inline]
    pub unsafe fn register_frame_address(
        this: *mut Self,
        interpreter_register: bytecode_register::Register,
        rscratch: Register,
    ) {
        Assembler::leaq((*this).masm as *mut Assembler, rscratch, {
            rt::local!(
                v = Operand::construct(RBP, interpreter_register.to_operand().wrapping_mul(SYSTEM_POINTER_SIZE))
            );
            *v
        });
    }

    #[inline]
    pub unsafe fn feedback_vector_operand(this: *mut Self) -> Operand {
        rt::local!(v = Operand::construct(RBP, UnoptimizedFrameConstants::FEEDBACK_VECTOR_FROM_FP));
        *v
    }

    #[inline]
    pub unsafe fn feedback_cell_operand(this: *mut Self) -> Operand {
        rt::local!(v = Operand::construct(RBP, BaselineFrameConstants::FEEDBACK_CELL_FROM_FP));
        *v
    }

    #[inline]
    pub unsafe fn bind(this: *mut Self, label: *mut Label) { Assembler::bind((*this).masm as *mut Assembler, label); }

    /// Marks the current position as a valid jump target on CFI enabled
    /// architectures.
    #[inline]
    pub unsafe fn jump_target(this: *mut Self) { Assembler::endbr64((*this).masm as *mut Assembler); }

    #[inline]
    pub unsafe fn jump(this: *mut Self, target: *mut Label, distance: LabelDistance) {
        Assembler::jmp((*this).masm as *mut Assembler, target, distance);
    }

    #[inline]
    pub unsafe fn jump_if_root(
        this: *mut Self,
        value: Register,
        index: RootIndex,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        MacroAssembler::jump_if_root((*this).masm, value, index, target, distance);
    }

    #[inline]
    pub unsafe fn jump_if_not_root(
        this: *mut Self,
        value: Register,
        index: RootIndex,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        MacroAssembler::jump_if_not_root((*this).masm, value, index, target, distance);
    }

    #[inline]
    pub unsafe fn jump_if_smi(this: *mut Self, value: Register, target: *mut Label, distance: LabelDistance) {
        MacroAssembler::jump_if_smi((*this).masm, value, target, distance);
    }

    #[inline]
    pub unsafe fn jump_if_not_smi(this: *mut Self, value: Register, target: *mut Label, distance: LabelDistance) {
        MacroAssembler::jump_if_not_smi((*this).masm, value, target, distance);
    }

    #[inline]
    pub unsafe fn test_and_branch(
        this: *mut Self,
        value: Register,
        mask: i32,
        cc: Condition,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        if (mask & 0xff) == mask {
            Assembler::testb_immediate((*this).masm as *mut Assembler, value, Immediate::new(mask));
        } else {
            Assembler::testl::<Register, Immediate>((*this).masm as *mut Assembler, value, Immediate::new(mask));
        }
        Assembler::j((*this).masm as *mut Assembler, cc, target, distance);
    }

    /// Fast JS_RECEIVER test which assumes to receive either a primitive object or
    /// a js receiver.
    #[inline]
    pub unsafe fn jump_if_js_any_is_primitive(
        this: *mut Self,
        heap_object: Register,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        rt::object!(temps = ScratchRegisterScope::construct(this));
        let scratch = ScratchRegisterScope::acquire_scratch(temps);
        MacroAssembler::jump_if_js_any_is_primitive((*this).masm, heap_object, scratch, target, distance);
    }

    /// Might not load the map into the scratch register.
    #[inline]
    pub unsafe fn jump_if_object_type_fast(
        this: *mut Self,
        cc: Condition,
        object: Register,
        instance_type: InstanceType,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        rt::object!(temps = ScratchRegisterScope::construct(this));
        let scratch = ScratchRegisterScope::acquire_scratch(temps);
        if matches!(cc, Condition::Equal | Condition::NotEqual) {
            MacroAssembler::is_object_type((*this).masm, object, instance_type, scratch);
        } else {
            MacroAssembler::cmp_object_type((*this).masm, object, instance_type, scratch);
        }
        Assembler::j((*this).masm as *mut Assembler, cc, target, distance);
    }

    #[inline]
    pub unsafe fn jump_if_object_type(
        this: *mut Self,
        cc: Condition,
        object: Register,
        instance_type: InstanceType,
        map: Register,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        MacroAssembler::cmp_object_type((*this).masm, object, instance_type, map);
        Assembler::j((*this).masm as *mut Assembler, cc, target, distance);
    }

    #[inline]
    pub unsafe fn jump_if_smi_condition(
        this: *mut Self,
        cc: Condition,
        lhs: Register,
        smi: TaggedSmi,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        MacroAssembler::smi_compare_smi((*this).masm, lhs, smi);
        Assembler::j((*this).masm as *mut Assembler, cc, target, distance);
    }

    /// Jumps to |target| unless both |lhs| and |rhs| are Smis, using a single
    /// merged tag test.
    #[inline]
    pub unsafe fn jump_if_not_both_smi(
        this: *mut Self,
        lhs: Register,
        rhs: Register,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        rt::object!(temps = ScratchRegisterScope::construct(this));
        let tmp = ScratchRegisterScope::acquire_scratch(temps);
        Assembler::movq::<Register, Register>((*this).masm as *mut Assembler, tmp, lhs);
        Assembler::orq_register::<Register>((*this).masm as *mut Assembler, tmp, rhs);
        MacroAssembler::jump_if_not_smi((*this).masm, tmp, target, distance);
    }

    /// Compares two tagged values without asserting that they are Smis.
    #[inline]
    pub unsafe fn jump_if_tagged(
        this: *mut Self,
        cc: Condition,
        lhs: Register,
        rhs: Register,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        Assembler::cmp_tagged::<Register, Register>((*this).masm as *mut Assembler, lhs, rhs);
        Assembler::j((*this).masm as *mut Assembler, cc, target, distance);
    }

    /// value := value + Smi(constant). Jumps to |overflow| when the result is not
    /// a valid Smi.
    #[inline]
    pub unsafe fn smi_add_constant_and_jump_if_overflow(
        this: *mut Self,
        value: Register,
        constant: i32,
        overflow: *mut Label,
        distance: LabelDistance,
    ) {
        rt::object!(scope = ScratchRegisterScope::construct(this));
        let tmp = ScratchRegisterScope::acquire_scratch(scope);
        if smi_values_are31_bits() {
            Assembler::movl::<Register, Register>((*this).masm as *mut Assembler, tmp, value);
            Assembler::addl::<Register, Immediate>(
                (*this).masm as *mut Assembler,
                tmp,
                Immediate::from_smi(Smi::from_int(constant)),
            );
            Assembler::j((*this).masm as *mut Assembler, Condition::Overflow, overflow, distance);
            Assembler::movsxlq((*this).masm as *mut Assembler, value, tmp);
        } else {
            MacroAssembler::move_smi((*this).masm, tmp, Smi::from_int(constant));
            Assembler::addq::<Register, Register>((*this).masm as *mut Assembler, tmp, value);
            Assembler::j((*this).masm as *mut Assembler, Condition::Overflow, overflow, distance);
            Assembler::movq::<Register, Register>((*this).masm as *mut Assembler, value, tmp);
        }
    }

    /// Computes a tagged Smi Add/Sub into |output|. |output| may alias |lhs|.
    /// Jumps to |overflow| without modifying |lhs| when the result is not a Smi.
    #[inline]
    pub unsafe fn smi_add_sub_and_jump_if_overflow(
        this: *mut Self,
        output: Register,
        lhs: Register,
        rhs: TaggedSmi,
        operation: Operation,
        overflow: *mut Label,
        distance: LabelDistance,
    ) {
        rt::object!(scope = ScratchRegisterScope::construct(this));
        let result = ScratchRegisterScope::acquire_scratch(scope);
        if smi_values_are31_bits() {
            Assembler::movl::<Register, Register>((*this).masm as *mut Assembler, result, lhs);
            match operation {
                Operation::Add => {
                    Assembler::addl::<Register, Immediate>(
                        (*this).masm as *mut Assembler,
                        result,
                        Immediate::from_smi(rhs),
                    );
                }
                Operation::Subtract => {
                    Assembler::subl::<Register, Immediate>(
                        (*this).masm as *mut Assembler,
                        result,
                        Immediate::from_smi(rhs),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
            Assembler::j((*this).masm as *mut Assembler, Condition::Overflow, overflow, distance);
            Assembler::movl::<Register, Register>((*this).masm as *mut Assembler, output, result);
        } else {
            let tmp = ScratchRegisterScope::acquire_scratch(scope);
            MacroAssembler::move_smi((*this).masm, tmp, rhs);
            Assembler::movq::<Register, Register>((*this).masm as *mut Assembler, result, lhs);
            match operation {
                Operation::Add => {
                    Assembler::addq::<Register, Register>((*this).masm as *mut Assembler, result, tmp);
                }
                Operation::Subtract => {
                    Assembler::subq_ps::<Register, Register>((*this).masm as *mut Assembler, result, tmp);
                }
                _ => {
                    unreachable!();
                }
            }
            Assembler::j((*this).masm as *mut Assembler, Condition::Overflow, overflow, distance);
            Assembler::movq::<Register, Register>((*this).masm as *mut Assembler, output, result);
        }
    }

    /// Computes BitwiseAnd/BitwiseOr/BitwiseXor/ShiftRight in place.
    /// TODO(yuheng): Add support for ShiftLeft and ShiftRightLogical with overflow
    /// checks. They are currently omitted because their results can exceed the Smi
    /// range.
    #[inline]
    pub unsafe fn smi_bitwise_op(this: *mut Self, lhs: Register, rhs: TaggedSmi, operation: Operation) {
        if smi_values_are31_bits() {
            match operation {
                Operation::ShiftRight => {
                    let shift = rhs.value() & 31;
                    if shift == 0 {
                        return;
                    }
                    // Shift the tagged value, then clear the bit shifted into the Smi tag.
                    const { assert!(SMI_TAG == 0) };
                    Assembler::sarl_register((*this).masm as *mut Assembler, lhs, Immediate::new(shift));
                    Assembler::andl_register::<Immediate>(
                        (*this).masm as *mut Assembler,
                        lhs,
                        Immediate::new(!SMI_TAG_MASK as i32),
                    );
                }
                Operation::BitwiseAnd => {
                    Assembler::andl_register::<Immediate>(
                        (*this).masm as *mut Assembler,
                        lhs,
                        Immediate::from_smi(rhs),
                    );
                }
                Operation::BitwiseOr => {
                    Assembler::orl_register::<Immediate>((*this).masm as *mut Assembler, lhs, Immediate::from_smi(rhs));
                }
                Operation::BitwiseXor => {
                    Assembler::xorl_register::<Immediate>(
                        (*this).masm as *mut Assembler,
                        lhs,
                        Immediate::from_smi(rhs),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
        } else {
            rt::object!(scope = ScratchRegisterScope::construct(this));
            let tmp = ScratchRegisterScope::acquire_scratch(scope);
            match operation {
                Operation::ShiftRight => {
                    let shift = rhs.value() & 31;
                    if shift == 0 {
                        return;
                    }
                    // Combine untagging with the shift, then restore the Smi tag and
                    // padding.
                    Assembler::sarq_register(
                        (*this).masm as *mut Assembler,
                        lhs,
                        Immediate::new(SMI_SHIFT_SIZE + SMI_TAG_SIZE + shift),
                    );
                    Assembler::shlq_register(
                        (*this).masm as *mut Assembler,
                        lhs,
                        Immediate::new(SMI_SHIFT_SIZE + SMI_TAG_SIZE),
                    );
                }
                Operation::BitwiseAnd => {
                    MacroAssembler::move_smi((*this).masm, tmp, rhs);
                    Assembler::andq_register::<Register>((*this).masm as *mut Assembler, lhs, tmp);
                }
                Operation::BitwiseOr => {
                    MacroAssembler::move_smi((*this).masm, tmp, rhs);
                    Assembler::orq_register::<Register>((*this).masm as *mut Assembler, lhs, tmp);
                }
                Operation::BitwiseXor => {
                    MacroAssembler::move_smi((*this).masm, tmp, rhs);
                    Assembler::xorq_register::<Register>((*this).masm as *mut Assembler, lhs, tmp);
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
        this: *mut Self,
        cc: Condition,
        value: Register,
        operand: Operand,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        Assembler::cmp_tagged::<Register, Operand>((*this).masm as *mut Assembler, value, operand);
        Assembler::j((*this).masm as *mut Assembler, cc, target, distance);
    }

    #[inline]
    pub unsafe fn jump_if_tagged_operand_operand(
        this: *mut Self,
        cc: Condition,
        operand: Operand,
        value: Register,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        Assembler::cmp_tagged::<Operand, Register>((*this).masm as *mut Assembler, operand, value);
        Assembler::j((*this).masm as *mut Assembler, cc, target, distance);
    }

    /// Jumps to the true or false target if the value is a static root known to by
    /// truthy/falsy, fallthrough otherwise.
    #[inline]
    pub unsafe fn jump_if_static_root_to_boolean(
        this: *mut Self,
        value: Register,
        true_target: *mut Label,
        true_distance: LabelDistance,
        false_target: *mut Label,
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
        MacroAssembler::cmp_smi((*this).masm, value, Smi::zero());
        Assembler::j((*this).masm as *mut Assembler, Condition::Equal, false_target, false_distance);
        // Other Smis are true.
        MacroAssembler::jump_if_smi((*this).masm, value, true_target, true_distance);
        // The falsey static roots are at the start of the cage, just before the true
        // value.
        Assembler::cmp_tagged::<Register, Immediate>(
            (*this).masm as *mut Assembler,
            value,
            Immediate::new(crate::static_roots::TrueValue as i32),
        );
        Assembler::j((*this).masm as *mut Assembler, Condition::UnsignedLessThan, false_target, false_distance);
        Assembler::j((*this).masm as *mut Assembler, Condition::Equal, true_target, true_distance);
        // Fallthrough for more complex cases.
    }

    #[inline]
    pub unsafe fn jump_if_byte(
        this: *mut Self,
        cc: Condition,
        value: Register,
        byte: i32,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        MacroAssembler::cmpb((*this).masm, value, byte);
        Assembler::j((*this).masm as *mut Assembler, cc, target, distance);
    }

    #[inline]
    pub unsafe fn move__3(this: *mut Self, output: bytecode_register::Register, source: Register) {
        Assembler::movq::<Operand, Register>(
            (*this).masm as *mut Assembler,
            Self::register_frame_operand(output),
            source,
        );
    }

    #[inline]
    pub unsafe fn move_tagged_index(this: *mut Self, output: Register, value: TaggedTaggedIndex) {
        MacroAssembler::move_tagged_index((*this).masm, output, value);
    }
}

impl Move<TaggedTaggedIndex> for BaselineAssembler {
    #[inline(always)]
    unsafe fn move_(this: *mut Self, output: Register, value: TaggedTaggedIndex) {
        BaselineAssembler::move_tagged_index(this, output, value)
    }
}

impl BaselineAssembler {
    #[inline]
    pub unsafe fn move_operand_operand(this: *mut Self, output: Operand, source: Register) {
        Assembler::movq::<Operand, Register>((*this).masm as *mut Assembler, output, source);
    }

    #[inline]
    pub unsafe fn move_external_reference(this: *mut Self, output: Register, reference: ExternalReference) {
        MacroAssembler::move_external_reference((*this).masm, output, reference);
    }

    #[inline]
    pub unsafe fn move_heap_object(this: *mut Self, output: Register, value: Handle<HeapObject>) {
        MacroAssembler::move_heap_object((*this).masm, output, value, RelocInfoMode::FULL_EMBEDDED_OBJECT);
    }
}

impl Move<Handle<HeapObject>> for BaselineAssembler {
    #[inline(always)]
    unsafe fn move_(this: *mut Self, output: Register, value: Handle<HeapObject>) {
        BaselineAssembler::move_heap_object(this, output, value)
    }
}

impl BaselineAssembler {
    #[inline]
    pub unsafe fn move_i32(this: *mut Self, output: Register, value: i32) {
        MacroAssembler::move_((*this).masm, output, value as isize);
    }
}

impl Move<i32> for BaselineAssembler {
    #[inline(always)]
    unsafe fn move_(this: *mut Self, output: Register, value: i32) { BaselineAssembler::move_i32(this, output, value) }
}

pub trait PushSingle<T>: Sized {
    unsafe fn push_single(masm: *mut MacroAssembler, value: T);
}

#[inline]
pub unsafe fn push_single(masm: *mut MacroAssembler, source: RootIndex) { MacroAssembler::push_root(masm, source); }

impl PushSingle<RootIndex> for *mut MacroAssembler {
    #[inline(always)]
    unsafe fn push_single(masm: Self, source: RootIndex) { push_single(masm, source) }
}

#[inline]
pub unsafe fn push_single_register(masm: *mut MacroAssembler, reg: Register) {
    MacroAssembler::push_register(masm, reg);
}

impl PushSingle<Register> for *mut MacroAssembler {
    #[inline(always)]
    unsafe fn push_single(masm: Self, reg: Register) { push_single_register(masm, reg) }
}

#[inline]
pub unsafe fn push_single_tagged_index(masm: *mut MacroAssembler, value: TaggedTaggedIndex) {
    MacroAssembler::push(masm, value);
}

impl PushSingle<TaggedTaggedIndex> for *mut MacroAssembler {
    #[inline(always)]
    unsafe fn push_single(masm: Self, value: TaggedTaggedIndex) { push_single_tagged_index(masm, value) }
}

#[inline]
pub unsafe fn push_single_smi(masm: *mut MacroAssembler, value: TaggedSmi) { MacroAssembler::push_smi(masm, value); }

impl PushSingle<TaggedSmi> for *mut MacroAssembler {
    #[inline(always)]
    unsafe fn push_single(masm: Self, value: TaggedSmi) { push_single_smi(masm, value) }
}

#[inline]
pub unsafe fn push_single_heap_object(masm: *mut MacroAssembler, object: Handle<HeapObject>) {
    MacroAssembler::push_heap_object(masm, object);
}

#[inline]
pub unsafe fn push_single_operand(masm: *mut MacroAssembler, operand: Operand) {
    MacroAssembler::push_operand(masm, operand);
}

impl PushSingle<Operand> for *mut MacroAssembler {
    #[inline(always)]
    unsafe fn push_single(masm: Self, operand: Operand) { push_single_operand(masm, operand) }
}

#[inline]
pub unsafe fn push_single_register_2(masm: *mut MacroAssembler, source: bytecode_register::Register) {
    push_single_operand(masm, BaselineAssembler::register_frame_operand(source));
}

impl PushSingle<bytecode_register::Register> for *mut MacroAssembler {
    #[inline(always)]
    unsafe fn push_single(masm: Self, source: bytecode_register::Register) { push_single_register_2(masm, source) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushHelper<Arg> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Arg>,
}

impl<T: Copy> PushHelper<Handle<T>> {
    #[inline]
    pub unsafe fn push_handle(basm: *mut BaselineAssembler, arg: Handle<T>) -> i32 {
        push_single_heap_object(BaselineAssembler::masm(basm), Handle::<HeapObject>::from_handle::<T>(arg));
        1
    }
}

impl<Arg: Copy> PushHelper<Arg> {
    #[inline]
    pub unsafe fn push(basm: *mut BaselineAssembler, arg: Arg) -> i32
    where
        *mut MacroAssembler: PushSingle<Arg>,
    {
        <*mut MacroAssembler as PushSingle<Arg>>::push_single(BaselineAssembler::masm(basm), arg);
        1
    }

    #[inline]
    pub unsafe fn push_reverse(basm: *mut BaselineAssembler, arg: Arg) -> i32
    where
        *mut MacroAssembler: PushSingle<Arg>,
    {
        Self::push(basm, arg)
    }
}

pub trait Push<T>: Sized {
    unsafe fn push(basm: *mut BaselineAssembler, arg: T) -> i32;
}

impl<T: Copy> Push<Handle<T>> for PushHelper<Handle<T>> {
    #[inline(always)]
    unsafe fn push(basm: *mut BaselineAssembler, arg: Handle<T>) -> i32 {
        PushHelper::<Handle<T>>::push_handle(basm, arg)
    }
}

impl Push<Operand> for PushHelper<Operand> {
    #[inline(always)]
    unsafe fn push(basm: *mut BaselineAssembler, arg: Operand) -> i32 { PushHelper::<Operand>::push(basm, arg) }
}

impl Push<Register> for PushHelper<Register> {
    #[inline(always)]
    unsafe fn push(basm: *mut BaselineAssembler, arg: Register) -> i32 { PushHelper::<Register>::push(basm, arg) }
}

impl Push<RootIndex> for PushHelper<RootIndex> {
    #[inline(always)]
    unsafe fn push(basm: *mut BaselineAssembler, arg: RootIndex) -> i32 { PushHelper::<RootIndex>::push(basm, arg) }
}

impl Push<TaggedSmi> for PushHelper<TaggedSmi> {
    #[inline(always)]
    unsafe fn push(basm: *mut BaselineAssembler, arg: TaggedSmi) -> i32 { PushHelper::<TaggedSmi>::push(basm, arg) }
}

impl Push<TaggedTaggedIndex> for PushHelper<TaggedTaggedIndex> {
    #[inline(always)]
    unsafe fn push(basm: *mut BaselineAssembler, arg: TaggedTaggedIndex) -> i32 {
        PushHelper::<TaggedTaggedIndex>::push(basm, arg)
    }
}

impl Push<bytecode_register::Register> for PushHelper<bytecode_register::Register> {
    #[inline(always)]
    unsafe fn push(basm: *mut BaselineAssembler, arg: bytecode_register::Register) -> i32 {
        PushHelper::<bytecode_register::Register>::push(basm, arg)
    }
}

pub trait PushReverse<T>: Sized {
    unsafe fn push_reverse(basm: *mut BaselineAssembler, arg: T) -> i32;
}

impl<Arg: Copy> PushReverse<Arg> for PushHelper<Arg>
where
    *mut MacroAssembler: PushSingle<Arg>,
{
    #[inline(always)]
    unsafe fn push_reverse(basm: *mut BaselineAssembler, arg: Arg) -> i32 { PushHelper::<Arg>::push_reverse(basm, arg) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushHelperRegisterList {
    pub _empty: u8,
}

impl PushHelperRegisterList {
    #[inline]
    pub unsafe fn push(basm: *mut BaselineAssembler, list: RegisterList) -> i32 {
        for reg_index in 0..list.register_count() {
            push_single_register_2(BaselineAssembler::masm(basm), list.index(reg_index as usize));
        }
        list.register_count()
    }

    #[inline]
    pub unsafe fn push_reverse(basm: *mut BaselineAssembler, list: RegisterList) -> i32 {
        let mut reg_index = list.register_count().wrapping_sub(1);
        while reg_index >= 0 {
            push_single_register_2(BaselineAssembler::masm(basm), list.index(reg_index as usize));
            reg_index -= 1;
        }
        list.register_count()
    }
}

impl Push<RegisterList> for PushHelperRegisterList {
    #[inline(always)]
    unsafe fn push(basm: *mut BaselineAssembler, list: RegisterList) -> i32 { PushHelperRegisterList::push(basm, list) }
}

impl PushReverse<RegisterList> for PushHelperRegisterList {
    #[inline(always)]
    unsafe fn push_reverse(basm: *mut BaselineAssembler, list: RegisterList) -> i32 {
        PushHelperRegisterList::push_reverse(basm, list)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_4 {
    pub _empty: u8,
}

impl PushAllHelper_4 {
    #[inline]
    pub unsafe fn push(masm: *mut BaselineAssembler) -> i32 { 0 }

    #[inline]
    pub unsafe fn push_reverse(masm: *mut BaselineAssembler) -> i32 { 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper<Args0, Args1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Args0, Args1)>,
}

pub type PushAllHelperName = PushAllHelper<Handle<Name>, Register>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_3<Args0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Args0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_2<Args0, Args1, Args2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Args0, Args1, Args2)>,
}

pub type PushAllHelperObjectBoilerplateDescription =
    PushAllHelper_2<Handle<ObjectBoilerplateDescription>, Register, TaggedSmi>;

pub type PushAllHelperSharedFunctionInfo = PushAllHelper<Handle<SharedFunctionInfo>, Register>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelperRegisterTagged<Args1, Args2, Args3> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Args1, Args2, Args3)>,
}

pub type PushAllHelperRegisterSmiObjectBoilerplateDescription =
    PushAllHelperRegisterTagged<Handle<ObjectBoilerplateDescription>, Register, TaggedSmi>;

pub type PushAllHelperRegisterTaggedIndex = PushAllHelperRegisterTagged<TaggedSmi, Operand, TaggedTaggedIndex>;

pub type PushAllHelperRootIndex = PushAllHelper_2<RootIndex, bytecode_register::Register, bytecode_register::Register>;

pub type PushAllHelperSmi = PushAllHelper_2<TaggedSmi, Operand, TaggedTaggedIndex>;

pub type PushAllHelperRegisterScopeInfo = PushAllHelper<bytecode_register::Register, Handle<ScopeInfo>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelperRegisterOperand {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelperRegisterSmiRegister {
    pub _empty: u8,
}

pub type PushAllHelperRegister =
    PushAllHelper_2<bytecode_register::Register, bytecode_register::Register, bytecode_register::Register>;

impl<Args0: Copy, Args1: Copy> PushAllHelper<Args0, Args1> {
    #[inline]
    pub unsafe fn push<T: Copy>(masm: *mut BaselineAssembler, arg: Args0, args: Args1) -> i32
    where
        PushHelper<Args0>: Push<Args0>,
        T: Push<Args1>,
    {
        let nargs = <PushHelper<Args0> as Push<Args0>>::push(masm, arg);
        nargs.wrapping_add(PushAllHelper_3::<Args1>::push::<T>(masm, args))
    }

    #[inline]
    pub unsafe fn push_reverse<T: Copy>(masm: *mut BaselineAssembler, arg: Args0, args: Args1) -> i32
    where
        T: PushReverse<Args1>,
        *mut MacroAssembler: PushSingle<Args0>,
    {
        let nargs = PushAllHelper_3::<Args1>::push_reverse::<T>(masm, args);
        nargs.wrapping_add(PushHelper::<Args0>::push_reverse(masm, arg))
    }
}

impl<Args0: Copy> PushAllHelper_3<Args0> {
    #[inline]
    pub unsafe fn push<T: Copy>(masm: *mut BaselineAssembler, arg: Args0) -> i32
    where
        T: Push<Args0>,
    {
        let nargs = <T as Push<Args0>>::push(masm, arg);
        nargs.wrapping_add(PushAllHelper_4::push(masm))
    }

    #[inline]
    pub unsafe fn push_reverse<T: Copy>(masm: *mut BaselineAssembler, arg: Args0) -> i32
    where
        T: PushReverse<Args0>,
    {
        let nargs = PushAllHelper_4::push_reverse(masm);
        nargs.wrapping_add(<T as PushReverse<Args0>>::push_reverse(masm, arg))
    }
}

impl<Args0: Copy, Args1: Copy, Args2: Copy> PushAllHelper_2<Args0, Args1, Args2> {
    #[inline]
    pub unsafe fn push(masm: *mut BaselineAssembler, arg: Args0, args: Args1, args_4: Args2) -> i32
    where
        PushHelper<Args0>: Push<Args0>,
        PushHelper<Args1>: Push<Args1>,
        PushHelper<Args2>: Push<Args2>,
    {
        let nargs = <PushHelper<Args0> as Push<Args0>>::push(masm, arg);
        nargs.wrapping_add(PushAllHelper::<Args1, Args2>::push::<PushHelper<Args2>>(masm, args, args_4))
    }
}

impl<Args1: Copy, Args2: Copy, Args3: Copy> PushAllHelperRegisterTagged<Args1, Args2, Args3> {
    #[inline]
    pub unsafe fn push(masm: *mut BaselineAssembler, arg: Register, args: Args1, args_4: Args2, args_5: Args3) -> i32
    where
        PushHelper<Args1>: Push<Args1>,
        PushHelper<Args2>: Push<Args2>,
        PushHelper<Args3>: Push<Args3>,
    {
        let nargs = PushHelper::<Register>::push(masm, arg);
        nargs.wrapping_add(PushAllHelper_2::<Args1, Args2, Args3>::push(masm, args, args_4, args_5))
    }
}

impl PushAllHelperRegisterOperand {
    #[inline]
    pub unsafe fn push(
        masm: *mut BaselineAssembler,
        arg: bytecode_register::Register,
        args: Register,
        args_4: TaggedSmi,
        args_5: Operand,
        args_6: TaggedTaggedIndex,
    ) -> i32 {
        let nargs = PushHelper::<bytecode_register::Register>::push(masm, arg);
        nargs.wrapping_add(PushAllHelperRegisterTaggedIndex::push(masm, args, args_4, args_5, args_6))
    }
}

impl PushAllHelperRegisterSmiRegister {
    #[inline]
    pub unsafe fn push(
        masm: *mut BaselineAssembler,
        arg: bytecode_register::Register,
        args: bytecode_register::Register,
        args_4: Register,
        args_5: TaggedSmi,
        args_6: Operand,
        args_7: TaggedTaggedIndex,
    ) -> i32 {
        let nargs = PushHelper::<bytecode_register::Register>::push(masm, arg);
        nargs.wrapping_add(PushAllHelperRegisterOperand::push(masm, args, args_4, args_5, args_6, args_7))
    }
}

impl<Args0: Copy> PushAllHelper_2<Args0, bytecode_register::Register, bytecode_register::Register> {
    #[inline]
    pub unsafe fn push_reverse(
        masm: *mut BaselineAssembler,
        arg: Args0,
        args: bytecode_register::Register,
        args_4: bytecode_register::Register,
    ) -> i32
    where
        *mut MacroAssembler: PushSingle<Args0>,
    {
        let nargs = PushAllHelper::<bytecode_register::Register, bytecode_register::Register>::push_reverse::<
            PushHelper<bytecode_register::Register>,
        >(masm, args, args_4);
        nargs.wrapping_add(PushHelper::<Args0>::push_reverse(masm, arg))
    }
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
    pub unsafe fn push_2(this: *mut Self) -> i32 { PushAllHelper_4::push(this) }

    #[inline]
    pub unsafe fn push_3<T0: Copy, T1: Copy, T: Copy>(this: *mut Self, vals: T0, vals_2: T1) -> i32
    where
        PushHelper<T0>: Push<T0>,
        T: Push<T1>,
    {
        PushAllHelper::<T0, T1>::push::<T>(this, vals, vals_2)
    }

    #[inline]
    pub unsafe fn push<T0: Copy, T: Copy>(this: *mut Self, vals: T0) -> i32
    where
        T: Push<T0>,
    {
        PushAllHelper_3::<T0>::push::<T>(this, vals)
    }

    #[inline]
    pub unsafe fn push_register<T0: Copy>(
        this: *mut Self,
        vals: T0,
        vals_2: bytecode_register::Register,
        vals_3: bytecode_register::Register,
    ) -> i32
    where
        PushHelper<T0>: Push<T0>,
    {
        PushAllHelper_2::<T0, bytecode_register::Register, bytecode_register::Register>::push(
            this, vals, vals_2, vals_3,
        )
    }

    /// Like Push(vals...), but pushes in reverse order, to support our reversed
    /// order argument JS calling convention. Doesn't return the number of
    /// arguments pushed though.
    ///
    /// Note that padding is still inserted before the first pushed value (i.e. the
    /// last value).
    #[inline]
    pub unsafe fn push_reverse<T0: Copy, T: Copy>(this: *mut Self, vals: T0)
    where
        T: PushReverse<T0>,
    {
        PushAllHelper_3::<T0>::push_reverse::<T>(this, vals);
    }

    #[inline]
    pub unsafe fn push_reverse_register<T0: Copy>(
        this: *mut Self,
        vals: T0,
        vals_2: bytecode_register::Register,
        vals_3: bytecode_register::Register,
    ) where
        *mut MacroAssembler: PushSingle<T0>,
    {
        PushAllHelper_2::<T0, bytecode_register::Register, bytecode_register::Register>::push_reverse(
            this, vals, vals_2, vals_3,
        );
    }

    #[inline]
    pub unsafe fn push_reverse_2<T0: Copy, T1: Copy, T: Copy>(this: *mut Self, vals: T0, vals_2: T1)
    where
        T: PushReverse<T1>,
        *mut MacroAssembler: PushSingle<T0>,
    {
        PushAllHelper::<T0, T1>::push_reverse::<T>(this, vals, vals_2);
    }

    #[inline]
    pub unsafe fn push_object_boilerplate_description(
        this: *mut Self,
        vals: Register,
        vals_2: Handle<ObjectBoilerplateDescription>,
        vals_3: Register,
        vals_4: TaggedSmi,
    ) -> i32 {
        PushAllHelperRegisterSmiObjectBoilerplateDescription::push(this, vals, vals_2, vals_3, vals_4)
    }

    #[inline]
    pub unsafe fn push_register_register(
        this: *mut Self,
        vals: bytecode_register::Register,
        vals_2: bytecode_register::Register,
        vals_3: Register,
        vals_4: TaggedSmi,
        vals_5: Operand,
        vals_6: TaggedTaggedIndex,
    ) -> i32 {
        PushAllHelperRegisterSmiRegister::push(this, vals, vals_2, vals_3, vals_4, vals_5, vals_6)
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
    pub unsafe fn pop_register(this: *mut Self, registers: Register, registers_2: Register) {
        MacroAssembler::pop((*this).masm, registers);
        MacroAssembler::pop((*this).masm, registers_2);
    }

    #[inline]
    pub unsafe fn pop(this: *mut Self, registers: Register) { MacroAssembler::pop((*this).masm, registers); }

    #[inline]
    pub unsafe fn load_tagged_field(this: *mut Self, output: Register, source: Register, offset: i32) {
        MacroAssembler::load_tagged_field((*this).masm, output, field_operand(source, offset));
    }

    #[inline]
    pub unsafe fn load_tagged_signed_field_and_untag(this: *mut Self, output: Register, source: Register, offset: i32) {
        MacroAssembler::smi_untag_field((*this).masm, output, field_operand(source, offset));
    }

    #[inline]
    pub unsafe fn load_word8_field(this: *mut Self, output: Register, source: Register, offset: i32) {
        Assembler::movb((*this).masm as *mut Assembler, output, field_operand(source, offset));
    }

    #[inline]
    pub unsafe fn store_tagged_signed_field(this: *mut Self, target: Register, offset: i32, value: TaggedSmi) {
        MacroAssembler::store_tagged_signed_field((*this).masm, field_operand(target, offset), value);
    }

    #[inline]
    pub unsafe fn store_tagged_field_with_write_barrier(
        this: *mut Self,
        target: Register,
        offset: i32,
        value: Register,
    ) {
        let scratch = WriteBarrierDescriptor::slot_address_register();
        MacroAssembler::store_tagged_field_register((*this).masm, field_operand(target, offset), value);
        MacroAssembler::record_write_field(
            (*this).masm,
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
    pub unsafe fn load_tagged_field_tagged_register(
        this: *mut Self,
        output: TaggedRegister,
        source: Register,
        offset: i32,
    ) {
        MacroAssembler::load_tagged_field_tagged_register((*this).masm, output, field_operand(source, offset));
    }

    #[inline]
    pub unsafe fn load_tagged_field_tagged_register_tagged_register(
        this: *mut Self,
        output: TaggedRegister,
        source: TaggedRegister,
        offset: i32,
    ) {
        MacroAssembler::load_tagged_field_tagged_register(
            (*this).masm,
            output,
            field_operand_tagged_register(source, offset),
        );
    }

    #[inline]
    pub unsafe fn load_tagged_field_tagged_register_register(
        this: *mut Self,
        output: Register,
        source: TaggedRegister,
        offset: i32,
    ) {
        MacroAssembler::load_tagged_field((*this).masm, output, field_operand_tagged_register(source, offset));
    }

    #[inline]
    pub unsafe fn load_fixed_array_element_tagged_register(
        this: *mut Self,
        output: Register,
        array: TaggedRegister,
        index: i32,
    ) {
        Self::load_tagged_field_tagged_register_register(
            this,
            output,
            array,
            FixedArray::offset_of_data_start_fixed_array().wrapping_add(index.wrapping_mul(TAGGED_SIZE)),
        );
    }

    #[inline]
    pub unsafe fn load_fixed_array_element_tagged_register_tagged_register(
        this: *mut Self,
        output: TaggedRegister,
        array: TaggedRegister,
        index: i32,
    ) {
        Self::load_tagged_field_tagged_register_tagged_register(
            this,
            output,
            array,
            FixedArray::offset_of_data_start_fixed_array().wrapping_add(index.wrapping_mul(TAGGED_SIZE)),
        );
    }

    /// Falls through and sets scratch_and_result to 0 on failure, jumps to
    /// on_result on success.
    #[inline]
    pub unsafe fn try_load_optimized_osr_code(
        this: *mut Self,
        scratch_and_result: Register,
        feedback_vector: Register,
        slot: FeedbackSlot,
        on_result: *mut Label,
        distance: LabelDistance,
    ) {
        MacroAssembler::try_load_optimized_osr_code(
            (*this).masm,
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
        this: *mut Self,
        weight: i32,
        skip_interrupt_label: *mut Label,
    ) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(this));
        let feedback_cell = ScratchRegisterScope::acquire_scratch(scratch_scope);
        Self::load_feedback_cell(this, feedback_cell);
        Assembler::addl::<Operand, Immediate>(
            (*this).masm as *mut Assembler,
            field_operand(feedback_cell, offset_of!(FeedbackCell, interrupt_budget) as i32),
            Immediate::new(weight),
        );
        if !skip_interrupt_label.is_null() {
            Assembler::j(
                (*this).masm as *mut Assembler,
                Condition::greater_equal,
                skip_interrupt_label,
                LabelDistance::Far,
            );
        }
    }

    #[inline]
    pub unsafe fn add_to_interrupt_budget_and_jump_if_not_exceeded_register(
        this: *mut Self,
        weight: Register,
        skip_interrupt_label: *mut Label,
    ) {
        rt::object!(scratch_scope = ScratchRegisterScope::construct(this));
        let feedback_cell = ScratchRegisterScope::acquire_scratch(scratch_scope);
        Self::load_feedback_cell(this, feedback_cell);
        Assembler::addl::<Operand, Register>(
            (*this).masm as *mut Assembler,
            field_operand(feedback_cell, offset_of!(FeedbackCell, interrupt_budget) as i32),
            weight,
        );
        if !skip_interrupt_label.is_null() {
            Assembler::j(
                (*this).masm as *mut Assembler,
                Condition::greater_equal,
                skip_interrupt_label,
                LabelDistance::Far,
            );
        }
    }

    #[inline]
    pub unsafe fn lda_context_slot_no_cell(
        this: *mut Self,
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
            Self::load_tagged_field(this, output, context, Context::offset_of_element_at(index as i32));
        } else {
            let mut tagged = TaggedRegister::new(context);
            Self::load_tagged_field_tagged_register(this, tagged, context, Context::PREVIOUS_OFFSET);
            depth -= 1;
            while depth > 0 {
                Self::load_tagged_field_tagged_register_tagged_register(this, tagged, tagged, Context::PREVIOUS_OFFSET);
                depth -= 1;
            }
            Self::load_tagged_field_tagged_register_register(
                this,
                output,
                tagged,
                Context::offset_of_element_at(index as i32),
            );
            if matches!(compression_mode, CompressionMode::ForceDecompression) {
                Assembler::orq_register::<Register>(
                    (*this).masm as *mut Assembler,
                    TaggedRegister::reg(&raw mut tagged),
                    PTR_COMPR_CAGE_BASE_REGISTER,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn sta_context_slot_no_cell(
        this: *mut Self,
        context: Register,
        value: Register,
        index: u32,
        mut depth: u32,
    ) {
        // [context] is coming from interpreter frame so it is already decompressed
        // when pointer compression is enabled. In order to make use of complex
        // addressing mode, any intermediate context pointer is loaded in compressed
        // form.
        if depth > 0 {
            let mut tagged = TaggedRegister::new(context);
            Self::load_tagged_field_tagged_register(this, tagged, context, Context::PREVIOUS_OFFSET);
            depth -= 1;
            while depth > 0 {
                Self::load_tagged_field_tagged_register_tagged_register(this, tagged, tagged, Context::PREVIOUS_OFFSET);
                depth -= 1;
            }
            // Decompress tagged pointer.
            Assembler::orq_register::<Register>(
                (*this).masm as *mut Assembler,
                TaggedRegister::reg(&raw mut tagged),
                PTR_COMPR_CAGE_BASE_REGISTER,
            );
        }
        Self::store_tagged_field_with_write_barrier(this, context, Context::offset_of_element_at(index as i32), value);
    }

    #[inline]
    pub unsafe fn lda_module_variable(this: *mut Self, context: Register, mut cell_index: i32, mut depth: u32) {
        // [context] is coming from interpreter frame so it is already decompressed.
        // In order to make use of complex addressing mode when pointer compression is
        // enabled, any intermediate context pointer is loaded in compressed form.
        let tagged = TaggedRegister::new(context);
        if depth == 0 {
            Self::load_tagged_field_tagged_register(this, tagged, context, Context::EXTENSION_OFFSET);
        } else {
            Self::load_tagged_field_tagged_register(this, tagged, context, Context::PREVIOUS_OFFSET);
            depth -= 1;
            while depth > 0 {
                Self::load_tagged_field_tagged_register_tagged_register(this, tagged, tagged, Context::PREVIOUS_OFFSET);
                depth -= 1;
            }
            Self::load_tagged_field_tagged_register_tagged_register(this, tagged, tagged, Context::EXTENSION_OFFSET);
        }
        if cell_index > 0 {
            Self::load_tagged_field_tagged_register_tagged_register(
                this,
                tagged,
                tagged,
                offset_of!(SourceTextModule, regular_exports) as i32,
            );
            // The actual array index is (cell_index - 1).
            cell_index -= 1;
        } else {
            Self::load_tagged_field_tagged_register_tagged_register(
                this,
                tagged,
                tagged,
                offset_of!(SourceTextModule, regular_imports) as i32,
            );
            // The actual array index is (-cell_index - 1).
            cell_index = cell_index.wrapping_neg().wrapping_sub(1);
        }
        Self::load_fixed_array_element_tagged_register_tagged_register(this, tagged, tagged, cell_index);
        Self::load_tagged_field_tagged_register_register(
            this,
            INTERPRETER_ACCUMULATOR_REGISTER,
            tagged,
            offset_of!(Cell, maybe_value) as i32,
        );
    }

    #[inline]
    pub unsafe fn sta_module_variable(
        this: *mut Self,
        context: Register,
        value: Register,
        mut cell_index: i32,
        mut depth: u32,
    ) {
        // [context] is coming from interpreter frame so it is already decompressed.
        // In order to make use of complex addressing mode when pointer compression is
        // enabled, any intermediate context pointer is loaded in compressed form.
        let tagged = TaggedRegister::new(context);
        if depth == 0 {
            Self::load_tagged_field_tagged_register(this, tagged, context, Context::EXTENSION_OFFSET);
        } else {
            Self::load_tagged_field_tagged_register(this, tagged, context, Context::PREVIOUS_OFFSET);
            depth -= 1;
            while depth > 0 {
                Self::load_tagged_field_tagged_register_tagged_register(this, tagged, tagged, Context::PREVIOUS_OFFSET);
                depth -= 1;
            }
            Self::load_tagged_field_tagged_register_tagged_register(this, tagged, tagged, Context::EXTENSION_OFFSET);
        }
        Self::load_tagged_field_tagged_register_tagged_register(
            this,
            tagged,
            tagged,
            offset_of!(SourceTextModule, regular_exports) as i32,
        );
        // The actual array index is (cell_index - 1).
        cell_index = cell_index.wrapping_sub(1);
        Self::load_fixed_array_element_tagged_register(this, context, tagged, cell_index);
        Self::store_tagged_field_with_write_barrier(this, context, offset_of!(Cell, maybe_value) as i32, value);
    }

    #[inline]
    pub unsafe fn increment_smi(this: *mut Self, lhs: Operand) {
        MacroAssembler::smi_add_constant((*this).masm, lhs, Smi::from_int(1));
    }

    #[inline]
    pub unsafe fn switch(
        this: *mut Self,
        reg: Register,
        case_value_base: i32,
        labels: *mut *mut Label,
        num_labels: i32,
    ) {
        rt::object!(scope = ScratchRegisterScope::construct(this));
        MacroAssembler::switch(
            (*this).masm,
            ScratchRegisterScope::acquire_scratch(scope),
            reg,
            case_value_base,
            labels,
            num_labels,
        );
    }

    #[inline]
    pub unsafe fn emit_return(masm: *mut MacroAssembler) {
        let mut basm = Self::new(masm);
        let weight = BaselineLeaveFrameDescriptor::weight_register();
        let params_size = BaselineLeaveFrameDescriptor::params_size_register();
        let mut skip_interrupt_label = Label::new();
        Self::add_to_interrupt_budget_and_jump_if_not_exceeded_register(
            &raw mut basm,
            weight,
            &raw mut skip_interrupt_label,
        );
        MacroAssembler::smi_tag(Self::masm(&raw mut basm), params_size);
        Self::push_3::<Register, Register, PushHelper<Register>>(
            &raw mut basm,
            params_size,
            INTERPRETER_ACCUMULATOR_REGISTER,
        );
        Self::load_context(&raw mut basm, CONTEXT_REGISTER);
        Self::push::<Operand, PushHelper<Operand>>(&raw mut basm, {
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::FUNCTION_OFFSET));
            *v
        });
        Self::call_runtime(&raw mut basm, FunctionId::BytecodeBudgetInterrupt_Sparkplug, 1);
        Self::pop_register(&raw mut basm, INTERPRETER_ACCUMULATOR_REGISTER, params_size);
        MacroAssembler::smi_untag_unsigned(Self::masm(&raw mut basm), params_size);
        Self::bind(&raw mut basm, &raw mut skip_interrupt_label);
        rt::object!(scope = ScratchRegisterScope::construct(&raw mut basm));
        let scratch = ScratchRegisterScope::acquire_scratch(scope);
        let actual_params_size = scratch;
        // Compute the size of the actual parameters + receiver.
        Assembler::movq::<Register, Operand>(Self::masm(&raw mut basm) as *mut Assembler, actual_params_size, {
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::ARG_C_OFFSET));
            *v
        });
        // If actual is bigger than formal, then we should use it to free up the stack
        // arguments.
        Assembler::cmpq::<Register, Register>(
            Self::masm(&raw mut basm) as *mut Assembler,
            params_size,
            actual_params_size,
        );
        Assembler::cmovq(
            Self::masm(&raw mut basm) as *mut Assembler,
            Condition::LessThan,
            params_size,
            actual_params_size,
        );
        // Leave the frame (also dropping the register file).
        MacroAssembler::leave_frame(Self::masm(&raw mut basm), StackFrame::BASELINE);
        // Drop receiver + arguments.
        MacroAssembler::drop_arguments_with_scratch(Self::masm(&raw mut basm), params_size, scratch);
        MacroAssembler::ret(Self::masm(&raw mut basm));
    }
}
