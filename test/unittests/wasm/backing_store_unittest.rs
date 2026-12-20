// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/backing-store-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_c166_9bb91e51747cc166, make_unique_T_712, unique_ptr_08bc, unique_ptr_dd26,
};
use crate::lib::string::basic_string;
use crate::opaque::{InitializedFlagTag, SharedFlagTag};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::allocation_type;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::backing_store::{BackingStore, grow_mode, wasm_memory_flag};
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::wasm::wasm_constants::kWasmPageSize;
use crate::src::wasm::wasm_module::address_type;
use crate::src::wasm::wasm_objects::WasmMemoryObject;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmBackingStoreTest;
use crate::test_::unittests::heap::heap_utils::TestWithHeapInternals;
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithIsolateMixin_WithCppHeap_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::test_::unittests::wasm::manually_externalized_buffer::ManuallyExternalizedBuffer;
use crate::test_::unittests::wasm::wasm_runner::WithWasmTrapHandlerMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBackingStoreTest {
    pub base: WithWasmTrapHandlerMixin<WithContextMixin<TestWithHeapInternals>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBackingStoreTest_vtable {
    pub destroy: unsafe fn(*mut WasmBackingStoreTest),
    pub delete: unsafe fn(*mut WasmBackingStoreTest),
    pub SetUp: unsafe fn(*mut WasmBackingStoreTest),
    pub TearDown: unsafe fn(*mut WasmBackingStoreTest),
    pub TestBody: unsafe fn(*mut WasmBackingStoreTest),
    pub Setup: unsafe fn(*mut WasmBackingStoreTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBackingStoreTest_VTABLE: rt::Const<(rt::VTable<WasmBackingStoreTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmBackingStoreTest_vtable {
            destroy: WasmBackingStoreTest::dtor,
            delete: |p0| unsafe {
                WasmBackingStoreTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmBackingStoreTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithContextMixin<TestWithHeapInternals>>::wasm_ctor_b331d(
            this as *mut WithWasmTrapHandlerMixin<WithContextMixin<TestWithHeapInternals>>,
        );
        *(this as *mut *const rt::Table) = &raw const WasmBackingStoreTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithContextMixin<TestWithHeapInternals>>::wasm_dtor_1556d(
            this as *mut WithWasmTrapHandlerMixin<WithContextMixin<TestWithHeapInternals>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Detach_Test {
    pub base: WasmBackingStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Detach_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Detach_Test),
    pub delete: unsafe fn(*mut WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Detach_Test),
    pub SetUp: unsafe fn(*mut WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Detach_Test),
    pub TearDown: unsafe fn(*mut WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Detach_Test),
    pub TestBody: unsafe fn(*mut WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Detach_Test),
    pub Setup: unsafe fn(
        *mut WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Detach_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Detach_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Detach_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Detach_Test_vtable {
        destroy: WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Detach_Test::dtor,
        delete: |p0| unsafe {
            WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Detach_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Detach_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Detach_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            // Regression test for
            // https://bugs.chromium.org/p/chromium/issues/detail?id=731046
            let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            );
            let _scope = rt::scoped(HandleScope::new(isolate));
            let result = Factory::NewJSArrayBufferAndBackingStore(
                Isolate::factory(isolate),
                kWasmPageSize,
                StrongAlias::<InitializedFlagTag, bool>::base_new_T_68e01(true),
                allocation_type::kYoung,
            );
            let buffer = result.ToHandleChecked();
            // Embedder requests contents.
            let mut external =
                ManuallyExternalizedBuffer::new(DirectHandle::<JSArrayBuffer>::internal_new_T_674_f08ef(buffer));
            let _external = rt::guard(&raw mut external);
            JSArrayBuffer::Detach(
                DirectHandle::<JSArrayBuffer>::internal_new_T_674_f08ef(buffer),
                false,
                DirectHandle::<Object>::new(),
            )
            .Check();
            rt::check!(
                JSArrayBuffer::was_detached(buffer.internal_op_arrow_const_e867b().op_arrow()),
                V8_Fatal,
                c"buffer->was_detached()"
            );
            // Make sure we can write to the buffer without crashing
            let int_buffer = ManuallyExternalizedBuffer::backing_store(&raw mut external) as *mut u32;
            *int_buffer.add(0) = 0;
            // Embedder frees contents.
        }
        TestWithHeapInternals::InvokeMemoryReducingMajorGCs(this as *mut TestWithHeapInternals);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmBackingStoreTest::ctor(this as *mut WasmBackingStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Detach_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Detach_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Detach_Test_test_info_() {
    *WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Detach_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c166_9bb91e51747cc166);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBackingStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_WasmModule_Buffer_Externalized_Detach".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/backing-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    19,
                );
                t_2.live()
            },
            GetTypeId_WasmBackingStoreTest(),
            SuiteApiResolver::<WasmBackingStoreTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/backing-store-unittest.cc".as_ptr(),
                19,
            ),
            SuiteApiResolver::<WasmBackingStoreTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/backing-store-unittest.cc".as_ptr(),
                19,
            ),
            __Cr_unique_ptr_c166_9bb91e51747cc166::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Detach_Test>,
                >(TestFactoryImpl::<
                    WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Detach_Test,
                >::internal_new_fa8ff());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Detach_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmBackingStoreTest::dtor(this as *mut WasmBackingStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree_Test {
    pub base: WasmBackingStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree_Test),
    pub delete: unsafe fn(*mut WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree_Test),
    pub SetUp: unsafe fn(*mut WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree_Test),
    pub TearDown: unsafe fn(*mut WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree_Test),
    pub TestBody: unsafe fn(*mut WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree_Test),
    pub Setup: unsafe fn(
        *mut WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree_Test_vtable {
        destroy: WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree_Test::dtor,
        delete: |p0| unsafe {
            WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            // Regression test for https://crbug.com/813876
            let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            );
            let _scope = rt::scoped(HandleScope::new(isolate));
            let result = WasmMemoryObject::New(
                isolate,
                1,
                1,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                address_type::kI32,
                MaybeDirectHandle::<Map>::new(),
            );
            let memory_object = result.ToHandleChecked();
            let buffer = WasmMemoryObject::GetArrayBuffer(isolate, memory_object);
            {
                // Embedder requests contents.
                let _external = rt::scoped(ManuallyExternalizedBuffer::new(buffer));
                // Growing (even by 0) detaches the old buffer.
                WasmMemoryObject::Grow(isolate, memory_object, 0, grow_mode::kGrowBy);
                rt::check!(
                    JSArrayBuffer::was_detached(buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"buffer->was_detached()"
                );
                // Embedder frees contents.
            }
            // Make sure the memory object has a new buffer that can be written to.
            let int_buffer = BackingStore::buffer_start(CppGCManaged_Ptr::<BackingStore>::op_arrow(
                &mut rt::scoped(WasmMemoryObject::backing_store(
                    memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
            )) as *mut u32;
            *int_buffer.add(0) = 0;
        }
        TestWithHeapInternals::InvokeMemoryReducingMajorGCs(this as *mut TestWithHeapInternals);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmBackingStoreTest::ctor(this as *mut WasmBackingStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }
}

pub static WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree_Test_test_info_() {
    *WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dd26);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBackingStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/backing-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    46,
                );
                t_2.live()
            },
            GetTypeId_WasmBackingStoreTest(),
            SuiteApiResolver::<WasmBackingStoreTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/backing-store-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver::<WasmBackingStoreTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/backing-store-unittest.cc".as_ptr(),
                46,
            ),
            unique_ptr_dd26::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree_Test,
                    >,
                >(TestFactoryImpl::<
                    WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree_Test,
                >::internal_new_e5ce6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBackingStoreTest_Run_WasmModule_Buffer_Externalized_Regression_UseAfterFree_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmBackingStoreTest::dtor(this as *mut WasmBackingStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBackingStoreTest_BackingStore_Reclaim_Test {
    pub base: WasmBackingStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBackingStoreTest_BackingStore_Reclaim_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBackingStoreTest_BackingStore_Reclaim_Test),
    pub delete: unsafe fn(*mut WasmBackingStoreTest_BackingStore_Reclaim_Test),
    pub SetUp: unsafe fn(*mut WasmBackingStoreTest_BackingStore_Reclaim_Test),
    pub TearDown: unsafe fn(*mut WasmBackingStoreTest_BackingStore_Reclaim_Test),
    pub TestBody: unsafe fn(*mut WasmBackingStoreTest_BackingStore_Reclaim_Test),
    pub Setup:
        unsafe fn(*mut WasmBackingStoreTest_BackingStore_Reclaim_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBackingStoreTest_BackingStore_Reclaim_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBackingStoreTest_BackingStore_Reclaim_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBackingStoreTest_BackingStore_Reclaim_Test_vtable {
        destroy: WasmBackingStoreTest_BackingStore_Reclaim_Test::dtor,
        delete: |p0| unsafe {
            WasmBackingStoreTest_BackingStore_Reclaim_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBackingStoreTest_BackingStore_Reclaim_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBackingStoreTest_BackingStore_Reclaim_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Make sure we can allocate memories without running out of address space.
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        for _ in 0..256i32 {
            let mut backing_store = BackingStore::AllocateWasmMemory(
                isolate,
                1,
                1,
                wasm_memory_flag::kWasmMemory32,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
            let _backing_store = rt::guard(&raw mut backing_store);
            rt::check!(backing_store.to_bool(), V8_Fatal, c"backing_store");
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmBackingStoreTest::ctor(this as *mut WasmBackingStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmBackingStoreTest_BackingStore_Reclaim_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmBackingStoreTest_BackingStore_Reclaim_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmBackingStoreTest_BackingStore_Reclaim_Test_test_info_() {
    *WasmBackingStoreTest_BackingStore_Reclaim_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_08bc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBackingStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BackingStore_Reclaim".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/backing-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    77,
                );
                t_2.live()
            },
            GetTypeId_WasmBackingStoreTest(),
            SuiteApiResolver::<WasmBackingStoreTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/backing-store-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver::<WasmBackingStoreTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/backing-store-unittest.cc".as_ptr(),
                77,
            ),
            unique_ptr_08bc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmBackingStoreTest_BackingStore_Reclaim_Test>>(
                    TestFactoryImpl::<WasmBackingStoreTest_BackingStore_Reclaim_Test>::internal_new_da8d7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBackingStoreTest_BackingStore_Reclaim_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmBackingStoreTest::dtor(this as *mut WasmBackingStoreTest); }
}
