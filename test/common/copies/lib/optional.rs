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
    OptionalMoveBaseExecutionResult, OptionalMoveBaseWasmCompilationResult, OptionalStorageBaseElementOfImplCorpusType,
    OptionalStorageBaseOfstream, OptionalStorageBaseWasmCompilationResult, __optional_destruct_base, optional,
    optional_2,
};
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::test_::common::copies::lib::memory::__construct_at_u32;
use crate::test_::common::wasm::fuzzer_common::ExecutionResult;

impl OptionalStorageBaseOfstream {
    #[inline]
    pub unsafe fn __construct_str(this: *mut Self, __args: *const i8, __args_2: u32) {
        __construct_at_u32(&raw mut (*this).base.__val, __args, __args_2);
        (*this).base.__engaged = true;
    }
}

impl optional_2<WasmCompilationResult, OptionalMoveBaseWasmCompilationResult> {
    #[inline]
    pub unsafe fn emplace_wasm_compilation_result(
        this: *mut Self,
        __args: *mut WasmCompilationResult,
    ) -> *mut WasmCompilationResult {
        __optional_destruct_base::<WasmCompilationResult>::reset(
            this as *mut __optional_destruct_base<WasmCompilationResult>,
        );
        OptionalStorageBaseWasmCompilationResult::__construct_9::<*mut WasmCompilationResult>(
            this as *mut OptionalStorageBaseWasmCompilationResult,
            __args,
        );
        OptionalStorageBaseWasmCompilationResult::__get(this as *mut OptionalStorageBaseWasmCompilationResult)
    }
}

impl optional<usize> {
    #[inline]
    pub unsafe fn value_or_mut_usize(this: *mut Self, __v: *const u32) -> usize {
        if (*this).base.base.base.base.base.has_value() {
            *OptionalStorageBaseElementOfImplCorpusType::__get_2(&raw mut (*this).base.base.base.base.base)
        } else {
            *__v as usize
        }
    }
}

impl rt::Destroy for optional_2<WasmCompilationResult, OptionalMoveBaseWasmCompilationResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<WasmCompilationResult, OptionalMoveBaseWasmCompilationResult>) {
        optional_2::<WasmCompilationResult, OptionalMoveBaseWasmCompilationResult>::destroy(this)
    }
}

impl rt::Destroy for optional_2<ExecutionResult, OptionalMoveBaseExecutionResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<ExecutionResult, OptionalMoveBaseExecutionResult>) {
        optional_2::<ExecutionResult, OptionalMoveBaseExecutionResult>::destroy(this)
    }
}
