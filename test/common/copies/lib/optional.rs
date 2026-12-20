//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::lib::optional::{
    OptionalExecutionResult, OptionalWasmCompilationResult, __optional_destruct_base, __optional_storage_base,
};
use crate::src::wasm::function_compiler::WasmCompilationResult;

impl OptionalWasmCompilationResult {
    #[inline]
    pub unsafe fn emplace_wasm_compilation_result(
        this: *mut Self,
        __args: *mut WasmCompilationResult,
    ) -> *mut WasmCompilationResult {
        __optional_destruct_base::reset(this as *mut __optional_destruct_base<WasmCompilationResult>);
        __optional_storage_base::<WasmCompilationResult, __optional_destruct_base<WasmCompilationResult>>::__construct(
            this as *mut __optional_storage_base<
                WasmCompilationResult,
                __optional_destruct_base<WasmCompilationResult>,
            >,
            __args,
        );
        __optional_storage_base::<WasmCompilationResult, __optional_destruct_base<WasmCompilationResult>>::__get_mut(
            this as *mut __optional_storage_base<
                WasmCompilationResult,
                __optional_destruct_base<WasmCompilationResult>,
            >,
        )
    }
}

impl rt::Destroy for OptionalWasmCompilationResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalWasmCompilationResult) { OptionalWasmCompilationResult::destroy(this) }
}

impl rt::Destroy for OptionalExecutionResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalExecutionResult) { OptionalExecutionResult::destroy(this) }
}
