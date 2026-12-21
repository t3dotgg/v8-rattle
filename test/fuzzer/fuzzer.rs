// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/fuzzer.cc

#[cfg(feature = "v8_simple_inspector_fuzzer")]
use crate::test_::fuzzer::inspector_fuzzer::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_json_fuzzer")]
use crate::test_::fuzzer::json::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_multi_return_fuzzer")]
use crate::test_::fuzzer::multi_return::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_parser_fuzzer")]
use crate::test_::fuzzer::parser::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_regexp_fuzzer")]
use crate::test_::fuzzer::regexp::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_wasm_async_fuzzer")]
use crate::test_::fuzzer::wasm::async_::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_wasm_code_fuzzer")]
use crate::test_::fuzzer::wasm::code::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_wasm_compile_fuzzer")]
use crate::test_::fuzzer::wasm::compile::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_wasm_compile_all_fuzzer")]
use crate::test_::fuzzer::wasm::compile_all::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_wasm_compile_revec_fuzzer")]
use crate::test_::fuzzer::wasm::compile_revec::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_wasm_compile_simd_fuzzer")]
use crate::test_::fuzzer::wasm::compile_simd::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_wasm_compile_wasmgc_fuzzer")]
use crate::test_::fuzzer::wasm::compile_wasmgc::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_wasm_deopt_fuzzer")]
use crate::test_::fuzzer::wasm::deopt::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_wasm_init_expr_fuzzer")]
use crate::test_::fuzzer::wasm::init_expr::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_wasm_module_fuzzer")]
use crate::test_::fuzzer::wasm::module::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_wasm_streaming_fuzzer")]
use crate::test_::fuzzer::wasm::streaming::llvm_fuzzer_initialize as llvm_fuzzer_initialize_;
#[cfg(feature = "v8_simple_inspector_fuzzer")]
use crate::test_::fuzzer::inspector_fuzzer::llvm_fuzzer_test_one_input as llvm_fuzzer_test_one_input_;
#[cfg(feature = "v8_simple_json_fuzzer")]
use crate::test_::fuzzer::json::llvm_fuzzer_test_one_input as llvm_fuzzer_test_one_input_;
#[cfg(feature = "v8_simple_multi_return_fuzzer")]
use crate::test_::fuzzer::multi_return::llvm_fuzzer_test_one_input as llvm_fuzzer_test_one_input_;
#[cfg(feature = "v8_simple_parser_fuzzer")]
use crate::test_::fuzzer::parser::llvm_fuzzer_test_one_input as llvm_fuzzer_test_one_input_;
#[cfg(feature = "v8_simple_regexp_fuzzer")]
use crate::test_::fuzzer::regexp::llvm_fuzzer_test_one_input as llvm_fuzzer_test_one_input_;
#[cfg(feature = "v8_simple_wasm_async_fuzzer")]
use crate::test_::fuzzer::wasm::async_::llvm_fuzzer_test_one_input as llvm_fuzzer_test_one_input_;
#[cfg(feature = "v8_simple_wasm_code_fuzzer")]
use crate::test_::fuzzer::wasm::code::llvm_fuzzer_test_one_input as llvm_fuzzer_test_one_input_;
#[cfg(feature = "v8_simple_wasm_compile_fuzzer")]
use crate::test_::fuzzer::wasm::compile::llvm_fuzzer_test_one_input as llvm_fuzzer_test_one_input_;
#[cfg(feature = "v8_simple_wasm_compile_all_fuzzer")]
use crate::test_::fuzzer::wasm::compile_all::llvm_fuzzer_test_one_input as llvm_fuzzer_test_one_input_;
#[cfg(feature = "v8_simple_wasm_compile_revec_fuzzer")]
use crate::test_::fuzzer::wasm::compile_revec::llvm_fuzzer_test_one_input as llvm_fuzzer_test_one_input_;
#[cfg(feature = "v8_simple_wasm_compile_simd_fuzzer")]
use crate::test_::fuzzer::wasm::compile_simd::llvm_fuzzer_test_one_input as llvm_fuzzer_test_one_input_;
#[cfg(feature = "v8_simple_wasm_compile_wasmgc_fuzzer")]
use crate::test_::fuzzer::wasm::compile_wasmgc::llvm_fuzzer_test_one_input as llvm_fuzzer_test_one_input_;
#[cfg(feature = "v8_simple_wasm_deopt_fuzzer")]
use crate::test_::fuzzer::wasm::deopt::llvm_fuzzer_test_one_input as llvm_fuzzer_test_one_input_;
#[cfg(feature = "v8_simple_wasm_init_expr_fuzzer")]
use crate::test_::fuzzer::wasm::init_expr::llvm_fuzzer_test_one_input as llvm_fuzzer_test_one_input_;
#[cfg(feature = "v8_simple_wasm_module_fuzzer")]
use crate::test_::fuzzer::wasm::module::llvm_fuzzer_test_one_input as llvm_fuzzer_test_one_input_;
#[cfg(feature = "v8_simple_wasm_streaming_fuzzer")]
use crate::test_::fuzzer::wasm::streaming::llvm_fuzzer_test_one_input as llvm_fuzzer_test_one_input_;
use crate::imports::{fclose, fopen, fseek, ftell, stderr};
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn main_(mut argc: i32, mut argv: Ptr<Ptr<i8>>) -> i32 {
    if llvm_fuzzer_initialize_(argc.p(), argv.p()) != 0 {
        rt::fprintf(*stderr.p(), c"Failed to initialize fuzzer target\n".p(), rt::va!());
        return 1;
    }
    rt::scoped!(vector<u8, allocator<u8>>, input_data = vector::<u8, allocator<u8>>::new());
    let mut after_dash_dash = false;
    let mut arg_idx: i32 = 1;
    while arg_idx < argc {
        'next: {
            let arg = *argv.offset(arg_idx as isize);
            // Ignore first '--' argument.
            if !after_dash_dash && *arg.add(0) as u8 == b'-' && *arg.add(1) as u8 == b'-' && *arg.add(2) == 0 {
                after_dash_dash = true;
                break 'next;
            }
            let input = Ptr::new(fopen(arg.raw(), c"rb".as_ptr()));
            if input.is_null() {
                rt::fprintf(*stderr.p(), c"Failed to open '%s'\n".p(), rt::va!(arg));
                return 1;
            }
            fseek(input.raw(), 0, 2);
            let size = ftell(input.raw()) as usize;
            fseek(input.raw(), 0, 0);
            let old_size = input_data.size();
            input_data.resize(old_size.wrapping_add(size));
            let bytes_read = fread(input_data.data_mut().add(old_size).raw() as *mut rt::c_void, 1, size, input.raw());
            fclose(input.raw());
            if bytes_read != size {
                rt::fprintf(*stderr.p(), c"Failed to read %zu bytes from %s\n".p(), rt::va!(size, arg));
                return 1;
            }
        }
        arg_idx += 1;
    }
    // Ensure that {input_data.data()} is not {nullptr} to avoid having to handle
    // this in specific fuzzers.
    if input_data.empty() {
        input_data.reserve(1);
    }
    llvm_fuzzer_test_one_input_(input_data.data_mut(), input_data.size())
}
