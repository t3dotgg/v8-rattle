// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/wasm/compile-simd.cc

use crate::src::base::vector::Vector_const_u8;
use crate::src::copies::lib::__vector::vector::vector_ExportData;
use crate::src::execution::isolate::Isolate;
use crate::src::wasm::fuzzing::random_module_generation::{GenerateRandomWasmModule, WasmModuleGenerationOptions};
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::src::zone::zone::Zone;
use crate::test_::common::wasm::fuzzer_common::WasmExecutionFuzzer;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;

// Fuzzer that may generate SIMD expressions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompileSIMDFuzzer {
    pub base: WasmExecutionFuzzer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompileSIMDFuzzer_vtable {
    pub destroy: unsafe fn(*mut WasmCompileSIMDFuzzer),
    pub delete: unsafe fn(*mut WasmCompileSIMDFuzzer),
    pub max_input_size: unsafe fn(*const WasmCompileSIMDFuzzer) -> usize,
    pub GenerateModule:
        unsafe fn(*mut WasmCompileSIMDFuzzer, *mut Isolate, *mut Zone, Vector_const_u8, *mut ZoneBuffer) -> bool,
}

impl rt::Destroy for WasmCompileSIMDFuzzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmCompileSIMDFuzzer) { WasmCompileSIMDFuzzer::dtor(this) }
}

pub static WasmCompileSIMDFuzzer_VTABLE: rt::Const<(rt::VTable<WasmCompileSIMDFuzzer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCompileSIMDFuzzer_vtable {
            destroy: WasmCompileSIMDFuzzer::dtor,
            delete: |p0| unsafe {
                WasmCompileSIMDFuzzer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            max_input_size: |p0| unsafe { WasmExecutionFuzzer::max_input_size(p0 as *const WasmExecutionFuzzer) },
            GenerateModule: WasmCompileSIMDFuzzer::GenerateModule,
        },
    },));

impl WasmCompileSIMDFuzzer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: WasmExecutionFuzzer::new() };
        this.base.vptr = &raw const WasmCompileSIMDFuzzer_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionFuzzer::dtor(this as *mut WasmExecutionFuzzer); }

    #[inline]
    pub unsafe fn GenerateModule(
        this: *mut Self,
        isolate: *mut Isolate,
        zone: *mut Zone,
        data: Vector_const_u8,
        buffer: *mut ZoneBuffer,
    ) -> bool {
        let wire_bytes: Vector_const_u8 = GenerateRandomWasmModule(
            zone,
            WasmModuleGenerationOptions::Simd(),
            data,
            std::ptr::null_mut::<vector_ExportData>(),
            std::ptr::null_mut::<vector_ExportData>(),
        )
        .to_Vector_const_u8_u8();
        if wire_bytes.empty() {
            return false;
        }
        ZoneBuffer::write(buffer, wire_bytes.data(), wire_bytes.size());
        true
    }
}

#[cfg(feature = "v8_simple_wasm_compile_simd_fuzzer")]
pub unsafe fn LLVMFuzzerInitialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::InitializeFuzzerSupport(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_compile_simd_fuzzer")]
pub unsafe fn LLVMFuzzerTestOneInput(data: *const u8, size: usize) -> i32 {
    let kRequireValid: bool = true;
    WasmExecutionFuzzer::FuzzWasmModule(
        &mut rt::scoped(WasmCompileSIMDFuzzer::new()).0.base,
        Vector_const_u8::new_u8_ptr(data, size),
        kRequireValid,
    )
}
