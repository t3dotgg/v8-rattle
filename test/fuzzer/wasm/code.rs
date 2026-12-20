// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/wasm/code.cc

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::macros::Use;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::execution::isolate::Isolate;
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_opcodes::kExprEnd;
use crate::src::zone::zone::Zone;
use crate::test_::common::wasm::fuzzer_common::WasmExecutionFuzzer;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeFuzzer {
    pub base: WasmExecutionFuzzer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeFuzzer_vtable {
    pub destroy: unsafe fn(*mut WasmCodeFuzzer),
    pub delete: unsafe fn(*mut WasmCodeFuzzer),
    pub max_input_size: unsafe fn(*const WasmCodeFuzzer) -> usize,
    pub GenerateModule:
        unsafe fn(*mut WasmCodeFuzzer, *mut Isolate, *mut Zone, base_Vector_d161b<u8>, *mut ZoneBuffer) -> bool,
}

impl rt::Destroy for WasmCodeFuzzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmCodeFuzzer) { WasmCodeFuzzer::dtor(this) }
}

pub static WasmCodeFuzzer_VTABLE: rt::Const<(rt::VTable<WasmCodeFuzzer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCodeFuzzer_vtable {
        destroy: WasmCodeFuzzer::dtor,
        delete: |p0| unsafe {
            WasmCodeFuzzer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        max_input_size: |p0| unsafe { WasmExecutionFuzzer::max_input_size(p0 as *const WasmExecutionFuzzer) },
        GenerateModule: WasmCodeFuzzer::GenerateModule,
    },
},));

impl WasmCodeFuzzer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: WasmExecutionFuzzer::new() };
        this.base.vptr = &raw const WasmCodeFuzzer_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionFuzzer::dtor(this as *mut WasmExecutionFuzzer); }

    #[inline]
    pub unsafe fn GenerateModule(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        data: base_Vector_d161b<u8>,
        buffer: *mut ZoneBuffer,
    ) -> bool {
        let sigs = rt::room!(TestSignatures);
        rt::local!(builder, WasmModuleBuilder);
        WasmModuleBuilder::ctor(builder, zone);
        let _builder = rt::guard(builder);
        let f = WasmModuleBuilder::AddFunction(builder, TestSignatures::i_iii());
        WasmFunctionBuilder::EmitCode_u8_ptr(f, data.begin(), data.size() as u32);
        WasmFunctionBuilder::Emit(f, kExprEnd);
        WasmModuleBuilder::AddExport(
            builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"main".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            f,
        );
        WasmModuleBuilder::AddMemory_u32(builder, 0, 32);
        WasmModuleBuilder::WriteTo(builder, buffer);
        true
    }
}

#[cfg(feature = "v8_simple_wasm_code_fuzzer")]
pub unsafe fn LLVMFuzzerInitialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::InitializeFuzzerSupport(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_code_fuzzer")]
pub unsafe fn LLVMFuzzerTestOneInput(data: *const u8, size: usize) -> i32 {
    // Differently to fuzzers generating "always valid" wasm modules, also mark
    // invalid modules as interesting to have coverage-guidance for invalid cases.
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<i32>(&mut WasmExecutionFuzzer::FuzzWasmModule(
            &mut rt::scoped(WasmCodeFuzzer::new()).0.base,
            base_Vector_d161b::<u8>::new_T_usize(data, size),
            false,
        ))];
    }
    0
}
