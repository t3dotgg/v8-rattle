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

use std::marker::PhantomData;
use std::ptr;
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
use rt::{Place as _, Ptr, Text as _};

pub static TYPE_ID_HELPER_DUMMY_WASM_CAPI_CALLBACKS_TEST: rt::Global<bool> = rt::Global::new(false);

pub static TYPE_ID_HELPER_DUMMY_WASM_CAPI_TEST: rt::Global<bool> = rt::Global::new(false);

/// get_type_id<T>() returns the ID of type T.  Different values will be
/// returned for different types.  Calling the function twice with the
/// same type argument is guaranteed to return the same ID.
pub unsafe fn get_type_id_wasm_capi_callbacks_test() -> Ptr<rt::c_void> {
    // The compiler is required to allocate a different
    // TypeIdHelper<T>::dummy variable for each T used to instantiate
    // the template.  Therefore, the address of dummy is guaranteed to
    // be unique.
    TYPE_ID_HELPER_DUMMY_WASM_CAPI_CALLBACKS_TEST.p().cast()
}

pub unsafe fn get_type_id_wasm_capi_test() -> Ptr<rt::c_void> {
    // The compiler is required to allocate a different
    // TypeIdHelper<T>::dummy variable for each T used to instantiate
    // the template.  Therefore, the address of dummy is guaranteed to
    // be unique.
    TYPE_ID_HELPER_DUMMY_WASM_CAPI_TEST.p().cast()
}

impl TestFactoryImpl<WasmCapiCallbacksTestGCTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_callbacks_test_gc_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_CALLBACKS_TEST_GC_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_callbacks_test_gc_test(&self) -> Ptr<Test> {
        let p = rt::operator_new(size_of::<WasmCapiCallbacksTestGCTest>()).cast::<WasmCapiCallbacksTestGCTest>();
        p.construct();
        p.cast()
    }
}

impl TestFactoryImpl<WasmCapiCallbacksTestTrapTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_callbacks_test_trap_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_CALLBACKS_TEST_TRAP_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_callbacks_test_trap_test(&self) -> Ptr<Test> {
        let p = rt::operator_new(size_of::<WasmCapiCallbacksTestTrapTest>()).cast::<WasmCapiCallbacksTestTrapTest>();
        p.construct();
        p.cast()
    }
}

impl TestFactoryImpl<WasmCapiTestCapiFunctionLifetimesTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_capi_function_lifetimes_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_CAPI_FUNCTION_LIFETIMES_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_capi_function_lifetimes_test(&self) -> Ptr<Test> {
        let p = rt::operator_new(size_of::<WasmCapiTestCapiFunctionLifetimesTest>())
            .cast::<WasmCapiTestCapiFunctionLifetimesTest>();
        p.construct();
        p.cast()
    }
}

impl TestFactoryImpl<WasmCapiTestDirectCallCapiFunctionWithManyArgsTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_direct_call_capi_function_with_many_args_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: PhantomData };
        this.vptr =
            Ptr::new(rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_WITH_MANY_ARGS_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_direct_call_capi_function_with_many_args_test(&self) -> Ptr<Test> {
        let p = rt::operator_new(size_of::<WasmCapiTestDirectCallCapiFunctionWithManyArgsTest>())
            .cast::<WasmCapiTestDirectCallCapiFunctionWithManyArgsTest>();
        p.construct();
        p.cast()
    }
}

impl TestFactoryImpl<WasmCapiTestDirectCallCapiFunctionTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_direct_call_capi_function_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_direct_call_capi_function_test(&self) -> Ptr<Test> {
        let p = rt::operator_new(size_of::<WasmCapiTestDirectCallCapiFunctionTest>())
            .cast::<WasmCapiTestDirectCallCapiFunctionTest>();
        p.construct();
        p.cast()
    }
}

impl TestFactoryImpl<WasmCapiTestFuncRefCallbackAndReturnTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_func_ref_callback_and_return_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_FUNC_REF_CALLBACK_AND_RETURN_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_func_ref_callback_and_return_test(&self) -> Ptr<Test> {
        let p = rt::operator_new(size_of::<WasmCapiTestFuncRefCallbackAndReturnTest>())
            .cast::<WasmCapiTestFuncRefCallbackAndReturnTest>();
        p.construct();
        p.cast()
    }
}

impl TestFactoryImpl<WasmCapiTestGlobalsTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_globals_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_GLOBALS_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_globals_test(&self) -> Ptr<Test> {
        let p = rt::operator_new(size_of::<WasmCapiTestGlobalsTest>()).cast::<WasmCapiTestGlobalsTest>();
        p.construct();
        p.cast()
    }
}

impl TestFactoryImpl<WasmCapiTestHostRefTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_host_ref_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_HOST_REF_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_host_ref_test(&self) -> Ptr<Test> {
        let p = rt::operator_new(size_of::<WasmCapiTestHostRefTest>()).cast::<WasmCapiTestHostRefTest>();
        p.construct();
        p.cast()
    }
}

impl TestFactoryImpl<WasmCapiTestInstanceFinalizationTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_instance_finalization_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_INSTANCE_FINALIZATION_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_instance_finalization_test(&self) -> Ptr<Test> {
        let p = rt::operator_new(size_of::<WasmCapiTestInstanceFinalizationTest>())
            .cast::<WasmCapiTestInstanceFinalizationTest>();
        p.construct();
        p.cast()
    }
}

impl TestFactoryImpl<WasmCapiTestMemoryTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_memory_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_MEMORY_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_memory_test(&self) -> Ptr<Test> {
        let p = rt::operator_new(size_of::<WasmCapiTestMemoryTest>()).cast::<WasmCapiTestMemoryTest>();
        p.construct();
        p.cast()
    }
}

impl TestFactoryImpl<WasmCapiTestMultiReturnTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_multi_return_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_MULTI_RETURN_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_multi_return_test(&self) -> Ptr<Test> {
        let p = rt::operator_new(size_of::<WasmCapiTestMultiReturnTest>()).cast::<WasmCapiTestMultiReturnTest>();
        p.construct();
        p.cast()
    }
}

impl TestFactoryImpl<WasmCapiTestMultiStoresOneThreadTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_multi_stores_one_thread_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_MULTI_STORES_ONE_THREAD_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_multi_stores_one_thread_test(&self) -> Ptr<Test> {
        let p = rt::operator_new(size_of::<WasmCapiTestMultiStoresOneThreadTest>())
            .cast::<WasmCapiTestMultiStoresOneThreadTest>();
        p.construct();
        p.cast()
    }
}

impl TestFactoryImpl<WasmCapiTestRecursionTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_recursion_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_RECURSION_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_recursion_test(&self) -> Ptr<Test> {
        let p = rt::operator_new(size_of::<WasmCapiTestRecursionTest>()).cast::<WasmCapiTestRecursionTest>();
        p.construct();
        p.cast()
    }
}

impl TestFactoryImpl<WasmCapiTestReflectTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_reflect_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_REFLECT_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_reflect_test(&self) -> Ptr<Test> {
        let p = rt::operator_new(size_of::<WasmCapiTestReflectTest>()).cast::<WasmCapiTestReflectTest>();
        p.construct();
        p.cast()
    }
}

impl TestFactoryImpl<WasmCapiTestRegressionsTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_regressions_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_REGRESSIONS_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_regressions_test(&self) -> Ptr<Test> {
        let p = rt::operator_new(size_of::<WasmCapiTestRegressionsTest>()).cast::<WasmCapiTestRegressionsTest>();
        p.construct();
        p.cast()
    }
}

impl TestFactoryImpl<WasmCapiTestSerializeTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_serialize_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_SERIALIZE_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_serialize_test(&self) -> Ptr<Test> {
        let p = rt::operator_new(size_of::<WasmCapiTestSerializeTest>()).cast::<WasmCapiTestSerializeTest>();
        p.construct();
        p.cast()
    }
}

impl TestFactoryImpl<WasmCapiTestStartupErrorsTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_startup_errors_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_STARTUP_ERRORS_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_startup_errors_test(&self) -> Ptr<Test> {
        let p = rt::operator_new(size_of::<WasmCapiTestStartupErrorsTest>()).cast::<WasmCapiTestStartupErrorsTest>();
        p.construct();
        p.cast()
    }
}

impl TestFactoryImpl<WasmCapiTestTableTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_table_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_TABLE_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_table_test(&self) -> Ptr<Test> {
        let p = rt::operator_new(size_of::<WasmCapiTestTableTest>()).cast::<WasmCapiTestTableTest>();
        p.construct();
        p.cast()
    }
}

impl TestFactoryImpl<WasmCapiTestThreadsTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_threads_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_THREADS_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_threads_test(&self) -> Ptr<Test> {
        let p = rt::operator_new(size_of::<WasmCapiTestThreadsTest>()).cast::<WasmCapiTestThreadsTest>();
        p.construct();
        p.cast()
    }
}

impl TestFactoryImpl<WasmCapiTestTrapsTest> {
    #[inline]
    pub unsafe fn new_wasm_capi_test_traps_test() -> Self {
        let mut this = Self { base: TestFactoryBase::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(TEST_FACTORY_IMPL_WASM_CAPI_TEST_TRAPS_TEST_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn create_test_wasm_capi_test_traps_test(&self) -> Ptr<Test> {
        let p = rt::operator_new(size_of::<WasmCapiTestTrapsTest>()).cast::<WasmCapiTestTrapsTest>();
        p.construct();
        p.cast()
    }
}

/// This class provides implementation of TestFactoryBase interface.
/// It is used in TEST and TEST_F macros.
pub static TEST_FACTORY_IMPL_WASM_CAPI_CALLBACKS_TEST_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiCallbacksTestGCTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiCallbacksTestGCTest> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test_wasm_capi_callbacks_test_gc_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_CALLBACKS_TEST_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiCallbacksTestTrapTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiCallbacksTestTrapTest> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test_wasm_capi_callbacks_test_trap_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_CAPI_FUNCTION_LIFETIMES_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestCapiFunctionLifetimesTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestCapiFunctionLifetimesTest> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test_wasm_capi_test_capi_function_lifetimes_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_WITH_MANY_ARGS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestDirectCallCapiFunctionWithManyArgsTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestDirectCallCapiFunctionWithManyArgsTest> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test_wasm_capi_test_direct_call_capi_function_with_many_args_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_DIRECT_CALL_CAPI_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestDirectCallCapiFunctionTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestDirectCallCapiFunctionTest> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test_wasm_capi_test_direct_call_capi_function_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_FUNC_REF_CALLBACK_AND_RETURN_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestFuncRefCallbackAndReturnTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestFuncRefCallbackAndReturnTest> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test_wasm_capi_test_func_ref_callback_and_return_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_GLOBALS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestGlobalsTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestGlobalsTest> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test_wasm_capi_test_globals_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_HOST_REF_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestHostRefTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestHostRefTest> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test_wasm_capi_test_host_ref_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_INSTANCE_FINALIZATION_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestInstanceFinalizationTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestInstanceFinalizationTest> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test_wasm_capi_test_instance_finalization_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_MEMORY_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestMemoryTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestMemoryTest> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test_wasm_capi_test_memory_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_MULTI_RETURN_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestMultiReturnTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestMultiReturnTest> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test_wasm_capi_test_multi_return_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_MULTI_STORES_ONE_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestMultiStoresOneThreadTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestMultiStoresOneThreadTest> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test_wasm_capi_test_multi_stores_one_thread_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_RECURSION_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestRecursionTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestRecursionTest> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test_wasm_capi_test_recursion_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_REFLECT_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestReflectTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestReflectTest> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test_wasm_capi_test_reflect_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_REGRESSIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestRegressionsTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestRegressionsTest> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test_wasm_capi_test_regressions_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_SERIALIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestSerializeTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestSerializeTest> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test_wasm_capi_test_serialize_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_STARTUP_ERRORS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestStartupErrorsTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestStartupErrorsTest> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test_wasm_capi_test_startup_errors_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_TABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestTableTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestTableTest> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test_wasm_capi_test_table_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_THREADS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestThreadsTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestThreadsTest> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test_wasm_capi_test_threads_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static TEST_FACTORY_IMPL_WASM_CAPI_TEST_TRAPS_TEST_VTABLE: rt::Const<(
    rt::VTable<TestFactoryImplVtable<WasmCapiTestTrapsTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestFactoryImplVtable::<WasmCapiTestTrapsTest> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_test: |p0| unsafe {
            let p_ = (*p0).create_test_wasm_capi_test_traps_test();
            p_.raw()
        },
        _of: PhantomData,
    },
},));
