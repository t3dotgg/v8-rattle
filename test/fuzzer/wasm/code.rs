// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/wasm/code.cc

use std::ptr;
use crate::lib::string_view::string_view;
use crate::src::base::macros::{Use, use_2};
use crate::src::base::vector::Vector;
use crate::src::execution::isolate::Isolate;
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_opcodes::EXPR_END;
use crate::src::zone::zone::Zone;
use crate::test_::common::wasm::fuzzer_common::WasmExecutionFuzzer;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeFuzzer {
    pub base: WasmExecutionFuzzer,
}

rt::derives!(WasmCodeFuzzer, base: WasmExecutionFuzzer);

impl WasmCodeFuzzer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: WasmExecutionFuzzer::new() };
        this.vptr = Ptr::new(rt::table!(WASM_CODE_FUZZER_VTABLE));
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
        let sigs = rt::room!(TestSignatures);
        rt::object!(builder = WasmModuleBuilder::construct(zone));
        let f = builder.add_function(TestSignatures::i_iii());
        f.emit_code_str(data.begin(), data.size() as u32);
        f.emit(EXPR_END);
        builder.add_export(string_view::of(c"main"), f);
        builder.add_memory_with_max_pages(0, 32);
        builder.write_to(buffer);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeFuzzerVtable {
    pub destroy: unsafe fn(*mut WasmCodeFuzzer),
    pub delete: unsafe fn(*mut WasmCodeFuzzer),
    pub max_input_size: unsafe fn(*const WasmCodeFuzzer) -> usize,
    pub generate_module: unsafe fn(*mut WasmCodeFuzzer, *mut Isolate, *mut Zone, Vector<u8>, *mut ZoneBuffer) -> bool,
}

impl rt::Destroy for WasmCodeFuzzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmCodeFuzzer) { WasmCodeFuzzer::destroy(&*this) }
}

pub static WASM_CODE_FUZZER_VTABLE: rt::Const<(rt::VTable<WasmCodeFuzzerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmCodeFuzzerVtable {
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

#[cfg(feature = "v8_simple_wasm_code_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: Ptr<i32>, argv: Ptr<Ptr<Ptr<i8>>>) -> i32 {
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_code_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: Ptr<u8>, size: usize) -> i32 {
    // Differently to fuzzers generating "always valid" wasm modules, also mark
    // invalid modules as interesting to have coverage-guidance for invalid cases.
    use_2!(Use::new(Ptr::to(
        &mut Ptr::to(&mut rt::scoped(WasmCodeFuzzer::new()).0.base)
            .fuzz_wasm_module(Vector::with_data(data, size), false)
    )));
    0
}
