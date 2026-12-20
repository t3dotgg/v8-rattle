// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/wasm/compile-revec.cc

use crate::src::base::vector::ConstVector;
use crate::src::execution::isolate::Isolate;
use crate::src::wasm::fuzzing::random_module_generation::generate_wasm_module_for_revec;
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

impl WasmCompileRevecFuzzer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: WasmExecutionFuzzer::new() };
        this.base.vptr = &raw const WASM_COMPILE_REVEC_FUZZER_VTABLE.0.0.slots as *const rt::Table;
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
        let wire_bytes = generate_wasm_module_for_revec(zone, data).to_u8_vector();
        if wire_bytes.empty() {
            return false;
        }
        ZoneBuffer::write(buffer, wire_bytes.data(), wire_bytes.size());
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCompileRevecFuzzerVtable {
    pub destroy: unsafe fn(*mut WasmCompileRevecFuzzer),
    pub delete: unsafe fn(*mut WasmCompileRevecFuzzer),
    pub max_input_size: unsafe fn(*const WasmCompileRevecFuzzer) -> usize,
    pub generate_module:
        unsafe fn(*mut WasmCompileRevecFuzzer, *mut Isolate, *mut Zone, ConstVector<u8>, *mut ZoneBuffer) -> bool,
}

impl rt::Destroy for WasmCompileRevecFuzzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmCompileRevecFuzzer) { WasmCompileRevecFuzzer::destroy(this) }
}

pub static WASM_COMPILE_REVEC_FUZZER_VTABLE: rt::Const<(rt::VTable<WasmCompileRevecFuzzerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCompileRevecFuzzerVtable {
            destroy: WasmCompileRevecFuzzer::destroy,
            delete: |p0| unsafe {
                WasmCompileRevecFuzzer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            max_input_size: |p0| unsafe { WasmExecutionFuzzer::max_input_size(p0 as *const WasmExecutionFuzzer) },
            generate_module: WasmCompileRevecFuzzer::generate_module,
        },
    },));

#[cfg(feature = "v8_simple_wasm_compile_revec_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_compile_revec_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: *const u8, size: usize) -> i32 {
    let require_valid = true;
    WasmExecutionFuzzer::fuzz_wasm_module(
        &mut rt::scoped(WasmCompileRevecFuzzer::new()).0.base,
        ConstVector::<u8>::with_data(data, size),
        require_valid,
    )
}
