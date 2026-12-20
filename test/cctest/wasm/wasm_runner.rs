// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/wasm/wasm-runner.h

use crate::test_::cctest::cctest::CcTest;
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunnerI32I32, CommonWasmRunner_3, ManuallyImportedJSFunction, TestExecutionTier,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunnerI32 {
    pub base: CommonWasmRunnerI32I32,
}

impl WasmRunnerI32 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CommonWasmRunnerI32I32::destroy(this as *mut CommonWasmRunnerI32I32); }

    /// If the caller does not provide an isolate, use CcTest's main isolate.
    #[inline]
    pub unsafe fn construct(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunnerI32I32::construct(
            this as *mut CommonWasmRunnerI32I32,
            CcTest::init_isolate_once(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner {
    pub base: CommonWasmRunner_3<i32>,
}

impl WasmRunner {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CommonWasmRunner_3::<i32>::destroy(this as *mut CommonWasmRunner_3<i32>); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_3::<i32>::construct(
            this as *mut CommonWasmRunner_3<i32>,
            CcTest::init_isolate_once(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

impl rt::Destroy for WasmRunnerI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunnerI32) { WasmRunnerI32::destroy(this) }
}

impl rt::Destroy for WasmRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner) { WasmRunner::destroy(this) }
}
