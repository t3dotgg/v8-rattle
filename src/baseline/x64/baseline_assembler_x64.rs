// Use of this source code is governed by a BSD-style license that can be
// Copyright 2021 the V8 project authors. All rights reserved.
// found in the LICENSE file.
//
// From src/baseline/x64/baseline-assembler-x64-inl.h

use crate::include::v8_internal::{SmiValuesAre31Bits, kSmiShiftSize, kSmiTagMask, kSmiTagSize};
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
use crate::src::gen_::intl_wasm::static_roots::StaticReadOnlyRoot;
use crate::src::handles::handles::{
    Handle_HeapObject, Handle_Name, Handle_ObjectBoilerplateDescription, Handle_ScopeInfo, Handle_SharedFunctionInfo,
};
use crate::src::interpreter::bytecode_register::RegisterList;
use crate::src::objects::cell::Cell;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::tagged::{Tagged_Smi, Tagged_TaggedIndex};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::Runtime;
use crate::src::utils::utils::FeedbackSlot;
use std::mem::offset_of;

// Avoid using kScratchRegister(==r10) since the macro-assembler doesn't use
// this scope and will conflict.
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
        rt::large!(v_1, Operand);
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
            rt::large!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rbp, interpreter_register.ToOperand().wrapping_mul(kSystemPointerSize));
            *v_1
        });
    }

    #[inline]
    pub unsafe fn FeedbackVectorOperand(this: *mut Self) -> Operand {
        rt::large!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, rbp, UnoptimizedFrameConstants::kFeedbackVectorFromFp);
        *v_1
    }

    #[inline]
    pub unsafe fn FeedbackCellOperand(this: *mut Self) -> Operand {
        rt::large!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, rbp, BaselineFrameConstants::kFeedbackCellFromFp);
        *v_1
    }

    #[inline]
    pub unsafe fn Bind(this: *mut Self, label: *mut Label) { Assembler::bind((*this).masm_ as *mut Assembler, label); }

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

    #[inline]
    pub unsafe fn JumpIfJSAnyIsPrimitive(
        this: *mut Self,
        heap_object: Register,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        let mut temps = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut temps, this);
        let _temps = rt::guard(&raw mut temps);
        let scratch = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut temps);
        MacroAssembler::JumpIfJSAnyIsPrimitive((*this).masm_, heap_object, scratch, target, distance);
    }

    #[inline]
    pub unsafe fn JumpIfObjectTypeFast(
        this: *mut Self,
        cc: Condition,
        object: Register,
        instance_type: InstanceType,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        let mut temps = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut temps, this);
        let _temps = rt::guard(&raw mut temps);
        let scratch = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut temps);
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

    #[inline]
    pub unsafe fn JumpIfNotBothSmi(
        this: *mut Self,
        lhs: Register,
        rhs: Register,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        let mut temps = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut temps, this);
        let _temps = rt::guard(&raw mut temps);
        let tmp = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut temps);
        Assembler::movq_Register_Register((*this).masm_ as *mut Assembler, tmp, lhs);
        Assembler::orq_Register_Register((*this).masm_ as *mut Assembler, tmp, rhs);
        MacroAssembler::JumpIfNotSmi_Register((*this).masm_, tmp, target, distance);
    }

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

    #[inline]
    pub unsafe fn SmiAddConstantAndJumpIfOverflow(
        this: *mut Self,
        value: Register,
        constant: i32,
        overflow: *mut Label,
        distance: Label_Distance,
    ) {
        let mut scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scope, this);
        let _scope = rt::guard(&raw mut scope);
        let tmp = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scope);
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
        let mut scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scope, this);
        let _scope = rt::guard(&raw mut scope);
        let result = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scope);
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
            let tmp = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scope);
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

    #[inline]
    pub unsafe fn SmiBitwiseOp(this: *mut Self, lhs: Register, rhs: Tagged_Smi, operation: Operation) {
        if SmiValuesAre31Bits() {
            match operation {
                operation::kShiftRight => {
                    let shift: i32 = rhs.value() & 31;
                    if shift == 0 {
                        return;
                    }
                    // Shift the tagged value, then clear the bit shifted into the Smi tag.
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
            let mut scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
            BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scope, this);
            let _scope = rt::guard(&raw mut scope);
            let tmp = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scope);
            match operation {
                operation::kShiftRight => {
                    let shift: i32 = rhs.value() & 31;
                    if shift == 0 {
                        return;
                    }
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

    // cmp_tagged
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

    #[inline]
    pub unsafe fn JumpIfStaticRootToBoolean(
        this: *mut Self,
        value: Register,
        true_target: *mut Label,
        true_distance: Label_Distance,
        false_target: *mut Label,
        false_distance: Label_Distance,
    ) {
        MacroAssembler::Cmp_Tagged_Smi((*this).masm_, value, Smi::zero());
        Assembler::j_Label_ptr((*this).masm_ as *mut Assembler, kEqual, false_target, false_distance);
        MacroAssembler::JumpIfSmi((*this).masm_, value, true_target, true_distance);
        Assembler::cmp_tagged_Register_Immediate(
            (*this).masm_ as *mut Assembler,
            value,
            Immediate::new(StaticReadOnlyRoot::kTrueValue as i32),
        );
        Assembler::j_Label_ptr((*this).masm_ as *mut Assembler, kUnsignedLessThan, false_target, false_distance);
        Assembler::j_Label_ptr((*this).masm_ as *mut Assembler, kEqual, true_target, true_distance);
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
    pub unsafe fn Move_Handle_HeapObject(this: *mut Self, output: Register, value: Handle_HeapObject) {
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
pub unsafe fn PushSingle_Handle_HeapObject(masm: *mut MacroAssembler, object: Handle_HeapObject) {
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
pub struct PushHelper_Handle_Name {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushHelper_17bd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushHelper_Handle_ScopeInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushHelper_Handle_SharedFunctionInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushHelper_Operand {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_PushHelper_Register_c0f34 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushHelper_RootIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushHelper_Tagged_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushHelper_Tagged_TaggedIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_PushHelper_Register_08498 {
    pub _empty: u8,
}

impl PushHelper_Handle_Name {
    #[inline]
    pub unsafe fn Push(basm: *mut BaselineAssembler, arg: Handle_Name) -> i32 {
        PushSingle_Handle_HeapObject(BaselineAssembler::masm(basm), Handle_HeapObject::new_Name(arg));
        1
    }
}

impl PushHelper_17bd {
    #[inline]
    pub unsafe fn Push(basm: *mut BaselineAssembler, arg: Handle_ObjectBoilerplateDescription) -> i32 {
        PushSingle_Handle_HeapObject(
            BaselineAssembler::masm(basm),
            Handle_HeapObject::new_ObjectBoilerplateDescription(arg),
        );
        1
    }
}

impl PushHelper_Handle_ScopeInfo {
    #[inline]
    pub unsafe fn Push(basm: *mut BaselineAssembler, arg: Handle_ScopeInfo) -> i32 {
        PushSingle_Handle_HeapObject(BaselineAssembler::masm(basm), Handle_HeapObject::new_ScopeInfo(arg));
        1
    }
}

impl PushHelper_Handle_SharedFunctionInfo {
    #[inline]
    pub unsafe fn Push(basm: *mut BaselineAssembler, arg: Handle_SharedFunctionInfo) -> i32 {
        PushSingle_Handle_HeapObject(BaselineAssembler::masm(basm), Handle_HeapObject::new_SharedFunctionInfo(arg));
        1
    }
}

impl PushHelper_Operand {
    #[inline]
    pub unsafe fn Push(basm: *mut BaselineAssembler, arg: Operand) -> i32 {
        PushSingle(BaselineAssembler::masm(basm), arg);
        1
    }
}

impl detail_PushHelper_Register_c0f34 {
    #[inline]
    pub unsafe fn Push(basm: *mut BaselineAssembler, arg: Register) -> i32 {
        detail_PushSingle_MacroAssembler_ptr_Register_4e1e1(BaselineAssembler::masm(basm), arg);
        1
    }
}

impl PushHelper_RootIndex {
    #[inline]
    pub unsafe fn Push(basm: *mut BaselineAssembler, arg: RootIndex) -> i32 {
        PushSingle_RootIndex(BaselineAssembler::masm(basm), arg);
        1
    }
}

impl PushHelper_Tagged_Smi {
    #[inline]
    pub unsafe fn Push(basm: *mut BaselineAssembler, arg: Tagged_Smi) -> i32 {
        PushSingle_Tagged_Smi(BaselineAssembler::masm(basm), arg);
        1
    }
}

impl PushHelper_Tagged_TaggedIndex {
    #[inline]
    pub unsafe fn Push(basm: *mut BaselineAssembler, arg: Tagged_TaggedIndex) -> i32 {
        PushSingle_Tagged_TaggedIndex(BaselineAssembler::masm(basm), arg);
        1
    }
}

impl detail_PushHelper_Register_08498 {
    #[inline]
    pub unsafe fn Push(basm: *mut BaselineAssembler, arg: crate::src::interpreter::bytecode_register::Register) -> i32 {
        detail_PushSingle_MacroAssembler_ptr_Register_c7c1e(BaselineAssembler::masm(basm), arg);
        1
    }
}

impl PushHelper_Operand {
    #[inline]
    pub unsafe fn PushReverse(basm: *mut BaselineAssembler, arg: Operand) -> i32 { Self::Push(basm, arg) }
}

impl PushHelper_RootIndex {
    #[inline]
    pub unsafe fn PushReverse(basm: *mut BaselineAssembler, arg: RootIndex) -> i32 { Self::Push(basm, arg) }
}

impl detail_PushHelper_Register_08498 {
    #[inline]
    pub unsafe fn PushReverse(
        basm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        Self::Push(basm, arg)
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
        let mut reg_index: i32 = list.register_count().wrapping_sub(1);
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
pub struct PushAllHelper {
    pub _empty: u8,
}

impl PushAllHelper {
    #[inline]
    pub unsafe fn Push(masm: *mut BaselineAssembler) -> i32 { 0 }

    #[inline]
    pub unsafe fn PushReverse(masm: *mut BaselineAssembler) -> i32 { 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_Handle_Name_Register {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_Handle_Name {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_b3c7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_Handle_ScopeInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_dffd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_Operand_Tagged_TaggedIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_Operand {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_Register_8808 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_Register_Operand {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_PushAllHelper_Register_Register_3727f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_Register_6f2d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_Register_Tagged_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_PushAllHelper_Register_4c838 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_RootIndex_Register_Register {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_RootIndex_Register {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_RootIndex_RegisterList {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_RootIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_Tagged_Smi_5669 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_Tagged_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_Tagged_TaggedIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_Register_Handle_ScopeInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_Register_c8c9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_PushAllHelper_Register_Register_2cd27 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_Register_bc7e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_Register_Register_Register {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_PushAllHelper_Register_Register_412b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_PushAllHelper_Register_cd89b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_RegisterList {
    pub _empty: u8,
}

impl PushAllHelper_Handle_Name_Register {
    #[inline]
    pub unsafe fn Push(masm: *mut BaselineAssembler, arg: Handle_Name, args: Register) -> i32 {
        let nargs = PushHelper_Handle_Name::Push(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_Register_4c838::Push(masm, args))
    }
}

impl PushAllHelper_Handle_Name {
    #[inline]
    pub unsafe fn Push(masm: *mut BaselineAssembler, arg: Handle_Name) -> i32 {
        let nargs = PushHelper_Handle_Name::Push(masm, arg);
        nargs.wrapping_add(PushAllHelper::Push(masm))
    }
}

impl PushAllHelper_b3c7 {
    #[inline]
    pub unsafe fn Push(
        masm: *mut BaselineAssembler,
        arg: Handle_ObjectBoilerplateDescription,
        args: Register,
        args_4: Tagged_Smi,
    ) -> i32 {
        let nargs = PushHelper_17bd::Push(masm, arg);
        nargs.wrapping_add(PushAllHelper_Register_Tagged_Smi::Push(masm, args, args_4))
    }
}

impl PushAllHelper_Handle_ScopeInfo {
    #[inline]
    pub unsafe fn Push(masm: *mut BaselineAssembler, arg: Handle_ScopeInfo) -> i32 {
        let nargs = PushHelper_Handle_ScopeInfo::Push(masm, arg);
        nargs.wrapping_add(PushAllHelper::Push(masm))
    }
}

impl PushAllHelper_dffd {
    #[inline]
    pub unsafe fn Push(masm: *mut BaselineAssembler, arg: Handle_SharedFunctionInfo, args: Register) -> i32 {
        let nargs = PushHelper_Handle_SharedFunctionInfo::Push(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_Register_4c838::Push(masm, args))
    }
}

impl PushAllHelper_Operand_Tagged_TaggedIndex {
    #[inline]
    pub unsafe fn Push(masm: *mut BaselineAssembler, arg: Operand, args: Tagged_TaggedIndex) -> i32 {
        let nargs = PushHelper_Operand::Push(masm, arg);
        nargs.wrapping_add(PushAllHelper_Tagged_TaggedIndex::Push(masm, args))
    }
}

impl PushAllHelper_Operand {
    #[inline]
    pub unsafe fn Push(masm: *mut BaselineAssembler, arg: Operand) -> i32 {
        let nargs = PushHelper_Operand::Push(masm, arg);
        nargs.wrapping_add(PushAllHelper::Push(masm))
    }
}

impl PushAllHelper_Register_8808 {
    #[inline]
    pub unsafe fn Push(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Handle_ObjectBoilerplateDescription,
        args_4: Register,
        args_5: Tagged_Smi,
    ) -> i32 {
        let nargs = detail_PushHelper_Register_c0f34::Push(masm, arg);
        nargs.wrapping_add(PushAllHelper_b3c7::Push(masm, args, args_4, args_5))
    }
}

impl PushAllHelper_Register_Operand {
    #[inline]
    pub unsafe fn Push(masm: *mut BaselineAssembler, arg: Register, args: Operand) -> i32 {
        let nargs = detail_PushHelper_Register_c0f34::Push(masm, arg);
        nargs.wrapping_add(PushAllHelper_Operand::Push(masm, args))
    }
}

impl detail_PushAllHelper_Register_Register_3727f {
    #[inline]
    pub unsafe fn Push(masm: *mut BaselineAssembler, arg: Register, args: Register) -> i32 {
        let nargs = detail_PushHelper_Register_c0f34::Push(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_Register_4c838::Push(masm, args))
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
        let nargs = detail_PushHelper_Register_c0f34::Push(masm, arg);
        nargs.wrapping_add(PushAllHelper_Tagged_Smi_5669::Push(masm, args, args_4, args_5))
    }
}

impl PushAllHelper_Register_Tagged_Smi {
    #[inline]
    pub unsafe fn Push(masm: *mut BaselineAssembler, arg: Register, args: Tagged_Smi) -> i32 {
        let nargs = detail_PushHelper_Register_c0f34::Push(masm, arg);
        nargs.wrapping_add(PushAllHelper_Tagged_Smi::Push(masm, args))
    }
}

impl detail_PushAllHelper_Register_4c838 {
    #[inline]
    pub unsafe fn Push(masm: *mut BaselineAssembler, arg: Register) -> i32 {
        let nargs = detail_PushHelper_Register_c0f34::Push(masm, arg);
        nargs.wrapping_add(PushAllHelper::Push(masm))
    }
}

impl PushAllHelper_RootIndex_Register_Register {
    #[inline]
    pub unsafe fn Push(
        masm: *mut BaselineAssembler,
        arg: RootIndex,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        let nargs = PushHelper_RootIndex::Push(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_Register_Register_412b8::Push(masm, args, args_4))
    }
}

impl PushAllHelper_RootIndex_Register {
    #[inline]
    pub unsafe fn Push(
        masm: *mut BaselineAssembler,
        arg: RootIndex,
        args: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        let nargs = PushHelper_RootIndex::Push(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_Register_cd89b::Push(masm, args))
    }
}

impl PushAllHelper_RootIndex_RegisterList {
    #[inline]
    pub unsafe fn Push(masm: *mut BaselineAssembler, arg: RootIndex, args: RegisterList) -> i32 {
        let nargs = PushHelper_RootIndex::Push(masm, arg);
        nargs.wrapping_add(PushAllHelper_RegisterList::Push(masm, args))
    }
}

impl PushAllHelper_RootIndex {
    #[inline]
    pub unsafe fn Push(masm: *mut BaselineAssembler, arg: RootIndex) -> i32 {
        let nargs = PushHelper_RootIndex::Push(masm, arg);
        nargs.wrapping_add(PushAllHelper::Push(masm))
    }
}

impl PushAllHelper_Tagged_Smi_5669 {
    #[inline]
    pub unsafe fn Push(
        masm: *mut BaselineAssembler,
        arg: Tagged_Smi,
        args: Operand,
        args_4: Tagged_TaggedIndex,
    ) -> i32 {
        let nargs = PushHelper_Tagged_Smi::Push(masm, arg);
        nargs.wrapping_add(PushAllHelper_Operand_Tagged_TaggedIndex::Push(masm, args, args_4))
    }
}

impl PushAllHelper_Tagged_Smi {
    #[inline]
    pub unsafe fn Push(masm: *mut BaselineAssembler, arg: Tagged_Smi) -> i32 {
        let nargs = PushHelper_Tagged_Smi::Push(masm, arg);
        nargs.wrapping_add(PushAllHelper::Push(masm))
    }
}

impl PushAllHelper_Tagged_TaggedIndex {
    #[inline]
    pub unsafe fn Push(masm: *mut BaselineAssembler, arg: Tagged_TaggedIndex) -> i32 {
        let nargs = PushHelper_Tagged_TaggedIndex::Push(masm, arg);
        nargs.wrapping_add(PushAllHelper::Push(masm))
    }
}

impl PushAllHelper_Register_Handle_ScopeInfo {
    #[inline]
    pub unsafe fn Push(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Handle_ScopeInfo,
    ) -> i32 {
        let nargs = detail_PushHelper_Register_08498::Push(masm, arg);
        nargs.wrapping_add(PushAllHelper_Handle_ScopeInfo::Push(masm, args))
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
        let nargs = detail_PushHelper_Register_08498::Push(masm, arg);
        nargs.wrapping_add(PushAllHelper_Register_6f2d::Push(masm, args, args_4, args_5, args_6))
    }
}

impl detail_PushAllHelper_Register_Register_2cd27 {
    #[inline]
    pub unsafe fn Push(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Register,
    ) -> i32 {
        let nargs = detail_PushHelper_Register_08498::Push(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_Register_4c838::Push(masm, args))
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
        let nargs = detail_PushHelper_Register_08498::Push(masm, arg);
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
        let nargs = detail_PushHelper_Register_08498::Push(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_Register_Register_412b8::Push(masm, args, args_4))
    }
}

impl detail_PushAllHelper_Register_Register_412b8 {
    #[inline]
    pub unsafe fn Push(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        let nargs = detail_PushHelper_Register_08498::Push(masm, arg);
        nargs.wrapping_add(detail_PushAllHelper_Register_cd89b::Push(masm, args))
    }
}

impl detail_PushAllHelper_Register_cd89b {
    #[inline]
    pub unsafe fn Push(masm: *mut BaselineAssembler, arg: crate::src::interpreter::bytecode_register::Register) -> i32 {
        let nargs = detail_PushHelper_Register_08498::Push(masm, arg);
        nargs.wrapping_add(PushAllHelper::Push(masm))
    }
}

impl PushAllHelper_RegisterList {
    #[inline]
    pub unsafe fn Push(masm: *mut BaselineAssembler, arg: RegisterList) -> i32 {
        let nargs = PushHelper_RegisterList::Push(masm, arg);
        nargs.wrapping_add(PushAllHelper::Push(masm))
    }
}

impl PushAllHelper_Operand {
    #[inline]
    pub unsafe fn PushReverse(masm: *mut BaselineAssembler, arg: Operand) -> i32 {
        let nargs = PushAllHelper::PushReverse(masm);
        nargs.wrapping_add(PushHelper_Operand::PushReverse(masm, arg))
    }
}

impl PushAllHelper_RootIndex_Register_Register {
    #[inline]
    pub unsafe fn PushReverse(
        masm: *mut BaselineAssembler,
        arg: RootIndex,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        let nargs = detail_PushAllHelper_Register_Register_412b8::PushReverse(masm, args, args_4);
        nargs.wrapping_add(PushHelper_RootIndex::PushReverse(masm, arg))
    }
}

impl PushAllHelper_RootIndex_Register {
    #[inline]
    pub unsafe fn PushReverse(
        masm: *mut BaselineAssembler,
        arg: RootIndex,
        args: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        let nargs = detail_PushAllHelper_Register_cd89b::PushReverse(masm, args);
        nargs.wrapping_add(PushHelper_RootIndex::PushReverse(masm, arg))
    }
}

impl PushAllHelper_RootIndex_RegisterList {
    #[inline]
    pub unsafe fn PushReverse(masm: *mut BaselineAssembler, arg: RootIndex, args: RegisterList) -> i32 {
        let nargs = PushAllHelper_RegisterList::PushReverse(masm, args);
        nargs.wrapping_add(PushHelper_RootIndex::PushReverse(masm, arg))
    }
}

impl PushAllHelper_RootIndex {
    #[inline]
    pub unsafe fn PushReverse(masm: *mut BaselineAssembler, arg: RootIndex) -> i32 {
        let nargs = PushAllHelper::PushReverse(masm);
        nargs.wrapping_add(PushHelper_RootIndex::PushReverse(masm, arg))
    }
}

impl PushAllHelper_Register_Register_Register {
    #[inline]
    pub unsafe fn PushReverse(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        let nargs = detail_PushAllHelper_Register_Register_412b8::PushReverse(masm, args, args_4);
        nargs.wrapping_add(detail_PushHelper_Register_08498::PushReverse(masm, arg))
    }
}

impl detail_PushAllHelper_Register_Register_412b8 {
    #[inline]
    pub unsafe fn PushReverse(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        let nargs = detail_PushAllHelper_Register_cd89b::PushReverse(masm, args);
        nargs.wrapping_add(detail_PushHelper_Register_08498::PushReverse(masm, arg))
    }
}

impl detail_PushAllHelper_Register_cd89b {
    #[inline]
    pub unsafe fn PushReverse(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        let nargs = PushAllHelper::PushReverse(masm);
        nargs.wrapping_add(detail_PushHelper_Register_08498::PushReverse(masm, arg))
    }
}

impl PushAllHelper_RegisterList {
    #[inline]
    pub unsafe fn PushReverse(masm: *mut BaselineAssembler, arg: RegisterList) -> i32 {
        let nargs = PushAllHelper::PushReverse(masm);
        nargs.wrapping_add(PushHelper_RegisterList::PushReverse(masm, arg))
    }
}

impl BaselineAssembler {
    #[inline]
    pub unsafe fn Push(this: *mut Self) -> i32 { PushAllHelper::Push(this) }

    #[inline]
    pub unsafe fn Push_Handle_Name_Register(this: *mut Self, vals: Handle_Name, vals_2: Register) -> i32 {
        PushAllHelper_Handle_Name_Register::Push(this, vals, vals_2)
    }

    #[inline]
    pub unsafe fn Push_Handle_Name(this: *mut Self, vals: Handle_Name) -> i32 {
        PushAllHelper_Handle_Name::Push(this, vals)
    }

    #[inline]
    pub unsafe fn Push_Handle_ScopeInfo(this: *mut Self, vals: Handle_ScopeInfo) -> i32 {
        PushAllHelper_Handle_ScopeInfo::Push(this, vals)
    }

    #[inline]
    pub unsafe fn Push_ccee(this: *mut Self, vals: Handle_SharedFunctionInfo, vals_2: Register) -> i32 {
        PushAllHelper_dffd::Push(this, vals, vals_2)
    }

    #[inline]
    pub unsafe fn Push_Operand(this: *mut Self, vals: Operand) -> i32 { PushAllHelper_Operand::Push(this, vals) }

    #[inline]
    pub unsafe fn Push_Register_6d1c(
        this: *mut Self,
        vals: Register,
        vals_2: Handle_ObjectBoilerplateDescription,
        vals_3: Register,
        vals_4: Tagged_Smi,
    ) -> i32 {
        PushAllHelper_Register_8808::Push(this, vals, vals_2, vals_3, vals_4)
    }

    #[inline]
    pub unsafe fn Push_Register_Operand(this: *mut Self, vals: Register, vals_2: Operand) -> i32 {
        PushAllHelper_Register_Operand::Push(this, vals, vals_2)
    }

    #[inline]
    pub unsafe fn baseline_Push_Register_Register_Register_Register_482_cc29f(
        this: *mut Self,
        vals: Register,
        vals_2: Register,
    ) -> i32 {
        detail_PushAllHelper_Register_Register_3727f::Push(this, vals, vals_2)
    }

    #[inline]
    pub unsafe fn baseline_Push_Register_Register_482_1706e(this: *mut Self, vals: Register) -> i32 {
        detail_PushAllHelper_Register_4c838::Push(this, vals)
    }

    #[inline]
    pub unsafe fn Push_RootIndex_Register_Register(
        this: *mut Self,
        vals: RootIndex,
        vals_2: crate::src::interpreter::bytecode_register::Register,
        vals_3: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        PushAllHelper_RootIndex_Register_Register::Push(this, vals, vals_2, vals_3)
    }

    #[inline]
    pub unsafe fn Push_RootIndex_Register(
        this: *mut Self,
        vals: RootIndex,
        vals_2: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        PushAllHelper_RootIndex_Register::Push(this, vals, vals_2)
    }

    #[inline]
    pub unsafe fn Push_RootIndex_RegisterList(this: *mut Self, vals: RootIndex, vals_2: RegisterList) -> i32 {
        PushAllHelper_RootIndex_RegisterList::Push(this, vals, vals_2)
    }

    #[inline]
    pub unsafe fn Push_RootIndex(this: *mut Self, vals: RootIndex) -> i32 { PushAllHelper_RootIndex::Push(this, vals) }

    #[inline]
    pub unsafe fn Push_Tagged_Smi(this: *mut Self, vals: Tagged_Smi) -> i32 {
        PushAllHelper_Tagged_Smi::Push(this, vals)
    }

    #[inline]
    pub unsafe fn Push_Register_Handle_ScopeInfo(
        this: *mut Self,
        vals: crate::src::interpreter::bytecode_register::Register,
        vals_2: Handle_ScopeInfo,
    ) -> i32 {
        PushAllHelper_Register_Handle_ScopeInfo::Push(this, vals, vals_2)
    }

    #[inline]
    pub unsafe fn baseline_Push_Register_Register_Register_Register_482_be191(
        this: *mut Self,
        vals: crate::src::interpreter::bytecode_register::Register,
        vals_2: Register,
    ) -> i32 {
        detail_PushAllHelper_Register_Register_2cd27::Push(this, vals, vals_2)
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
        detail_PushAllHelper_Register_Register_412b8::Push(this, vals, vals_2)
    }

    #[inline]
    pub unsafe fn baseline_Push_Register_Register_482_5cb59(
        this: *mut Self,
        vals: crate::src::interpreter::bytecode_register::Register,
    ) -> i32 {
        detail_PushAllHelper_Register_cd89b::Push(this, vals)
    }

    #[inline]
    pub unsafe fn Push_RegisterList(this: *mut Self, vals: RegisterList) -> i32 {
        PushAllHelper_RegisterList::Push(this, vals)
    }

    #[inline]
    pub unsafe fn PushReverse_Operand(this: *mut Self, vals: Operand) {
        PushAllHelper_Operand::PushReverse(this, vals);
    }

    #[inline]
    pub unsafe fn PushReverse_RootIndex_Register_Register(
        this: *mut Self,
        vals: RootIndex,
        vals_2: crate::src::interpreter::bytecode_register::Register,
        vals_3: crate::src::interpreter::bytecode_register::Register,
    ) {
        PushAllHelper_RootIndex_Register_Register::PushReverse(this, vals, vals_2, vals_3);
    }

    #[inline]
    pub unsafe fn PushReverse_RootIndex_Register(
        this: *mut Self,
        vals: RootIndex,
        vals_2: crate::src::interpreter::bytecode_register::Register,
    ) {
        PushAllHelper_RootIndex_Register::PushReverse(this, vals, vals_2);
    }

    #[inline]
    pub unsafe fn PushReverse_RootIndex_RegisterList(this: *mut Self, vals: RootIndex, vals_2: RegisterList) {
        PushAllHelper_RootIndex_RegisterList::PushReverse(this, vals, vals_2);
    }

    #[inline]
    pub unsafe fn PushReverse_RootIndex(this: *mut Self, vals: RootIndex) {
        PushAllHelper_RootIndex::PushReverse(this, vals);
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
        detail_PushAllHelper_Register_Register_412b8::PushReverse(this, vals, vals_2);
    }

    #[inline]
    pub unsafe fn PushReverse_Register(this: *mut Self, vals: crate::src::interpreter::bytecode_register::Register) {
        detail_PushAllHelper_Register_cd89b::PushReverse(this, vals);
    }

    #[inline]
    pub unsafe fn PushReverse_RegisterList(this: *mut Self, vals: RegisterList) {
        PushAllHelper_RegisterList::PushReverse(this, vals);
    }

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

    #[inline]
    pub unsafe fn AddToInterruptBudgetAndJumpIfNotExceeded(
        this: *mut Self,
        weight: i32,
        skip_interrupt_label: *mut Label,
    ) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let feedback_cell = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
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
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, this);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let feedback_cell = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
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
        let mut scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scope, this);
        let _scope = rt::guard(&raw mut scope);
        MacroAssembler::Switch(
            (*this).masm_,
            BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scope),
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
            rt::large!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rbp, StandardFrameConstants::kFunctionOffset);
            *v_1
        });
        Self::CallRuntime(&raw mut basm, Runtime::kBytecodeBudgetInterrupt_Sparkplug, 1);
        Self::Pop_Register_Register(&raw mut basm, kInterpreterAccumulatorRegister, params_size);
        MacroAssembler::SmiUntagUnsigned(Self::masm(&raw mut basm), params_size);
        Self::Bind(&raw mut basm, &raw mut skip_interrupt_label);
        let mut scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scope, &raw mut basm);
        let _scope = rt::guard(&raw mut scope);
        let scratch = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scope);
        let actual_params_size = scratch;
        Assembler::movq_Register_Operand(Self::masm(&raw mut basm) as *mut Assembler, actual_params_size, {
            rt::large!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rbp, StandardFrameConstants::kArgCOffset);
            *v_2
        });
        Assembler::cmpq_Register_Register(Self::masm(&raw mut basm) as *mut Assembler, params_size, actual_params_size);
        Assembler::cmovq_Register(
            Self::masm(&raw mut basm) as *mut Assembler,
            kLessThan,
            params_size,
            actual_params_size,
        );
        MacroAssembler::LeaveFrame(Self::masm(&raw mut basm), StackFrame::BASELINE);
        MacroAssembler::DropArguments_Register(Self::masm(&raw mut basm), params_size, scratch);
        MacroAssembler::Ret(Self::masm(&raw mut basm));
    }
}
