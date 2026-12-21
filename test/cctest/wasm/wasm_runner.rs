// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/wasm/wasm-runner.h

use crate::test_::cctest::cctest::CcTest;
use crate::test_::common::wasm::wasm_run_utils::{CommonWasmRunner0, CommonWasmRunner2, TestExecutionTier};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunnerI32 {
    pub base: CommonWasmRunner2<i32, i32, i32>,
}

rt::derives!(WasmRunnerI32, base: CommonWasmRunner2<i32, i32, i32>);

impl WasmRunnerI32 {
    #[inline]
    pub unsafe fn destroy(&self) { CommonWasmRunner2::<i32, i32, i32>::destroy(self); }

    /// If the caller does not provide an isolate, use CcTest's main isolate.
    #[inline]
    pub unsafe fn construct(&self, execution_tier: TestExecutionTier) {
        CommonWasmRunner2::<i32, i32, i32>::construct(
            self,
            CcTest::init_isolate_once(),
            execution_tier,
            Ptr::null(),
            c"main".p(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRunner {
    pub base: CommonWasmRunner0<i32>,
}

rt::derives!(WasmRunner, base: CommonWasmRunner0<i32>);

impl WasmRunner {
    #[inline]
    pub unsafe fn destroy(&self) { CommonWasmRunner0::<i32>::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, execution_tier: TestExecutionTier) {
        CommonWasmRunner0::<i32>::construct(
            self,
            CcTest::init_isolate_once(),
            execution_tier,
            Ptr::null(),
            c"main".p(),
        );
    }
}

impl rt::Destroy for WasmRunnerI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunnerI32) { WasmRunnerI32::destroy(&*this) }
}

impl rt::Destroy for WasmRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmRunner) { WasmRunner::destroy(&*this) }
}
