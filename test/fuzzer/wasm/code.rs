// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/wasm/code.cc

use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::macros::{Use, use_};
use crate::src::base::vector::ConstVector;
use crate::src::execution::isolate::Isolate;
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_opcodes::EXPR_END;
use crate::src::zone::zone::Zone;
use crate::test_::common::wasm::fuzzer_common::WasmExecutionFuzzer;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeFuzzer {
    pub base: WasmExecutionFuzzer,
}

impl WasmCodeFuzzer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: WasmExecutionFuzzer::new() };
        this.base.vptr = &raw const WASM_CODE_FUZZER_VTABLE.0.0.slots as *const rt::Table;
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
        let sigs = rt::room!(TestSignatures);
        rt::object!(builder = WasmModuleBuilder::construct(zone));
        let f = WasmModuleBuilder::add_function(builder, TestSignatures::i_iii());
        WasmFunctionBuilder::emit_code_str(f, data.begin(), data.size() as u32);
        WasmFunctionBuilder::emit(f, EXPR_END);
        WasmModuleBuilder::add_export(
            builder,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"main".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            f,
        );
        WasmModuleBuilder::add_memory_with_max_pages(builder, 0, 32);
        WasmModuleBuilder::write_to(builder, buffer);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodeFuzzerVtable {
    pub destroy: unsafe fn(*mut WasmCodeFuzzer),
    pub delete: unsafe fn(*mut WasmCodeFuzzer),
    pub max_input_size: unsafe fn(*const WasmCodeFuzzer) -> usize,
    pub generate_module:
        unsafe fn(*mut WasmCodeFuzzer, *mut Isolate, *mut Zone, ConstVector<u8>, *mut ZoneBuffer) -> bool,
}

impl rt::Destroy for WasmCodeFuzzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmCodeFuzzer) { WasmCodeFuzzer::destroy(this) }
}

pub static WASM_CODE_FUZZER_VTABLE: rt::Const<(rt::VTable<WasmCodeFuzzerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCodeFuzzerVtable {
        destroy: WasmCodeFuzzer::destroy,
        delete: |p0| unsafe {
            WasmCodeFuzzer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        max_input_size: |p0| unsafe { WasmExecutionFuzzer::max_input_size(p0 as *const WasmExecutionFuzzer) },
        generate_module: WasmCodeFuzzer::generate_module,
    },
},));

#[cfg(feature = "v8_simple_wasm_code_fuzzer")]
pub unsafe fn llvm_fuzzer_initialize(argc: *mut i32, argv: *mut *mut *mut i8) -> i32 {
    FuzzerSupport::initialize_fuzzer_support(argc, argv);
    0
}

#[cfg(feature = "v8_simple_wasm_code_fuzzer")]
pub unsafe fn llvm_fuzzer_test_one_input(data: *const u8, size: usize) -> i32 {
    // Differently to fuzzers generating "always valid" wasm modules, also mark
    // invalid modules as interesting to have coverage-guidance for invalid cases.
    use_!(Use::new::<i32>(&mut WasmExecutionFuzzer::fuzz_wasm_module(
        &mut rt::scoped(WasmCodeFuzzer::new()).0.base,
        ConstVector::<u8>::with_data(data, size),
        false
    )));
    0
}
