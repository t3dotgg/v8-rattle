// Use of this source code is governed by a BSD-style license that can be
// Copyright 2021 the V8 project authors. All rights reserved.
// found in the LICENSE file.
//
// From src/baseline/x64/baseline-assembler-x64-inl.h

use crate::include::v8_internal::{SmiValuesAre31Bits, kSmiShiftSize, kSmiTag, kSmiTagMask, kSmiTagSize};
use crate::src::base::logging::V8_Fatal;
use crate::src::baseline::baseline_assembler::{
    BaselineAssembler, BaselineAssembler_CompressionMode, baseline_assembler_compression_mode,
};
use crate::src::codegen::assembler::SlotDescriptor;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{BaselineLeaveFrameDescriptor, WriteBarrierDescriptor};
use crate::src::codegen::label::{Label, Label_Distance};
use crate::src::codegen::macro_assembler::{read_only_check, smi_check};
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::codegen::x64::assembler_x64::{
    Assembler, Condition, Immediate, Operand, greater_equal, kEqual, kLessThan, kNotEqual, kOverflow, kUnsignedLessThan,
};
use crate::src::codegen::x64::macro_assembler_x64::{FieldOperand, FieldOperand_TaggedRegister, MacroAssembler};
use crate::src::codegen::x64::register_x64::{
    Register, TaggedRegister, kContextRegister, kInterpreterAccumulatorRegister, kPtrComprCageBaseRegister, r11, r12,
    r15, r8, r9, rbp,
};
use crate::src::common::globals::{kSystemPointerSize, kTaggedSize, save_fp_regs_mode};
use crate::src::common::operation::{Operation, operation};
use crate::src::execution::frame_constants::{BaselineFrameConstants, StandardFrameConstants, UnoptimizedFrameConstants};
use crate::src::execution::frames::StackFrame;
use crate::src::handles::handles::Handle;
use crate::src::interpreter::bytecode_register::RegisterList;
use crate::src::objects::cell::Cell;
use crate::src::objects::code_kind::code_kind;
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
use crate::src::objects::tagged::{Tagged_Smi, Tagged_TaggedIndex};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::Runtime;
use crate::src::utils::utils::FeedbackSlot;
use rt::offset_of;

/// Avoid using kScratchRegister(==r10) since the macro-assembler doesn't use
/// this scope and will conflict.
pub static kScratchRegisters: rt::Const<[Register; 5]> = rt::Const::new([r8, r9, r11, r12, r15]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineAssembler_ScratchRegisterScope {
    pub assembler_: *mut BaselineAssembler,
    pub prev_scope_: *mut BaselineAssembler_ScratchRegisterScope,
    pub registers_used_: i32,
}

impl rt::Destroy for BaselineAssembler_ScratchRegisterScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BaselineAssembler_ScratchRegisterScope) {
        BaselineAssembler_ScratchRegisterScope::dtor(this)
    }
}

impl BaselineAssembler_ScratchRegisterScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, assembler: *mut BaselineAssembler) {
        (*this).assembler_ = assembler;
        (*this).prev_scope_ = (*assembler).scratch_register_scope_;
        (*this).registers_used_ =
            if (*this).prev_scope_.is_null() { 0 } else { (*(*this).prev_scope_).registers_used_ };
        (*(*this).assembler_).scratch_register_scope_ = this;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { (*(*this).assembler_).scratch_register_scope_ = (*this).prev_scope_; }

    #[inline]
    pub unsafe fn AcquireScratch(this: *mut Self) -> Register {
        let v_1 = (*this).registers_used_;
        (*this).registers_used_ = v_1.wrapping_add(1);
        *(kScratchRegisters.p() as *const Register).offset(v_1 as isize)
    }
}

impl BaselineAssembler {
    #[inline]
    pub unsafe fn RegisterFrameOperand(
        interpreter_register: crate::src::interpreter::bytecode_register::Register,
    ) -> Operand {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, rbp, interpreter_register.ToOperand().wrapping_mul(kSystemPointerSize));
        *v_1
    }

    #[inline]
    pub unsafe fn RegisterFrameAddress(
        this: *mut Self,
        interpreter_register: crate::src::interpreter::bytecode_register::Register,
        rscratch: Register,
    ) {
        Assembler::leaq_Register_Operand((*this).masm_ as *mut Assembler, rscratch, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rbp, interpreter_register.ToOperand().wrapping_mul(kSystemPointerSize));
            *v_1
        });
    }

    #[inline]
    pub unsafe fn FeedbackVectorOperand(this: *mut Self) -> Operand {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, rbp, UnoptimizedFrameConstants::kFeedbackVectorFromFp);
        *v_1
    }

    #[inline]
    pub unsafe fn FeedbackCellOperand(this: *mut Self) -> Operand {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, rbp, BaselineFrameConstants::kFeedbackCellFromFp);
        *v_1
    }

    #[inline]
    pub unsafe fn Bind(this: *mut Self, label: *mut Label) { Assembler::bind((*this).masm_ as *mut Assembler, label); }

    /// Marks the current position as a valid jump target on CFI enabled
    /// architectures.
    #[inline]
    pub unsafe fn JumpTarget(this: *mut Self) { Assembler::endbr64((*this).masm_ as *mut Assembler); }

    #[inline]
    pub unsafe fn Jump(this: *mut Self, target: *mut Label, distance: Label_Distance) {
        Assembler::jmp_Label_ptr((*this).masm_ as *mut Assembler, target, distance);
    }

    #[inline]
    pub unsafe fn JumpIfRoot(
        this: *mut Self,
        value: Register,
        index: RootIndex,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        MacroAssembler::JumpIfRoot((*this).masm_, value, index, target, distance);
    }

    #[inline]
    pub unsafe fn JumpIfNotRoot(
        this: *mut Self,
        value: Register,
        index: RootIndex,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        MacroAssembler::JumpIfNotRoot((*this).masm_, value, index, target, distance);
    }

    #[inline]
    pub unsafe fn JumpIfSmi(this: *mut Self, value: Register, target: *mut Label, distance: Label_Distance) {
        MacroAssembler::JumpIfSmi((*this).masm_, value, target, distance);
    }

    #[inline]
    pub unsafe fn JumpIfNotSmi(this: *mut Self, value: Register, target: *mut Label, distance: Label_Distance) {
        MacroAssembler::JumpIfNotSmi_Register((*this).masm_, value, target, distance);
    }

    #[inline]
    pub unsafe fn TestAndBranch(
        this: *mut Self,
        value: Register,
        mask: i32,
        cc: Condition,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        if (mask & 0xff) == mask {
            Assembler::testb_Register_Immediate((*this).masm_ as *mut Assembler, value, Immediate::new(mask));
        } else {
            Assembler::testl_Register_Immediate((*this).masm_ as *mut Assembler, value, Immediate::new(mask));
        }
        Assembler::j_Label_ptr((*this).masm_ as *mut Assembler, cc, target, distance);
    }

    /// Fast JS_RECEIVER test which assumes to receive either a primitive object or
    /// a js receiver.
    #[inline]
    pub unsafe fn JumpIfJSAnyIsPrimitive(
        this: *mut Self,
        heap_object: Register,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        rt::local!(temps, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(temps, this);
        let _temps = rt::guard(temps);
        let scratch = BaselineAssembler_ScratchRegisterScope::AcquireScratch(temps);
        MacroAssembler::JumpIfJSAnyIsPrimitive((*this).masm_, heap_object, scratch, target, distance);
    }

    /// Might not load the map into the scratch register.
    #[inline]
    pub unsafe fn JumpIfObjectTypeFast(
        this: *mut Self,
        cc: Condition,
        object: Register,
        instance_type: InstanceType,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        rt::local!(temps, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(temps, this);
        let _temps = rt::guard(temps);
        let scratch = BaselineAssembler_ScratchRegisterScope::AcquireScratch(temps);
        if cc == kEqual || cc == kNotEqual {
            MacroAssembler::IsObjectType((*this).masm_, object, instance_type, scratch);
        } else {
            MacroAssembler::CmpObjectType((*this).masm_, object, instance_type, scratch);
        }
        Assembler::j_Label_ptr((*this).masm_ as *mut Assembler, cc, target, distance);
    }

    #[inline]
    pub unsafe fn JumpIfObjectType(
        this: *mut Self,
        cc: Condition,
        object: Register,
        instance_type: InstanceType,
        map: Register,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        MacroAssembler::CmpObjectType((*this).masm_, object, instance_type, map);
        Assembler::j_Label_ptr((*this).masm_ as *mut Assembler, cc, target, distance);
    }

    #[inline]
    pub unsafe fn JumpIfSmi_Condition(
        this: *mut Self,
        cc: Condition,
        lhs: Register,
        smi: Tagged_Smi,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        MacroAssembler::SmiCompare_Register_Tagged_Smi((*this).masm_, lhs, smi);
        Assembler::j_Label_ptr((*this).masm_ as *mut Assembler, cc, target, distance);
    }

    /// Jumps to |target| unless both |lhs| and |rhs| are Smis, using a single
    /// merged tag test.
    #[inline]
    pub unsafe fn JumpIfNotBothSmi(
        this: *mut Self,
        lhs: Register,
        rhs: Register,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        rt::local!(temps, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(temps, this);
        let _temps = rt::guard(temps);
        let tmp = BaselineAssembler_ScratchRegisterScope::AcquireScratch(temps);
        Assembler::movq_Register_Register((*this).masm_ as *mut Assembler, tmp, lhs);
        Assembler::orq_Register_Register((*this).masm_ as *mut Assembler, tmp, rhs);
        MacroAssembler::JumpIfNotSmi_Register((*this).masm_, tmp, target, distance);
    }

    /// Compares two tagged values without asserting that they are Smis.
    #[inline]
    pub unsafe fn JumpIfTagged_Condition_Register_Register_Label_ptr_Distance(
        this: *mut Self,
        cc: Condition,
        lhs: Register,
        rhs: Register,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        Assembler::cmp_tagged_Register_Register((*this).masm_ as *mut Assembler, lhs, rhs);
        Assembler::j_Label_ptr((*this).masm_ as *mut Assembler, cc, target, distance);
    }

    /// value := value + Smi(constant). Jumps to |overflow| when the result is not
    /// a valid Smi.
    #[inline]
    pub unsafe fn SmiAddConstantAndJumpIfOverflow(
        this: *mut Self,
        value: Register,
        constant: i32,
        overflow: *mut Label,
        distance: Label_Distance,
    ) {
        rt::local!(scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scope, this);
        let _scope = rt::guard(scope);
        let tmp = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scope);
        if SmiValuesAre31Bits() {
            Assembler::movl_Register_Register((*this).masm_ as *mut Assembler, tmp, value);
            Assembler::addl_Register_Immediate(
                (*this).masm_ as *mut Assembler,
                tmp,
                Immediate::new_Tagged_Smi(Smi::FromInt(constant)),
            );
            Assembler::j_Label_ptr((*this).masm_ as *mut Assembler, kOverflow, overflow, distance);
            Assembler::movsxlq_Register((*this).masm_ as *mut Assembler, value, tmp);
        } else {
            MacroAssembler::Move_Register_Tagged_Smi((*this).masm_, tmp, Smi::FromInt(constant));
            Assembler::addq_Register_Register((*this).masm_ as *mut Assembler, tmp, value);
            Assembler::j_Label_ptr((*this).masm_ as *mut Assembler, kOverflow, overflow, distance);
            Assembler::movq_Register_Register((*this).masm_ as *mut Assembler, value, tmp);
        }
    }

    /// Computes a tagged Smi Add/Sub into |output|. |output| may alias |lhs|.
    /// Jumps to |overflow| without modifying |lhs| when the result is not a Smi.
    #[inline]
    pub unsafe fn SmiAddSubAndJumpIfOverflow(
        this: *mut Self,
        output: Register,
        lhs: Register,
        rhs: Tagged_Smi,
        operation: Operation,
        overflow: *mut Label,
        distance: Label_Distance,
    ) {
        rt::local!(scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scope, this);
        let _scope = rt::guard(scope);
        let result = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scope);
        if SmiValuesAre31Bits() {
            Assembler::movl_Register_Register((*this).masm_ as *mut Assembler, result, lhs);
            match operation {
                operation::kAdd => {
                    Assembler::addl_Register_Immediate(
                        (*this).masm_ as *mut Assembler,
                        result,
                        Immediate::new_Tagged_Smi(rhs),
                    );
                }
                operation::kSubtract => {
                    Assembler::subl_Register_Immediate(
                        (*this).masm_ as *mut Assembler,
                        result,
                        Immediate::new_Tagged_Smi(rhs),
                    );
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            Assembler::j_Label_ptr((*this).masm_ as *mut Assembler, kOverflow, overflow, distance);
            Assembler::movl_Register_Register((*this).masm_ as *mut Assembler, output, result);
        } else {
            let tmp = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scope);
            MacroAssembler::Move_Register_Tagged_Smi((*this).masm_, tmp, rhs);
            Assembler::movq_Register_Register((*this).masm_ as *mut Assembler, result, lhs);
            match operation {
                operation::kAdd => {
                    Assembler::addq_Register_Register((*this).masm_ as *mut Assembler, result, tmp);
                }
                operation::kSubtract => {
                    Assembler::subq_Register_Register((*this).masm_ as *mut Assembler, result, tmp);
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            Assembler::j_Label_ptr((*this).masm_ as *mut Assembler, kOverflow, overflow, distance);
            Assembler::movq_Register_Register((*this).masm_ as *mut Assembler, output, result);
        }
    }

    /// Computes BitwiseAnd/BitwiseOr/BitwiseXor/ShiftRight in place.
    /// TODO(yuheng): Add support for ShiftLeft and ShiftRightLogical with overflow
    /// checks. They are currently omitted because their results can exceed the Smi
    /// range.
    #[inline]
    pub unsafe fn SmiBitwiseOp(this: *mut Self, lhs: Register, rhs: Tagged_Smi, operation: Operation) {
        if SmiValuesAre31Bits() {
            match operation {
                operation::kShiftRight => {
                    let shift = rhs.value() & 31;
                    if shift == 0 {
                        return;
                    }
                    // Shift the tagged value, then clear the bit shifted into the Smi tag.
                    const { assert!(kSmiTag == 0) };
                    Assembler::sarl_Register((*this).masm_ as *mut Assembler, lhs, Immediate::new(shift));
                    Assembler::andl_Register_Immediate(
                        (*this).masm_ as *mut Assembler,
                        lhs,
                        Immediate::new(!kSmiTagMask as i32),
                    );
                }
                operation::kBitwiseAnd => {
                    Assembler::andl_Register_Immediate(
                        (*this).masm_ as *mut Assembler,
                        lhs,
                        Immediate::new_Tagged_Smi(rhs),
                    );
                }
                operation::kBitwiseOr => {
                    Assembler::orl_Register_Immediate(
                        (*this).masm_ as *mut Assembler,
                        lhs,
                        Immediate::new_Tagged_Smi(rhs),
                    );
                }
                operation::kBitwiseXor => {
                    Assembler::xorl_Register_Immediate(
                        (*this).masm_ as *mut Assembler,
                        lhs,
                        Immediate::new_Tagged_Smi(rhs),
                    );
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        } else {
            rt::local!(scope, BaselineAssembler_ScratchRegisterScope);
            BaselineAssembler_ScratchRegisterScope::ctor(scope, this);
            let _scope = rt::guard(scope);
            let tmp = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scope);
            match operation {
                operation::kShiftRight => {
                    let shift = rhs.value() & 31;
                    if shift == 0 {
                        return;
                    }
                    // Combine untagging with the shift, then restore the Smi tag and
                    // padding.
                    Assembler::sarq_Register(
                        (*this).masm_ as *mut Assembler,
                        lhs,
                        Immediate::new((kSmiShiftSize + kSmiTagSize).wrapping_add(shift)),
                    );
                    Assembler::shlq_Register(
                        (*this).masm_ as *mut Assembler,
                        lhs,
                        Immediate::new(kSmiShiftSize + kSmiTagSize),
                    );
                }
                operation::kBitwiseAnd => {
                    MacroAssembler::Move_Register_Tagged_Smi((*this).masm_, tmp, rhs);
                    Assembler::andq_Register_Register((*this).masm_ as *mut Assembler, lhs, tmp);
                }
                operation::kBitwiseOr => {
                    MacroAssembler::Move_Register_Tagged_Smi((*this).masm_, tmp, rhs);
                    Assembler::orq_Register_Register((*this).masm_ as *mut Assembler, lhs, tmp);
                }
                operation::kBitwiseXor => {
                    MacroAssembler::Move_Register_Tagged_Smi((*this).masm_, tmp, rhs);
                    Assembler::xorq_Register_Register((*this).masm_ as *mut Assembler, lhs, tmp);
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
    }

    /// cmp_tagged
    #[inline]
    pub unsafe fn JumpIfTagged_Condition_Register_Operand_Label_ptr_Distance(
        this: *mut Self,
        cc: Condition,
        value: Register,
        operand: Operand,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        Assembler::cmp_tagged_Register_Operand((*this).masm_ as *mut Assembler, value, operand);
        Assembler::j_Label_ptr((*this).masm_ as *mut Assembler, cc, target, distance);
    }

    #[inline]
    pub unsafe fn JumpIfTagged(
        this: *mut Self,
        cc: Condition,
        operand: Operand,
        value: Register,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        Assembler::cmp_tagged_Operand_Register((*this).masm_ as *mut Assembler, operand, value);
        Assembler::j_Label_ptr((*this).masm_ as *mut Assembler, cc, target, distance);
    }

    /// Jumps to the true or false target if the value is a static root known to by
    /// truthy/falsy, fallthrough otherwise.
    #[inline]
    pub unsafe fn JumpIfStaticRootToBoolean(
        this: *mut Self,
        value: Register,
        true_target: *mut Label,
        true_distance: Label_Distance,
        false_target: *mut Label,
        false_distance: Label_Distance,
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
        MacroAssembler::Cmp_Tagged_Smi((*this).masm_, value, Smi::zero());
        Assembler::j_Label_ptr((*this).masm_ as *mut Assembler, kEqual, false_target, false_distance);
        // Other Smis are true.
        MacroAssembler::JumpIfSmi((*this).masm_, value, true_target, true_distance);
        // The falsey static roots are at the start of the cage, just before the true
        // value.
        Assembler::cmp_tagged_Register_Immediate(
            (*this).masm_ as *mut Assembler,
            value,
            Immediate::new(crate::static_roots::TrueValue as i32),
        );
        Assembler::j_Label_ptr((*this).masm_ as *mut Assembler, kUnsignedLessThan, false_target, false_distance);
        Assembler::j_Label_ptr((*this).masm_ as *mut Assembler, kEqual, true_target, true_distance);
        // Fallthrough for more complex cases.
    }

    #[inline]
    pub unsafe fn JumpIfByte(
        this: *mut Self,
        cc: Condition,
        value: Register,
        byte: i32,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        MacroAssembler::Cmpb((*this).masm_, value, byte);
        Assembler::j_Label_ptr((*this).masm_ as *mut Assembler, cc, target, distance);
    }

    #[inline]
    pub unsafe fn baseline_Move_Register_Register_98329(
        this: *mut Self,
        output: crate::src::interpreter::bytecode_register::Register,
        source: Register,
    ) {
        Assembler::movq_Operand_Register((*this).masm_ as *mut Assembler, Self::RegisterFrameOperand(output), source);
    }

    #[inline]
    pub unsafe fn Move_Tagged_TaggedIndex(this: *mut Self, output: Register, value: Tagged_TaggedIndex) {
        MacroAssembler::Move_Register_Tagged_TaggedIndex((*this).masm_, output, value);
    }

    #[inline]
    pub unsafe fn Move_Operand_Register(this: *mut Self, output: Operand, source: Register) {
        Assembler::movq_Operand_Register((*this).masm_ as *mut Assembler, output, source);
    }

    #[inline]
    pub unsafe fn Move_ExternalReference(this: *mut Self, output: Register, reference: ExternalReference) {
        MacroAssembler::Move_Register_ExternalReference((*this).masm_, output, reference);
    }

    #[inline]
    pub unsafe fn Move_Handle_HeapObject(this: *mut Self, output: Register, value: Handle<HeapObject>) {
        MacroAssembler::Move_Register_Handle_HeapObject_Mode(
            (*this).masm_,
            output,
            value,
            RelocInfo::FULL_EMBEDDED_OBJECT,
        );
    }

    #[inline]
    pub unsafe fn Move(this: *mut Self, output: Register, value: i32) {
        MacroAssembler::Move_Register_isize((*this).masm_, output, value as isize);
    }
}

#[inline]
pub unsafe fn PushSingle_RootIndex(masm: *mut MacroAssembler, source: RootIndex) {
    MacroAssembler::PushRoot(masm, source);
}

#[inline]
pub unsafe fn detail_PushSingle_MacroAssembler_ptr_Register_4e1e1(masm: *mut MacroAssembler, reg: Register) {
    MacroAssembler::Push_Register(masm, reg);
}

#[inline]
pub unsafe fn PushSingle_Tagged_TaggedIndex(masm: *mut MacroAssembler, value: Tagged_TaggedIndex) {
    MacroAssembler::Push_Tagged_TaggedIndex(masm, value);
}

#[inline]
pub unsafe fn PushSingle_Tagged_Smi(masm: *mut MacroAssembler, value: Tagged_Smi) {
    MacroAssembler::Push_Tagged_Smi(masm, value);
}

#[inline]
pub unsafe fn PushSingle_Handle_HeapObject(masm: *mut MacroAssembler, object: Handle<HeapObject>) {
    MacroAssembler::Push_Handle_HeapObject(masm, object);
}

#[inline]
pub unsafe fn PushSingle(masm: *mut MacroAssembler, operand: Operand) { MacroAssembler::Push(masm, operand); }

#[inline]
pub unsafe fn detail_PushSingle_MacroAssembler_ptr_Register_c7c1e(
    masm: *mut MacroAssembler,
    source: crate::src::interpreter::bytecode_register::Register,
) {
    PushSingle(masm, BaselineAssembler::RegisterFrameOperand(source));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushHelper<Arg> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Arg>,
}

impl<T: Copy> PushHelper<Handle<T>> {
    #[inline]
    pub unsafe fn Push(basm: *mut BaselineAssembler, arg: Handle<T>) -> i32 {
        PushSingle_Handle_HeapObject(BaselineAssembler::masm(basm), Handle::<HeapObject>::new_T_172::<T>(arg));
        1
    }
}

impl PushHelper<Operand> {
    #[inline]
    pub unsafe fn Push_Operand(basm: *mut BaselineAssembler, arg: Operand) -> i32 {
        PushSingle(BaselineAssembler::masm(basm), arg);
        1
    }

    #[inline]
    pub unsafe fn PushReverse(basm: *mut BaselineAssembler, arg: Operand) -> i32 { Self::Push_Operand(basm, arg) }
}

impl PushHelper<Register> {
    #[inline]
    pub unsafe fn detail_Push_BaselineAssembler_ptr_Register_fb207(basm: *mut BaselineAssembler, arg: Register) -> i32 {
        detail_PushSingle_MacroAssembler_ptr_Register_4e1e1(BaselineAssembler::masm(basm), arg);
        1
    }
}

impl PushHelper<RootIndex> {
    #[inline]
    pub unsafe fn Push_RootIndex(basm: *mut BaselineAssembler, arg: RootIndex) -> i32 {
        PushSingle_RootIndex(BaselineAssembler::masm(basm), arg);
        1
    }

    #[inline]
    pub unsafe fn PushReverse_RootIndex(basm: *mut BaselineAssembler, arg: RootIndex) -> i32 {
        Self::Push_RootIndex(basm, arg)
    }
}

impl PushHelper<Tagged_Smi> {
    #[inline]
    pub unsafe fn Push_Tagged_Smi(basm: *mut BaselineAssembler, arg: Tagged_Smi) -> i32 {
        PushSingle_Tagged_Smi(BaselineAssembler::masm(basm), arg);
        1
    }
}

impl PushHelper<Tagged_TaggedIndex> {
    #[inline]
    pub unsafe fn Push_Tagged_TaggedIndex(basm: *mut BaselineAssembler, arg: Tagged_TaggedIndex) -> i32 {
        PushSingle_Tagged_TaggedIndex(BaselineAssembler::masm(basm), arg);
        1
    }
}

impl PushHelper<crate::src::interpreter::bytecode_register::Register> {
    #[inline]
    pub unsafe fn detail_Push_BaselineAssembler_ptr_Register_2b026(
        basm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        detail_PushSingle_MacroAssembler_ptr_Register_c7c1e(BaselineAssembler::masm(basm), arg);
        1
    }

    #[inline]
    pub unsafe fn PushReverse_Register(
        basm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        Self::detail_Push_BaselineAssembler_ptr_Register_2b026(basm, arg)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushHelper_RegisterList {
    pub _empty: u8,
}

impl PushHelper_RegisterList {
    #[inline]
    pub unsafe fn Push(basm: *mut BaselineAssembler, list: RegisterList) -> i32 {
        for reg_index in 0..list.register_count() {
            detail_PushSingle_MacroAssembler_ptr_Register_c7c1e(
                BaselineAssembler::masm(basm),
                list.op_index(reg_index as usize),
            );
        }
        list.register_count()
    }

    #[inline]
    pub unsafe fn PushReverse(basm: *mut BaselineAssembler, list: RegisterList) -> i32 {
        let mut reg_index = list.register_count().wrapping_sub(1);
        while reg_index >= 0 {
            detail_PushSingle_MacroAssembler_ptr_Register_c7c1e(
                BaselineAssembler::masm(basm),
                list.op_index(reg_index as usize),
            );
            reg_index = reg_index.wrapping_sub(1);
        }
        list.register_count()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_PushAllHelper_9f20a {
    pub _empty: u8,
}

impl detail_PushAllHelper_9f20a {
    #[inline]
    pub unsafe fn Push(masm: *mut BaselineAssembler) -> i32 { 0 }

    #[inline]
    pub unsafe fn PushReverse(masm: *mut BaselineAssembler) -> i32 { 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_PushAllHelper_8081d<Args0, Args1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Args0, Args1)>,
}

pub type PushAllHelper_Handle_Name_Register = detail_PushAllHelper_8081d<Handle<Name>, Register>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_PushAllHelper_39e15<Args0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Args0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_PushAllHelper_79daf<Args0, Args1, Args2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Args0, Args1, Args2)>,
}

pub type PushAllHelper_b3c7 = detail_PushAllHelper_79daf<Handle<ObjectBoilerplateDescription>, Register, Tagged_Smi>;

pub type PushAllHelper_dffd = detail_PushAllHelper_8081d<Handle<SharedFunctionInfo>, Register>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_PushAllHelper_c9985<Args1, Args2, Args3> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Args1, Args2, Args3)>,
}

pub type PushAllHelper_Register_8808 =
    detail_PushAllHelper_c9985<Handle<ObjectBoilerplateDescription>, Register, Tagged_Smi>;

pub type PushAllHelper_Register_6f2d = detail_PushAllHelper_c9985<Tagged_Smi, Operand, Tagged_TaggedIndex>;

pub type PushAllHelper_RootIndex_Register_Register = detail_PushAllHelper_79daf<
    RootIndex,
    crate::src::interpreter::bytecode_register::Register,
    crate::src::interpreter::bytecode_register::Register,
>;

pub type PushAllHelper_Tagged_Smi_5669 = detail_PushAllHelper_79daf<Tagged_Smi, Operand, Tagged_TaggedIndex>;

pub type PushAllHelper_Register_Handle_ScopeInfo =
    detail_PushAllHelper_8081d<crate::src::interpreter::bytecode_register::Register, Handle<ScopeInfo>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_Register_c8c9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_Register_bc7e {
    pub _empty: u8,
}

pub type PushAllHelper_Register_Register_Register = detail_PushAllHelper_79daf<
    crate::src::interpreter::bytecode_register::Register,
    crate::src::interpreter::bytecode_register::Register,
    crate::src::interpreter::bytecode_register::Register,
>;

impl<T: Copy> detail_PushAllHelper_8081d<Handle<T>, Register> {
    #[inline]
    pub unsafe fn Push(masm: *mut BaselineAssembler, arg: Handle<T>, args: Register) -> i32 {
        let nargs = PushHelper::<Handle<T>>::Push(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_39e15::<Register>::detail_Push_BaselineAssembler_ptr_Register_2d891(
            masm, args,
        ))
    }
}

impl<T: Copy> detail_PushAllHelper_39e15<Handle<T>> {
    #[inline]
    pub unsafe fn Push(masm: *mut BaselineAssembler, arg: Handle<T>) -> i32 {
        let nargs = PushHelper::<Handle<T>>::Push(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_9f20a::Push(masm))
    }
}

impl PushAllHelper_b3c7 {
    #[inline]
    pub unsafe fn Push_Handle_ObjectBoilerplateDescription(
        masm: *mut BaselineAssembler,
        arg: Handle<ObjectBoilerplateDescription>,
        args: Register,
        args_4: Tagged_Smi,
    ) -> i32 {
        let nargs = PushHelper::<Handle<ObjectBoilerplateDescription>>::Push(masm, arg);
        nargs.wrapping_add(
            detail_PushAllHelper_8081d::<Register, Tagged_Smi>::Push_BaselineAssembler_ptr_Register_Tagged_Smi(
                masm, args, args_4,
            ),
        )
    }
}

impl detail_PushAllHelper_8081d<Operand, Tagged_TaggedIndex> {
    #[inline]
    pub unsafe fn Push_Operand(masm: *mut BaselineAssembler, arg: Operand, args: Tagged_TaggedIndex) -> i32 {
        let nargs = PushHelper::<Operand>::Push_Operand(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_39e15::<Tagged_TaggedIndex>::Push_Tagged_TaggedIndex(masm, args))
    }
}

impl detail_PushAllHelper_39e15<Operand> {
    #[inline]
    pub unsafe fn Push_Operand(masm: *mut BaselineAssembler, arg: Operand) -> i32 {
        let nargs = PushHelper::<Operand>::Push_Operand(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_9f20a::Push(masm))
    }

    #[inline]
    pub unsafe fn PushReverse(masm: *mut BaselineAssembler, arg: Operand) -> i32 {
        let nargs = detail_PushAllHelper_9f20a::PushReverse(masm);
        nargs.wrapping_add(PushHelper::<Operand>::PushReverse(masm, arg))
    }
}

impl PushAllHelper_Register_8808 {
    #[inline]
    pub unsafe fn Push_Handle_ObjectBoilerplateDescription(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Handle<ObjectBoilerplateDescription>,
        args_4: Register,
        args_5: Tagged_Smi,
    ) -> i32 {
        let nargs = PushHelper::<Register>::detail_Push_BaselineAssembler_ptr_Register_fb207(masm, arg);
        nargs.wrapping_add(PushAllHelper_b3c7::Push_Handle_ObjectBoilerplateDescription(masm, args, args_4, args_5))
    }
}

impl detail_PushAllHelper_8081d<Register, Operand> {
    #[inline]
    pub unsafe fn Push_BaselineAssembler_ptr_Register_Operand(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Operand,
    ) -> i32 {
        let nargs = PushHelper::<Register>::detail_Push_BaselineAssembler_ptr_Register_fb207(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_39e15::<Operand>::Push_Operand(masm, args))
    }
}

impl detail_PushAllHelper_8081d<Register, Register> {
    #[inline]
    pub unsafe fn detail_Push_BaselineAssembler_ptr_Register_Register_ee80f(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Register,
    ) -> i32 {
        let nargs = PushHelper::<Register>::detail_Push_BaselineAssembler_ptr_Register_fb207(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_39e15::<Register>::detail_Push_BaselineAssembler_ptr_Register_2d891(
            masm, args,
        ))
    }
}

impl PushAllHelper_Register_6f2d {
    #[inline]
    pub unsafe fn Push(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Tagged_Smi,
        args_4: Operand,
        args_5: Tagged_TaggedIndex,
    ) -> i32 {
        let nargs = PushHelper::<Register>::detail_Push_BaselineAssembler_ptr_Register_fb207(masm, arg);
        nargs.wrapping_add(PushAllHelper_Tagged_Smi_5669::Push_Tagged_Smi(masm, args, args_4, args_5))
    }
}

impl detail_PushAllHelper_8081d<Register, Tagged_Smi> {
    #[inline]
    pub unsafe fn Push_BaselineAssembler_ptr_Register_Tagged_Smi(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Tagged_Smi,
    ) -> i32 {
        let nargs = PushHelper::<Register>::detail_Push_BaselineAssembler_ptr_Register_fb207(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_39e15::<Tagged_Smi>::Push_Tagged_Smi(masm, args))
    }
}

impl detail_PushAllHelper_39e15<Register> {
    #[inline]
    pub unsafe fn detail_Push_BaselineAssembler_ptr_Register_2d891(masm: *mut BaselineAssembler, arg: Register) -> i32 {
        let nargs = PushHelper::<Register>::detail_Push_BaselineAssembler_ptr_Register_fb207(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_9f20a::Push(masm))
    }
}

impl PushAllHelper_RootIndex_Register_Register {
    #[inline]
    pub unsafe fn Push_RootIndex(
        masm: *mut BaselineAssembler,
        arg: RootIndex,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        let nargs = PushHelper::<RootIndex>::Push_RootIndex(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_8081d::<
            crate::src::interpreter::bytecode_register::Register,
            crate::src::interpreter::bytecode_register::Register,
        >::detail_Push_BaselineAssembler_ptr_Register_Register_67fc8(masm, args, args_4))
    }

    #[inline]
    pub unsafe fn PushReverse_RootIndex(
        masm: *mut BaselineAssembler,
        arg: RootIndex,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        let nargs = detail_PushAllHelper_8081d::<
            crate::src::interpreter::bytecode_register::Register,
            crate::src::interpreter::bytecode_register::Register,
        >::PushReverse(masm, args, args_4);
        nargs.wrapping_add(PushHelper::<RootIndex>::PushReverse_RootIndex(masm, arg))
    }
}

impl detail_PushAllHelper_8081d<RootIndex, crate::src::interpreter::bytecode_register::Register> {
    #[inline]
    pub unsafe fn Push_BaselineAssembler_ptr_RootIndex_Register(
        masm: *mut BaselineAssembler,
        arg: RootIndex,
        args: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        let nargs = PushHelper::<RootIndex>::Push_RootIndex(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_39e15::<crate::src::interpreter::bytecode_register::Register>::detail_Push_BaselineAssembler_ptr_Register_bf757(masm, args))
    }

    #[inline]
    pub unsafe fn PushReverse_BaselineAssembler_ptr_RootIndex_Register(
        masm: *mut BaselineAssembler,
        arg: RootIndex,
        args: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        let nargs =
            detail_PushAllHelper_39e15::<crate::src::interpreter::bytecode_register::Register>::PushReverse_Register(
                masm, args,
            );
        nargs.wrapping_add(PushHelper::<RootIndex>::PushReverse_RootIndex(masm, arg))
    }
}

impl detail_PushAllHelper_8081d<RootIndex, RegisterList> {
    #[inline]
    pub unsafe fn Push_BaselineAssembler_ptr_RootIndex_RegisterList(
        masm: *mut BaselineAssembler,
        arg: RootIndex,
        args: RegisterList,
    ) -> i32 {
        let nargs = PushHelper::<RootIndex>::Push_RootIndex(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_39e15::<RegisterList>::Push_RegisterList(masm, args))
    }

    #[inline]
    pub unsafe fn PushReverse_BaselineAssembler_ptr_RootIndex_RegisterList(
        masm: *mut BaselineAssembler,
        arg: RootIndex,
        args: RegisterList,
    ) -> i32 {
        let nargs = detail_PushAllHelper_39e15::<RegisterList>::PushReverse_RegisterList(masm, args);
        nargs.wrapping_add(PushHelper::<RootIndex>::PushReverse_RootIndex(masm, arg))
    }
}

impl detail_PushAllHelper_39e15<RootIndex> {
    #[inline]
    pub unsafe fn Push_RootIndex(masm: *mut BaselineAssembler, arg: RootIndex) -> i32 {
        let nargs = PushHelper::<RootIndex>::Push_RootIndex(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_9f20a::Push(masm))
    }

    #[inline]
    pub unsafe fn PushReverse_RootIndex(masm: *mut BaselineAssembler, arg: RootIndex) -> i32 {
        let nargs = detail_PushAllHelper_9f20a::PushReverse(masm);
        nargs.wrapping_add(PushHelper::<RootIndex>::PushReverse_RootIndex(masm, arg))
    }
}

impl PushAllHelper_Tagged_Smi_5669 {
    #[inline]
    pub unsafe fn Push_Tagged_Smi(
        masm: *mut BaselineAssembler,
        arg: Tagged_Smi,
        args: Operand,
        args_4: Tagged_TaggedIndex,
    ) -> i32 {
        let nargs = PushHelper::<Tagged_Smi>::Push_Tagged_Smi(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_8081d::<Operand, Tagged_TaggedIndex>::Push_Operand(masm, args, args_4))
    }
}

impl detail_PushAllHelper_39e15<Tagged_Smi> {
    #[inline]
    pub unsafe fn Push_Tagged_Smi(masm: *mut BaselineAssembler, arg: Tagged_Smi) -> i32 {
        let nargs = PushHelper::<Tagged_Smi>::Push_Tagged_Smi(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_9f20a::Push(masm))
    }
}

impl detail_PushAllHelper_39e15<Tagged_TaggedIndex> {
    #[inline]
    pub unsafe fn Push_Tagged_TaggedIndex(masm: *mut BaselineAssembler, arg: Tagged_TaggedIndex) -> i32 {
        let nargs = PushHelper::<Tagged_TaggedIndex>::Push_Tagged_TaggedIndex(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_9f20a::Push(masm))
    }
}

impl PushAllHelper_Register_Handle_ScopeInfo {
    #[inline]
    pub unsafe fn Push_BaselineAssembler_ptr_Register_Handle_ScopeInfo(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Handle<ScopeInfo>,
    ) -> i32 {
        let nargs = PushHelper::<crate::src::interpreter::bytecode_register::Register>::detail_Push_BaselineAssembler_ptr_Register_2b026(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_39e15::<Handle<ScopeInfo>>::Push(masm, args))
    }
}

impl PushAllHelper_Register_c8c9 {
    #[inline]
    pub unsafe fn Push(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Register,
        args_4: Tagged_Smi,
        args_5: Operand,
        args_6: Tagged_TaggedIndex,
    ) -> i32 {
        let nargs = PushHelper::<crate::src::interpreter::bytecode_register::Register>::detail_Push_BaselineAssembler_ptr_Register_2b026(masm, arg);
        nargs.wrapping_add(PushAllHelper_Register_6f2d::Push(masm, args, args_4, args_5, args_6))
    }
}

impl detail_PushAllHelper_8081d<crate::src::interpreter::bytecode_register::Register, Register> {
    #[inline]
    pub unsafe fn detail_Push_BaselineAssembler_ptr_Register_Register_a05cd(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Register,
    ) -> i32 {
        let nargs = PushHelper::<crate::src::interpreter::bytecode_register::Register>::detail_Push_BaselineAssembler_ptr_Register_2b026(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_39e15::<Register>::detail_Push_BaselineAssembler_ptr_Register_2d891(
            masm, args,
        ))
    }
}

impl PushAllHelper_Register_bc7e {
    #[inline]
    pub unsafe fn Push(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: Register,
        args_5: Tagged_Smi,
        args_6: Operand,
        args_7: Tagged_TaggedIndex,
    ) -> i32 {
        let nargs = PushHelper::<crate::src::interpreter::bytecode_register::Register>::detail_Push_BaselineAssembler_ptr_Register_2b026(masm, arg);
        nargs.wrapping_add(PushAllHelper_Register_c8c9::Push(masm, args, args_4, args_5, args_6, args_7))
    }
}

impl PushAllHelper_Register_Register_Register {
    #[inline]
    pub unsafe fn Push(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        let nargs = PushHelper::<crate::src::interpreter::bytecode_register::Register>::detail_Push_BaselineAssembler_ptr_Register_2b026(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_8081d::<
            crate::src::interpreter::bytecode_register::Register,
            crate::src::interpreter::bytecode_register::Register,
        >::detail_Push_BaselineAssembler_ptr_Register_Register_67fc8(masm, args, args_4))
    }

    #[inline]
    pub unsafe fn PushReverse(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        let nargs = detail_PushAllHelper_8081d::<
            crate::src::interpreter::bytecode_register::Register,
            crate::src::interpreter::bytecode_register::Register,
        >::PushReverse(masm, args, args_4);
        nargs.wrapping_add(PushHelper::<crate::src::interpreter::bytecode_register::Register>::PushReverse_Register(
            masm, arg,
        ))
    }
}

impl
    detail_PushAllHelper_8081d<
        crate::src::interpreter::bytecode_register::Register,
        crate::src::interpreter::bytecode_register::Register,
    >
{
    #[inline]
    pub unsafe fn detail_Push_BaselineAssembler_ptr_Register_Register_67fc8(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        let nargs = PushHelper::<crate::src::interpreter::bytecode_register::Register>::detail_Push_BaselineAssembler_ptr_Register_2b026(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_39e15::<crate::src::interpreter::bytecode_register::Register>::detail_Push_BaselineAssembler_ptr_Register_bf757(masm, args))
    }

    #[inline]
    pub unsafe fn PushReverse(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        let nargs =
            detail_PushAllHelper_39e15::<crate::src::interpreter::bytecode_register::Register>::PushReverse_Register(
                masm, args,
            );
        nargs.wrapping_add(PushHelper::<crate::src::interpreter::bytecode_register::Register>::PushReverse_Register(
            masm, arg,
        ))
    }
}

impl detail_PushAllHelper_39e15<crate::src::interpreter::bytecode_register::Register> {
    #[inline]
    pub unsafe fn detail_Push_BaselineAssembler_ptr_Register_bf757(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        let nargs = PushHelper::<crate::src::interpreter::bytecode_register::Register>::detail_Push_BaselineAssembler_ptr_Register_2b026(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_9f20a::Push(masm))
    }

    #[inline]
    pub unsafe fn PushReverse_Register(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        let nargs = detail_PushAllHelper_9f20a::PushReverse(masm);
        nargs.wrapping_add(PushHelper::<crate::src::interpreter::bytecode_register::Register>::PushReverse_Register(
            masm, arg,
        ))
    }
}

impl detail_PushAllHelper_39e15<RegisterList> {
    #[inline]
    pub unsafe fn Push_RegisterList(masm: *mut BaselineAssembler, arg: RegisterList) -> i32 {
        let nargs = PushHelper_RegisterList::Push(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_9f20a::Push(masm))
    }

    #[inline]
    pub unsafe fn PushReverse_RegisterList(masm: *mut BaselineAssembler, arg: RegisterList) -> i32 {
        let nargs = detail_PushAllHelper_9f20a::PushReverse(masm);
        nargs.wrapping_add(PushHelper_RegisterList::PushReverse(masm, arg))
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
    pub unsafe fn Push(this: *mut Self) -> i32 { detail_PushAllHelper_9f20a::Push(this) }

    #[inline]
    pub unsafe fn Push_T_Register_482<T: Copy>(this: *mut Self, vals: Handle<T>, vals_2: Register) -> i32 {
        detail_PushAllHelper_8081d::<Handle<T>, Register>::Push(this, vals, vals_2)
    }

    #[inline]
    pub unsafe fn Push_T_482<T: Copy>(this: *mut Self, vals: Handle<T>) -> i32 {
        detail_PushAllHelper_39e15::<Handle<T>>::Push(this, vals)
    }

    #[inline]
    pub unsafe fn Push_Operand(this: *mut Self, vals: Operand) -> i32 {
        detail_PushAllHelper_39e15::<Operand>::Push_Operand(this, vals)
    }

    #[inline]
    pub unsafe fn Push_Register_6d1c(
        this: *mut Self,
        vals: Register,
        vals_2: Handle<ObjectBoilerplateDescription>,
        vals_3: Register,
        vals_4: Tagged_Smi,
    ) -> i32 {
        PushAllHelper_Register_8808::Push_Handle_ObjectBoilerplateDescription(this, vals, vals_2, vals_3, vals_4)
    }

    #[inline]
    pub unsafe fn Push_Register_Operand(this: *mut Self, vals: Register, vals_2: Operand) -> i32 {
        detail_PushAllHelper_8081d::<Register, Operand>::Push_BaselineAssembler_ptr_Register_Operand(this, vals, vals_2)
    }

    #[inline]
    pub unsafe fn baseline_Push_Register_Register_Register_Register_482_cc29f(
        this: *mut Self,
        vals: Register,
        vals_2: Register,
    ) -> i32 {
        detail_PushAllHelper_8081d::<Register, Register>::detail_Push_BaselineAssembler_ptr_Register_Register_ee80f(
            this, vals, vals_2,
        )
    }

    #[inline]
    pub unsafe fn baseline_Push_Register_Register_482_1706e(this: *mut Self, vals: Register) -> i32 {
        detail_PushAllHelper_39e15::<Register>::detail_Push_BaselineAssembler_ptr_Register_2d891(this, vals)
    }

    #[inline]
    pub unsafe fn Push_RootIndex_Register_Register(
        this: *mut Self,
        vals: RootIndex,
        vals_2: crate::src::interpreter::bytecode_register::Register,
        vals_3: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        PushAllHelper_RootIndex_Register_Register::Push_RootIndex(this, vals, vals_2, vals_3)
    }

    #[inline]
    pub unsafe fn Push_RootIndex_Register(
        this: *mut Self,
        vals: RootIndex,
        vals_2: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        detail_PushAllHelper_8081d::<RootIndex, crate::src::interpreter::bytecode_register::Register>::Push_BaselineAssembler_ptr_RootIndex_Register(this, vals, vals_2)
    }

    #[inline]
    pub unsafe fn Push_RootIndex_RegisterList(this: *mut Self, vals: RootIndex, vals_2: RegisterList) -> i32 {
        detail_PushAllHelper_8081d::<RootIndex, RegisterList>::Push_BaselineAssembler_ptr_RootIndex_RegisterList(
            this, vals, vals_2,
        )
    }

    #[inline]
    pub unsafe fn Push_RootIndex(this: *mut Self, vals: RootIndex) -> i32 {
        detail_PushAllHelper_39e15::<RootIndex>::Push_RootIndex(this, vals)
    }

    #[inline]
    pub unsafe fn Push_Tagged_Smi(this: *mut Self, vals: Tagged_Smi) -> i32 {
        detail_PushAllHelper_39e15::<Tagged_Smi>::Push_Tagged_Smi(this, vals)
    }

    #[inline]
    pub unsafe fn Push_Register_Handle_ScopeInfo(
        this: *mut Self,
        vals: crate::src::interpreter::bytecode_register::Register,
        vals_2: Handle<ScopeInfo>,
    ) -> i32 {
        PushAllHelper_Register_Handle_ScopeInfo::Push_BaselineAssembler_ptr_Register_Handle_ScopeInfo(
            this, vals, vals_2,
        )
    }

    #[inline]
    pub unsafe fn baseline_Push_Register_Register_Register_Register_482_be191(
        this: *mut Self,
        vals: crate::src::interpreter::bytecode_register::Register,
        vals_2: Register,
    ) -> i32 {
        detail_PushAllHelper_8081d::<crate::src::interpreter::bytecode_register::Register, Register>::detail_Push_BaselineAssembler_ptr_Register_Register_a05cd(this, vals, vals_2)
    }

    #[inline]
    pub unsafe fn Push_Register_b20f(
        this: *mut Self,
        vals: crate::src::interpreter::bytecode_register::Register,
        vals_2: crate::src::interpreter::bytecode_register::Register,
        vals_3: Register,
        vals_4: Tagged_Smi,
        vals_5: Operand,
        vals_6: Tagged_TaggedIndex,
    ) -> i32 {
        PushAllHelper_Register_bc7e::Push(this, vals, vals_2, vals_3, vals_4, vals_5, vals_6)
    }

    #[inline]
    pub unsafe fn Push_Register_Register_Register(
        this: *mut Self,
        vals: crate::src::interpreter::bytecode_register::Register,
        vals_2: crate::src::interpreter::bytecode_register::Register,
        vals_3: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        PushAllHelper_Register_Register_Register::Push(this, vals, vals_2, vals_3)
    }

    #[inline]
    pub unsafe fn baseline_Push_Register_Register_Register_Register_482_54f68(
        this: *mut Self,
        vals: crate::src::interpreter::bytecode_register::Register,
        vals_2: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        detail_PushAllHelper_8081d::<
            crate::src::interpreter::bytecode_register::Register,
            crate::src::interpreter::bytecode_register::Register,
        >::detail_Push_BaselineAssembler_ptr_Register_Register_67fc8(this, vals, vals_2)
    }

    #[inline]
    pub unsafe fn baseline_Push_Register_Register_482_5cb59(
        this: *mut Self,
        vals: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        detail_PushAllHelper_39e15::<crate::src::interpreter::bytecode_register::Register>::detail_Push_BaselineAssembler_ptr_Register_bf757(this, vals)
    }

    #[inline]
    pub unsafe fn Push_RegisterList(this: *mut Self, vals: RegisterList) -> i32 {
        detail_PushAllHelper_39e15::<RegisterList>::Push_RegisterList(this, vals)
    }

    /// Like Push(vals...), but pushes in reverse order, to support our reversed
    /// order argument JS calling convention. Doesn't return the number of
    /// arguments pushed though.
    ///
    /// Note that padding is still inserted before the first pushed value (i.e. the
    /// last value).
    #[inline]
    pub unsafe fn PushReverse_Operand(this: *mut Self, vals: Operand) {
        detail_PushAllHelper_39e15::<Operand>::PushReverse(this, vals);
    }

    #[inline]
    pub unsafe fn PushReverse_RootIndex_Register_Register(
        this: *mut Self,
        vals: RootIndex,
        vals_2: crate::src::interpreter::bytecode_register::Register,
        vals_3: crate::src::interpreter::bytecode_register::Register,
    ) {
        PushAllHelper_RootIndex_Register_Register::PushReverse_RootIndex(this, vals, vals_2, vals_3);
    }

    #[inline]
    pub unsafe fn PushReverse_RootIndex_Register(
        this: *mut Self,
        vals: RootIndex,
        vals_2: crate::src::interpreter::bytecode_register::Register,
    ) {
        detail_PushAllHelper_8081d::<RootIndex, crate::src::interpreter::bytecode_register::Register>::PushReverse_BaselineAssembler_ptr_RootIndex_Register(this, vals, vals_2);
    }

    #[inline]
    pub unsafe fn PushReverse_RootIndex_RegisterList(this: *mut Self, vals: RootIndex, vals_2: RegisterList) {
        detail_PushAllHelper_8081d::<RootIndex, RegisterList>::PushReverse_BaselineAssembler_ptr_RootIndex_RegisterList(
            this, vals, vals_2,
        );
    }

    #[inline]
    pub unsafe fn PushReverse_RootIndex(this: *mut Self, vals: RootIndex) {
        detail_PushAllHelper_39e15::<RootIndex>::PushReverse_RootIndex(this, vals);
    }

    #[inline]
    pub unsafe fn PushReverse_Register_Register_Register(
        this: *mut Self,
        vals: crate::src::interpreter::bytecode_register::Register,
        vals_2: crate::src::interpreter::bytecode_register::Register,
        vals_3: crate::src::interpreter::bytecode_register::Register,
    ) {
        PushAllHelper_Register_Register_Register::PushReverse(this, vals, vals_2, vals_3);
    }

    #[inline]
    pub unsafe fn PushReverse_Register_Register(
        this: *mut Self,
        vals: crate::src::interpreter::bytecode_register::Register,
        vals_2: crate::src::interpreter::bytecode_register::Register,
    ) {
        detail_PushAllHelper_8081d::<
            crate::src::interpreter::bytecode_register::Register,
            crate::src::interpreter::bytecode_register::Register,
        >::PushReverse(this, vals, vals_2);
    }

    #[inline]
    pub unsafe fn PushReverse_Register(this: *mut Self, vals: crate::src::interpreter::bytecode_register::Register) {
        detail_PushAllHelper_39e15::<crate::src::interpreter::bytecode_register::Register>::PushReverse_Register(
            this, vals,
        );
    }

    #[inline]
    pub unsafe fn PushReverse_RegisterList(this: *mut Self, vals: RegisterList) {
        detail_PushAllHelper_39e15::<RegisterList>::PushReverse_RegisterList(this, vals);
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
    pub unsafe fn Pop_Register_Register(this: *mut Self, registers: Register, registers_2: Register) {
        MacroAssembler::Pop_Register((*this).masm_, registers);
        MacroAssembler::Pop_Register((*this).masm_, registers_2);
    }

    #[inline]
    pub unsafe fn Pop_Register(this: *mut Self, registers: Register) {
        MacroAssembler::Pop_Register((*this).masm_, registers);
    }

    #[inline]
    pub unsafe fn LoadTaggedField(this: *mut Self, output: Register, source: Register, offset: i32) {
        MacroAssembler::LoadTaggedField((*this).masm_, output, FieldOperand(source, offset));
    }

    #[inline]
    pub unsafe fn LoadTaggedSignedFieldAndUntag(this: *mut Self, output: Register, source: Register, offset: i32) {
        MacroAssembler::SmiUntagField((*this).masm_, output, FieldOperand(source, offset));
    }

    #[inline]
    pub unsafe fn LoadWord8Field(this: *mut Self, output: Register, source: Register, offset: i32) {
        Assembler::movb_Register_Operand((*this).masm_ as *mut Assembler, output, FieldOperand(source, offset));
    }

    #[inline]
    pub unsafe fn StoreTaggedSignedField(this: *mut Self, target: Register, offset: i32, value: Tagged_Smi) {
        MacroAssembler::StoreTaggedSignedField((*this).masm_, FieldOperand(target, offset), value);
    }

    #[inline]
    pub unsafe fn StoreTaggedFieldWithWriteBarrier(this: *mut Self, target: Register, offset: i32, value: Register) {
        let scratch = WriteBarrierDescriptor::SlotAddressRegister();
        MacroAssembler::StoreTaggedField((*this).masm_, FieldOperand(target, offset), value);
        MacroAssembler::RecordWriteField(
            (*this).masm_,
            target,
            offset,
            value,
            scratch,
            save_fp_regs_mode::kIgnore,
            smi_check::kInline,
            read_only_check::kInline,
            SlotDescriptor::ForDirectPointerSlot(),
        );
    }

    // Loads compressed pointer or loads from compressed pointer. This is because
    // X64 supports complex addressing mode, pointer decompression can be done by
    // [%compressed_base + %r1 + K].

    #[inline]
    pub unsafe fn LoadTaggedField_TaggedRegister_Register_i32(
        this: *mut Self,
        output: TaggedRegister,
        source: Register,
        offset: i32,
    ) {
        MacroAssembler::LoadTaggedField_TaggedRegister((*this).masm_, output, FieldOperand(source, offset));
    }

    #[inline]
    pub unsafe fn LoadTaggedField_TaggedRegister_TaggedRegister_i32(
        this: *mut Self,
        output: TaggedRegister,
        source: TaggedRegister,
        offset: i32,
    ) {
        MacroAssembler::LoadTaggedField_TaggedRegister(
            (*this).masm_,
            output,
            FieldOperand_TaggedRegister(source, offset),
        );
    }

    #[inline]
    pub unsafe fn LoadTaggedField_Register_TaggedRegister_i32(
        this: *mut Self,
        output: Register,
        source: TaggedRegister,
        offset: i32,
    ) {
        MacroAssembler::LoadTaggedField((*this).masm_, output, FieldOperand_TaggedRegister(source, offset));
    }

    #[inline]
    pub unsafe fn LoadFixedArrayElement_Register_TaggedRegister_i32(
        this: *mut Self,
        output: Register,
        array: TaggedRegister,
        index: i32,
    ) {
        Self::LoadTaggedField_Register_TaggedRegister_i32(
            this,
            output,
            array,
            FixedArray::OffsetOfDataStart_FixedArray().wrapping_add(index.wrapping_mul(kTaggedSize)),
        );
    }

    #[inline]
    pub unsafe fn LoadFixedArrayElement_TaggedRegister_TaggedRegister_i32(
        this: *mut Self,
        output: TaggedRegister,
        array: TaggedRegister,
        index: i32,
    ) {
        Self::LoadTaggedField_TaggedRegister_TaggedRegister_i32(
            this,
            output,
            array,
            FixedArray::OffsetOfDataStart_FixedArray().wrapping_add(index.wrapping_mul(kTaggedSize)),
        );
    }

    /// Falls through and sets scratch_and_result to 0 on failure, jumps to
    /// on_result on success.
    #[inline]
    pub unsafe fn TryLoadOptimizedOsrCode(
        this: *mut Self,
        scratch_and_result: Register,
        feedback_vector: Register,
        slot: FeedbackSlot,
        on_result: *mut Label,
        distance: Label_Distance,
    ) {
        MacroAssembler::TryLoadOptimizedOsrCode(
            (*this).masm_,
            scratch_and_result,
            code_kind::MAGLEV,
            feedback_vector,
            slot,
            on_result,
            distance,
        );
    }

    /// Loads the feedback cell from the function, and sets flags on add so that
    /// we can compare afterward.
    #[inline]
    pub unsafe fn AddToInterruptBudgetAndJumpIfNotExceeded(
        this: *mut Self,
        weight: i32,
        skip_interrupt_label: *mut Label,
    ) {
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let feedback_cell = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
        Self::LoadFeedbackCell(this, feedback_cell);
        Assembler::addl_Operand_Immediate(
            (*this).masm_ as *mut Assembler,
            FieldOperand(feedback_cell, offset_of!(FeedbackCell, interrupt_budget_) as i32),
            Immediate::new(weight),
        );
        if !skip_interrupt_label.is_null() {
            Assembler::j_Label_ptr((*this).masm_ as *mut Assembler, greater_equal, skip_interrupt_label, Label::kFar);
        }
    }

    #[inline]
    pub unsafe fn AddToInterruptBudgetAndJumpIfNotExceeded_Register(
        this: *mut Self,
        weight: Register,
        skip_interrupt_label: *mut Label,
    ) {
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        let feedback_cell = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
        Self::LoadFeedbackCell(this, feedback_cell);
        Assembler::addl_Operand_Register(
            (*this).masm_ as *mut Assembler,
            FieldOperand(feedback_cell, offset_of!(FeedbackCell, interrupt_budget_) as i32),
            weight,
        );
        if !skip_interrupt_label.is_null() {
            Assembler::j_Label_ptr((*this).masm_ as *mut Assembler, greater_equal, skip_interrupt_label, Label::kFar);
        }
    }

    #[inline]
    pub unsafe fn LdaContextSlotNoCell(
        this: *mut Self,
        context: Register,
        index: u32,
        mut depth: u32,
        compression_mode: BaselineAssembler_CompressionMode,
        output: Register,
    ) {
        // [context] is coming from interpreter frame so it is already decompressed
        // when pointer compression is enabled. In order to make use of complex
        // addressing mode, any intermediate context pointer is loaded in compressed
        // form.
        if depth == 0 {
            Self::LoadTaggedField(this, output, context, Context::OffsetOfElementAt(index as i32));
        } else {
            let mut tagged = TaggedRegister::new(context);
            Self::LoadTaggedField_TaggedRegister_Register_i32(this, tagged, context, Context::kPreviousOffset);
            depth = depth.wrapping_sub(1);
            while depth > 0 {
                Self::LoadTaggedField_TaggedRegister_TaggedRegister_i32(this, tagged, tagged, Context::kPreviousOffset);
                depth = depth.wrapping_sub(1);
            }
            Self::LoadTaggedField_Register_TaggedRegister_i32(
                this,
                output,
                tagged,
                Context::OffsetOfElementAt(index as i32),
            );
            if compression_mode == baseline_assembler_compression_mode::kForceDecompression {
                Assembler::orq_Register_Register(
                    (*this).masm_ as *mut Assembler,
                    TaggedRegister::reg(&raw mut tagged),
                    kPtrComprCageBaseRegister,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn StaContextSlotNoCell(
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
            Self::LoadTaggedField_TaggedRegister_Register_i32(this, tagged, context, Context::kPreviousOffset);
            depth = depth.wrapping_sub(1);
            while depth > 0 {
                Self::LoadTaggedField_TaggedRegister_TaggedRegister_i32(this, tagged, tagged, Context::kPreviousOffset);
                depth = depth.wrapping_sub(1);
            }
            // Decompress tagged pointer.
            Assembler::orq_Register_Register(
                (*this).masm_ as *mut Assembler,
                TaggedRegister::reg(&raw mut tagged),
                kPtrComprCageBaseRegister,
            );
        }
        Self::StoreTaggedFieldWithWriteBarrier(this, context, Context::OffsetOfElementAt(index as i32), value);
    }

    #[inline]
    pub unsafe fn LdaModuleVariable(this: *mut Self, context: Register, mut cell_index: i32, mut depth: u32) {
        // [context] is coming from interpreter frame so it is already decompressed.
        // In order to make use of complex addressing mode when pointer compression is
        // enabled, any intermediate context pointer is loaded in compressed form.
        let tagged = TaggedRegister::new(context);
        if depth == 0 {
            Self::LoadTaggedField_TaggedRegister_Register_i32(this, tagged, context, Context::kExtensionOffset);
        } else {
            Self::LoadTaggedField_TaggedRegister_Register_i32(this, tagged, context, Context::kPreviousOffset);
            depth = depth.wrapping_sub(1);
            while depth > 0 {
                Self::LoadTaggedField_TaggedRegister_TaggedRegister_i32(this, tagged, tagged, Context::kPreviousOffset);
                depth = depth.wrapping_sub(1);
            }
            Self::LoadTaggedField_TaggedRegister_TaggedRegister_i32(this, tagged, tagged, Context::kExtensionOffset);
        }
        if cell_index > 0 {
            Self::LoadTaggedField_TaggedRegister_TaggedRegister_i32(
                this,
                tagged,
                tagged,
                offset_of!(SourceTextModule, regular_exports_) as i32,
            );
            // The actual array index is (cell_index - 1).
            cell_index = cell_index.wrapping_sub(1);
        } else {
            Self::LoadTaggedField_TaggedRegister_TaggedRegister_i32(
                this,
                tagged,
                tagged,
                offset_of!(SourceTextModule, regular_imports_) as i32,
            );
            // The actual array index is (-cell_index - 1).
            cell_index = cell_index.wrapping_neg().wrapping_sub(1);
        }
        Self::LoadFixedArrayElement_TaggedRegister_TaggedRegister_i32(this, tagged, tagged, cell_index);
        Self::LoadTaggedField_Register_TaggedRegister_i32(
            this,
            kInterpreterAccumulatorRegister,
            tagged,
            offset_of!(Cell, maybe_value_) as i32,
        );
    }

    #[inline]
    pub unsafe fn StaModuleVariable(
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
            Self::LoadTaggedField_TaggedRegister_Register_i32(this, tagged, context, Context::kExtensionOffset);
        } else {
            Self::LoadTaggedField_TaggedRegister_Register_i32(this, tagged, context, Context::kPreviousOffset);
            depth = depth.wrapping_sub(1);
            while depth > 0 {
                Self::LoadTaggedField_TaggedRegister_TaggedRegister_i32(this, tagged, tagged, Context::kPreviousOffset);
                depth = depth.wrapping_sub(1);
            }
            Self::LoadTaggedField_TaggedRegister_TaggedRegister_i32(this, tagged, tagged, Context::kExtensionOffset);
        }
        Self::LoadTaggedField_TaggedRegister_TaggedRegister_i32(
            this,
            tagged,
            tagged,
            offset_of!(SourceTextModule, regular_exports_) as i32,
        );
        // The actual array index is (cell_index - 1).
        cell_index = cell_index.wrapping_sub(1);
        Self::LoadFixedArrayElement_Register_TaggedRegister_i32(this, context, tagged, cell_index);
        Self::StoreTaggedFieldWithWriteBarrier(this, context, offset_of!(Cell, maybe_value_) as i32, value);
    }

    #[inline]
    pub unsafe fn IncrementSmi(this: *mut Self, lhs: Operand) {
        MacroAssembler::SmiAddConstant((*this).masm_, lhs, Smi::FromInt(1));
    }

    #[inline]
    pub unsafe fn Switch(
        this: *mut Self,
        reg: Register,
        case_value_base: i32,
        labels: *mut *mut Label,
        num_labels: i32,
    ) {
        rt::local!(scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scope, this);
        let _scope = rt::guard(scope);
        MacroAssembler::Switch(
            (*this).masm_,
            BaselineAssembler_ScratchRegisterScope::AcquireScratch(scope),
            reg,
            case_value_base,
            labels,
            num_labels,
        );
    }

    #[inline]
    pub unsafe fn EmitReturn(masm: *mut MacroAssembler) {
        let mut basm = Self::new(masm);
        let weight = BaselineLeaveFrameDescriptor::WeightRegister();
        let params_size = BaselineLeaveFrameDescriptor::ParamsSizeRegister();
        let mut skip_interrupt_label = Label::new();
        Self::AddToInterruptBudgetAndJumpIfNotExceeded_Register(&raw mut basm, weight, &raw mut skip_interrupt_label);
        MacroAssembler::SmiTag(Self::masm(&raw mut basm), params_size);
        Self::baseline_Push_Register_Register_Register_Register_482_cc29f(
            &raw mut basm,
            params_size,
            kInterpreterAccumulatorRegister,
        );
        Self::LoadContext(&raw mut basm, kContextRegister);
        Self::Push_Operand(&raw mut basm, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rbp, StandardFrameConstants::kFunctionOffset);
            *v_1
        });
        Self::CallRuntime(&raw mut basm, Runtime::kBytecodeBudgetInterrupt_Sparkplug, 1);
        Self::Pop_Register_Register(&raw mut basm, kInterpreterAccumulatorRegister, params_size);
        MacroAssembler::SmiUntagUnsigned(Self::masm(&raw mut basm), params_size);
        Self::Bind(&raw mut basm, &raw mut skip_interrupt_label);
        rt::local!(scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scope, &raw mut basm);
        let _scope = rt::guard(scope);
        let scratch = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scope);
        let actual_params_size = scratch;
        // Compute the size of the actual parameters + receiver.
        Assembler::movq_Register_Operand(Self::masm(&raw mut basm) as *mut Assembler, actual_params_size, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rbp, StandardFrameConstants::kArgCOffset);
            *v_2
        });
        // If actual is bigger than formal, then we should use it to free up the stack
        // arguments.
        Assembler::cmpq_Register_Register(Self::masm(&raw mut basm) as *mut Assembler, params_size, actual_params_size);
        Assembler::cmovq_Register(
            Self::masm(&raw mut basm) as *mut Assembler,
            kLessThan,
            params_size,
            actual_params_size,
        );
        // Leave the frame (also dropping the register file).
        MacroAssembler::LeaveFrame(Self::masm(&raw mut basm), StackFrame::BASELINE);
        // Drop receiver + arguments.
        MacroAssembler::DropArguments_Register(Self::masm(&raw mut basm), params_size, scratch);
        MacroAssembler::Ret(Self::masm(&raw mut basm));
    }
}
