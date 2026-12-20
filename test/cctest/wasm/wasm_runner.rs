// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/wasm/wasm-runner.h

use crate::test_::cctest::cctest::CcTest;
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner_i32_i32_i32, ManuallyImportedJSFunction, TestExecutionTier, wasm_CommonWasmRunner_43501,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32_i32_i32 {
    pub base: CommonWasmRunner_i32_i32_i32,
}

impl rt::Destroy for WasmRunner_i32_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32_i32_i32) { WasmRunner_i32_i32_i32::dtor(this) }
}

impl WasmRunner_i32_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CommonWasmRunner_i32_i32_i32::dtor(this as *mut CommonWasmRunner_i32_i32_i32);
    }

    /// If the caller does not provide an isolate, use CcTest's main isolate.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        CommonWasmRunner_i32_i32_i32::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_85029(
            this as *mut CommonWasmRunner_i32_i32_i32,
            CcTest::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner_i32 {
    pub base: wasm_CommonWasmRunner_43501<i32>,
}

impl rt::Destroy for WasmRunner_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner_i32) { WasmRunner_i32::dtor(this) }
}

impl WasmRunner_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        wasm_CommonWasmRunner_43501::<i32>::dtor(this as *mut wasm_CommonWasmRunner_43501<i32>);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_CommonWasmRunner_43501::<i32>::wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_d8f09(
            this as *mut wasm_CommonWasmRunner_43501<i32>,
            CcTest::InitIsolateOnce(),
            execution_tier,
            std::ptr::null_mut::<ManuallyImportedJSFunction>(),
            c"main".as_ptr(),
        );
    }
}
