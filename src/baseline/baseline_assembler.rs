// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/baseline/baseline-assembler-inl.h, src/baseline/baseline-assembler.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::source_location::{__Cr_source_location___impl_value_564b1, source_location};
use crate::lib::string_view::basic_string_view;
use crate::src::baseline::x64::baseline_assembler_x64::BaselineAssembler_ScratchRegisterScope;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::AssemblerBase;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::x64::assembler_x64::{Assembler, Operand};
use crate::src::codegen::x64::macro_assembler_x64::{
    MacroAssembler, MacroAssembler_DecodeField_BitField_u32_0_3_u8_mask,
    MacroAssembler_DecodeField_BitField_u32_0_3_u8_shift,
};
use crate::src::common::globals::kTaggedSize;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::FlagValues;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::map::Map;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::Runtime_FunctionId;
use rt::offset_of;

impl BaselineAssembler {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn GetCode(this: *mut Self, isolate: *mut LocalIsolate, desc: *mut CodeDesc) {
        Assembler::GetCode_LocalIsolate_ptr_CodeDesc_ptr((*this).masm_ as *mut Assembler, isolate, desc);
    }

    #[inline]
    pub unsafe fn pc_offset(self) -> i32 { AssemblerBase::pc_offset(self.masm_ as *const AssemblerBase) }

    #[inline]
    pub unsafe fn CodeEntry(self) { MacroAssembler::CodeEntry(self.masm_); }

    #[inline(always)]
    pub unsafe fn RecordComment(this: *mut Self, string: *const i8) {
        if !FlagValues::code_comments.to_bool() {
            return;
        }
        AssemblerBase::RecordComment(
            (*this).masm_ as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(string),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_564b1.p() }),
        );
    }

    #[inline]
    pub unsafe fn Trap(this: *mut Self) { MacroAssembler::Trap((*this).masm_); }

    #[inline]
    pub unsafe fn CallRuntime(this: *mut Self, function: Runtime_FunctionId, nargs: i32) {
        MacroAssembler::CallRuntime_i32((*this).masm_, function, nargs);
    }

    #[inline]
    pub unsafe fn CallBuiltin(this: *mut Self, builtin: Builtin) {
        // BaselineAssemblerOptions defines how builtin calls are generated.
        MacroAssembler::CallBuiltin((*this).masm_, builtin);
    }

    #[inline]
    pub unsafe fn TailCallBuiltin(this: *mut Self, builtin: Builtin) {
        // BaselineAssemblerOptions defines how builtin tail calls are generated.
        MacroAssembler::TailCallBuiltin((*this).masm_, builtin);
    }

    #[inline]
    pub unsafe fn FunctionOperand(this: *mut Self) -> Operand {
        Self::RegisterFrameOperand(Register::function_closure())
    }

    #[inline]
    pub unsafe fn LoadMap(
        this: *mut Self,
        output: crate::src::codegen::x64::register_x64::Register,
        value: crate::src::codegen::x64::register_x64::Register,
    ) {
        MacroAssembler::LoadMap((*this).masm_, output, value);
    }

    #[inline]
    pub unsafe fn LoadRoot(
        this: *mut Self,
        output: crate::src::codegen::x64::register_x64::Register,
        index: RootIndex,
    ) {
        MacroAssembler::LoadRoot((*this).masm_, output, index);
    }

    #[inline]
    pub unsafe fn LoadNativeContextSlot(
        this: *mut Self,
        output: crate::src::codegen::x64::register_x64::Register,
        index: u32,
    ) {
        MacroAssembler::LoadNativeContextSlot((*this).masm_, output, index as i32);
    }

    #[inline]
    pub unsafe fn baseline_Move_Register_Register_46cee(
        this: *mut Self,
        output: crate::src::codegen::x64::register_x64::Register,
        source: Register,
    ) {
        MacroAssembler::Move_Register_Operand((*this).masm_, output, Self::RegisterFrameOperand(source));
    }

    #[inline]
    pub unsafe fn Move_RootIndex(
        this: *mut Self,
        output: crate::src::codegen::x64::register_x64::Register,
        source: RootIndex,
    ) {
        MacroAssembler::LoadRoot((*this).masm_, output, source);
    }

    #[inline]
    pub unsafe fn baseline_Move_Register_Register_d40a7(
        this: *mut Self,
        output: crate::src::codegen::x64::register_x64::Register,
        source: crate::src::codegen::x64::register_x64::Register,
    ) {
        MacroAssembler::Move_Register_Register((*this).masm_, output, source);
    }

    #[inline]
    pub unsafe fn Move_Register_Operand(
        this: *mut Self,
        output: crate::src::codegen::x64::register_x64::Register,
        operand: Operand,
    ) {
        MacroAssembler::Move_Register_Operand((*this).masm_, output, operand);
    }

    #[inline]
    pub unsafe fn Move_Tagged_Smi(
        this: *mut Self,
        output: crate::src::codegen::x64::register_x64::Register,
        value: Tagged_Smi,
    ) {
        MacroAssembler::Move_Register_Tagged_Smi((*this).masm_, output, value);
    }

    #[inline]
    pub unsafe fn SmiUntag(
        this: *mut Self,
        output: crate::src::codegen::x64::register_x64::Register,
        value: crate::src::codegen::x64::register_x64::Register,
    ) {
        MacroAssembler::SmiUntag_Register((*this).masm_, output, value);
    }

    #[inline]
    pub unsafe fn LoadFixedArrayElement(
        this: *mut Self,
        output: crate::src::codegen::x64::register_x64::Register,
        array: crate::src::codegen::x64::register_x64::Register,
        index: i32,
    ) {
        Self::LoadTaggedField(
            this,
            output,
            array,
            FixedArray::OffsetOfDataStart_FixedArray().wrapping_add(index.wrapping_mul(kTaggedSize)),
        );
    }

    #[inline]
    pub unsafe fn LoadPrototype(
        this: *mut Self,
        prototype: crate::src::codegen::x64::register_x64::Register,
        object: crate::src::codegen::x64::register_x64::Register,
    ) {
        MacroAssembler::LoadMap((*this).masm_, prototype, object);
        Self::LoadTaggedField(this, prototype, prototype, offset_of!(Map, prototype_) as i32);
    }

    #[inline]
    pub unsafe fn LoadContext(this: *mut Self, output: crate::src::codegen::x64::register_x64::Register) {
        Self::LoadRegister(this, output, Register::current_context());
    }

    #[inline]
    pub unsafe fn StoreContext(this: *mut Self, context: crate::src::codegen::x64::register_x64::Register) {
        Self::StoreRegister(this, Register::current_context(), context);
    }

    /// Register operands.
    #[inline]
    pub unsafe fn LoadRegister(
        this: *mut Self,
        output: crate::src::codegen::x64::register_x64::Register,
        source: Register,
    ) {
        Self::baseline_Move_Register_Register_46cee(this, output, source);
    }

    #[inline]
    pub unsafe fn StoreRegister(
        this: *mut Self,
        output: Register,
        value: crate::src::codegen::x64::register_x64::Register,
    ) {
        Self::baseline_Move_Register_Register_98329(this, output, value);
    }

    #[inline]
    pub unsafe fn LoadFeedbackCell(this: *mut Self, output: crate::src::codegen::x64::register_x64::Register) {
        Self::Move_Register_Operand(this, output, Self::FeedbackCellOperand(this));
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, this);
        let _scratch_scope = rt::guard(scratch_scope);
        BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
    }

    #[inline]
    pub unsafe fn DecodeField_BitField_u32_0_3_u8(
        this: *mut Self,
        reg: crate::src::codegen::x64::register_x64::Register,
    ) {
        MacroAssembler::DecodeField::<
            { MacroAssembler_DecodeField_BitField_u32_0_3_u8_shift },
            { MacroAssembler_DecodeField_BitField_u32_0_3_u8_mask },
        >((*this).masm_, reg);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineAssembler {
    pub masm_: *mut MacroAssembler,
    pub scratch_register_scope_: *mut BaselineAssembler_ScratchRegisterScope,
}

impl BaselineAssembler {
    #[inline]
    pub unsafe fn new(masm: *mut MacroAssembler) -> Self {
        Self { masm_: masm, scratch_register_scope_: std::ptr::null_mut::<BaselineAssembler_ScratchRegisterScope>() }
    }
}

/// By default, the output register may be compressed on 64-bit architectures
/// that support pointer compression.
pub type BaselineAssembler_CompressionMode = i32;
pub mod baseline_assembler_compression_mode {
    pub const kDefault: i32 = 0;
    pub const kForceDecompression: i32 = 1;
}

impl BaselineAssembler {
    #[inline]
    pub unsafe fn masm(this: *mut Self) -> *mut MacroAssembler { (*this).masm_ }
}
