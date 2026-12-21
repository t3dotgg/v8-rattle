// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/backing-store-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrWasmBackingStoreTestBackingStoreReclaimTest,
    UniquePtrWasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest,
    UniquePtrWasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_5};
use crate::src::base::strong_alias::{InitializedFlag, SharedFlag};
use crate::src::common::globals::AllocationType;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::backing_store::{BackingStore, GrowMode, WasmMemoryFlag};
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::wasm::wasm_constants::WASM_PAGE_SIZE;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_objects::WasmMemoryObject;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_backing_store_test;
use crate::test_::unittests::heap::heap_utils::{TestWithHeapInternals, WithCppHeap};
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithHeapInternalsAndContext, TestWithPlatform, WithIsolateMixin, WithIsolateScopeMixin,
};
use crate::test_::unittests::wasm::manually_externalized_buffer::ManuallyExternalizedBuffer;
use crate::test_::unittests::wasm::wasm_runner::WithWasmTrapHandlerMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBackingStoreTest {
    pub base: WithWasmTrapHandlerMixin<TestWithHeapInternalsAndContext>,
}

rt::derives!(WasmBackingStoreTest, base: WithWasmTrapHandlerMixin<TestWithHeapInternalsAndContext>);

impl WasmBackingStoreTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithWasmTrapHandlerMixin::<TestWithHeapInternalsAndContext>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_BACKING_STORE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WithWasmTrapHandlerMixin::<TestWithHeapInternalsAndContext>::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBackingStoreTestVtable {
    pub destroy: unsafe fn(*mut WasmBackingStoreTest),
    pub delete: unsafe fn(*mut WasmBackingStoreTest),
    pub set_up: unsafe fn(*mut WasmBackingStoreTest),
    pub tear_down: unsafe fn(*mut WasmBackingStoreTest),
    pub test_body: unsafe fn(*mut WasmBackingStoreTest),
    pub setup: unsafe fn(*mut WasmBackingStoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BACKING_STORE_TEST_VTABLE: rt::Const<(rt::VTable<WasmBackingStoreTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmBackingStoreTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest {
    pub base: WasmBackingStoreTest,
}

rt::derives!(WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest, base: WasmBackingStoreTest);

impl WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest {
    pub unsafe fn test_body(&self) {
        {
            // Regression test for
            // https://bugs.chromium.org/p/chromium/issues/detail?id=731046
            let isolate = WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self);
            let _scope = rt::scoped(HandleScope::new(isolate));
            let result = isolate.factory().new_js_array_buffer_and_backing_store(
                WASM_PAGE_SIZE,
                InitializedFlag::new(true),
                AllocationType::Young,
            );
            let buffer = result.to_handle_checked();
            // Embedder requests contents.
            rt::scoped!(
                ManuallyExternalizedBuffer,
                external = ManuallyExternalizedBuffer::new(DirectHandle::from_handle(buffer))
            );
            JSArrayBuffer::detach(DirectHandle::from_handle(buffer), false, DirectHandle::new()).check();
            check!(buffer.was_detached(), c"buffer->was_detached()");
            // Make sure we can write to the buffer without crashing
            let int_buffer = external.backing_store().cast::<u32>();
            *int_buffer.add(0).m() = 0;
            // Embedder frees contents.
        }
        TestWithHeapInternals::invoke_memory_reducing_major_gcs(self);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBackingStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_WasmModule_Buffer_Externalized_Detach".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/backing-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 19)).0), get_type_id_wasm_backing_store_test(), SuiteApiResolver::<WasmBackingStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/backing-store-unittest.cc".p(), 19), SuiteApiResolver::<WasmBackingStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/backing-store-unittest.cc".p(), 19), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest>(TestFactoryImpl::<WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest>::new_wasm_backing_store_test_run_wasm_module_buffer_externalized_detach_test())).0).release().cast())
    };
}

impl WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmBackingStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BACKING_STORE_TEST_RUN_WASM_MODULE_BUFFER_EXTERNALIZED_DETACH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmBackingStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTestVtable {
    pub destroy: unsafe fn(*mut WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest),
    pub delete: unsafe fn(*mut WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest),
    pub set_up: unsafe fn(*mut WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest),
    pub tear_down: unsafe fn(*mut WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest),
    pub test_body: unsafe fn(*mut WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest),
    pub setup: unsafe fn(
        *mut WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BACKING_STORE_TEST_RUN_WASM_MODULE_BUFFER_EXTERNALIZED_DETACH_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest {
    pub base: WasmBackingStoreTest,
}

rt::derives!(WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest, base: WasmBackingStoreTest);

impl WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest {
    pub unsafe fn test_body(&self) {
        {
            // Regression test for https://crbug.com/813876
            let isolate = WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self);
            let _scope = rt::scoped(HandleScope::new(isolate));
            let result = WasmMemoryObject::make_i32(
                isolate,
                1,
                1,
                SharedFlag::new(false),
                AddressType::I32,
                MaybeDirectHandle::new(),
            );
            let memory_object = result.to_handle_checked();
            let buffer = WasmMemoryObject::get_array_buffer(isolate, memory_object);
            {
                // Embedder requests contents.
                let _external = rt::scoped(ManuallyExternalizedBuffer::new(buffer));
                // Growing (even by 0) detaches the old buffer.
                WasmMemoryObject::grow(isolate, memory_object, 0, GrowMode::GrowBy);
                check!(buffer.was_detached(), c"buffer->was_detached()");
                // Embedder frees contents.
            }
            // Make sure the memory object has a new buffer that can be written to.
            let int_buffer =
                Ptr::to(&mut rt::scoped(memory_object.backing_store()).0).arrow_mut().buffer_start().cast::<u32>();
            *int_buffer.add(0).m() = 0;
        }
        TestWithHeapInternals::invoke_memory_reducing_major_gcs(self);
    }
}

pub static WASM_BACKING_STORE_TEST_RUN_WASM_MODULE_BUFFER_EXTERNALIZED_REGRESSION_USE_AFTER_FREE_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_backing_store_test_run_wasm_module_buffer_externalized_regression_use_after_free_test_test_info()
 {
    *WASM_BACKING_STORE_TEST_RUN_WASM_MODULE_BUFFER_EXTERNALIZED_REGRESSION_USE_AFTER_FREE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBackingStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/backing-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 46)).0), get_type_id_wasm_backing_store_test(), SuiteApiResolver::<WasmBackingStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/backing-store-unittest.cc".p(), 46), SuiteApiResolver::<WasmBackingStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/backing-store-unittest.cc".p(), 46), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest>(TestFactoryImpl::<WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest>::new_wasm_backing_store_test_run_wasm_module_buffer_externalized_regression_use_after_free_test())).0).release().cast())
    };
}

impl WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmBackingStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WASM_BACKING_STORE_TEST_RUN_WASM_MODULE_BUFFER_EXTERNALIZED_REGRESSION_USE_AFTER_FREE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmBackingStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTestVtable {
    pub destroy: unsafe fn(*mut WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest),
    pub delete: unsafe fn(*mut WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest),
    pub set_up: unsafe fn(*mut WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest),
    pub tear_down: unsafe fn(*mut WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest),
    pub test_body: unsafe fn(*mut WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest),
    pub setup: unsafe fn(
        *mut WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BACKING_STORE_TEST_RUN_WASM_MODULE_BUFFER_EXTERNALIZED_REGRESSION_USE_AFTER_FREE_TEST_VTABLE:
    rt::Const<(rt::VTable<WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBackingStoreTestBackingStoreReclaimTest {
    pub base: WasmBackingStoreTest,
}

rt::derives!(WasmBackingStoreTestBackingStoreReclaimTest, base: WasmBackingStoreTest);

impl WasmBackingStoreTestBackingStoreReclaimTest {
    pub unsafe fn test_body(&self) {
        // Make sure we can allocate memories without running out of address space.
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        for _ in 0..256i32 {
            rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = BackingStore::allocate_wasm_memory(isolate, 1, 1, WasmMemoryFlag::WasmMemory32, SharedFlag::new(false)));
            check_5!(backing_store, c"backing_store");
        }
    }
}

pub static WASM_BACKING_STORE_TEST_BACKING_STORE_RECLAIM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_backing_store_test_backing_store_reclaim_test_test_info() {
    *WASM_BACKING_STORE_TEST_BACKING_STORE_RECLAIM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBackingStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"BackingStore_Reclaim".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/backing-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 77)).0), get_type_id_wasm_backing_store_test(), SuiteApiResolver::<WasmBackingStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/backing-store-unittest.cc".p(), 77), SuiteApiResolver::<WasmBackingStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/backing-store-unittest.cc".p(), 77), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBackingStoreTestBackingStoreReclaimTest>(TestFactoryImpl::<WasmBackingStoreTestBackingStoreReclaimTest>::new_wasm_backing_store_test_backing_store_reclaim_test())).0).release().cast())
    };
}

impl WasmBackingStoreTestBackingStoreReclaimTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmBackingStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BACKING_STORE_TEST_BACKING_STORE_RECLAIM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmBackingStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBackingStoreTestBackingStoreReclaimTestVtable {
    pub destroy: unsafe fn(*mut WasmBackingStoreTestBackingStoreReclaimTest),
    pub delete: unsafe fn(*mut WasmBackingStoreTestBackingStoreReclaimTest),
    pub set_up: unsafe fn(*mut WasmBackingStoreTestBackingStoreReclaimTest),
    pub tear_down: unsafe fn(*mut WasmBackingStoreTestBackingStoreReclaimTest),
    pub test_body: unsafe fn(*mut WasmBackingStoreTestBackingStoreReclaimTest),
    pub setup: unsafe fn(*mut WasmBackingStoreTestBackingStoreReclaimTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BACKING_STORE_TEST_BACKING_STORE_RECLAIM_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBackingStoreTestBackingStoreReclaimTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmBackingStoreTestBackingStoreReclaimTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
