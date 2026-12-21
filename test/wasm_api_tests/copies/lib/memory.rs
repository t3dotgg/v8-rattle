// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/unique_ptr.h

use crate::lib::memory::{
    UniquePtrWasmCapiCallbacksTestGCTest, UniquePtrWasmCapiCallbacksTestTrapTest,
    UniquePtrWasmCapiTestCapiFunctionLifetimesTest, UniquePtrWasmCapiTestDirectCallCapiFunctionTest,
    UniquePtrWasmCapiTestDirectCallCapiFunctionWithManyArgsTest, UniquePtrWasmCapiTestFuncRefCallbackAndReturnTest,
    UniquePtrWasmCapiTestGlobalsTest, UniquePtrWasmCapiTestHostRefTest, UniquePtrWasmCapiTestInstanceFinalizationTest,
    UniquePtrWasmCapiTestMemoryTest, UniquePtrWasmCapiTestMultiReturnTest,
    UniquePtrWasmCapiTestMultiStoresOneThreadTest, UniquePtrWasmCapiTestRecursionTest,
    UniquePtrWasmCapiTestReflectTest, UniquePtrWasmCapiTestRegressionsTest, UniquePtrWasmCapiTestSerializeTest,
    UniquePtrWasmCapiTestStartupErrorsTest, UniquePtrWasmCapiTestTableTest, UniquePtrWasmCapiTestThreadsTest,
    UniquePtrWasmCapiTestTrapsTest, default_delete, unique_ptr,
};
use crate::lib::tuple::TupleThreadStructFn;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use rt::{Place as _, Ptr, Text as _};

impl default_delete<TupleThreadStructFn> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TupleThreadStructFn>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<AccountingAllocator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<AccountingAllocator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl rt::Destroy for unique_ptr<TupleThreadStructFn, default_delete<TupleThreadStructFn>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TupleThreadStructFn, default_delete<TupleThreadStructFn>>) {
        unique_ptr::<TupleThreadStructFn, default_delete<TupleThreadStructFn>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiCallbacksTestGCTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiCallbacksTestGCTest) {
        UniquePtrWasmCapiCallbacksTestGCTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiCallbacksTestTrapTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiCallbacksTestTrapTest) {
        UniquePtrWasmCapiCallbacksTestTrapTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestCapiFunctionLifetimesTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestCapiFunctionLifetimesTest) {
        UniquePtrWasmCapiTestCapiFunctionLifetimesTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestDirectCallCapiFunctionWithManyArgsTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestDirectCallCapiFunctionWithManyArgsTest) {
        UniquePtrWasmCapiTestDirectCallCapiFunctionWithManyArgsTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestDirectCallCapiFunctionTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestDirectCallCapiFunctionTest) {
        UniquePtrWasmCapiTestDirectCallCapiFunctionTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestFuncRefCallbackAndReturnTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestFuncRefCallbackAndReturnTest) {
        UniquePtrWasmCapiTestFuncRefCallbackAndReturnTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestGlobalsTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestGlobalsTest) {
        UniquePtrWasmCapiTestGlobalsTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestHostRefTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestHostRefTest) {
        UniquePtrWasmCapiTestHostRefTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestInstanceFinalizationTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestInstanceFinalizationTest) {
        UniquePtrWasmCapiTestInstanceFinalizationTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestMemoryTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestMemoryTest) {
        UniquePtrWasmCapiTestMemoryTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestMultiReturnTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestMultiReturnTest) {
        UniquePtrWasmCapiTestMultiReturnTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestMultiStoresOneThreadTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestMultiStoresOneThreadTest) {
        UniquePtrWasmCapiTestMultiStoresOneThreadTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestRecursionTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestRecursionTest) {
        UniquePtrWasmCapiTestRecursionTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestReflectTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestReflectTest) {
        UniquePtrWasmCapiTestReflectTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestRegressionsTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestRegressionsTest) {
        UniquePtrWasmCapiTestRegressionsTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestSerializeTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestSerializeTest) {
        UniquePtrWasmCapiTestSerializeTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestStartupErrorsTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestStartupErrorsTest) {
        UniquePtrWasmCapiTestStartupErrorsTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestTableTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestTableTest) {
        UniquePtrWasmCapiTestTableTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestThreadsTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestThreadsTest) {
        UniquePtrWasmCapiTestThreadsTest::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWasmCapiTestTrapsTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmCapiTestTrapsTest) {
        UniquePtrWasmCapiTestTrapsTest::destroy::<(), (), (), ()>(&*this)
    }
}

#[inline]
pub unsafe fn make_unique() -> unique_ptr<AccountingAllocator, default_delete<AccountingAllocator>> {
    let p = rt::operator_new(size_of::<AccountingAllocator>()).cast::<AccountingAllocator>();
    p.construct();
    unique_ptr::with_ptr(p)
}
