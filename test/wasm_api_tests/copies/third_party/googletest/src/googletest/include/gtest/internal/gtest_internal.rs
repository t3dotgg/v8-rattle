// Copyright 2005, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googletest/include/gtest/internal/gtest-internal.h

use crate::test_::wasm_api_tests::callbacks::{
    WasmCapiCallbacksTestGCTest, WasmCapiCallbacksTestTrapTest, WasmCapiTestDirectCallCapiFunctionTest,
    WasmCapiTestDirectCallCapiFunctionWithManyArgsTest, WasmCapiTestFuncRefCallbackAndReturnTest,
    WasmCapiTestRecursionTest,
};
use crate::test_::wasm_api_tests::finalize::{WasmCapiTestCapiFunctionLifetimesTest, WasmCapiTestInstanceFinalizationTest};
use crate::test_::wasm_api_tests::globals::WasmCapiTestGlobalsTest;
use crate::test_::wasm_api_tests::hostref::WasmCapiTestHostRefTest;
use crate::test_::wasm_api_tests::memory::WasmCapiTestMemoryTest;
use crate::test_::wasm_api_tests::multi_return::WasmCapiTestMultiReturnTest;
use crate::test_::wasm_api_tests::reflect::WasmCapiTestReflectTest;
use crate::test_::wasm_api_tests::regressions::WasmCapiTestRegressionsTest;
use crate::test_::wasm_api_tests::serialize::WasmCapiTestSerializeTest;
use crate::test_::wasm_api_tests::startup_errors::WasmCapiTestStartupErrorsTest;
use crate::test_::wasm_api_tests::table::WasmCapiTestTableTest;
use crate::test_::wasm_api_tests::threads::{WasmCapiTestMultiStoresOneThreadTest, WasmCapiTestThreadsTest};
use crate::test_::wasm_api_tests::traps::WasmCapiTestTrapsTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::Test;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    TestFactoryBase, TestFactoryImpl, TestFactoryImplVtable,
};

pub static TYPE_ID_HELPER_DUMMY_WASM_CAPI_CALLBACKS_TEST: rt::Global<bool> = rt::Global::new(false);

pub static TYPE_ID_HELPER_DUMMY_WASM_CAPI_TEST: rt::Global<bool> = rt::Global::new(false);

/// get_type_id<T>() returns the ID of type T.  Different values will be
/// returned for different types.  Calling the function twice with the
/// same type argument is guaranteed to return the same ID.
pub unsafe fn get_type_id_wasm_capi_callbacks_test() -> *const rt::c_void {
    // The compiler is required to allocate a different
    // TypeIdHelper<T>::dummy variable for each T used to instantiate
    // the template.  Therefore, the address of dummy is guaranteed to
    // be unique.
    TYPE_ID_HELPER_DUMMY_WASM_CAPI_CALLBACKS_TEST.p() as *const rt::c_void
}

pub unsafe fn get_type_id_wasm_capi_test() -> *const rt::c_void {
    // The compiler is required to allocate a different
    // TypeIdHelper<T>::dummy variable for each T used to instantiate
    // the template.  Therefore, the address of dummy is guaranteed to
    // be unique.
    TYPE_ID_HELPER_DUMMY_WASM_CAPI_TEST.p() as *const rt::c_void
}

impl TestFactoryImpl<WasmCapiCallbacksTestGCTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_callbacks_test_gc_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_CALLBACKS_TEST_GC_TEST_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_callbacks_test_gc_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_callbacks_test_gc_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiCallbacksTestGCTest>()) as *mut WasmCapiCallbacksTestGCTest;
        WasmCapiCallbacksTestGCTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImpl<WasmCapiCallbacksTestTrapTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_callbacks_test_trap_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_CALLBACKS_TEST_TRAP_TEST_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_callbacks_test_trap_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_callbacks_test_trap_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiCallbacksTestTrapTest>()) as *mut WasmCapiCallbacksTestTrapTest;
        WasmCapiCallbacksTestTrapTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImpl<WasmCapiTestCapiFunctionLifetimesTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_capi_function_lifetimes_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_CAPI_FUNCTION_LIFETIMES_TEST_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_capi_function_lifetimes_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_capi_function_lifetimes_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestCapiFunctionLifetimesTest>())
            as *mut WasmCapiTestCapiFunctionLifetimesTest;
        WasmCapiTestCapiFunctionLifetimesTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImpl<WasmCapiTestDirectCallCapiFunctionWithManyArgsTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_direct_call_capi_function_with_many_args_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr =
            rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_WITH_MANY_ARGS_TEST_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_direct_call_capi_function_with_many_args_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_direct_call_capi_function_with_many_args_test(
        this: *mut Self,
    ) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestDirectCallCapiFunctionWithManyArgsTest>())
            as *mut WasmCapiTestDirectCallCapiFunctionWithManyArgsTest;
        WasmCapiTestDirectCallCapiFunctionWithManyArgsTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImpl<WasmCapiTestDirectCallCapiFunctionTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_direct_call_capi_function_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_TEST_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_direct_call_capi_function_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_direct_call_capi_function_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestDirectCallCapiFunctionTest>())
            as *mut WasmCapiTestDirectCallCapiFunctionTest;
        WasmCapiTestDirectCallCapiFunctionTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImpl<WasmCapiTestFuncRefCallbackAndReturnTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_func_ref_callback_and_return_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_FUNC_REF_CALLBACK_AND_RETURN_TEST_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_func_ref_callback_and_return_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_func_ref_callback_and_return_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestFuncRefCallbackAndReturnTest>())
            as *mut WasmCapiTestFuncRefCallbackAndReturnTest;
        WasmCapiTestFuncRefCallbackAndReturnTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImpl<WasmCapiTestGlobalsTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_globals_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_GLOBALS_TEST_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_globals_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_globals_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestGlobalsTest>()) as *mut WasmCapiTestGlobalsTest;
        WasmCapiTestGlobalsTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImpl<WasmCapiTestHostRefTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_host_ref_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_HOST_REF_TEST_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_host_ref_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_host_ref_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestHostRefTest>()) as *mut WasmCapiTestHostRefTest;
        WasmCapiTestHostRefTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImpl<WasmCapiTestInstanceFinalizationTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_instance_finalization_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_INSTANCE_FINALIZATION_TEST_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_instance_finalization_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_instance_finalization_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestInstanceFinalizationTest>())
            as *mut WasmCapiTestInstanceFinalizationTest;
        WasmCapiTestInstanceFinalizationTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImpl<WasmCapiTestMemoryTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_memory_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_MEMORY_TEST_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_memory_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_memory_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestMemoryTest>()) as *mut WasmCapiTestMemoryTest;
        WasmCapiTestMemoryTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImpl<WasmCapiTestMultiReturnTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_multi_return_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_MULTI_RETURN_TEST_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_multi_return_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_multi_return_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestMultiReturnTest>()) as *mut WasmCapiTestMultiReturnTest;
        WasmCapiTestMultiReturnTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImpl<WasmCapiTestMultiStoresOneThreadTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_multi_stores_one_thread_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_MULTI_STORES_ONE_THREAD_TEST_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_multi_stores_one_thread_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_multi_stores_one_thread_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestMultiStoresOneThreadTest>())
            as *mut WasmCapiTestMultiStoresOneThreadTest;
        WasmCapiTestMultiStoresOneThreadTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImpl<WasmCapiTestRecursionTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_recursion_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_RECURSION_TEST_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_recursion_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_recursion_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestRecursionTest>()) as *mut WasmCapiTestRecursionTest;
        WasmCapiTestRecursionTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImpl<WasmCapiTestReflectTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_reflect_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_REFLECT_TEST_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_reflect_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_reflect_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestReflectTest>()) as *mut WasmCapiTestReflectTest;
        WasmCapiTestReflectTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImpl<WasmCapiTestRegressionsTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_regressions_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_REGRESSIONS_TEST_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_regressions_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_regressions_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestRegressionsTest>()) as *mut WasmCapiTestRegressionsTest;
        WasmCapiTestRegressionsTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImpl<WasmCapiTestSerializeTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_serialize_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_SERIALIZE_TEST_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_serialize_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_serialize_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestSerializeTest>()) as *mut WasmCapiTestSerializeTest;
        WasmCapiTestSerializeTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImpl<WasmCapiTestStartupErrorsTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_startup_errors_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_STARTUP_ERRORS_TEST_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_startup_errors_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_startup_errors_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestStartupErrorsTest>()) as *mut WasmCapiTestStartupErrorsTest;
        WasmCapiTestStartupErrorsTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImpl<WasmCapiTestTableTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_table_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_TABLE_TEST_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_table_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_table_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestTableTest>()) as *mut WasmCapiTestTableTest;
        WasmCapiTestTableTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImpl<WasmCapiTestThreadsTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_threads_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_THREADS_TEST_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_threads_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_threads_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestThreadsTest>()) as *mut WasmCapiTestThreadsTest;
        WasmCapiTestThreadsTest::construct(p);
        p as *mut Test
    }
}

impl TestFactoryImpl<WasmCapiTestTrapsTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_traps_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_TRAPS_TEST_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_wasm_capi_test_traps_test(this: *mut Self) {
        TestFactoryBase::destroy(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_traps_test(this: *mut Self) -> *mut Test {
        let p = rt::operator_new(size_of::<WasmCapiTestTrapsTest>()) as *mut WasmCapiTestTrapsTest;
        WasmCapiTestTrapsTest::construct(p);
        p as *mut Test
    }
}

/// This class provides implementation of TestFactoryBase interface.
/// It is used in TEST and TEST_F macros.
pub static TEST_FACTORY_IMPL_WASM_CAPI_CALLBACKS_TEST_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiCallbacksTestGCTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiCallbacksTestGCTest> {
        destroy: TestFactoryImpl::<WasmCapiCallbacksTestGCTest>::destroy_wasm_capi_callbacks_test_gc_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiCallbacksTestGCTest>::destroy_wasm_capi_callbacks_test_gc_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WasmCapiCallbacksTestGCTest>::create_test_wasm_capi_callbacks_test_gc_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_CALLBACKS_TEST_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiCallbacksTestTrapTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiCallbacksTestTrapTest> {
        destroy: TestFactoryImpl::<WasmCapiCallbacksTestTrapTest>::destroy_wasm_capi_callbacks_test_trap_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiCallbacksTestTrapTest>::destroy_wasm_capi_callbacks_test_trap_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WasmCapiCallbacksTestTrapTest>::create_test_wasm_capi_callbacks_test_trap_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_CAPI_FUNCTION_LIFETIMES_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<WasmCapiTestCapiFunctionLifetimesTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<WasmCapiTestCapiFunctionLifetimesTest> { destroy: TestFactoryImpl::<WasmCapiTestCapiFunctionLifetimesTest>::destroy_wasm_capi_test_capi_function_lifetimes_test, delete: |p0| unsafe {
        TestFactoryImpl::<WasmCapiTestCapiFunctionLifetimesTest>::destroy_wasm_capi_test_capi_function_lifetimes_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<WasmCapiTestCapiFunctionLifetimesTest>::create_test_wasm_capi_test_capi_function_lifetimes_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_WITH_MANY_ARGS_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<WasmCapiTestDirectCallCapiFunctionWithManyArgsTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<WasmCapiTestDirectCallCapiFunctionWithManyArgsTest> { destroy: TestFactoryImpl::<WasmCapiTestDirectCallCapiFunctionWithManyArgsTest>::destroy_wasm_capi_test_direct_call_capi_function_with_many_args_test, delete: |p0| unsafe {
        TestFactoryImpl::<WasmCapiTestDirectCallCapiFunctionWithManyArgsTest>::destroy_wasm_capi_test_direct_call_capi_function_with_many_args_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<WasmCapiTestDirectCallCapiFunctionWithManyArgsTest>::create_test_wasm_capi_test_direct_call_capi_function_with_many_args_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<WasmCapiTestDirectCallCapiFunctionTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<WasmCapiTestDirectCallCapiFunctionTest> { destroy: TestFactoryImpl::<WasmCapiTestDirectCallCapiFunctionTest>::destroy_wasm_capi_test_direct_call_capi_function_test, delete: |p0| unsafe {
        TestFactoryImpl::<WasmCapiTestDirectCallCapiFunctionTest>::destroy_wasm_capi_test_direct_call_capi_function_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<WasmCapiTestDirectCallCapiFunctionTest>::create_test_wasm_capi_test_direct_call_capi_function_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_FUNC_REF_CALLBACK_AND_RETURN_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<WasmCapiTestFuncRefCallbackAndReturnTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<WasmCapiTestFuncRefCallbackAndReturnTest> { destroy: TestFactoryImpl::<WasmCapiTestFuncRefCallbackAndReturnTest>::destroy_wasm_capi_test_func_ref_callback_and_return_test, delete: |p0| unsafe {
        TestFactoryImpl::<WasmCapiTestFuncRefCallbackAndReturnTest>::destroy_wasm_capi_test_func_ref_callback_and_return_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<WasmCapiTestFuncRefCallbackAndReturnTest>::create_test_wasm_capi_test_func_ref_callback_and_return_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_GLOBALS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestGlobalsTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestGlobalsTest> {
        destroy: TestFactoryImpl::<WasmCapiTestGlobalsTest>::destroy_wasm_capi_test_globals_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTestGlobalsTest>::destroy_wasm_capi_test_globals_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WasmCapiTestGlobalsTest>::create_test_wasm_capi_test_globals_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_HOST_REF_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestHostRefTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestHostRefTest> {
        destroy: TestFactoryImpl::<WasmCapiTestHostRefTest>::destroy_wasm_capi_test_host_ref_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTestHostRefTest>::destroy_wasm_capi_test_host_ref_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WasmCapiTestHostRefTest>::create_test_wasm_capi_test_host_ref_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_INSTANCE_FINALIZATION_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<WasmCapiTestInstanceFinalizationTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<WasmCapiTestInstanceFinalizationTest> { destroy: TestFactoryImpl::<WasmCapiTestInstanceFinalizationTest>::destroy_wasm_capi_test_instance_finalization_test, delete: |p0| unsafe {
        TestFactoryImpl::<WasmCapiTestInstanceFinalizationTest>::destroy_wasm_capi_test_instance_finalization_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<WasmCapiTestInstanceFinalizationTest>::create_test_wasm_capi_test_instance_finalization_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_MEMORY_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestMemoryTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestMemoryTest> {
        destroy: TestFactoryImpl::<WasmCapiTestMemoryTest>::destroy_wasm_capi_test_memory_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTestMemoryTest>::destroy_wasm_capi_test_memory_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WasmCapiTestMemoryTest>::create_test_wasm_capi_test_memory_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_MULTI_RETURN_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestMultiReturnTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestMultiReturnTest> {
        destroy: TestFactoryImpl::<WasmCapiTestMultiReturnTest>::destroy_wasm_capi_test_multi_return_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTestMultiReturnTest>::destroy_wasm_capi_test_multi_return_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WasmCapiTestMultiReturnTest>::create_test_wasm_capi_test_multi_return_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_MULTI_STORES_ONE_THREAD_TEST_VTABLE: rt::Const<(rt::VTable<TestFactoryImplVtable<WasmCapiTestMultiStoresOneThreadTest>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TestFactoryImplVtable::<WasmCapiTestMultiStoresOneThreadTest> { destroy: TestFactoryImpl::<WasmCapiTestMultiStoresOneThreadTest>::destroy_wasm_capi_test_multi_stores_one_thread_test, delete: |p0| unsafe {
        TestFactoryImpl::<WasmCapiTestMultiStoresOneThreadTest>::destroy_wasm_capi_test_multi_stores_one_thread_test(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, create_test: TestFactoryImpl::<WasmCapiTestMultiStoresOneThreadTest>::create_test_wasm_capi_test_multi_stores_one_thread_test, _of: std::marker::PhantomData } },
));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_RECURSION_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestRecursionTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestRecursionTest> {
        destroy: TestFactoryImpl::<WasmCapiTestRecursionTest>::destroy_wasm_capi_test_recursion_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTestRecursionTest>::destroy_wasm_capi_test_recursion_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WasmCapiTestRecursionTest>::create_test_wasm_capi_test_recursion_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_REFLECT_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestReflectTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestReflectTest> {
        destroy: TestFactoryImpl::<WasmCapiTestReflectTest>::destroy_wasm_capi_test_reflect_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTestReflectTest>::destroy_wasm_capi_test_reflect_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WasmCapiTestReflectTest>::create_test_wasm_capi_test_reflect_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_REGRESSIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestRegressionsTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestRegressionsTest> {
        destroy: TestFactoryImpl::<WasmCapiTestRegressionsTest>::destroy_wasm_capi_test_regressions_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTestRegressionsTest>::destroy_wasm_capi_test_regressions_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WasmCapiTestRegressionsTest>::create_test_wasm_capi_test_regressions_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_SERIALIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestSerializeTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestSerializeTest> {
        destroy: TestFactoryImpl::<WasmCapiTestSerializeTest>::destroy_wasm_capi_test_serialize_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTestSerializeTest>::destroy_wasm_capi_test_serialize_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WasmCapiTestSerializeTest>::create_test_wasm_capi_test_serialize_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_STARTUP_ERRORS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestStartupErrorsTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestStartupErrorsTest> {
        destroy: TestFactoryImpl::<WasmCapiTestStartupErrorsTest>::destroy_wasm_capi_test_startup_errors_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTestStartupErrorsTest>::destroy_wasm_capi_test_startup_errors_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WasmCapiTestStartupErrorsTest>::create_test_wasm_capi_test_startup_errors_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_TABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestTableTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestTableTest> {
        destroy: TestFactoryImpl::<WasmCapiTestTableTest>::destroy_wasm_capi_test_table_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTestTableTest>::destroy_wasm_capi_test_table_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WasmCapiTestTableTest>::create_test_wasm_capi_test_table_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_THREADS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestThreadsTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestThreadsTest> {
        destroy: TestFactoryImpl::<WasmCapiTestThreadsTest>::destroy_wasm_capi_test_threads_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTestThreadsTest>::destroy_wasm_capi_test_threads_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WasmCapiTestThreadsTest>::create_test_wasm_capi_test_threads_test,
        _of: std::marker::PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_TRAPS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestTrapsTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestTrapsTest> {
        destroy: TestFactoryImpl::<WasmCapiTestTrapsTest>::destroy_wasm_capi_test_traps_test,
        delete: |p0| unsafe {
            TestFactoryImpl::<WasmCapiTestTrapsTest>::destroy_wasm_capi_test_traps_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_test: TestFactoryImpl::<WasmCapiTestTrapsTest>::create_test_wasm_capi_test_traps_test,
        _of: std::marker::PhantomData,
    },
},));
