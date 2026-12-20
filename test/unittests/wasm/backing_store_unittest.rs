// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/backing-store-unittest.cc

use crate::lib::memory::{
    UniquePtrWasmBackingStoreTestBackingStoreReclaimTest,
    UniquePtrWasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest,
    UniquePtrWasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::strong_alias::{InitializedFlag, SharedFlag};
use crate::src::common::globals::AllocationType;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::backing_store::{BackingStore, GrowMode, WasmMemoryFlag};
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBackingStoreTest {
    pub base: WithWasmTrapHandlerMixin<TestWithHeapInternalsAndContext>,
}

impl WasmBackingStoreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithWasmTrapHandlerMixin::<TestWithHeapInternalsAndContext>::construct(
            this as *mut WithWasmTrapHandlerMixin<TestWithHeapInternalsAndContext>,
        );
        *(this as *mut *const rt::Table) = rt::table!(WASM_BACKING_STORE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithWasmTrapHandlerMixin::<TestWithHeapInternalsAndContext>::destroy(
            this as *mut WithWasmTrapHandlerMixin<TestWithHeapInternalsAndContext>,
        );
    }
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
        type_info: std::ptr::null(),
        slots: WasmBackingStoreTestVtable {
            destroy: WasmBackingStoreTest::destroy,
            delete: |p0| unsafe {
                WasmBackingStoreTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest {
    pub base: WasmBackingStoreTest,
}

impl WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            // Regression test for
            // https://bugs.chromium.org/p/chromium/issues/detail?id=731046
            let isolate = WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >,
            );
            let _scope = rt::scoped(HandleScope::new(isolate));
            let result = Factory::new_js_array_buffer_and_backing_store(
                Isolate::factory(isolate),
                WASM_PAGE_SIZE,
                InitializedFlag::new(true),
                AllocationType::Young,
            );
            let buffer = result.to_handle_checked();
            // Embedder requests contents.
            rt::scoped!(
                ManuallyExternalizedBuffer,
                external = ManuallyExternalizedBuffer::new(DirectHandle::<JSArrayBuffer>::from_handle(buffer))
            );
            JSArrayBuffer::detach(
                DirectHandle::<JSArrayBuffer>::from_handle(buffer),
                false,
                DirectHandle::<Object>::new(),
            )
            .check();
            check!(JSArrayBuffer::was_detached(buffer.arrow().arrow()), c"buffer->was_detached()");
            // Make sure we can write to the buffer without crashing
            let int_buffer = ManuallyExternalizedBuffer::backing_store(&raw mut external) as *mut u32;
            *int_buffer.add(0) = 0;
            // Embedder frees contents.
        }
        TestWithHeapInternals::invoke_memory_reducing_major_gcs(this as *mut TestWithHeapInternals);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WasmBackingStoreTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Run_WasmModule_Buffer_Externalized_Detach".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/backing-store-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                19,
            ))
            .0,
            get_type_id_wasm_backing_store_test(),
            SuiteApiResolver::<WasmBackingStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/backing-store-unittest.cc".as_ptr(),
                19,
            ),
            SuiteApiResolver::<WasmBackingStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/backing-store-unittest.cc".as_ptr(),
                19,
            ),
            UniquePtrWasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest>,
                        UniquePtrWasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest,
                    >(TestFactoryImpl::<
                        WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest,
                    >::new_wasm_backing_store_test_run_wasm_module_buffer_externalized_detach_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmBackingStoreTest::construct(this as *mut WasmBackingStoreTest);
        *(this as *mut *const rt::Table) =
            rt::table!(WASM_BACKING_STORE_TEST_RUN_WASM_MODULE_BUFFER_EXTERNALIZED_DETACH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmBackingStoreTest::destroy(this as *mut WasmBackingStoreTest); }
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
    type_info: std::ptr::null(),
    slots: WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTestVtable {
        destroy: WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest::destroy,
        delete: |p0| unsafe {
            WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBackingStoreTestRunWasmModuleBufferExternalizedDetachTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest {
    pub base: WasmBackingStoreTest,
}

impl WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            // Regression test for https://crbug.com/813876
            let isolate = WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >,
            );
            let _scope = rt::scoped(HandleScope::new(isolate));
            let result = WasmMemoryObject::make_i32(
                isolate,
                1,
                1,
                SharedFlag::new(false),
                AddressType::I32,
                MaybeDirectHandle::<Map>::new(),
            );
            let memory_object = result.to_handle_checked();
            let buffer = WasmMemoryObject::get_array_buffer(isolate, memory_object);
            {
                // Embedder requests contents.
                let _external = rt::scoped(ManuallyExternalizedBuffer::new(buffer));
                // Growing (even by 0) detaches the old buffer.
                WasmMemoryObject::grow(isolate, memory_object, 0, GrowMode::GrowBy);
                check!(JSArrayBuffer::was_detached(buffer.arrow().arrow().arrow()), c"buffer->was_detached()");
                // Embedder frees contents.
            }
            // Make sure the memory object has a new buffer that can be written to.
            let int_buffer = BackingStore::buffer_start(CppGCManagedPtr::<BackingStore>::arrow_mut(
                &mut rt::scoped(WasmMemoryObject::backing_store(memory_object.arrow().arrow().arrow())).0,
            )) as *mut u32;
            *int_buffer.add(0) = 0;
        }
        TestWithHeapInternals::invoke_memory_reducing_major_gcs(this as *mut TestWithHeapInternals);
    }
}

pub static WASM_BACKING_STORE_TEST_RUN_WASM_MODULE_BUFFER_EXTERNALIZED_REGRESSION_USE_AFTER_FREE_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_backing_store_test_run_wasm_module_buffer_externalized_regression_use_after_free_test_test_info()
 {
    *WASM_BACKING_STORE_TEST_RUN_WASM_MODULE_BUFFER_EXTERNALIZED_REGRESSION_USE_AFTER_FREE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmBackingStoreTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/backing-store-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 46)).0, get_type_id_wasm_backing_store_test(), SuiteApiResolver::<WasmBackingStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/backing-store-unittest.cc".as_ptr(), 46), SuiteApiResolver::<WasmBackingStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/backing-store-unittest.cc".as_ptr(), 46), UniquePtrWasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest>, UniquePtrWasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest>(TestFactoryImpl::<WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest>::new_wasm_backing_store_test_run_wasm_module_buffer_externalized_regression_use_after_free_test())).0) as *mut TestFactoryBase)
    };
}

impl WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmBackingStoreTest::construct(this as *mut WasmBackingStoreTest);
        *(this as *mut *const rt::Table) = rt::table!(
            WASM_BACKING_STORE_TEST_RUN_WASM_MODULE_BUFFER_EXTERNALIZED_REGRESSION_USE_AFTER_FREE_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmBackingStoreTest::destroy(this as *mut WasmBackingStoreTest); }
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
        type_info: std::ptr::null(),
        slots: WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTestVtable {
            destroy: WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest::destroy,
            delete: |p0| unsafe {
                WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmBackingStoreTestRunWasmModuleBufferExternalizedRegressionUseAfterFreeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBackingStoreTestBackingStoreReclaimTest {
    pub base: WasmBackingStoreTest,
}

impl WasmBackingStoreTestBackingStoreReclaimTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Make sure we can allocate memories without running out of address space.
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        for _ in 0..256i32 {
            rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = BackingStore::allocate_wasm_memory(isolate, 1, 1, WasmMemoryFlag::WasmMemory32, SharedFlag::new(false)));
            rt::check!(backing_store.to_bool(), v8_fatal, c"backing_store");
        }
    }
}

pub static WASM_BACKING_STORE_TEST_BACKING_STORE_RECLAIM_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_backing_store_test_backing_store_reclaim_test_test_info() {
    *WASM_BACKING_STORE_TEST_BACKING_STORE_RECLAIM_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmBackingStoreTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BackingStore_Reclaim".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/backing-store-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 77)).0, get_type_id_wasm_backing_store_test(), SuiteApiResolver::<WasmBackingStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/backing-store-unittest.cc".as_ptr(), 77), SuiteApiResolver::<WasmBackingStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/backing-store-unittest.cc".as_ptr(), 77), UniquePtrWasmBackingStoreTestBackingStoreReclaimTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmBackingStoreTestBackingStoreReclaimTest>, UniquePtrWasmBackingStoreTestBackingStoreReclaimTest>(TestFactoryImpl::<WasmBackingStoreTestBackingStoreReclaimTest>::new_wasm_backing_store_test_backing_store_reclaim_test())).0) as *mut TestFactoryBase)
    };
}

impl WasmBackingStoreTestBackingStoreReclaimTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmBackingStoreTest::construct(this as *mut WasmBackingStoreTest);
        *(this as *mut *const rt::Table) = rt::table!(WASM_BACKING_STORE_TEST_BACKING_STORE_RECLAIM_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmBackingStoreTest::destroy(this as *mut WasmBackingStoreTest); }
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
    type_info: std::ptr::null(),
    slots: WasmBackingStoreTestBackingStoreReclaimTestVtable {
        destroy: WasmBackingStoreTestBackingStoreReclaimTest::destroy,
        delete: |p0| unsafe {
            WasmBackingStoreTestBackingStoreReclaimTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBackingStoreTestBackingStoreReclaimTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
