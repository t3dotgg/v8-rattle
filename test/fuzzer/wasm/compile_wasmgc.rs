// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/wasm/compile-wasmgc.cc

use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::vector::ConstVector;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::wasm::fuzzing::random_module_generation::{
    ExportData, WasmModuleGenerationOptions, generate_random_wasm_module,
};
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::src::zone::zone::Zone;
use crate::test_::common::wasm::fuzzer_common::WasmExecutionFuzzer;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;

/// Fuzzer that may generate wasm_gc expressions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompileWasmGCFuzzer {
    pub base: WasmExecutionFuzzer,
}

impl WasmCompileWasmGCFuzzer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: WasmExecutionFuzzer::new() };
        this.base.vptr = rt::table!(WASM_COMPILE_WASM_GC_FUZZER_VTABLE);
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
            WasmModuleGenerationOptions::wasm_gc(),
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
pub struct WasmCompileWasmGCFuzzerVtable {
    pub destroy: unsafe fn(*mut WasmCompileWasmGCFuzzer),
    pub delete: unsafe fn(*mut WasmCompileWasmGCFuzzer),
    pub max_input_size: unsafe fn(*const WasmCompileWasmGCFuzzer) -> usize,
    pub generate_module:
        unsafe fn(*mut WasmCompileWasmGCFuzzer, *mut Isolate, *mut Zone, ConstVector<u8>, *mut ZoneBuffer) -> bool,
}

impl rt::Destroy for WasmCompileWasmGCFuzzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmCompileWasmGCFuzzer) { WasmCompileWasmGCFuzzer::destroy(this) }
}

pub static WASM_COMPILE_WASM_GC_FUZZER_VTABLE: rt::Const<(rt::VTable<WasmCompileWasmGCFuzzerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCompileWasmGCFuzzerVtable {
            destroy: WasmCompileWasmGCFuzzer::destroy,
            delete: |p0| unsafe {
                WasmCompileWasmGCFuzzer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            max_input_size: |p0| unsafe { WasmExecutionFuzzer::max_input_size(p0 as *const WasmExecutionFuzzer) },
            generate_module: WasmCompileWasmGCFuzzer::generate_module,
        },
    },));

#[cfg(feature = "v8_simple_wasm_compile_wasmgc_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    // shared_heap and shared_strings are needed for
    // shared-everything-threads fuzzing.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).shared_heap, true);
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).shared_strings, true);
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_shared, true);
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_compile_wasmgc_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: *const u8, size: usize) -> i32 {
    let require_valid = true;
    WasmExecutionFuzzer::fuzz_wasm_module(
        &mut rt::scoped(WasmCompileWasmGCFuzzer::new()).0.base,
        ConstVector::<u8>::with_data(data, size),
        require_valid,
    )
}
