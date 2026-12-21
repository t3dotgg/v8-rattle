//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::include::v8_locker::Locker;
use crate::lib::fstream::ofstream;
use crate::lib::optional::{OptionalExecutionResult, OptionalWasmCompilationResult, __optional_destruct_base};
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::test_::common::wasm::fuzzer_common::ExecutionResult;
use rt::{Place as _, Ptr, Text as _};

impl __optional_destruct_base<ofstream> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_ofstream(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<Locker> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_locker(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<WasmCompilationResult> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_wasm_compilation_result(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<ExecutionResult> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }
}

impl rt::Destroy for OptionalWasmCompilationResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalWasmCompilationResult) { OptionalWasmCompilationResult::destroy(&*this) }
}

impl rt::Destroy for OptionalExecutionResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalExecutionResult) { OptionalExecutionResult::destroy(&*this) }
}
