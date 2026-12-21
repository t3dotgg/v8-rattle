// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/wasm/compile-simd.cc

use std::ptr;
use crate::src::base::vector::Vector;
use crate::src::execution::isolate::Isolate;
use crate::src::wasm::fuzzing::random_module_generation::{WasmModuleGenerationOptions, generate_random_wasm_module};
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::src::zone::zone::Zone;
use crate::test_::common::wasm::fuzzer_common::WasmExecutionFuzzer;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use rt::{Place as _, Ptr, Text as _};

/// Fuzzer that may generate SIMD expressions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompileSIMDFuzzer {
    pub base: WasmExecutionFuzzer,
}

rt::derives!(WasmCompileSIMDFuzzer, base: WasmExecutionFuzzer);

impl WasmCompileSIMDFuzzer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: WasmExecutionFuzzer::new() };
        this.vptr = Ptr::new(rt::table!(WASM_COMPILE_SIMD_FUZZER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionFuzzer::destroy(self); }

    #[inline]
    pub unsafe fn generate_module(
        &self,
        isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        data: Vector<u8>,
        buffer: Ptr<ZoneBuffer>,
    ) -> bool {
        let wire_bytes =
            generate_random_wasm_module(zone, WasmModuleGenerationOptions::simd(), data, Ptr::null(), Ptr::null())
                .to_vector();
        if wire_bytes.empty() {
            return false;
        }
        buffer.write(wire_bytes.data(), wire_bytes.size());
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
        unsafe fn(*mut WasmCompileSIMDFuzzer, *mut Isolate, *mut Zone, Vector<u8>, *mut ZoneBuffer) -> bool,
}

impl rt::Destroy for WasmCompileSIMDFuzzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmCompileSIMDFuzzer) { WasmCompileSIMDFuzzer::destroy(&*this) }
}

pub static WASM_COMPILE_SIMD_FUZZER_VTABLE: rt::Const<(rt::VTable<WasmCompileSIMDFuzzerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmCompileSIMDFuzzerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            max_input_size: |p0| unsafe { Ptr::new(p0 as *mut WasmExecutionFuzzer).max_input_size() },
            generate_module: |p0, p1, p2, p3, p4| unsafe {
                (*p0).generate_module(Ptr::new(p1), Ptr::new(p2), p3, Ptr::new(p4))
            },
        },
    },));

#[cfg(feature = "v8_simple_wasm_compile_simd_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: Ptr<i32>, argv: Ptr<Ptr<Ptr<i8>>>) -> i32 {
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_compile_simd_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: Ptr<u8>, size: usize) -> i32 {
    let require_valid = true;
    Ptr::to(&mut rt::scoped(WasmCompileSIMDFuzzer::new()).0.base)
        .fuzz_wasm_module(Vector::with_data(data, size), require_valid)
}
