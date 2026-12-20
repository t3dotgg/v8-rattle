// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/wasm/compile-simd.cc

use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::vector::ConstVector;
use crate::src::execution::isolate::Isolate;
use crate::src::wasm::fuzzing::random_module_generation::{
    ExportData, WasmModuleGenerationOptions, generate_random_wasm_module,
};
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::src::zone::zone::Zone;
use crate::test_::common::wasm::fuzzer_common::WasmExecutionFuzzer;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;

/// Fuzzer that may generate SIMD expressions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompileSIMDFuzzer {
    pub base: WasmExecutionFuzzer,
}

impl WasmCompileSIMDFuzzer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: WasmExecutionFuzzer::new() };
        this.base.vptr = rt::table!(WASM_COMPILE_SIMD_FUZZER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionFuzzer::destroy(this as *mut WasmExecutionFuzzer); }

    #[inline]
    pub unsafe fn generate_module(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        data: ConstVector<u8>,
        buffer: *mut ZoneBuffer,
    ) -> bool {
        let wire_bytes = generate_random_wasm_module(
            zone,
            WasmModuleGenerationOptions::simd(),
            data,
            std::ptr::null_mut::<vector<ExportData, allocator<ExportData>>>(),
            std::ptr::null_mut::<vector<ExportData, allocator<ExportData>>>(),
        )
        .to_u8_vector();
        if wire_bytes.empty() {
            return false;
        }
        ZoneBuffer::write(buffer, wire_bytes.data(), wire_bytes.size());
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompileSIMDFuzzerVtable {
    pub destroy: unsafe fn(*mut WasmCompileSIMDFuzzer),
    pub delete: unsafe fn(*mut WasmCompileSIMDFuzzer),
    pub max_input_size: unsafe fn(*const WasmCompileSIMDFuzzer) -> usize,
    pub generate_module:
        unsafe fn(*mut WasmCompileSIMDFuzzer, *mut Isolate, *mut Zone, ConstVector<u8>, *mut ZoneBuffer) -> bool,
}

impl rt::Destroy for WasmCompileSIMDFuzzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmCompileSIMDFuzzer) { WasmCompileSIMDFuzzer::destroy(this) }
}

pub static WASM_COMPILE_SIMD_FUZZER_VTABLE: rt::Const<(rt::VTable<WasmCompileSIMDFuzzerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCompileSIMDFuzzerVtable {
            destroy: WasmCompileSIMDFuzzer::destroy,
            delete: |p0| unsafe {
                WasmCompileSIMDFuzzer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            max_input_size: |p0| unsafe { WasmExecutionFuzzer::max_input_size(p0 as *const WasmExecutionFuzzer) },
            generate_module: WasmCompileSIMDFuzzer::generate_module,
        },
    },));

#[cfg(feature = "v8_simple_wasm_compile_simd_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_compile_simd_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: *const u8, size: usize) -> i32 {
    let require_valid = true;
    WasmExecutionFuzzer::fuzz_wasm_module(
        &mut rt::scoped(WasmCompileSIMDFuzzer::new()).0.base,
        ConstVector::<u8>::with_data(data, size),
        require_valid,
    )
}
