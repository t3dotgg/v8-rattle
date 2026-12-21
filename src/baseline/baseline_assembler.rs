// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/baseline/baseline-assembler-inl.h, src/baseline/baseline-assembler.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_262_VALUE, source_location};
use crate::lib::string_view::string_view;
use crate::src::baseline::baseline_compiler::Move;
use crate::src::baseline::x64::baseline_assembler_x64::ScratchRegisterScope;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::x64::register_x64;
use crate::src::codegen::x64::assembler_x64::Operand;
use crate::src::codegen::x64::macro_assembler_x64::{DECODE_FIELD_MASK_U32, DECODE_FIELD_SHIFT_U32, MacroAssembler};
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
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineAssembler {
    pub masm: Ptr<MacroAssembler>,
    pub scratch_register_scope: Ptr<ScratchRegisterScope>,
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
    pub unsafe fn new(masm: Ptr<MacroAssembler>) -> Self { Self { masm, scratch_register_scope: Ptr::null() } }

    #[inline]
    pub unsafe fn masm(&self) -> Ptr<MacroAssembler> { self.masm }

    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn get_code(&self, isolate: Ptr<LocalIsolate>, desc: Ptr<CodeDesc>) {
        self.masm.get_code(isolate, desc);
    }

    #[inline]
    pub unsafe fn pc_offset(self) -> i32 { self.masm.pc_offset() }

    #[inline]
    pub unsafe fn code_entry(self) { self.masm.code_entry(); }

    #[inline(always)]
    pub unsafe fn record_comment(&self, string: Ptr<i8>) {
        if !FlagValues::CODE_COMMENTS.to_value() {
            return;
        }
        self.masm.record_comment(
            string_view::from_value(string),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_262_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn trap(&self) { self.masm.trap(); }

    #[inline]
    pub unsafe fn call_runtime(&self, function: FunctionId, nargs: i32) {
        self.masm.call_runtime_with_num_arguments(function, nargs);
    }

    #[inline]
    pub unsafe fn call_builtin(&self, builtin: Builtin) {
        // baseline_assembler_options defines how builtin calls are generated.
        self.masm.call_builtin(builtin);
    }

    #[inline]
    pub unsafe fn tail_call_builtin(&self, builtin: Builtin) {
        // baseline_assembler_options defines how builtin tail calls are generated.
        self.masm.tail_call_builtin(builtin);
    }

    #[inline]
    pub unsafe fn function_operand(&self) -> Operand { Self::register_frame_operand(Register::function_closure()) }

    #[inline]
    pub unsafe fn load_map(&self, output: register_x64::Register, value: register_x64::Register) {
        self.masm.load_map(output, value);
    }

    #[inline]
    pub unsafe fn load_root(&self, output: register_x64::Register, index: RootIndex) {
        self.masm.load_root(output, index);
    }

    #[inline]
    pub unsafe fn load_native_context_slot(&self, output: register_x64::Register, index: u32) {
        self.masm.load_native_context_slot(output, index as i32);
    }

    #[inline]
    pub unsafe fn move_(&self, output: register_x64::Register, source: Register) {
        self.masm.move_operand_register(output, Self::register_frame_operand(source));
    }
}

rt::forward!(BaselineAssembler as Move<Register>: move_(&self, output: register_x64::Register, source: Register) = Self::move_);

impl BaselineAssembler {
    #[inline]
    pub unsafe fn move_root_index(&self, output: register_x64::Register, source: RootIndex) {
        self.masm.load_root(output, source);
    }
}

rt::forward!(BaselineAssembler as Move<RootIndex>: move_(&self, output: register_x64::Register, source: RootIndex) = Self::move_root_index);

impl BaselineAssembler {
    #[inline]
    pub unsafe fn move__2(&self, output: register_x64::Register, source: register_x64::Register) {
        self.masm.move_register(output, source);
    }
}

rt::forward!(BaselineAssembler as Move<register_x64::Register>: move_(&self, output: register_x64::Register, source: register_x64::Register) = Self::move__2);

impl BaselineAssembler {
    #[inline]
    pub unsafe fn move_operand(&self, output: register_x64::Register, operand: Operand) {
        self.masm.move_operand_register(output, operand);
    }
}

rt::forward!(BaselineAssembler as Move<Operand>: move_(&self, output: register_x64::Register, operand: Operand) = Self::move_operand);

impl BaselineAssembler {
    #[inline]
    pub unsafe fn move_smi(&self, output: register_x64::Register, value: TaggedSmi) {
        self.masm.move_smi(output, value);
    }
}

rt::forward!(BaselineAssembler as Move<TaggedSmi>: move_(&self, output: register_x64::Register, value: TaggedSmi) = Self::move_smi);

impl BaselineAssembler {
    #[inline]
    pub unsafe fn smi_untag(&self, output: register_x64::Register, value: register_x64::Register) {
        self.masm.smi_untag_with_src(output, value);
    }

    #[inline]
    pub unsafe fn load_fixed_array_element(
        &self,
        output: register_x64::Register,
        array: register_x64::Register,
        index: i32,
    ) {
        self.load_tagged_field(
            output,
            array,
            FixedArray::offset_of_data_start_fixed_array().wrapping_add(index.wrapping_mul(TAGGED_SIZE)),
        );
    }

    #[inline]
    pub unsafe fn load_prototype(&self, prototype: register_x64::Register, object: register_x64::Register) {
        self.masm.load_map(prototype, object);
        self.load_tagged_field(prototype, prototype, offset_of!(Map, prototype) as i32);
    }

    #[inline]
    pub unsafe fn load_context(&self, output: register_x64::Register) {
        self.load_register(output, Register::current_context());
    }

    #[inline]
    pub unsafe fn store_context(&self, context: register_x64::Register) {
        self.store_register(Register::current_context(), context);
    }

    /// Register operands.
    #[inline]
    pub unsafe fn load_register(&self, output: register_x64::Register, source: Register) { self.move_(output, source); }

    #[inline]
    pub unsafe fn store_register(&self, output: Register, value: register_x64::Register) {
        self.move__3(output, value);
    }

    #[inline]
    pub unsafe fn load_feedback_cell(&self, output: register_x64::Register) {
        self.move_operand(output, self.feedback_cell_operand());
        rt::object!(scratch_scope = ScratchRegisterScope::construct(self.p()));
        scratch_scope.acquire_scratch();
    }

    #[inline]
    pub unsafe fn decode_field(&self, reg: register_x64::Register) {
        self.masm.decode_field::<{ DECODE_FIELD_SHIFT_U32 }, { DECODE_FIELD_MASK_U32 }>(reg);
    }
}
