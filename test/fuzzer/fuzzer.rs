// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/fuzzer/fuzzer.cc

#[cfg(any(
    feature = "cctest",
    feature = "v8_unittests",
    feature = "cppgc_basic_benchmarks",
    feature = "cppgc_binary_trees_perf",
    feature = "v8_heap_base_unittests",
    feature = "inspector-test",
    feature = "wasm_api_tests",
    feature = "bigint_shell",
    feature = "mkgrokdump",
    feature = "generate-bytecode-expectations",
    feature = "wami",
    feature = "corruption_harness",
    feature = "bindings_benchmark",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "fast_api_benchmark"
))]
use crate::imports::LLVMFuzzerInitialize;
#[cfg(feature = "v8_simple_inspector_fuzzer")]
use crate::test_::fuzzer::inspector_fuzzer::LLVMFuzzerInitialize;
#[cfg(feature = "v8_simple_json_fuzzer")]
use crate::test_::fuzzer::json::LLVMFuzzerInitialize;
#[cfg(feature = "v8_simple_multi_return_fuzzer")]
use crate::test_::fuzzer::multi_return::LLVMFuzzerInitialize;
#[cfg(feature = "v8_simple_parser_fuzzer")]
use crate::test_::fuzzer::parser::LLVMFuzzerInitialize;
#[cfg(feature = "v8_simple_regexp_fuzzer")]
use crate::test_::fuzzer::regexp::LLVMFuzzerInitialize;
#[cfg(feature = "v8_simple_wasm_async_fuzzer")]
use crate::test_::fuzzer::wasm::async_::LLVMFuzzerInitialize;
#[cfg(feature = "v8_simple_wasm_code_fuzzer")]
use crate::test_::fuzzer::wasm::code::LLVMFuzzerInitialize;
#[cfg(feature = "v8_simple_wasm_compile_fuzzer")]
use crate::test_::fuzzer::wasm::compile::LLVMFuzzerInitialize;
#[cfg(feature = "v8_simple_wasm_compile_all_fuzzer")]
use crate::test_::fuzzer::wasm::compile_all::LLVMFuzzerInitialize;
#[cfg(feature = "v8_simple_wasm_compile_revec_fuzzer")]
use crate::test_::fuzzer::wasm::compile_revec::LLVMFuzzerInitialize;
#[cfg(feature = "v8_simple_wasm_compile_simd_fuzzer")]
use crate::test_::fuzzer::wasm::compile_simd::LLVMFuzzerInitialize;
#[cfg(feature = "v8_simple_wasm_compile_wasmgc_fuzzer")]
use crate::test_::fuzzer::wasm::compile_wasmgc::LLVMFuzzerInitialize;
#[cfg(feature = "v8_simple_wasm_deopt_fuzzer")]
use crate::test_::fuzzer::wasm::deopt::LLVMFuzzerInitialize;
#[cfg(feature = "v8_simple_wasm_init_expr_fuzzer")]
use crate::test_::fuzzer::wasm::init_expr::LLVMFuzzerInitialize;
#[cfg(feature = "v8_simple_wasm_module_fuzzer")]
use crate::test_::fuzzer::wasm::module::LLVMFuzzerInitialize;
#[cfg(feature = "v8_simple_wasm_streaming_fuzzer")]
use crate::test_::fuzzer::wasm::streaming::LLVMFuzzerInitialize;
#[cfg(any(
    feature = "cctest",
    feature = "v8_unittests",
    feature = "cppgc_basic_benchmarks",
    feature = "cppgc_binary_trees_perf",
    feature = "v8_heap_base_unittests",
    feature = "inspector-test",
    feature = "wasm_api_tests",
    feature = "bigint_shell",
    feature = "mkgrokdump",
    feature = "generate-bytecode-expectations",
    feature = "wami",
    feature = "corruption_harness",
    feature = "bindings_benchmark",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "fast_api_benchmark"
))]
use crate::imports::LLVMFuzzerTestOneInput;
#[cfg(feature = "v8_simple_inspector_fuzzer")]
use crate::test_::fuzzer::inspector_fuzzer::LLVMFuzzerTestOneInput;
#[cfg(feature = "v8_simple_json_fuzzer")]
use crate::test_::fuzzer::json::LLVMFuzzerTestOneInput;
#[cfg(feature = "v8_simple_multi_return_fuzzer")]
use crate::test_::fuzzer::multi_return::LLVMFuzzerTestOneInput;
#[cfg(feature = "v8_simple_parser_fuzzer")]
use crate::test_::fuzzer::parser::LLVMFuzzerTestOneInput;
#[cfg(feature = "v8_simple_regexp_fuzzer")]
use crate::test_::fuzzer::regexp::LLVMFuzzerTestOneInput;
#[cfg(feature = "v8_simple_wasm_async_fuzzer")]
use crate::test_::fuzzer::wasm::async_::LLVMFuzzerTestOneInput;
#[cfg(feature = "v8_simple_wasm_code_fuzzer")]
use crate::test_::fuzzer::wasm::code::LLVMFuzzerTestOneInput;
#[cfg(feature = "v8_simple_wasm_compile_fuzzer")]
use crate::test_::fuzzer::wasm::compile::LLVMFuzzerTestOneInput;
#[cfg(feature = "v8_simple_wasm_compile_all_fuzzer")]
use crate::test_::fuzzer::wasm::compile_all::LLVMFuzzerTestOneInput;
#[cfg(feature = "v8_simple_wasm_compile_revec_fuzzer")]
use crate::test_::fuzzer::wasm::compile_revec::LLVMFuzzerTestOneInput;
#[cfg(feature = "v8_simple_wasm_compile_simd_fuzzer")]
use crate::test_::fuzzer::wasm::compile_simd::LLVMFuzzerTestOneInput;
#[cfg(feature = "v8_simple_wasm_compile_wasmgc_fuzzer")]
use crate::test_::fuzzer::wasm::compile_wasmgc::LLVMFuzzerTestOneInput;
#[cfg(feature = "v8_simple_wasm_deopt_fuzzer")]
use crate::test_::fuzzer::wasm::deopt::LLVMFuzzerTestOneInput;
#[cfg(feature = "v8_simple_wasm_init_expr_fuzzer")]
use crate::test_::fuzzer::wasm::init_expr::LLVMFuzzerTestOneInput;
#[cfg(feature = "v8_simple_wasm_module_fuzzer")]
use crate::test_::fuzzer::wasm::module::LLVMFuzzerTestOneInput;
#[cfg(feature = "v8_simple_wasm_streaming_fuzzer")]
use crate::test_::fuzzer::wasm::streaming::LLVMFuzzerTestOneInput;
use crate::imports::{fclose, fopen, fseek, ftell, stderr};
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::src::copies::lib::__vector::vector::vector_u8;

pub unsafe fn main_(mut argc: i32, mut argv: *mut *mut i8) -> i32 {
    if LLVMFuzzerInitialize(&raw mut argc, &raw mut argv) != 0 {
        rt::fprintf(*stderr.p(), c"Failed to initialize fuzzer target\n".as_ptr(), rt::va!());
        return 1;
    }
    let mut input_data = vector_u8::new();
    let _input_data = rt::guard(&raw mut input_data);
    let mut after_dash_dash: bool = false;
    let mut arg_idx: i32 = 1;
    while arg_idx < argc {
        'next: {
            let arg = *argv.offset(arg_idx as isize) as *const i8;
            // Ignore first '--' argument.
            if !after_dash_dash && *arg.add(0) as u8 == b'-' && *arg.add(1) as u8 == b'-' && *arg.add(2) == 0 {
                after_dash_dash = true;
                break 'next;
            }
            let input = fopen(arg, c"rb".as_ptr());
            if input.is_null() {
                rt::fprintf(*stderr.p(), c"Failed to open '%s'\n".as_ptr(), rt::va!(arg));
                return 1;
            }
            fseek(input, 0, 2);
            let size = ftell(input) as usize;
            fseek(input, 0, 0);
            let old_size = vector_u8::size(&raw const input_data);
            vector_u8::resize(&raw mut input_data, old_size.wrapping_add(size));
            let bytes_read =
                fread(vector_u8::data(&raw mut input_data).add(old_size) as *mut rt::c_void, 1, size, input);
            fclose(input);
            if bytes_read != size {
                rt::fprintf(*stderr.p(), c"Failed to read %zu bytes from %s\n".as_ptr(), rt::va!(size, arg));
                return 1;
            }
        }
        arg_idx = arg_idx.wrapping_add(1);
    }
    // Ensure that {input_data.data()} is not {nullptr} to avoid having to handle
    // this in specific fuzzers.
    if vector_u8::empty(&raw const input_data) {
        vector_u8::reserve(&raw mut input_data, 1);
    }
    LLVMFuzzerTestOneInput(vector_u8::data(&raw mut input_data), vector_u8::size(&raw const input_data))
}
