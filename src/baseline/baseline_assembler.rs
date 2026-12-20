// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/baseline/baseline-assembler-inl.h, src/baseline/baseline-assembler.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_744_VALUE, source_location};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::baseline::x64::baseline_assembler_x64::ScratchRegisterScope;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::AssemblerBase;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::x64::register_x64;
use crate::src::codegen::x64::assembler_x64::{Assembler, Operand};
use crate::src::codegen::x64::macro_assembler_x64::{
    DECODE_FIELD_MASK_U32_BIT_FIELD, DECODE_FIELD_SHIFT_U32_BIT_FIELD, MacroAssembler,
};
use crate::src::common::globals::TAGGED_SIZE;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::FlagValues;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::map::Map;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineAssembler {
    pub masm: *mut MacroAssembler,
    pub scratch_register_scope: *mut ScratchRegisterScope,
}

/// By default, the output register may be compressed on 64-bit architectures
/// that support pointer compression.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompressionMode {
    Default,
    ForceDecompression,
}

impl BaselineAssembler {
    #[inline]
    pub unsafe fn new(masm: *mut MacroAssembler) -> Self {
        Self { masm, scratch_register_scope: std::ptr::null_mut::<ScratchRegisterScope>() }
    }

    #[inline]
    pub unsafe fn masm(this: *mut Self) -> *mut MacroAssembler { (*this).masm }

    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn get_code(this: *mut Self, isolate: *mut LocalIsolate, desc: *mut CodeDesc) {
        Assembler::get_code((*this).masm as *mut Assembler, isolate, desc);
    }

    #[inline]
    pub unsafe fn pc_offset(self) -> i32 { AssemblerBase::pc_offset(self.masm as *const AssemblerBase) }

    #[inline]
    pub unsafe fn code_entry(self) { MacroAssembler::code_entry(self.masm); }

    #[inline(always)]
    pub unsafe fn record_comment(this: *mut Self, string: *const i8) {
        if !FlagValues::CODE_COMMENTS.to_bool() {
            return;
        }
        AssemblerBase::record_comment(
            (*this).masm as *mut AssemblerBase,
            basic_string_view::<i8, CharTraitsI8>::from_s(string),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_744_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn trap(this: *mut Self) { MacroAssembler::trap((*this).masm); }

    #[inline]
    pub unsafe fn call_runtime(this: *mut Self, function: FunctionId, nargs: i32) {
        MacroAssembler::call_runtime_with_num_arguments((*this).masm, function, nargs);
    }

    #[inline]
    pub unsafe fn call_builtin(this: *mut Self, builtin: Builtin) {
        // baseline_assembler_options defines how builtin calls are generated.
        MacroAssembler::call_builtin((*this).masm, builtin);
    }

    #[inline]
    pub unsafe fn tail_call_builtin(this: *mut Self, builtin: Builtin) {
        // baseline_assembler_options defines how builtin tail calls are generated.
        MacroAssembler::tail_call_builtin((*this).masm, builtin);
    }

    #[inline]
    pub unsafe fn function_operand(this: *mut Self) -> Operand {
        Self::register_frame_operand(Register::function_closure())
    }

    #[inline]
    pub unsafe fn load_map(this: *mut Self, output: register_x64::Register, value: register_x64::Register) {
        MacroAssembler::load_map((*this).masm, output, value);
    }

    #[inline]
    pub unsafe fn load_root(this: *mut Self, output: register_x64::Register, index: RootIndex) {
        MacroAssembler::load_root((*this).masm, output, index);
    }

    #[inline]
    pub unsafe fn load_native_context_slot(this: *mut Self, output: register_x64::Register, index: u32) {
        MacroAssembler::load_native_context_slot((*this).masm, output, index as i32);
    }
}

pub trait Move<T>: Sized {
    unsafe fn move_(this: *mut BaselineAssembler, output: register_x64::Register, value: T);
}

impl BaselineAssembler {
    #[inline]
    pub unsafe fn move_(this: *mut Self, output: register_x64::Register, source: Register) {
        MacroAssembler::move_operand_register((*this).masm, output, Self::register_frame_operand(source));
    }
}

impl Move<Register> for BaselineAssembler {
    #[inline(always)]
    unsafe fn move_(this: *mut Self, output: register_x64::Register, source: Register) {
        BaselineAssembler::move_(this, output, source)
    }
}

impl BaselineAssembler {
    #[inline]
    pub unsafe fn move_root_index(this: *mut Self, output: register_x64::Register, source: RootIndex) {
        MacroAssembler::load_root((*this).masm, output, source);
    }
}

impl Move<RootIndex> for BaselineAssembler {
    #[inline(always)]
    unsafe fn move_(this: *mut Self, output: register_x64::Register, source: RootIndex) {
        BaselineAssembler::move_root_index(this, output, source)
    }
}

impl BaselineAssembler {
    #[inline]
    pub unsafe fn move__2(this: *mut Self, output: register_x64::Register, source: register_x64::Register) {
        MacroAssembler::move_register((*this).masm, output, source);
    }
}

impl Move<register_x64::Register> for BaselineAssembler {
    #[inline(always)]
    unsafe fn move_(this: *mut Self, output: register_x64::Register, source: register_x64::Register) {
        BaselineAssembler::move__2(this, output, source)
    }
}

impl BaselineAssembler {
    #[inline]
    pub unsafe fn move_operand(this: *mut Self, output: register_x64::Register, operand: Operand) {
        MacroAssembler::move_operand_register((*this).masm, output, operand);
    }
}

impl Move<Operand> for BaselineAssembler {
    #[inline(always)]
    unsafe fn move_(this: *mut Self, output: register_x64::Register, operand: Operand) {
        BaselineAssembler::move_operand(this, output, operand)
    }
}

impl BaselineAssembler {
    #[inline]
    pub unsafe fn move_smi(this: *mut Self, output: register_x64::Register, value: TaggedSmi) {
        MacroAssembler::move_smi((*this).masm, output, value);
    }
}

impl Move<TaggedSmi> for BaselineAssembler {
    #[inline(always)]
    unsafe fn move_(this: *mut Self, output: register_x64::Register, value: TaggedSmi) {
        BaselineAssembler::move_smi(this, output, value)
    }
}

impl BaselineAssembler {
    #[inline]
    pub unsafe fn smi_untag(this: *mut Self, output: register_x64::Register, value: register_x64::Register) {
        MacroAssembler::smi_untag_with_src((*this).masm, output, value);
    }

    #[inline]
    pub unsafe fn load_fixed_array_element(
        this: *mut Self,
        output: register_x64::Register,
        array: register_x64::Register,
        index: i32,
    ) {
        Self::load_tagged_field(
            this,
            output,
            array,
            FixedArray::offset_of_data_start_fixed_array().wrapping_add(index.wrapping_mul(TAGGED_SIZE)),
        );
    }

    #[inline]
    pub unsafe fn load_prototype(this: *mut Self, prototype: register_x64::Register, object: register_x64::Register) {
        MacroAssembler::load_map((*this).masm, prototype, object);
        Self::load_tagged_field(this, prototype, prototype, offset_of!(Map, prototype) as i32);
    }

    #[inline]
    pub unsafe fn load_context(this: *mut Self, output: register_x64::Register) {
        Self::load_register(this, output, Register::current_context());
    }

    #[inline]
    pub unsafe fn store_context(this: *mut Self, context: register_x64::Register) {
        Self::store_register(this, Register::current_context(), context);
    }

    /// Register operands.
    #[inline]
    pub unsafe fn load_register(this: *mut Self, output: register_x64::Register, source: Register) {
        Self::move_(this, output, source);
    }

    #[inline]
    pub unsafe fn store_register(this: *mut Self, output: Register, value: register_x64::Register) {
        Self::move__3(this, output, value);
    }

    #[inline]
    pub unsafe fn load_feedback_cell(this: *mut Self, output: register_x64::Register) {
        Self::move_operand(this, output, Self::feedback_cell_operand(this));
        rt::object!(scratch_scope = ScratchRegisterScope::construct(this));
        ScratchRegisterScope::acquire_scratch(scratch_scope);
    }

    #[inline]
    pub unsafe fn decode_field(this: *mut Self, reg: register_x64::Register) {
        MacroAssembler::decode_field::<{ DECODE_FIELD_SHIFT_U32_BIT_FIELD }, { DECODE_FIELD_MASK_U32_BIT_FIELD }>(
            (*this).masm,
            reg,
        );
    }
}
