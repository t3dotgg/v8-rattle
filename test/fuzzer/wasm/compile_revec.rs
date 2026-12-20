// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/wasm/compile-revec.cc

use crate::src::base::vector::base_Vector_d161b;
use crate::src::execution::isolate::Isolate;
use crate::src::wasm::fuzzing::random_module_generation::GenerateWasmModuleForRevec;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::src::zone::zone::Zone;
use crate::test_::common::wasm::fuzzer_common::WasmExecutionFuzzer;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;

/// Fuzzer that generates SIMD expressions which may be revectorized.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompileRevecFuzzer {
    pub base: WasmExecutionFuzzer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompileRevecFuzzer_vtable {
    pub destroy: unsafe fn(*mut WasmCompileRevecFuzzer),
    pub delete: unsafe fn(*mut WasmCompileRevecFuzzer),
    pub max_input_size: unsafe fn(*const WasmCompileRevecFuzzer) -> usize,
    pub GenerateModule:
        unsafe fn(*mut WasmCompileRevecFuzzer, *mut Isolate, *mut Zone, base_Vector_d161b<u8>, *mut ZoneBuffer) -> bool,
}

impl rt::Destroy for WasmCompileRevecFuzzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmCompileRevecFuzzer) { WasmCompileRevecFuzzer::dtor(this) }
}

pub static WasmCompileRevecFuzzer_VTABLE: rt::Const<(rt::VTable<WasmCompileRevecFuzzer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCompileRevecFuzzer_vtable {
            destroy: WasmCompileRevecFuzzer::dtor,
            delete: |p0| unsafe {
                WasmCompileRevecFuzzer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            max_input_size: |p0| unsafe { WasmExecutionFuzzer::max_input_size(p0 as *const WasmExecutionFuzzer) },
            GenerateModule: WasmCompileRevecFuzzer::GenerateModule,
        },
    },));

impl WasmCompileRevecFuzzer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: WasmExecutionFuzzer::new() };
        this.base.vptr = &raw const WasmCompileRevecFuzzer_VTABLE.0.0.slots as *const rt::Table;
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
        let wire_bytes = GenerateWasmModuleForRevec(zone, data).to_Vector_const_u8_u8();
        if wire_bytes.empty() {
            return false;
        }
        ZoneBuffer::write(buffer, wire_bytes.data(), wire_bytes.size());
        true
    }
}

#[cfg(feature = "v8_simple_wasm_compile_revec_fuzzer")]
pub unsafe fn LLVMFuzzerInitialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::InitializeFuzzerSupport(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_compile_revec_fuzzer")]
pub unsafe fn LLVMFuzzerTestOneInput(data: *const u8, size: usize) -> i32 {
    let kRequireValid = true;
    WasmExecutionFuzzer::FuzzWasmModule(
        &mut rt::scoped(WasmCompileRevecFuzzer::new()).0.base,
        base_Vector_d161b::<u8>::new_T_usize(data, size),
        kRequireValid,
    )
}
