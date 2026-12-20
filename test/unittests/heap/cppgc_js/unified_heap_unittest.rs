// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc-js/unified-heap-unittest.cc

use crate::include::cppgc::allocation::AdditionalBytes;
use crate::include::cppgc::common::embedder_stack_state;
use crate::include::cppgc::custom_space::{CustomSpace, CustomSpaceIndex};
use crate::include::cppgc::heap::heap_sweeping_type;
use crate::include::cppgc::internal::pointer_policies::{StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::testing::StandaloneTestingHeap;
use crate::include::cppgc::visitor::Visitor;
use crate::include::libplatform::libplatform::message_loop_behavior;
use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_cppgc::{CppHeap, CppHeapCreateParams, CustomSpaceStatisticsReceiver};
use crate::include::v8_internal::{KB, ValueHelper};
use crate::include::v8_isolate::{Isolate, Isolate_Scope};
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_locker::Locker;
use crate::include::v8_object::{Object, Private};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{Primitive, String_, Undefined, new_string_type};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::{BasicTracedReference, TracedReference, TracedReferenceBase};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_016d_8016d, __Cr_unique_ptr_2ed5_e2ed5, __Cr_unique_ptr_4138_b4138, __Cr_unique_ptr_57da_757da,
    __Cr_unique_ptr_8378_d8378, __Cr_unique_ptr_CppHeap_ec652, __Cr_unique_ptr_b264_ab264, __Cr_unique_ptr_c033_6c033,
    make_unique_T_712, unique_ptr_096c, unique_ptr_0a29, unique_ptr_0a5e, unique_ptr_0c4d, unique_ptr_26ca,
    unique_ptr_2b97, unique_ptr_2c71, unique_ptr_469e, unique_ptr_91d6, unique_ptr_CustomSpaceStatisticsReceiver,
    unique_ptr_StatisticsReceiver, unique_ptr_b94a, unique_ptr_c812, unique_ptr_d56c, unique_ptr_e7d9, unique_ptr_e99d,
    unique_ptr_fa94,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_CustomSpaceIndex, vector_unique_ptr_CustomSpaceBase};
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::{PerformHeapLimitCheckTag, PerformIneffectiveMarkCompactCheckTag};
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpNEImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{NEW_SPACE, OLD_SPACE, garbage_collection_reason, kGlobalHandleZapValue};
use crate::src::flags::flags::{FlagValue, FlagValues, v8_flags};
use crate::src::handles::handles::{DirectHandle, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::object_allocator::{AllocationHandle, ObjectAllocator};
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::src::heap::factory::Factory;
use crate::src::heap::gc_tracer::GCTracer;
use crate::src::heap::heap::{
    DisableConservativeStackScanningScopeForTesting, EmbedderStackStateScope, Heap, complete_sweeping_reason,
    embedder_stack_state_origin, heap_sweeping_forced_finalization_mode,
};
use crate::src::heap::heap_controller::HeapLimits;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::PumpMessageLoop;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d1ea1;
use crate::src::objects::js_collection::{JSWeakCollection, JSWeakMap};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::tagged::Tagged_Object;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_39a8, MakeGarbageCollected_GCedWithHeapRef, MakeGarbageCollected_Wrappable_AdditionalBytes,
    MakeGarbageCollected_WrappedData_7edf, MakeGarbageCollected_c19f, MakeGarbageCollected_f146,
    cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_eef50,
    cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_f124e,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::make_unique_ThreadUsingV8Locker_0;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_2624d, __Cr_source_location___impl_value_37657,
    __Cr_source_location___impl_value_422cc, __Cr_source_location___impl_value_6e9a9,
    __Cr_source_location___impl_value_816db, __Cr_source_location___impl_value_92882,
    __Cr_source_location___impl_value_94a51, __Cr_source_location___impl_value_bc386,
    __Cr_source_location___impl_value_d42f9, __Cr_source_location___impl_value_d4410,
    __Cr_source_location___impl_value_fa169,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperGT_i32_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_0f11, GetTypeId_TestWithHeapInternals, GetTypeId_UnifiedHeapTest, GetTypeId_b163, GetTypeId_b605,
    GetTypeId_f049,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_utils::{
    WithUnifiedHeap, WithUnifiedHeap_2329, WithUnifiedHeap_8bcf, WrapperHelper,
};
use crate::test_::unittests::heap::heap_utils::{
    InvokeMajorGC, IsNewObjectInCorrectGeneration, ManualGCScope, TestWithHeapInternals, WithCppHeap, WithHeapInternals,
};
use crate::test_::unittests::test_utils::{
    IsolateWrapper, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
    WithInternalIsolateMixin_4ce3, WithIsolateMixin, WithIsolateMixin_WithCppHeap_TestWithPlatform,
    WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolver_UnifiedHeapTest, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Wrappable {
    pub wrapper_: TracedReference<Object>,
}

impl Wrappable {
    #[inline]
    pub unsafe fn new() -> Self { Self { wrapper_: TracedReference::<Object>::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *Wrappable_destructor_callcount.p() = (*Wrappable_destructor_callcount.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_172::<Object>(visitor, &raw const (*this).wrapper_);
    }
}

pub static Wrappable_destructor_callcount: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_OnlyGC_Test {
    pub base: WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_OnlyGC_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTest_OnlyGC_Test),
    pub delete: unsafe fn(*mut UnifiedHeapTest_OnlyGC_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapTest_OnlyGC_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapTest_OnlyGC_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapTest_OnlyGC_Test),
    pub Setup: unsafe fn(*mut UnifiedHeapTest_OnlyGC_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapTest_OnlyGC_Test_VTABLE: rt::Const<(rt::VTable<UnifiedHeapTest_OnlyGC_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnifiedHeapTest_OnlyGC_Test_vtable {
            destroy: UnifiedHeapTest_OnlyGC_Test::dtor,
            delete: |p0| unsafe {
                UnifiedHeapTest_OnlyGC_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: UnifiedHeapTest_OnlyGC_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl UnifiedHeapTest_OnlyGC_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectGarbageWithEmbedderStack(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            heap_sweeping_type::kAtomic,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_ctor_f1083(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
        *(this as *mut *const rt::Table) = &raw const UnifiedHeapTest_OnlyGC_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapTest_OnlyGC_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapTest_OnlyGC_Test_test_info_() {
    *UnifiedHeapTest_OnlyGC_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c033_6c033);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OnlyGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    61,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapTest(),
            SuiteApiResolver_UnifiedHeapTest::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                61,
            ),
            SuiteApiResolver_UnifiedHeapTest::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                61,
            ),
            __Cr_unique_ptr_c033_6c033::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapTest_OnlyGC_Test>>(TestFactoryImpl::<
                    UnifiedHeapTest_OnlyGC_Test,
                >::internal_new_07acf(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapTest_OnlyGC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_dtor_17a71(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_FindingV8ToCppReference_Test {
    pub base: WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_FindingV8ToCppReference_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTest_FindingV8ToCppReference_Test),
    pub delete: unsafe fn(*mut UnifiedHeapTest_FindingV8ToCppReference_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapTest_FindingV8ToCppReference_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapTest_FindingV8ToCppReference_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapTest_FindingV8ToCppReference_Test),
    pub Setup: unsafe fn(*mut UnifiedHeapTest_FindingV8ToCppReference_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapTest_FindingV8ToCppReference_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTest_FindingV8ToCppReference_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTest_FindingV8ToCppReference_Test_vtable {
        destroy: UnifiedHeapTest_FindingV8ToCppReference_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapTest_FindingV8ToCppReference_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapTest_FindingV8ToCppReference_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapTest_FindingV8ToCppReference_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let wrappable_object = cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_f124e(WithUnifiedHeap::<
            WithContextMixin<TestWithHeapInternals>,
        >::allocation_handle(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        ));
        let api_object = WrapperHelper::CreateWrapper(
            Isolate::GetCurrentContext(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )),
            wrappable_object as *mut rt::c_void,
            std::ptr::null::<i8>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(api_object.base.base.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        68,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"api_object.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // With direct locals, api_object may be invalid after a stackless GC.
        let handle_api_object =
            Utils::OpenIndirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const api_object), false);
        *Wrappable_destructor_callcount.p() = 0;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &0,
                Wrappable_destructor_callcount.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectGarbageWithoutEmbedderStack(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            heap_sweeping_type::kAtomic,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &0,
                Wrappable_destructor_callcount.p(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        WrapperHelper::ResetWrappableConnection(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            Utils::ToLocal_Handle_JSReceiver(handle_api_object),
        );
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectGarbageWithoutEmbedderStack(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            heap_sweeping_type::kAtomic,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &1,
                Wrappable_destructor_callcount.p(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_ctor_f1083(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapTest_FindingV8ToCppReference_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapTest_FindingV8ToCppReference_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapTest_FindingV8ToCppReference_Test_test_info_() {
    *UnifiedHeapTest_FindingV8ToCppReference_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d56c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FindingV8ToCppReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    63,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapTest(),
            SuiteApiResolver_UnifiedHeapTest::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                63,
            ),
            SuiteApiResolver_UnifiedHeapTest::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                63,
            ),
            unique_ptr_d56c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapTest_FindingV8ToCppReference_Test>>(
                    TestFactoryImpl::<UnifiedHeapTest_FindingV8ToCppReference_Test>::internal_new_a1192(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapTest_FindingV8ToCppReference_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_dtor_17a71(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_WriteBarrierV8ToCppReference_Test {
    pub base: WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_WriteBarrierV8ToCppReference_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTest_WriteBarrierV8ToCppReference_Test),
    pub delete: unsafe fn(*mut UnifiedHeapTest_WriteBarrierV8ToCppReference_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapTest_WriteBarrierV8ToCppReference_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapTest_WriteBarrierV8ToCppReference_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapTest_WriteBarrierV8ToCppReference_Test),
    pub Setup:
        unsafe fn(*mut UnifiedHeapTest_WriteBarrierV8ToCppReference_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapTest_WriteBarrierV8ToCppReference_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTest_WriteBarrierV8ToCppReference_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTest_WriteBarrierV8ToCppReference_Test_vtable {
        destroy: UnifiedHeapTest_WriteBarrierV8ToCppReference_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapTest_WriteBarrierV8ToCppReference_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapTest_WriteBarrierV8ToCppReference_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapTest_WriteBarrierV8ToCppReference_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        let wrappable = cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_f124e(WithUnifiedHeap::<
            WithContextMixin<TestWithHeapInternals>,
        >::allocation_handle(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        )) as *mut rt::c_void;
        let api_object = WrapperHelper::CreateWrapper(
            Isolate::GetCurrentContext(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null::<i8>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(api_object.base.base.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        87,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"api_object.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // With direct locals, api_object may be invalid after a stackless GC.
        let handle_api_object =
            Utils::OpenIndirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const api_object), false);
        // Create an additional Global that gets picked up by the incremetnal marker
        // as root.
        let _global = rt::scoped(Global::<Object>::new_Isolate_ptr_T_367(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            api_object,
        ));
        *Wrappable_destructor_callcount.p() = 0;
        WrapperHelper::ResetWrappableConnection(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            api_object,
        );
        TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
        WrapperHelper::SetWrappableConnection(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            Utils::ToLocal_Handle_JSReceiver(handle_api_object),
            wrappable,
        );
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectGarbageWithoutEmbedderStack(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            heap_sweeping_type::kAtomic,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &0,
                Wrappable_destructor_callcount.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_ctor_f1083(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapTest_WriteBarrierV8ToCppReference_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapTest_WriteBarrierV8ToCppReference_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapTest_WriteBarrierV8ToCppReference_Test_test_info_() {
    *UnifiedHeapTest_WriteBarrierV8ToCppReference_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b94a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WriteBarrierV8ToCppReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    81,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapTest(),
            SuiteApiResolver_UnifiedHeapTest::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver_UnifiedHeapTest::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                81,
            ),
            unique_ptr_b94a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapTest_WriteBarrierV8ToCppReference_Test>>(
                    TestFactoryImpl::<UnifiedHeapTest_WriteBarrierV8ToCppReference_Test>::internal_new_406f8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapTest_WriteBarrierV8ToCppReference_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_dtor_17a71(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_TracedReferenceRetainsFromStack_Test {
    pub base: WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_TracedReferenceRetainsFromStack_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTest_TracedReferenceRetainsFromStack_Test),
    pub delete: unsafe fn(*mut UnifiedHeapTest_TracedReferenceRetainsFromStack_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapTest_TracedReferenceRetainsFromStack_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapTest_TracedReferenceRetainsFromStack_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapTest_TracedReferenceRetainsFromStack_Test),
    pub Setup:
        unsafe fn(*mut UnifiedHeapTest_TracedReferenceRetainsFromStack_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapTest_TracedReferenceRetainsFromStack_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTest_TracedReferenceRetainsFromStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTest_TracedReferenceRetainsFromStack_Test_vtable {
        destroy: UnifiedHeapTest_TracedReferenceRetainsFromStack_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapTest_TracedReferenceRetainsFromStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapTest_TracedReferenceRetainsFromStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapTest_TracedReferenceRetainsFromStack_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut holder = TracedReference::<Object>::new();
        {
            let _inner_handle_scope =
                rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )));
            let local = Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Value::IsObject(Local::<Object>::op_arrow(
                        &raw const local,
                    )
                        as *const Value)),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                                __size_: 59,
                                _of: std::marker::PhantomData,
                            },
                            141,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"local->IsObject()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            TracedReference::<Object>::v8_Reset_Isolate_ptr_T_358_bf12d(
                &raw mut holder,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &raw const local,
            );
        }
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectGarbageWithEmbedderStack(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            heap_sweeping_type::kAtomic,
        );
        let local = BasicTracedReference::<Object>::Get(
            &raw const holder.base,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsObject(Local::<Object>::op_arrow(
                    &raw const local,
                ) as *const Value)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        146,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"local->IsObject()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_ctor_f1083(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapTest_TracedReferenceRetainsFromStack_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapTest_TracedReferenceRetainsFromStack_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapTest_TracedReferenceRetainsFromStack_Test_test_info_() {
    *UnifiedHeapTest_TracedReferenceRetainsFromStack_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4138_b4138);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TracedReferenceRetainsFromStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    136,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapTest(),
            SuiteApiResolver_UnifiedHeapTest::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                136,
            ),
            SuiteApiResolver_UnifiedHeapTest::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                136,
            ),
            __Cr_unique_ptr_4138_b4138::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapTest_TracedReferenceRetainsFromStack_Test>>(
                    TestFactoryImpl::<UnifiedHeapTest_TracedReferenceRetainsFromStack_Test>::internal_new_b1145(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapTest_TracedReferenceRetainsFromStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_dtor_17a71(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform {
    pub base: WithDefaultPlatformMixin<Test>,
    pub weak_holder_: BasicPersistent<Wrappable, WeakPersistentPolicy>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform_vtable {
    pub destroy: unsafe fn(*mut WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform),
    pub delete: unsafe fn(*mut WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform),
    pub SetUp: unsafe fn(*mut WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform),
    pub TearDown: unsafe fn(*mut WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform),
    pub TestBody: unsafe fn(*mut WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform),
    pub Setup: unsafe fn(
        *mut WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform_VTABLE: rt::Const<(
    rt::VTable<WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform_vtable {
        destroy: WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform::dtor,
        delete: |p0| unsafe {
            WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform_VTABLE.0.0.slots
                as *const rt::Table;
        BasicPersistent::<Wrappable, WeakPersistentPolicy>::internal_dtor_04591(&raw mut (*this).weak_holder_);
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).weak_holder_ =
            BasicPersistent::<Wrappable, WeakPersistentPolicy>::new(SourceLocation::Current(source_location {
                __ptr_: __Cr_source_location___impl_value_816db.p(),
            }));
        let mut heap = CppHeap::Create(
            V8::GetCurrentPlatform(),
            &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(vector_unique_ptr_CustomSpaceBase::new()).0)).0,
        );
        let _heap = rt::guard(&raw mut heap);
        let object = cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_f124e(CppHeap::GetAllocationHandle(
            heap.op_arrow(),
        ));
        {
            rt::temp!(t_1, BasicPersistent<Wrappable, WeakPersistentPolicy>);
            BasicPersistent::<Wrappable, WeakPersistentPolicy>::internal_ctor_Wrappable_ptr_SourceLocation_e7c1b(
                t_1.p(),
                object,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_92882.p() }),
            );
            BasicPersistent::<Wrappable, WeakPersistentPolicy>::internal_op_assign_T_4863d(
                &raw mut (*this).weak_holder_,
                t_1.live(),
            );
        }
        IsolateWrapper::set_cpp_heap_for_next_isolate(__Cr_unique_ptr_CppHeap_ec652::new(&raw mut heap));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestWithAllocationBeforeConfigureHeap_AllocationBeforeConfigureHeap_Test {
    pub base: WithUnifiedHeap_8bcf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestWithAllocationBeforeConfigureHeap_AllocationBeforeConfigureHeap_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTestWithAllocationBeforeConfigureHeap_AllocationBeforeConfigureHeap_Test),
    pub delete: unsafe fn(*mut UnifiedHeapTestWithAllocationBeforeConfigureHeap_AllocationBeforeConfigureHeap_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapTestWithAllocationBeforeConfigureHeap_AllocationBeforeConfigureHeap_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapTestWithAllocationBeforeConfigureHeap_AllocationBeforeConfigureHeap_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapTestWithAllocationBeforeConfigureHeap_AllocationBeforeConfigureHeap_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapTestWithAllocationBeforeConfigureHeap_AllocationBeforeConfigureHeap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapTestWithAllocationBeforeConfigureHeap_AllocationBeforeConfigureHeap_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTestWithAllocationBeforeConfigureHeap_AllocationBeforeConfigureHeap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTestWithAllocationBeforeConfigureHeap_AllocationBeforeConfigureHeap_Test_vtable {
        destroy: UnifiedHeapTestWithAllocationBeforeConfigureHeap_AllocationBeforeConfigureHeap_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapTestWithAllocationBeforeConfigureHeap_AllocationBeforeConfigureHeap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapTestWithAllocationBeforeConfigureHeap_AllocationBeforeConfigureHeap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapTestWithAllocationBeforeConfigureHeap_AllocationBeforeConfigureHeap_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let js_heap =
            crate::src::execution::isolate::Isolate::heap(WithInternalIsolateMixin_4ce3::isolate::<
                WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform,
                0,
            >(this as *const WithInternalIsolateMixin_4ce3));
        let cpp_heap = crate::src::heap::cppgc_js::cpp_heap::CppHeap::From(Heap::cpp_heap(
            crate::src::execution::isolate::Isolate::heap(WithInternalIsolateMixin_4ce3::isolate::<
                WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform,
                0,
            >(this as *const WithInternalIsolateMixin_4ce3)),
        ));
        rt::local!(weak_holder, BasicPersistent<Wrappable, WeakPersistentPolicy>);
        BasicPersistent::<Wrappable, WeakPersistentPolicy>::ctor(
            weak_holder,
            &raw mut (*(this as *mut WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform)).weak_holder_,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_94a51.p() }),
        );
        let _weak_holder = rt::guard(weak_holder);
        WithHeapInternals::<WithInternalIsolateMixin_4ce3>::InvokeMajorGC(
            this as *mut WithHeapInternals<WithInternalIsolateMixin_4ce3>,
        );
        Sweeper::FinishIfRunning(HeapBase::sweeper(crate::src::heap::cppgc_js::cpp_heap::CppHeap::AsBase(cpp_heap)));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_T_161_f3a39::<Wrappable, WeakPersistentPolicy>(
                    weak_holder,
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        182,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak_holder".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::local!(stack_scope, EmbedderStackStateScope);
            EmbedderStackStateScope::ctor(
                stack_scope,
                js_heap,
                embedder_stack_state_origin::kExplicitInvocation,
                embedder_stack_state::kNoHeapPointers,
            );
            let _stack_scope = rt::guard(stack_scope);
            WithHeapInternals::<WithInternalIsolateMixin_4ce3>::InvokeMajorGC(
                this as *mut WithHeapInternals<WithInternalIsolateMixin_4ce3>,
            );
            Sweeper::FinishIfRunning(HeapBase::sweeper(crate::src::heap::cppgc_js::cpp_heap::CppHeap::AsBase(
                cpp_heap,
            )));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_161_f3a39::<Wrappable, WeakPersistentPolicy>(
                        weak_holder,
                    ),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                                __size_: 59,
                                _of: std::marker::PhantomData,
                            },
                            190,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak_holder".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithUnifiedHeap_8bcf::internal_ctor_28f31(this as *mut WithUnifiedHeap_8bcf);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapTestWithAllocationBeforeConfigureHeap_AllocationBeforeConfigureHeap_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }
}

pub static UnifiedHeapTestWithAllocationBeforeConfigureHeap_AllocationBeforeConfigureHeap_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapTestWithAllocationBeforeConfigureHeap_AllocationBeforeConfigureHeap_Test_test_info_() {
    *UnifiedHeapTestWithAllocationBeforeConfigureHeap_AllocationBeforeConfigureHeap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_469e);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"UnifiedHeapTestWithAllocationBeforeConfigureHeap".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocationBeforeConfigureHeap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    175,
                );
                t_2.live()
            },
            GetTypeId_b163(),
            SuiteApiResolver::<WithUnifiedHeap_8bcf>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver::<WithUnifiedHeap_8bcf>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                175,
            ),
            unique_ptr_469e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        UnifiedHeapTestWithAllocationBeforeConfigureHeap_AllocationBeforeConfigureHeap_Test,
                    >,
                >(TestFactoryImpl::<
                    UnifiedHeapTestWithAllocationBeforeConfigureHeap_AllocationBeforeConfigureHeap_Test,
                >::internal_new_06d87());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapTestWithAllocationBeforeConfigureHeap_AllocationBeforeConfigureHeap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithUnifiedHeap_8bcf::internal_dtor_c6a4d(this as *mut WithUnifiedHeap_8bcf);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapDetachedTest_StandAloneCppGC_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapDetachedTest_StandAloneCppGC_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapDetachedTest_StandAloneCppGC_Test),
    pub delete: unsafe fn(*mut UnifiedHeapDetachedTest_StandAloneCppGC_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapDetachedTest_StandAloneCppGC_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapDetachedTest_StandAloneCppGC_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapDetachedTest_StandAloneCppGC_Test),
    pub Setup: unsafe fn(*mut UnifiedHeapDetachedTest_StandAloneCppGC_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapDetachedTest_StandAloneCppGC_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapDetachedTest_StandAloneCppGC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapDetachedTest_StandAloneCppGC_Test_vtable {
        destroy: UnifiedHeapDetachedTest_StandAloneCppGC_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapDetachedTest_StandAloneCppGC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapDetachedTest_StandAloneCppGC_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapDetachedTest_StandAloneCppGC_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Test ensures that stand-alone C++ GC are possible when using CppHeap. This
        // works even in the presence of wrappables using TracedReference as long
        // as the reference is empty.
        let mut heap = CppHeap::Create(
            V8::GetCurrentPlatform(),
            &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(vector_unique_ptr_CustomSpaceBase::new()).0)).0,
        );
        let _heap = rt::guard(&raw mut heap);
        let object = cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_f124e(CppHeap::GetAllocationHandle(
            heap.op_arrow(),
        ));
        rt::local!(weak_holder, BasicPersistent<Wrappable, WeakPersistentPolicy>);
        BasicPersistent::<Wrappable, WeakPersistentPolicy>::internal_ctor_Wrappable_ptr_SourceLocation_e7c1b(
            weak_holder,
            object,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fa169.p() }),
        );
        let _weak_holder = rt::guard(weak_holder);
        CppHeap::EnableDetachedGarbageCollectionsForTesting(heap.op_arrow());
        CppHeap::CollectGarbageForTesting(heap.op_arrow(), embedder_stack_state::kMayContainHeapPointers);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_T_161_f3a39::<Wrappable, WeakPersistentPolicy>(
                    weak_holder,
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        208,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak_holder".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        CppHeap::CollectGarbageForTesting(heap.op_arrow(), embedder_stack_state::kNoHeapPointers);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_T_161_f3a39::<Wrappable, WeakPersistentPolicy>(
                    weak_holder,
                ),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        213,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak_holder".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapDetachedTest_StandAloneCppGC_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapDetachedTest_StandAloneCppGC_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapDetachedTest_StandAloneCppGC_Test_test_info_() {
    *UnifiedHeapDetachedTest_StandAloneCppGC_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_26ca);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapDetachedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StandAloneCppGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    194,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                194,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                194,
            ),
            unique_ptr_26ca::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapDetachedTest_StandAloneCppGC_Test>>(
                    TestFactoryImpl::<UnifiedHeapDetachedTest_StandAloneCppGC_Test>::internal_new_2f088(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapDetachedTest_StandAloneCppGC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapDetachedTest_StandaloneTestingHeap_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapDetachedTest_StandaloneTestingHeap_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapDetachedTest_StandaloneTestingHeap_Test),
    pub delete: unsafe fn(*mut UnifiedHeapDetachedTest_StandaloneTestingHeap_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapDetachedTest_StandaloneTestingHeap_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapDetachedTest_StandaloneTestingHeap_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapDetachedTest_StandaloneTestingHeap_Test),
    pub Setup:
        unsafe fn(*mut UnifiedHeapDetachedTest_StandaloneTestingHeap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapDetachedTest_StandaloneTestingHeap_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapDetachedTest_StandaloneTestingHeap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapDetachedTest_StandaloneTestingHeap_Test_vtable {
        destroy: UnifiedHeapDetachedTest_StandaloneTestingHeap_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapDetachedTest_StandaloneTestingHeap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapDetachedTest_StandaloneTestingHeap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapDetachedTest_StandaloneTestingHeap_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Perform garbage collection through the StandaloneTestingHeap API.
        let mut cpp_heap = CppHeap::Create(
            V8::GetCurrentPlatform(),
            &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(vector_unique_ptr_CustomSpaceBase::new()).0)).0,
        );
        let _cpp_heap = rt::guard(&raw mut cpp_heap);
        CppHeap::EnableDetachedGarbageCollectionsForTesting(cpp_heap.op_arrow());
        rt::local!(heap, StandaloneTestingHeap);
        StandaloneTestingHeap::ctor(heap, CppHeap::GetHeapHandle(cpp_heap.op_arrow()));
        StandaloneTestingHeap::StartGarbageCollection(heap);
        StandaloneTestingHeap::PerformMarkingStep(heap, embedder_stack_state::kNoHeapPointers);
        StandaloneTestingHeap::FinalizeGarbageCollection(heap, embedder_stack_state::kNoHeapPointers);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapDetachedTest_StandaloneTestingHeap_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapDetachedTest_StandaloneTestingHeap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapDetachedTest_StandaloneTestingHeap_Test_test_info_() {
    *UnifiedHeapDetachedTest_StandaloneTestingHeap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e7d9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapDetachedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StandaloneTestingHeap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    217,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                217,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                217,
            ),
            unique_ptr_e7d9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapDetachedTest_StandaloneTestingHeap_Test>>(
                    TestFactoryImpl::<UnifiedHeapDetachedTest_StandaloneTestingHeap_Test>::internal_new_50aba(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapDetachedTest_StandaloneTestingHeap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpaceForTest {
    pub base: CustomSpace<CustomSpaceForTest>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpaceForTest_vtable {
    pub destroy: unsafe fn(*mut CustomSpaceForTest),
    pub delete: unsafe fn(*mut CustomSpaceForTest),
    pub GetCustomSpaceIndex: unsafe fn(*const CustomSpaceForTest) -> CustomSpaceIndex,
    pub IsCompactable: unsafe fn(*const CustomSpaceForTest) -> bool,
}

pub static CustomSpaceForTest_VTABLE: rt::Const<(rt::VTable<CustomSpaceForTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CustomSpaceForTest_vtable {
            destroy: CustomSpaceForTest::dtor,
            delete: |p0| unsafe {
                CustomSpaceForTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCustomSpaceIndex: |p0| unsafe {
                CustomSpace::<CustomSpaceForTest>::cppgc_GetCustomSpaceIndex_const_e5f32(
                    p0 as *const CustomSpace<CustomSpaceForTest>,
                )
            },
            IsCompactable: |p0| unsafe {
                CustomSpace::<CustomSpaceForTest>::cppgc_IsCompactable_const_e2874(
                    p0 as *const CustomSpace<CustomSpaceForTest>,
                )
            },
        },
    },));

impl CustomSpaceForTest {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::cppgc_new_11626() };
        this.base.base.vptr = &raw const CustomSpaceForTest_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CustomSpace::<Self>::cppgc_dtor_02820(this as *mut CustomSpace<Self>); }

    pub const kSpaceIndex: usize = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatisticsReceiver {
    pub base: CustomSpaceStatisticsReceiver,
    pub expected_space_index_: CustomSpaceIndex,
    pub expected_bytes_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatisticsReceiver_vtable {
    pub destroy: unsafe fn(*mut StatisticsReceiver),
    pub delete: unsafe fn(*mut StatisticsReceiver),
    pub AllocatedBytes: unsafe fn(*mut StatisticsReceiver, usize, usize),
}

pub static StatisticsReceiver_VTABLE: rt::Const<(rt::VTable<StatisticsReceiver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StatisticsReceiver_vtable {
            destroy: StatisticsReceiver::dtor,
            delete: |p0| unsafe {
                StatisticsReceiver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            AllocatedBytes: |p0, p1, p2| unsafe { StatisticsReceiver::AllocatedBytes(p0, rt::same_bytes(p1), p2) },
        },
    },));

impl StatisticsReceiver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CustomSpaceStatisticsReceiver::dtor(this as *mut CustomSpaceStatisticsReceiver);
    }

    #[inline]
    pub unsafe fn new(space_index: CustomSpaceIndex, bytes: usize) -> Self {
        let mut this = Self {
            base: CustomSpaceStatisticsReceiver::new(),
            expected_space_index_: space_index,
            expected_bytes_: bytes,
        };
        this.base.vptr = &raw const StatisticsReceiver_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn AllocatedBytes(this: *mut Self, space_index: CustomSpaceIndex, bytes: usize) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_space_index_.value".as_ptr(),
                c"space_index.value".as_ptr(),
                &raw const (*this).expected_space_index_.value,
                &raw const space_index.value,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        253,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_bytes_".as_ptr(),
                c"bytes".as_ptr(),
                &raw const (*this).expected_bytes_,
                &raw const bytes,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        254,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        *StatisticsReceiver_num_calls_.p() = (*StatisticsReceiver_num_calls_.p()).wrapping_add(1);
    }
}

pub static StatisticsReceiver_num_calls_: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub data_: [i8; KB as usize],
}

impl GCed {
    #[inline]
    pub unsafe fn GetAllocatedSize() -> usize { size_of::<Self>() + size_of::<HeapObjectHeader>() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeapWithCustomSpace_TestWithPlatform {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeapWithCustomSpace_TestWithPlatform_vtable {
    pub destroy: unsafe fn(*mut WithCppHeapWithCustomSpace_TestWithPlatform),
    pub delete: unsafe fn(*mut WithCppHeapWithCustomSpace_TestWithPlatform),
    pub SetUp: unsafe fn(*mut WithCppHeapWithCustomSpace_TestWithPlatform),
    pub TearDown: unsafe fn(*mut WithCppHeapWithCustomSpace_TestWithPlatform),
    pub TestBody: unsafe fn(*mut WithCppHeapWithCustomSpace_TestWithPlatform),
    pub Setup: unsafe fn(*mut WithCppHeapWithCustomSpace_TestWithPlatform) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithCppHeapWithCustomSpace_TestWithPlatform_VTABLE: rt::Const<(
    rt::VTable<WithCppHeapWithCustomSpace_TestWithPlatform_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithCppHeapWithCustomSpace_TestWithPlatform_vtable {
        destroy: WithCppHeapWithCustomSpace_TestWithPlatform::dtor,
        delete: |p0| unsafe {
            WithCppHeapWithCustomSpace_TestWithPlatform::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithCppHeapWithCustomSpace_TestWithPlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }

    #[inline]
    pub unsafe fn GetCustomSpaces(ret: *mut vector_unique_ptr_CustomSpaceBase) {
        *ret = vector_unique_ptr_CustomSpaceBase::new();
        let _custom_spaces = rt::guard(ret);
        vector_unique_ptr_CustomSpaceBase::emplace_back_unique_ptr_CustomSpaceForTest(
            ret,
            &mut rt::scoped(make_unique_T_712::<CustomSpaceForTest>(CustomSpaceForTest::new())).0,
        );
        core::mem::forget(_custom_spaces);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const WithCppHeapWithCustomSpace_TestWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, vector_unique_ptr_CustomSpaceBase);
            rt::temp!(t_2, CppHeapCreateParams);
            IsolateWrapper::set_cpp_heap_for_next_isolate(CppHeap::Create(V8::GetCurrentPlatform(), {
                Self::GetCustomSpaces(t_1.p());
                *t_2.p() = CppHeapCreateParams::new(t_1.live());
                t_2.live()
            }));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapWithCustomSpaceTest_CollectCustomSpaceStatisticsAtLastGC_Test {
    pub base: WithUnifiedHeap_2329,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapWithCustomSpaceTest_CollectCustomSpaceStatisticsAtLastGC_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapWithCustomSpaceTest_CollectCustomSpaceStatisticsAtLastGC_Test),
    pub delete: unsafe fn(*mut UnifiedHeapWithCustomSpaceTest_CollectCustomSpaceStatisticsAtLastGC_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapWithCustomSpaceTest_CollectCustomSpaceStatisticsAtLastGC_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapWithCustomSpaceTest_CollectCustomSpaceStatisticsAtLastGC_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapWithCustomSpaceTest_CollectCustomSpaceStatisticsAtLastGC_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapWithCustomSpaceTest_CollectCustomSpaceStatisticsAtLastGC_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapWithCustomSpaceTest_CollectCustomSpaceStatisticsAtLastGC_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapWithCustomSpaceTest_CollectCustomSpaceStatisticsAtLastGC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapWithCustomSpaceTest_CollectCustomSpaceStatisticsAtLastGC_Test_vtable {
        destroy: UnifiedHeapWithCustomSpaceTest_CollectCustomSpaceStatisticsAtLastGC_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapWithCustomSpaceTest_CollectCustomSpaceStatisticsAtLastGC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapWithCustomSpaceTest_CollectCustomSpaceStatisticsAtLastGC_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapWithCustomSpaceTest_CollectCustomSpaceStatisticsAtLastGC_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        *StatisticsReceiver_num_calls_.p() = 0;
        // Initial state.
        {
            let mut t_2 = rt::room!([CustomSpaceIndex; 1]);
            rt::temp!(t_1, vector_CustomSpaceIndex);
            rt::temp!(t_3, unique_ptr_StatisticsReceiver);
            crate::src::heap::cppgc_js::cpp_heap::CppHeap::CollectCustomSpaceStatisticsAtLastGC(
                WithUnifiedHeap_2329::cpp_heap(this as *const WithUnifiedHeap_2329),
                {
                    vector_CustomSpaceIndex::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<CustomSpaceIndex> {
                            __begin_: {
                                t_2 = [CustomSpaceIndex::new(CustomSpaceForTest::kSpaceIndex)];
                                &raw const t_2
                            } as *const CustomSpaceIndex,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                },
                unique_ptr_CustomSpaceStatisticsReceiver::__Cr_new_T_192_5224d::<StatisticsReceiver>({
                    *t_3.p() = make_unique_T_712::<StatisticsReceiver>(StatisticsReceiver::new(
                        CustomSpaceIndex::new(CustomSpaceForTest::kSpaceIndex),
                        0,
                    ));
                    t_3.live()
                }),
            );
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"StatisticsReceiver::num_calls_".as_ptr(),
                &1,
                StatisticsReceiver_num_calls_.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        330,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // State unpdated only after GC.
        rt::local!(live_obj, BasicPersistent<GCed, StrongPersistentPolicy>);
        BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_d86ed(
            live_obj,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_eef50(WithUnifiedHeap_2329::allocation_handle(
                this as *mut WithUnifiedHeap_2329,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d4410.p() }),
        );
        let _live_obj = rt::guard(live_obj);
        cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_eef50(WithUnifiedHeap_2329::allocation_handle(
            this as *mut WithUnifiedHeap_2329,
        ));
        {
            let mut t_8 = rt::room!([CustomSpaceIndex; 1]);
            rt::temp!(t_7, vector_CustomSpaceIndex);
            rt::temp!(t_9, unique_ptr_StatisticsReceiver);
            crate::src::heap::cppgc_js::cpp_heap::CppHeap::CollectCustomSpaceStatisticsAtLastGC(
                WithUnifiedHeap_2329::cpp_heap(this as *const WithUnifiedHeap_2329),
                {
                    vector_CustomSpaceIndex::__Cr_ctor_T_494ed(
                        t_7.p(),
                        initializer_list::<CustomSpaceIndex> {
                            __begin_: {
                                t_8 = [CustomSpaceIndex::new(CustomSpaceForTest::kSpaceIndex)];
                                &raw const t_8
                            } as *const CustomSpaceIndex,
                            __size_: 1,
                        },
                    );
                    t_7.live()
                },
                unique_ptr_CustomSpaceStatisticsReceiver::__Cr_new_T_192_5224d::<StatisticsReceiver>({
                    *t_9.p() = make_unique_T_712::<StatisticsReceiver>(StatisticsReceiver::new(
                        CustomSpaceIndex::new(CustomSpaceForTest::kSpaceIndex),
                        0,
                    ));
                    t_9.live()
                }),
            );
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"StatisticsReceiver::num_calls_".as_ptr(),
                &2,
                StatisticsReceiver_num_calls_.p(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        339,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // Check state after GC.
        WithUnifiedHeap_2329::CollectGarbageWithoutEmbedderStack(
            this as *mut WithUnifiedHeap_2329,
            heap_sweeping_type::kAtomic,
        );
        {
            let mut t_14 = rt::room!([CustomSpaceIndex; 1]);
            rt::temp!(t_13, vector_CustomSpaceIndex);
            rt::temp!(t_15, unique_ptr_StatisticsReceiver);
            crate::src::heap::cppgc_js::cpp_heap::CppHeap::CollectCustomSpaceStatisticsAtLastGC(
                WithUnifiedHeap_2329::cpp_heap(this as *const WithUnifiedHeap_2329),
                {
                    vector_CustomSpaceIndex::__Cr_ctor_T_494ed(
                        t_13.p(),
                        initializer_list::<CustomSpaceIndex> {
                            __begin_: {
                                t_14 = [CustomSpaceIndex::new(CustomSpaceForTest::kSpaceIndex)];
                                &raw const t_14
                            } as *const CustomSpaceIndex,
                            __size_: 1,
                        },
                    );
                    t_13.live()
                },
                unique_ptr_CustomSpaceStatisticsReceiver::__Cr_new_T_192_5224d::<StatisticsReceiver>({
                    *t_15.p() = make_unique_T_712::<StatisticsReceiver>(StatisticsReceiver::new(
                        CustomSpaceIndex::new(CustomSpaceForTest::kSpaceIndex),
                        GCed::GetAllocatedSize(),
                    ));
                    t_15.live()
                }),
            );
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"StatisticsReceiver::num_calls_".as_ptr(),
                &3,
                StatisticsReceiver_num_calls_.p(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        346,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        // State callback delayed during sweeping.
        rt::local!(another_live_obj, BasicPersistent<GCed, StrongPersistentPolicy>);
        BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_d86ed(
            another_live_obj,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_eef50(WithUnifiedHeap_2329::allocation_handle(
                this as *mut WithUnifiedHeap_2329,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d42f9.p() }),
        );
        let _another_live_obj = rt::guard(another_live_obj);
        while PumpMessageLoop(
            V8::GetCurrentPlatform(),
            <WithIsolateMixin<WithCppHeapWithCustomSpace_TestWithPlatform>>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeapWithCustomSpace_TestWithPlatform>,
            ),
            message_loop_behavior::kDoNotWait,
        ) {
            // Empty the message loop to avoid finalizing garbage collections through
            // unrelated tasks.
        }
        WithUnifiedHeap_2329::CollectGarbageWithoutEmbedderStack(
            this as *mut WithUnifiedHeap_2329,
            heap_sweeping_type::kIncrementalAndConcurrent,
        );
        {
            let mut t_20 = rt::room!([CustomSpaceIndex; 1]);
            rt::temp!(t_19, vector_CustomSpaceIndex);
            rt::temp!(t_21, unique_ptr_StatisticsReceiver);
            crate::src::heap::cppgc_js::cpp_heap::CppHeap::CollectCustomSpaceStatisticsAtLastGC(
                WithUnifiedHeap_2329::cpp_heap(this as *const WithUnifiedHeap_2329),
                {
                    vector_CustomSpaceIndex::__Cr_ctor_T_494ed(
                        t_19.p(),
                        initializer_list::<CustomSpaceIndex> {
                            __begin_: {
                                t_20 = [CustomSpaceIndex::new(CustomSpaceForTest::kSpaceIndex)];
                                &raw const t_20
                            } as *const CustomSpaceIndex,
                            __size_: 1,
                        },
                    );
                    t_19.live()
                },
                unique_ptr_CustomSpaceStatisticsReceiver::__Cr_new_T_192_5224d::<StatisticsReceiver>({
                    *t_21.p() = make_unique_T_712::<StatisticsReceiver>(StatisticsReceiver::new(
                        CustomSpaceIndex::new(CustomSpaceForTest::kSpaceIndex),
                        2usize.wrapping_mul(GCed::GetAllocatedSize()),
                    ));
                    t_21.live()
                }),
            );
        }
        while PumpMessageLoop(
            V8::GetCurrentPlatform(),
            <WithIsolateMixin<WithCppHeapWithCustomSpace_TestWithPlatform>>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeapWithCustomSpace_TestWithPlatform>,
            ),
            message_loop_behavior::kWaitForWork,
        ) {
            if 3 < *StatisticsReceiver_num_calls_.p() {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Sweeper::IsSweepingInProgress(
                            HeapBase::sweeper(
                                WithUnifiedHeap_2329::cpp_heap(this as *const WithUnifiedHeap_2329) as *mut HeapBase
                            ),
                        )),
                        expected_result: false,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_22, Message);
                            rt::temp!(t_25, basic_string<i8>);
                            rt::temp!(t_24, AssertHelper);
                            Message::ctor(t_22.p());
                            let a_23 = t_22.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_24.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                                    __size_: 59,
                                    _of: std::marker::PhantomData,
                                },
                                368,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_25.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"cpp_heap().sweeper().IsSweepingInProgress()".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_25.live()
                                }),
                            );
                            AssertHelper::op_assign(t_24.live(), a_23);
                        }
                    }
                }
                break;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"StatisticsReceiver::num_calls_".as_ptr(),
                &4,
                StatisticsReceiver_num_calls_.p(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        372,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithUnifiedHeap_2329::internal_ctor_bb43b(this as *mut WithUnifiedHeap_2329);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapWithCustomSpaceTest_CollectCustomSpaceStatisticsAtLastGC_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnifiedHeapWithCustomSpaceTest_CollectCustomSpaceStatisticsAtLastGC_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapWithCustomSpaceTest_CollectCustomSpaceStatisticsAtLastGC_Test_test_info_() {
    *UnifiedHeapWithCustomSpaceTest_CollectCustomSpaceStatisticsAtLastGC_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fa94);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapWithCustomSpaceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CollectCustomSpaceStatisticsAtLastGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    323,
                );
                t_2.live()
            },
            GetTypeId_b605(),
            SuiteApiResolver::<WithUnifiedHeap_2329>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                323,
            ),
            SuiteApiResolver::<WithUnifiedHeap_2329>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                323,
            ),
            unique_ptr_fa94::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<UnifiedHeapWithCustomSpaceTest_CollectCustomSpaceStatisticsAtLastGC_Test>,
                >(TestFactoryImpl::<
                    UnifiedHeapWithCustomSpaceTest_CollectCustomSpaceStatisticsAtLastGC_Test,
                >::internal_new_56eeb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapWithCustomSpaceTest_CollectCustomSpaceStatisticsAtLastGC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithUnifiedHeap_2329::internal_dtor_8bba3(this as *mut WithUnifiedHeap_2329);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InConstructionObjectReferringToGlobalHandle {
    pub wrapper_: TracedReference<Object>,
}

impl InConstructionObjectReferringToGlobalHandle {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, wrapper: Local<Object>) {
        TracedReference::<Object>::ctor_Isolate_ptr(
            &raw mut (*this).wrapper_,
            Heap::isolate(heap) as *mut Isolate,
            wrapper,
        );
        Heap::CollectGarbage(
            heap,
            OLD_SPACE,
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
            StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
        );
        Heap::CollectGarbage(
            heap,
            OLD_SPACE,
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
            StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
        );
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_172::<Object>(visitor, &raw const (*this).wrapper_);
    }

    #[inline]
    pub unsafe fn GetWrapper(this: *mut Self) -> *mut TracedReference<Object> { &raw mut (*this).wrapper_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_InConstructionObjectReferringToGlobalHandle_Test {
    pub base: WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_InConstructionObjectReferringToGlobalHandle_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTest_InConstructionObjectReferringToGlobalHandle_Test),
    pub delete: unsafe fn(*mut UnifiedHeapTest_InConstructionObjectReferringToGlobalHandle_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapTest_InConstructionObjectReferringToGlobalHandle_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapTest_InConstructionObjectReferringToGlobalHandle_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapTest_InConstructionObjectReferringToGlobalHandle_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapTest_InConstructionObjectReferringToGlobalHandle_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapTest_InConstructionObjectReferringToGlobalHandle_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTest_InConstructionObjectReferringToGlobalHandle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTest_InConstructionObjectReferringToGlobalHandle_Test_vtable {
        destroy: UnifiedHeapTest_InConstructionObjectReferringToGlobalHandle_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapTest_InConstructionObjectReferringToGlobalHandle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapTest_InConstructionObjectReferringToGlobalHandle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapTest_InConstructionObjectReferringToGlobalHandle_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        )));
        {
            let _inner_handle_scope =
                rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )));
            let mut local = Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ));
            let cpp_obj = MakeGarbageCollected_c19f(
                WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                    this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                ),
                &mut crate::src::execution::isolate::Isolate::heap(
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ) as *mut crate::src::execution::isolate::Isolate,
                ),
                &raw mut local,
            );
            let _cmp = CmpNEImpl_usize_usize(
                kGlobalHandleZapValue,
                ValueHelper::ValueAsAddress::<Object>(ValueHelper::HandleAsValue_TracedReference_Object(
                    InConstructionObjectReferringToGlobalHandle::GetWrapper(cpp_obj),
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"kGlobalHandleZapValue != ValueHelper::ValueAsAddress( ValueHelper::HandleAsValue(cpp_obj->GetWrapper()))");
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_ctor_f1083(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapTest_InConstructionObjectReferringToGlobalHandle_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnifiedHeapTest_InConstructionObjectReferringToGlobalHandle_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapTest_InConstructionObjectReferringToGlobalHandle_Test_test_info_() {
    *UnifiedHeapTest_InConstructionObjectReferringToGlobalHandle_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_096c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InConstructionObjectReferringToGlobalHandle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    398,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapTest(),
            SuiteApiResolver_UnifiedHeapTest::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                398,
            ),
            SuiteApiResolver_UnifiedHeapTest::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                398,
            ),
            unique_ptr_096c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<UnifiedHeapTest_InConstructionObjectReferringToGlobalHandle_Test>,
                >(TestFactoryImpl::<
                    UnifiedHeapTest_InConstructionObjectReferringToGlobalHandle_Test,
                >::internal_new_eaa98());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapTest_InConstructionObjectReferringToGlobalHandle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_dtor_17a71(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResetReferenceInDestructorObject {
    pub wrapper_: TracedReference<Object>,
}

impl ResetReferenceInDestructorObject {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, wrapper: Local<Object>) {
        TracedReference::<Object>::ctor_Isolate_ptr(
            &raw mut (*this).wrapper_,
            Heap::isolate(heap) as *mut Isolate,
            wrapper,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TracedReferenceBase::Reset(&raw mut (*this).wrapper_.base.base); }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_172::<Object>(visitor, &raw const (*this).wrapper_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_ResetReferenceInDestructor_Test {
    pub base: WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_ResetReferenceInDestructor_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTest_ResetReferenceInDestructor_Test),
    pub delete: unsafe fn(*mut UnifiedHeapTest_ResetReferenceInDestructor_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapTest_ResetReferenceInDestructor_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapTest_ResetReferenceInDestructor_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapTest_ResetReferenceInDestructor_Test),
    pub Setup:
        unsafe fn(*mut UnifiedHeapTest_ResetReferenceInDestructor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapTest_ResetReferenceInDestructor_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTest_ResetReferenceInDestructor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTest_ResetReferenceInDestructor_Test_vtable {
        destroy: UnifiedHeapTest_ResetReferenceInDestructor_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapTest_ResetReferenceInDestructor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapTest_ResetReferenceInDestructor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapTest_ResetReferenceInDestructor_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        )));
        {
            let _inner_handle_scope =
                rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )));
            let mut local = Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ));
            MakeGarbageCollected_f146(
                WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                    this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                ),
                &mut crate::src::execution::isolate::Isolate::heap(
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ) as *mut crate::src::execution::isolate::Isolate,
                ),
                &raw mut local,
            );
        }
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectGarbageWithoutEmbedderStack(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            heap_sweeping_type::kAtomic,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_ctor_f1083(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapTest_ResetReferenceInDestructor_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapTest_ResetReferenceInDestructor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapTest_ResetReferenceInDestructor_Test_test_info_() {
    *UnifiedHeapTest_ResetReferenceInDestructor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_91d6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ResetReferenceInDestructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    430,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapTest(),
            SuiteApiResolver_UnifiedHeapTest::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                430,
            ),
            SuiteApiResolver_UnifiedHeapTest::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                430,
            ),
            unique_ptr_91d6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapTest_ResetReferenceInDestructor_Test>>(
                    TestFactoryImpl::<UnifiedHeapTest_ResetReferenceInDestructor_Test>::internal_new_ed733(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapTest_ResetReferenceInDestructor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_dtor_17a71(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_OnStackReferencesAreTemporary_Test {
    pub base: WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_OnStackReferencesAreTemporary_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTest_OnStackReferencesAreTemporary_Test),
    pub delete: unsafe fn(*mut UnifiedHeapTest_OnStackReferencesAreTemporary_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapTest_OnStackReferencesAreTemporary_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapTest_OnStackReferencesAreTemporary_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapTest_OnStackReferencesAreTemporary_Test),
    pub Setup:
        unsafe fn(*mut UnifiedHeapTest_OnStackReferencesAreTemporary_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapTest_OnStackReferencesAreTemporary_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTest_OnStackReferencesAreTemporary_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTest_OnStackReferencesAreTemporary_Test_vtable {
        destroy: UnifiedHeapTest_OnStackReferencesAreTemporary_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapTest_OnStackReferencesAreTemporary_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapTest_OnStackReferencesAreTemporary_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapTest_OnStackReferencesAreTemporary_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(manual_gc, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc = rt::guard(manual_gc);
        let mut observer = Global::<Object>::new();
        let _observer = rt::guard(&raw mut observer);
        {
            let mut stack_ref = TracedReference::<Value>::new();
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let api_object = WrapperHelper::CreateWrapper(
                Isolate::GetCurrentContext(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null::<i8>(),
            );
            TracedReference::<Value>::v8_Reset_Isolate_ptr_T_358_86e21::<Object>(
                &raw mut stack_ref,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &raw const api_object,
            );
            PersistentBase::<Object>::v8_Reset_Isolate_ptr_T_465_379b9(
                &raw mut observer.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &raw const api_object,
            );
            PersistentBase::<Object>::SetWeak(&raw mut observer.base);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(observer.base.base.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        454,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"observer.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            // Conservative scanning may find stale pointers to on-stack handles.
            // Disable scanning, assuming the slots are overwritten.
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_stack_scanning,
                crate::src::execution::isolate::Isolate::heap(
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ) as *mut crate::src::execution::isolate::Isolate,
                ),
            );
            let _no_stack_scanning = rt::guard(no_stack_scanning);
            WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectGarbageWithoutEmbedderStack(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                heap_sweeping_type::kAtomic,
            );
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(observer.base.base.IsEmpty()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        462,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"observer.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_ctor_f1083(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapTest_OnStackReferencesAreTemporary_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapTest_OnStackReferencesAreTemporary_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapTest_OnStackReferencesAreTemporary_Test_test_info_() {
    *UnifiedHeapTest_OnStackReferencesAreTemporary_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0a5e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OnStackReferencesAreTemporary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    442,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapTest(),
            SuiteApiResolver_UnifiedHeapTest::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                442,
            ),
            SuiteApiResolver_UnifiedHeapTest::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                442,
            ),
            unique_ptr_0a5e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapTest_OnStackReferencesAreTemporary_Test>>(
                    TestFactoryImpl::<UnifiedHeapTest_OnStackReferencesAreTemporary_Test>::internal_new_601d2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapTest_OnStackReferencesAreTemporary_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_dtor_17a71(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_TracedReferenceOnStack_Test {
    pub base: WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_TracedReferenceOnStack_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTest_TracedReferenceOnStack_Test),
    pub delete: unsafe fn(*mut UnifiedHeapTest_TracedReferenceOnStack_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapTest_TracedReferenceOnStack_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapTest_TracedReferenceOnStack_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapTest_TracedReferenceOnStack_Test),
    pub Setup: unsafe fn(*mut UnifiedHeapTest_TracedReferenceOnStack_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapTest_TracedReferenceOnStack_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTest_TracedReferenceOnStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTest_TracedReferenceOnStack_Test_vtable {
        destroy: UnifiedHeapTest_TracedReferenceOnStack_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapTest_TracedReferenceOnStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapTest_TracedReferenceOnStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapTest_TracedReferenceOnStack_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(manual_gc, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc = rt::guard(manual_gc);
        let mut observer = Global::<Object>::new();
        let _observer = rt::guard(&raw mut observer);
        let mut stack_ref = TracedReference::<Value>::new();
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let object = WrapperHelper::CreateWrapper(
                Isolate::GetCurrentContext(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null::<i8>(),
            );
            TracedReference::<Value>::v8_Reset_Isolate_ptr_T_358_86e21::<Object>(
                &raw mut stack_ref,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &raw const object,
            );
            PersistentBase::<Object>::v8_Reset_Isolate_ptr_T_465_379b9(
                &raw mut observer.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &raw const object,
            );
            PersistentBase::<Object>::SetWeak(&raw mut observer.base);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(observer.base.base.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        477,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"observer.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(observer.base.base.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        479,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"observer.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_ctor_f1083(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapTest_TracedReferenceOnStack_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapTest_TracedReferenceOnStack_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapTest_TracedReferenceOnStack_Test_test_info_() {
    *UnifiedHeapTest_TracedReferenceOnStack_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8378_d8378);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TracedReferenceOnStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    465,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapTest(),
            SuiteApiResolver_UnifiedHeapTest::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                465,
            ),
            SuiteApiResolver_UnifiedHeapTest::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                465,
            ),
            __Cr_unique_ptr_8378_d8378::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapTest_TracedReferenceOnStack_Test>>(
                    TestFactoryImpl::<UnifiedHeapTest_TracedReferenceOnStack_Test>::internal_new_dc9b4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapTest_TracedReferenceOnStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_dtor_17a71(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
    }
}

pub type Operation = i32;
pub mod operation {
    pub const kCopy: i32 = 0;
    pub const kMove: i32 = 1;
}

#[inline(never)]
pub unsafe fn PerformOperation_TracedReference_Value(
    op: Operation,
    target: *mut TracedReference<Value>,
    source: *mut TracedReference<Value>,
) {
    match op {
        operation::kMove => {
            TracedReference::<Value>::v8_op_assign_T_fe425(target, source);
        }
        operation::kCopy => {
            TracedReference::<Value>::v8_op_assign_T_0fc3d(target, source);
            TracedReferenceBase::Reset(source as *mut TracedReferenceBase);
        }
        _ => {}
    }
}

pub type TargetHandling = i32;
pub mod target_handling {
    pub const kNonInitialized: i32 = 0;
    pub const kInitializedYoungGen: i32 = 1;
    pub const kInitializedOldGen: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithHeapRef {
    pub heap_handle: TracedReference<Value>,
}

impl GCedWithHeapRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { heap_handle: TracedReference::<Value>::new() } }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_172::<Value>(visitor, &raw const (*this).heap_handle);
    }
}

#[inline(never)]
pub unsafe fn StackToHeapTest(v8_isolate: *mut Isolate, op: Operation, target_handling: TargetHandling) {
    let i_isolate = v8_isolate as *mut crate::src::execution::isolate::Isolate;
    rt::local!(manual_gc_scope, ManualGCScope);
    ManualGCScope::ctor(manual_gc_scope, i_isolate);
    let _manual_gc_scope = rt::guard(manual_gc_scope);
    let mut observer = Global::<Object>::new();
    let _observer = rt::guard(&raw mut observer);
    let mut stack_handle = TracedReference::<Value>::new();
    let cpp_heap = Isolate::GetCppHeap(v8_isolate);
    rt::local!(cpp_heap_obj, BasicPersistent<GCedWithHeapRef, StrongPersistentPolicy>);
    BasicPersistent::<GCedWithHeapRef, StrongPersistentPolicy>::ctor_GCedWithHeapRef_ptr(
        cpp_heap_obj,
        MakeGarbageCollected_GCedWithHeapRef(CppHeap::GetAllocationHandle(cpp_heap)),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6e9a9.p() }),
    );
    let _cpp_heap_obj = rt::guard(cpp_heap_obj);
    if target_handling != target_handling::kNonInitialized {
        let _scope = rt::scoped(HandleScope::new(v8_isolate));
        let to_object = WrapperHelper::CreateWrapper(
            Isolate::GetCurrentContext(v8_isolate),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null::<i8>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsNewObjectInCorrectGeneration(
                    Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const to_object), false)
                        .internal_op_deref_const_6bcd5()
                        .base,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        530,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsNewObjectInCorrectGeneration( *v8::Utils::OpenDirectHandle(*to_object))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        if !FlagValues::single_generation.to_bool() && target_handling == target_handling::kInitializedOldGen {
            InvokeMajorGC(i_isolate);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapLayout::InYoungGeneration_Tagged_HeapObject(
                        Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const to_object), false)
                            .internal_op_deref_const_6bcd5()
                            .base,
                    )),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                                __size_: 59,
                                _of: std::marker::PhantomData,
                            },
                            535,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i::HeapLayout::InYoungGeneration( *v8::Utils::OpenDirectHandle(*to_object))"
                                        .as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
        }
        TracedReference::<Value>::v8_Reset_Isolate_ptr_T_358_86e21::<Object>(
            &raw mut (*BasicPersistent::<GCedWithHeapRef, StrongPersistentPolicy>::op_arrow(cpp_heap_obj)).heap_handle,
            v8_isolate,
            &raw const to_object,
        );
    }
    {
        let _scope_2 = rt::scoped(HandleScope::new(v8_isolate));
        let object = WrapperHelper::CreateWrapper(
            Isolate::GetCurrentContext(v8_isolate),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null::<i8>(),
        );
        TracedReference::<Value>::v8_Reset_Isolate_ptr_T_358_86e21::<Object>(
            &raw mut stack_handle,
            v8_isolate,
            &raw const object,
        );
        PersistentBase::<Object>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut observer.base,
            v8_isolate,
            &raw const object,
        );
        PersistentBase::<Object>::SetWeak(&raw mut observer.base);
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(observer.base.base.IsEmpty()),
            expected_result: false,
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_9, Message);
                rt::temp!(t_12, basic_string<i8>);
                rt::temp!(t_11, AssertHelper);
                Message::ctor(t_9.p());
                let a_10 = t_9.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_11.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        __size_: 59,
                        _of: std::marker::PhantomData,
                    },
                    547,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_12.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_12.live()
                    }),
                );
                AssertHelper::op_assign(t_11.live(), a_10);
            }
        }
    }
    InvokeMajorGC(i_isolate);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(observer.base.base.IsEmpty()),
            expected_result: false,
        };
        let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_13, Message);
                rt::temp!(t_16, basic_string<i8>);
                rt::temp!(t_15, AssertHelper);
                Message::ctor(t_13.p());
                let a_14 = t_13.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_15.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        __size_: 59,
                        _of: std::marker::PhantomData,
                    },
                    549,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_16.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_16.live()
                    }),
                );
                AssertHelper::op_assign(t_15.live(), a_14);
            }
        }
    }
    PerformOperation_TracedReference_Value(
        op,
        &raw mut (*BasicPersistent::<GCedWithHeapRef, StrongPersistentPolicy>::op_arrow(cpp_heap_obj)).heap_handle,
        &raw mut stack_handle,
    );
    InvokeMajorGC(i_isolate);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(observer.base.base.IsEmpty()),
            expected_result: false,
        };
        let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_17, Message);
                rt::temp!(t_20, basic_string<i8>);
                rt::temp!(t_19, AssertHelper);
                Message::ctor(t_17.p());
                let a_18 = t_17.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_19.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        __size_: 59,
                        _of: std::marker::PhantomData,
                    },
                    552,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_20.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_20.live()
                    }),
                );
                AssertHelper::op_assign(t_19.live(), a_18);
            }
        }
    }
    BasicPersistent::<GCedWithHeapRef, StrongPersistentPolicy>::internal_Clear_c443d(cpp_heap_obj);
    {
        // Conservative scanning may find stale pointers to on-stack handles.
        // Disable scanning, assuming the slots are overwritten.
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            no_stack_scanning,
            crate::src::execution::isolate::Isolate::heap(i_isolate),
        );
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        InvokeMajorGC(i_isolate);
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(observer.base.base.IsEmpty()),
            expected_result: true,
        };
        let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_21, Message);
                rt::temp!(t_24, basic_string<i8>);
                rt::temp!(t_23, AssertHelper);
                Message::ctor(t_21.p());
                let a_22 = t_21.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_23.p(),
                    TestPartResult::kFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        __size_: 59,
                        _of: std::marker::PhantomData,
                    },
                    561,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_24.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_24.live()
                    }),
                );
                AssertHelper::op_assign(t_23.live(), a_22);
            }
            return;
        }
    }
}

#[inline(never)]
pub unsafe fn HeapToStackTest(v8_isolate: *mut Isolate, op: Operation, target_handling: TargetHandling) {
    let i_isolate = v8_isolate as *mut crate::src::execution::isolate::Isolate;
    rt::local!(manual_gc_scope, ManualGCScope);
    ManualGCScope::ctor(manual_gc_scope, i_isolate);
    let _manual_gc_scope = rt::guard(manual_gc_scope);
    let mut observer = Global::<Object>::new();
    let _observer = rt::guard(&raw mut observer);
    let mut stack_handle = TracedReference::<Value>::new();
    let cpp_heap = Isolate::GetCppHeap(v8_isolate);
    rt::local!(cpp_heap_obj, BasicPersistent<GCedWithHeapRef, StrongPersistentPolicy>);
    BasicPersistent::<GCedWithHeapRef, StrongPersistentPolicy>::ctor_GCedWithHeapRef_ptr(
        cpp_heap_obj,
        MakeGarbageCollected_GCedWithHeapRef(CppHeap::GetAllocationHandle(cpp_heap)),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_422cc.p() }),
    );
    let _cpp_heap_obj = rt::guard(cpp_heap_obj);
    if target_handling != target_handling::kNonInitialized {
        let _scope = rt::scoped(HandleScope::new(v8_isolate));
        let to_object = WrapperHelper::CreateWrapper(
            Isolate::GetCurrentContext(v8_isolate),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null::<i8>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsNewObjectInCorrectGeneration(
                    Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const to_object), false)
                        .internal_op_deref_const_6bcd5()
                        .base,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        579,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsNewObjectInCorrectGeneration( *v8::Utils::OpenDirectHandle(*to_object))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        if !FlagValues::single_generation.to_bool() && target_handling == target_handling::kInitializedOldGen {
            InvokeMajorGC(i_isolate);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapLayout::InYoungGeneration_Tagged_HeapObject(
                        Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const to_object), false)
                            .internal_op_deref_const_6bcd5()
                            .base,
                    )),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                                __size_: 59,
                                _of: std::marker::PhantomData,
                            },
                            584,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i::HeapLayout::InYoungGeneration( *v8::Utils::OpenDirectHandle(*to_object))"
                                        .as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
        }
        TracedReference::<Value>::v8_Reset_Isolate_ptr_T_358_86e21::<Object>(
            &raw mut stack_handle,
            v8_isolate,
            &raw const to_object,
        );
    }
    {
        let _scope_2 = rt::scoped(HandleScope::new(v8_isolate));
        let object = WrapperHelper::CreateWrapper(
            Isolate::GetCurrentContext(v8_isolate),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null::<i8>(),
        );
        TracedReference::<Value>::v8_Reset_Isolate_ptr_T_358_86e21::<Object>(
            &raw mut (*BasicPersistent::<GCedWithHeapRef, StrongPersistentPolicy>::op_arrow(cpp_heap_obj)).heap_handle,
            v8_isolate,
            &raw const object,
        );
        PersistentBase::<Object>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut observer.base,
            v8_isolate,
            &raw const object,
        );
        PersistentBase::<Object>::SetWeak(&raw mut observer.base);
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(observer.base.base.IsEmpty()),
            expected_result: false,
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_9, Message);
                rt::temp!(t_12, basic_string<i8>);
                rt::temp!(t_11, AssertHelper);
                Message::ctor(t_9.p());
                let a_10 = t_9.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_11.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        __size_: 59,
                        _of: std::marker::PhantomData,
                    },
                    596,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_12.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_12.live()
                    }),
                );
                AssertHelper::op_assign(t_11.live(), a_10);
            }
        }
    }
    InvokeMajorGC(i_isolate);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(observer.base.base.IsEmpty()),
            expected_result: false,
        };
        let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_13, Message);
                rt::temp!(t_16, basic_string<i8>);
                rt::temp!(t_15, AssertHelper);
                Message::ctor(t_13.p());
                let a_14 = t_13.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_15.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        __size_: 59,
                        _of: std::marker::PhantomData,
                    },
                    598,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_16.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_16.live()
                    }),
                );
                AssertHelper::op_assign(t_15.live(), a_14);
            }
        }
    }
    PerformOperation_TracedReference_Value(
        op,
        &raw mut stack_handle,
        &raw mut (*BasicPersistent::<GCedWithHeapRef, StrongPersistentPolicy>::op_arrow(cpp_heap_obj)).heap_handle,
    );
    InvokeMajorGC(i_isolate);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(observer.base.base.IsEmpty()),
            expected_result: false,
        };
        let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_17, Message);
                rt::temp!(t_20, basic_string<i8>);
                rt::temp!(t_19, AssertHelper);
                Message::ctor(t_17.p());
                let a_18 = t_17.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_19.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        __size_: 59,
                        _of: std::marker::PhantomData,
                    },
                    601,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_20.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_20.live()
                    }),
                );
                AssertHelper::op_assign(t_19.live(), a_18);
            }
        }
    }
    TracedReferenceBase::Reset(&raw mut stack_handle.base.base);
    {
        // Conservative scanning may find stale pointers to on-stack handles.
        // Disable scanning, assuming the slots are overwritten.
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            no_stack_scanning,
            crate::src::execution::isolate::Isolate::heap(i_isolate),
        );
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        InvokeMajorGC(i_isolate);
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(observer.base.base.IsEmpty()),
            expected_result: true,
        };
        let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_21, Message);
                rt::temp!(t_24, basic_string<i8>);
                rt::temp!(t_23, AssertHelper);
                Message::ctor(t_21.p());
                let a_22 = t_21.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_23.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        __size_: 59,
                        _of: std::marker::PhantomData,
                    },
                    610,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_24.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_24.live()
                    }),
                );
                AssertHelper::op_assign(t_23.live(), a_22);
            }
        }
    }
}

#[inline(never)]
pub unsafe fn StackToStackTest(v8_isolate: *mut Isolate, op: Operation, target_handling: TargetHandling) {
    let i_isolate = v8_isolate as *mut crate::src::execution::isolate::Isolate;
    rt::local!(manual_gc_scope, ManualGCScope);
    ManualGCScope::ctor(manual_gc_scope, i_isolate);
    let _manual_gc_scope = rt::guard(manual_gc_scope);
    let mut observer = Global::<Object>::new();
    let _observer = rt::guard(&raw mut observer);
    let mut stack_handle1 = TracedReference::<Value>::new();
    let mut stack_handle2 = TracedReference::<Value>::new();
    if target_handling != target_handling::kNonInitialized {
        let _scope = rt::scoped(HandleScope::new(v8_isolate));
        let to_object = WrapperHelper::CreateWrapper(
            Isolate::GetCurrentContext(v8_isolate),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null::<i8>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsNewObjectInCorrectGeneration(
                    Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const to_object), false)
                        .internal_op_deref_const_6bcd5()
                        .base,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        625,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsNewObjectInCorrectGeneration( *v8::Utils::OpenDirectHandle(*to_object))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        if !FlagValues::single_generation.to_bool() && target_handling == target_handling::kInitializedOldGen {
            InvokeMajorGC(i_isolate);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapLayout::InYoungGeneration_Tagged_HeapObject(
                        Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const to_object), false)
                            .internal_op_deref_const_6bcd5()
                            .base,
                    )),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                                __size_: 59,
                                _of: std::marker::PhantomData,
                            },
                            630,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i::HeapLayout::InYoungGeneration( *v8::Utils::OpenDirectHandle(*to_object))"
                                        .as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
        }
        TracedReference::<Value>::v8_Reset_Isolate_ptr_T_358_86e21::<Object>(
            &raw mut stack_handle2,
            v8_isolate,
            &raw const to_object,
        );
    }
    {
        let _scope_2 = rt::scoped(HandleScope::new(v8_isolate));
        let object = WrapperHelper::CreateWrapper(
            Isolate::GetCurrentContext(v8_isolate),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null::<i8>(),
        );
        TracedReference::<Value>::v8_Reset_Isolate_ptr_T_358_86e21::<Object>(
            &raw mut stack_handle1,
            v8_isolate,
            &raw const object,
        );
        PersistentBase::<Object>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut observer.base,
            v8_isolate,
            &raw const object,
        );
        PersistentBase::<Object>::SetWeak(&raw mut observer.base);
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(observer.base.base.IsEmpty()),
            expected_result: false,
        };
        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_9, Message);
                rt::temp!(t_12, basic_string<i8>);
                rt::temp!(t_11, AssertHelper);
                Message::ctor(t_9.p());
                let a_10 = t_9.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_11.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        __size_: 59,
                        _of: std::marker::PhantomData,
                    },
                    642,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_12.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_12.live()
                    }),
                );
                AssertHelper::op_assign(t_11.live(), a_10);
            }
        }
    }
    InvokeMajorGC(i_isolate);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(observer.base.base.IsEmpty()),
            expected_result: false,
        };
        let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_13, Message);
                rt::temp!(t_16, basic_string<i8>);
                rt::temp!(t_15, AssertHelper);
                Message::ctor(t_13.p());
                let a_14 = t_13.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_15.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        __size_: 59,
                        _of: std::marker::PhantomData,
                    },
                    644,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_16.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_16.live()
                    }),
                );
                AssertHelper::op_assign(t_15.live(), a_14);
            }
        }
    }
    PerformOperation_TracedReference_Value(op, &raw mut stack_handle2, &raw mut stack_handle1);
    InvokeMajorGC(i_isolate);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(observer.base.base.IsEmpty()),
            expected_result: false,
        };
        let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_17, Message);
                rt::temp!(t_20, basic_string<i8>);
                rt::temp!(t_19, AssertHelper);
                Message::ctor(t_17.p());
                let a_18 = t_17.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_19.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        __size_: 59,
                        _of: std::marker::PhantomData,
                    },
                    647,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_20.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_20.live()
                    }),
                );
                AssertHelper::op_assign(t_19.live(), a_18);
            }
        }
    }
    TracedReferenceBase::Reset(&raw mut stack_handle2.base.base);
    {
        // Conservative scanning may find stale pointers to on-stack handles.
        // Disable scanning, assuming the slots are overwritten.
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            no_stack_scanning,
            crate::src::execution::isolate::Isolate::heap(i_isolate),
        );
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        InvokeMajorGC(i_isolate);
    }
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(observer.base.base.IsEmpty()),
            expected_result: true,
        };
        let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_21, Message);
                rt::temp!(t_24, basic_string<i8>);
                rt::temp!(t_23, AssertHelper);
                Message::ctor(t_21.p());
                let a_22 = t_21.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_23.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        __size_: 59,
                        _of: std::marker::PhantomData,
                    },
                    656,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_24.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_24.live()
                    }),
                );
                AssertHelper::op_assign(t_23.live(), a_22);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_TracedReferenceMove_Test {
    pub base: WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_TracedReferenceMove_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTest_TracedReferenceMove_Test),
    pub delete: unsafe fn(*mut UnifiedHeapTest_TracedReferenceMove_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapTest_TracedReferenceMove_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapTest_TracedReferenceMove_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapTest_TracedReferenceMove_Test),
    pub Setup: unsafe fn(*mut UnifiedHeapTest_TracedReferenceMove_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapTest_TracedReferenceMove_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTest_TracedReferenceMove_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTest_TracedReferenceMove_Test_vtable {
        destroy: UnifiedHeapTest_TracedReferenceMove_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapTest_TracedReferenceMove_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapTest_TracedReferenceMove_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapTest_TracedReferenceMove_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(manual_gc, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc = rt::guard(manual_gc);
        StackToHeapTest(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            operation::kMove,
            target_handling::kNonInitialized,
        );
        StackToHeapTest(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            operation::kMove,
            target_handling::kInitializedYoungGen,
        );
        StackToHeapTest(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            operation::kMove,
            target_handling::kInitializedOldGen,
        );
        HeapToStackTest(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            operation::kMove,
            target_handling::kNonInitialized,
        );
        HeapToStackTest(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            operation::kMove,
            target_handling::kInitializedYoungGen,
        );
        HeapToStackTest(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            operation::kMove,
            target_handling::kInitializedOldGen,
        );
        StackToStackTest(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            operation::kMove,
            target_handling::kNonInitialized,
        );
        StackToStackTest(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            operation::kMove,
            target_handling::kInitializedYoungGen,
        );
        StackToStackTest(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            operation::kMove,
            target_handling::kInitializedOldGen,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_ctor_f1083(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapTest_TracedReferenceMove_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapTest_TracedReferenceMove_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapTest_TracedReferenceMove_Test_test_info_() {
    *UnifiedHeapTest_TracedReferenceMove_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_2c71);
            <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TracedReferenceMove".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        661,
                    );
                    t_2.live()
                },
                GetTypeId_UnifiedHeapTest(),
                SuiteApiResolver_UnifiedHeapTest::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                    661,
                ),
                SuiteApiResolver_UnifiedHeapTest::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                    661,
                ),
                unique_ptr_2c71::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapTest_TracedReferenceMove_Test>>(
                        TestFactoryImpl::<UnifiedHeapTest_TracedReferenceMove_Test>::internal_new_c324a(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl UnifiedHeapTest_TracedReferenceMove_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_dtor_17a71(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_TracedReferenceCopy_Test {
    pub base: WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_TracedReferenceCopy_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTest_TracedReferenceCopy_Test),
    pub delete: unsafe fn(*mut UnifiedHeapTest_TracedReferenceCopy_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapTest_TracedReferenceCopy_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapTest_TracedReferenceCopy_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapTest_TracedReferenceCopy_Test),
    pub Setup: unsafe fn(*mut UnifiedHeapTest_TracedReferenceCopy_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapTest_TracedReferenceCopy_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTest_TracedReferenceCopy_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTest_TracedReferenceCopy_Test_vtable {
        destroy: UnifiedHeapTest_TracedReferenceCopy_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapTest_TracedReferenceCopy_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapTest_TracedReferenceCopy_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapTest_TracedReferenceCopy_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(manual_gc, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc = rt::guard(manual_gc);
        StackToHeapTest(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            operation::kCopy,
            target_handling::kNonInitialized,
        );
        StackToHeapTest(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            operation::kCopy,
            target_handling::kInitializedYoungGen,
        );
        StackToHeapTest(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            operation::kCopy,
            target_handling::kInitializedOldGen,
        );
        HeapToStackTest(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            operation::kCopy,
            target_handling::kNonInitialized,
        );
        HeapToStackTest(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            operation::kCopy,
            target_handling::kInitializedYoungGen,
        );
        HeapToStackTest(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            operation::kCopy,
            target_handling::kInitializedOldGen,
        );
        StackToStackTest(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            operation::kCopy,
            target_handling::kNonInitialized,
        );
        StackToStackTest(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            operation::kCopy,
            target_handling::kInitializedYoungGen,
        );
        StackToStackTest(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            operation::kCopy,
            target_handling::kInitializedOldGen,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_ctor_f1083(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapTest_TracedReferenceCopy_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapTest_TracedReferenceCopy_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapTest_TracedReferenceCopy_Test_test_info_() {
    *UnifiedHeapTest_TracedReferenceCopy_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_c812);
            <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TracedReferenceCopy".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        683,
                    );
                    t_2.live()
                },
                GetTypeId_UnifiedHeapTest(),
                SuiteApiResolver_UnifiedHeapTest::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                    683,
                ),
                SuiteApiResolver_UnifiedHeapTest::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                    683,
                ),
                unique_ptr_c812::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapTest_TracedReferenceCopy_Test>>(
                        TestFactoryImpl::<UnifiedHeapTest_TracedReferenceCopy_Test>::internal_new_0f0e1(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl UnifiedHeapTest_TracedReferenceCopy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_dtor_17a71(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_TracingInEphemerons_Test {
    pub base: WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_TracingInEphemerons_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTest_TracingInEphemerons_Test),
    pub delete: unsafe fn(*mut UnifiedHeapTest_TracingInEphemerons_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapTest_TracingInEphemerons_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapTest_TracingInEphemerons_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapTest_TracingInEphemerons_Test),
    pub Setup: unsafe fn(*mut UnifiedHeapTest_TracingInEphemerons_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapTest_TracingInEphemerons_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTest_TracingInEphemerons_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTest_TracingInEphemerons_Test_vtable {
        destroy: UnifiedHeapTest_TracingInEphemerons_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapTest_TracingInEphemerons_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapTest_TracingInEphemerons_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapTest_TracingInEphemerons_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Tests that wrappers that are part of ephemerons are traced.
        rt::local!(manual_gc, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc = rt::guard(manual_gc);
        *Wrappable_destructor_callcount.p() = 0;
        let key = Local::<Object>::v8_New_Isolate_ptr_T_bdcdd(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )),
        );
        let weak_map = DirectHandle::<JSWeakMap>::internal_new_T_674_f08ef(Factory::NewJSWeakMap(
            crate::src::execution::isolate::Isolate::factory(WithIsolateScopeMixin::<
                WithIsolateMixin_WithCppHeap_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            )),
        ));
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            // C++ object that should be traced through ephemeron value.
            let wrappable_object =
                cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_f124e(WithUnifiedHeap::<
                    WithContextMixin<TestWithHeapInternals>,
                >::allocation_handle(
                    this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                ));
            let value = WrapperHelper::CreateWrapper(
                Isolate::GetCurrentContext(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
                wrappable_object as *mut rt::c_void,
                std::ptr::null::<i8>(),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(value.base.base.IsEmpty()),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                                __size_: 59,
                                _of: std::marker::PhantomData,
                            },
                            721,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"value.IsEmpty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            let js_key = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSObject>(
                internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                    Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const key), false)
                        .internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                ),
            );
            let js_value = Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const value), false);
            let hash = crate::src::objects::objects::Object::GetOrCreateHash(
                Tagged_Object::new_TaggedImpl_1_usize(js_key.internal_op_deref_const_6bcd5().base.base),
                WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                ),
            )
            .value();
            JSWeakCollection::Set(
                DirectHandle::<JSWeakCollection>::new_T_669::<JSWeakMap>(weak_map),
                DirectHandle::<crate::src::objects::objects::Object>::new_T_669::<JSObject>(js_key),
                DirectHandle::<crate::src::objects::objects::Object>::new_T_669::<JSReceiver>(js_value),
                hash,
            );
        }
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectGarbageWithoutEmbedderStack(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            heap_sweeping_type::kAtomic,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"Wrappable::destructor_callcount".as_ptr(),
                c"0u".as_ptr(),
                Wrappable_destructor_callcount.p(),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        729,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_ctor_f1083(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapTest_TracingInEphemerons_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapTest_TracingInEphemerons_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapTest_TracingInEphemerons_Test_test_info_() {
    *UnifiedHeapTest_TracingInEphemerons_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_016d_8016d);
            <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TracingInEphemerons".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        705,
                    );
                    t_2.live()
                },
                GetTypeId_UnifiedHeapTest(),
                SuiteApiResolver_UnifiedHeapTest::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                    705,
                ),
                SuiteApiResolver_UnifiedHeapTest::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                    705,
                ),
                __Cr_unique_ptr_016d_8016d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapTest_TracingInEphemerons_Test>>(
                        TestFactoryImpl::<UnifiedHeapTest_TracingInEphemerons_Test>::internal_new_f6a41(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl UnifiedHeapTest_TracingInEphemerons_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_dtor_17a71(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_TracedReferenceHandlesDoNotLeak_Test {
    pub base: WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_TracedReferenceHandlesDoNotLeak_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTest_TracedReferenceHandlesDoNotLeak_Test),
    pub delete: unsafe fn(*mut UnifiedHeapTest_TracedReferenceHandlesDoNotLeak_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapTest_TracedReferenceHandlesDoNotLeak_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapTest_TracedReferenceHandlesDoNotLeak_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapTest_TracedReferenceHandlesDoNotLeak_Test),
    pub Setup:
        unsafe fn(*mut UnifiedHeapTest_TracedReferenceHandlesDoNotLeak_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapTest_TracedReferenceHandlesDoNotLeak_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTest_TracedReferenceHandlesDoNotLeak_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTest_TracedReferenceHandlesDoNotLeak_Test_vtable {
        destroy: UnifiedHeapTest_TracedReferenceHandlesDoNotLeak_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapTest_TracedReferenceHandlesDoNotLeak_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapTest_TracedReferenceHandlesDoNotLeak_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapTest_TracedReferenceHandlesDoNotLeak_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // TracedReference handles are not cleared by the destructor of the embedder
        // object. To avoid leaks we need to mark these handles during GC.
        // This test checks that unmarked handles do not leak.
        rt::local!(manual_gc, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc = rt::guard(manual_gc);
        let mut ref_ = TracedReference::<Value>::new();
        TracedReference::<Value>::v8_Reset_Isolate_ptr_T_358_86e21::<Primitive>(
            &raw mut ref_,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            &Undefined(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )),
        );
        let traced_handles = crate::src::execution::isolate::Isolate::traced_handles(WithIsolateScopeMixin::<
            WithIsolateMixin_WithCppHeap_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        ));
        let initial_count = TracedHandles::used_node_count(traced_handles);
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectGarbageWithoutEmbedderStack(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            heap_sweeping_type::kAtomic,
        );
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectGarbageWithoutEmbedderStack(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            heap_sweeping_type::kAtomic,
        );
        let final_count = TracedHandles::used_node_count(traced_handles);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"initial_count".as_ptr(),
                c"final_count + 1".as_ptr(),
                &raw const initial_count,
                &final_count.wrapping_add(1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        744,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_ctor_f1083(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapTest_TracedReferenceHandlesDoNotLeak_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapTest_TracedReferenceHandlesDoNotLeak_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapTest_TracedReferenceHandlesDoNotLeak_Test_test_info_() {
    *UnifiedHeapTest_TracedReferenceHandlesDoNotLeak_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0a29);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TracedReferenceHandlesDoNotLeak".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    732,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapTest(),
            SuiteApiResolver_UnifiedHeapTest::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                732,
            ),
            SuiteApiResolver_UnifiedHeapTest::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                732,
            ),
            unique_ptr_0a29::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapTest_TracedReferenceHandlesDoNotLeak_Test>>(
                    TestFactoryImpl::<UnifiedHeapTest_TracedReferenceHandlesDoNotLeak_Test>::internal_new_48c1b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapTest_TracedReferenceHandlesDoNotLeak_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_dtor_17a71(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedData {
    pub data_: TracedReference<Private>,
}

impl WrappedData {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, data: Local<Private>) {
        (*this).data_ = TracedReference::<Private>::new();
        TracedReference::<Private>::v8_Reset_Isolate_ptr_T_358_bf12d(&raw mut (*this).data_, isolate, &raw const data);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_172::<Private>(visitor, &raw const (*this).data_);
    }

    #[inline]
    pub unsafe fn data(this: *mut Self, isolate: *mut Isolate) -> Local<Private> {
        BasicTracedReference::<Private>::Get(&raw const (*this).data_.base, isolate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_WrapperWithTracedReferenceData_Test {
    pub base: WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_WrapperWithTracedReferenceData_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTest_WrapperWithTracedReferenceData_Test),
    pub delete: unsafe fn(*mut UnifiedHeapTest_WrapperWithTracedReferenceData_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapTest_WrapperWithTracedReferenceData_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapTest_WrapperWithTracedReferenceData_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapTest_WrapperWithTracedReferenceData_Test),
    pub Setup:
        unsafe fn(*mut UnifiedHeapTest_WrapperWithTracedReferenceData_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapTest_WrapperWithTracedReferenceData_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTest_WrapperWithTracedReferenceData_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTest_WrapperWithTracedReferenceData_Test_vtable {
        destroy: UnifiedHeapTest_WrapperWithTracedReferenceData_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapTest_WrapperWithTracedReferenceData_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapTest_WrapperWithTracedReferenceData_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapTest_WrapperWithTracedReferenceData_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        let mut live_wrap =
            BasicPersistent::<WrappedData, StrongPersistentPolicy>::new(SourceLocation::Current(source_location {
                __ptr_: __Cr_source_location___impl_value_bc386.p(),
            }));
        let _live_wrap = rt::guard(&raw mut live_wrap);
        BasicPersistent::<WrappedData, StrongPersistentPolicy>::op_assign_WrappedData_ptr(
            &raw mut live_wrap,
            MakeGarbageCollected_WrappedData_7edf(
                WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                    this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                ),
                &raw mut isolate,
                &mut Private::New(
                    isolate,
                    String_::NewFromUtf8Literal_i8_array_ref::<5, 5>(
                        isolate,
                        c"test".as_ptr() as *const [i8; 5],
                        new_string_type::kNormal,
                    ),
                ),
            ),
        );
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectGarbageWithoutEmbedderStack(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            heap_sweeping_type::kAtomic,
        );
        let name = Private::Name(Local::<Private>::op_arrow(&WrappedData::data(
            BasicPersistent::<WrappedData, StrongPersistentPolicy>::internal_Get_const_4bcfd(&raw const live_wrap),
            isolate,
        )));
        rt::check!(Value::IsString(Local::<Value>::op_arrow(&raw const name)), V8_Fatal, c"name->IsString()");
        rt::check!(
            String_::StringEquals(
                Local::<String_>::op_arrow(&name.v8_As_const_432_fa655::<String_>()),
                String_::NewFromUtf8Literal_i8_array_ref::<5, 5>(
                    isolate,
                    c"test".as_ptr() as *const [i8; 5],
                    new_string_type::kNormal
                )
            ),
            V8_Fatal,
            c"name.As<v8::String>()->StringEquals( v8::String::NewFromUtf8Literal(isolate, \"test\"))"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_ctor_f1083(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapTest_WrapperWithTracedReferenceData_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapTest_WrapperWithTracedReferenceData_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapTest_WrapperWithTracedReferenceData_Test_test_info_() {
    *UnifiedHeapTest_WrapperWithTracedReferenceData_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e99d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WrapperWithTracedReferenceData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    776,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapTest(),
            SuiteApiResolver_UnifiedHeapTest::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                776,
            ),
            SuiteApiResolver_UnifiedHeapTest::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                776,
            ),
            unique_ptr_e99d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapTest_WrapperWithTracedReferenceData_Test>>(
                    TestFactoryImpl::<UnifiedHeapTest_WrapperWithTracedReferenceData_Test>::internal_new_be14a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapTest_WrapperWithTracedReferenceData_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_dtor_17a71(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_CppgcSweepingDuringMinorV8Sweeping_Test {
    pub base: WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_CppgcSweepingDuringMinorV8Sweeping_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTest_CppgcSweepingDuringMinorV8Sweeping_Test),
    pub delete: unsafe fn(*mut UnifiedHeapTest_CppgcSweepingDuringMinorV8Sweeping_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapTest_CppgcSweepingDuringMinorV8Sweeping_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapTest_CppgcSweepingDuringMinorV8Sweeping_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapTest_CppgcSweepingDuringMinorV8Sweeping_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapTest_CppgcSweepingDuringMinorV8Sweeping_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapTest_CppgcSweepingDuringMinorV8Sweeping_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTest_CppgcSweepingDuringMinorV8Sweeping_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTest_CppgcSweepingDuringMinorV8Sweeping_Test_vtable {
        destroy: UnifiedHeapTest_CppgcSweepingDuringMinorV8Sweeping_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapTest_CppgcSweepingDuringMinorV8Sweeping_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapTest_CppgcSweepingDuringMinorV8Sweeping_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapTest_CppgcSweepingDuringMinorV8Sweeping_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).minor_ms.to_bool() {
            return;
        }
        if FlagValues::single_generation.to_bool() {
            return;
        }
        // Heap verification finalizes sweeping in the atomic pause.
        if FlagValues::verify_heap.to_bool() {
            return;
        }
        let single_threaded_gc_flag = (*v8_flags.p()).single_threaded_gc.to_bool();
        // Single threaded gc force non-concurrent sweeping in cppgc, which makes
        // CppHeap bail out of `FinishSweepingIfOutOfWork`.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).single_threaded_gc, true);
        rt::local!(manual_gc, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
        );
        let _manual_gc = rt::guard(manual_gc);
        let heap =
            crate::src::execution::isolate::Isolate::heap(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            >::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ));
        let cppheap = crate::src::heap::cppgc_js::cpp_heap::CppHeap::From(Heap::cpp_heap(heap));
        crate::src::heap::cppgc_js::cpp_heap::CppHeap::UpdateGCCapabilitiesFromFlagsForTesting(cppheap);
        Heap::CollectGarbage(
            heap,
            OLD_SPACE,
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
            StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
        );
        rt::check!(Heap::sweeping_in_progress(heap), V8_Fatal, c"heap->sweeping_in_progress()");
        rt::check!(
            Sweeper::IsSweepingInProgress(HeapBase::sweeper(cppheap as *mut HeapBase)),
            V8_Fatal,
            c"cppheap->sweeper().IsSweepingInProgress()"
        );
        Heap::EnsureSweepingCompleted(
            heap,
            heap_sweeping_forced_finalization_mode::kV8Only,
            complete_sweeping_reason::kTesting,
        );
        rt::check!(!Heap::sweeping_in_progress(heap), V8_Fatal, c"!heap->sweeping_in_progress()");
        rt::check!(
            Sweeper::IsSweepingInProgress(HeapBase::sweeper(cppheap as *mut HeapBase)),
            V8_Fatal,
            c"cppheap->sweeper().IsSweepingInProgress()"
        );
        Heap::CollectGarbage(
            heap,
            NEW_SPACE,
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
            StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
        );
        rt::check!(!Heap::major_sweeping_in_progress(heap), V8_Fatal, c"!heap->major_sweeping_in_progress()");
        rt::check!(Heap::minor_sweeping_in_progress(heap), V8_Fatal, c"heap->minor_sweeping_in_progress()");
        rt::check!(
            Sweeper::IsSweepingInProgress(HeapBase::sweeper(cppheap as *mut HeapBase)),
            V8_Fatal,
            c"cppheap->sweeper().IsSweepingInProgress()"
        );
        Sweeper::FinishIfRunning(HeapBase::sweeper(cppheap as *mut HeapBase));
        rt::check!(!Heap::major_sweeping_in_progress(heap), V8_Fatal, c"!heap->major_sweeping_in_progress()");
        rt::check!(Heap::minor_sweeping_in_progress(heap), V8_Fatal, c"heap->minor_sweeping_in_progress()");
        rt::check!(
            !Sweeper::IsSweepingInProgress(HeapBase::sweeper(cppheap as *mut HeapBase)),
            V8_Fatal,
            c"!cppheap->sweeper().IsSweepingInProgress()"
        );
        Heap::EnsureSweepingCompleted(
            heap,
            heap_sweeping_forced_finalization_mode::kUnifiedHeap,
            complete_sweeping_reason::kTesting,
        );
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).single_threaded_gc, single_threaded_gc_flag);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_ctor_f1083(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapTest_CppgcSweepingDuringMinorV8Sweeping_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapTest_CppgcSweepingDuringMinorV8Sweeping_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapTest_CppgcSweepingDuringMinorV8Sweeping_Test_test_info_() {
    *UnifiedHeapTest_CppgcSweepingDuringMinorV8Sweeping_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2ed5_e2ed5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CppgcSweepingDuringMinorV8Sweeping".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    795,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapTest(),
            SuiteApiResolver_UnifiedHeapTest::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                795,
            ),
            SuiteApiResolver_UnifiedHeapTest::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                795,
            ),
            __Cr_unique_ptr_2ed5_e2ed5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapTest_CppgcSweepingDuringMinorV8Sweeping_Test>>(
                    TestFactoryImpl::<UnifiedHeapTest_CppgcSweepingDuringMinorV8Sweeping_Test>::internal_new_93aee(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapTest_CppgcSweepingDuringMinorV8Sweeping_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_dtor_17a71(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomGCIntervalTestSetter {
    pub _empty: u8,
}

impl RandomGCIntervalTestSetter {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { _empty: 0 };
        FlagValue::<i32>::Set_i32(
            &raw mut (*v8_flags.p()).cppgc_random_gc_interval,
            RandomGCIntervalTestSetter_new_kInterval,
        );
        this
    }
}

pub const RandomGCIntervalTestSetter_new_kInterval: i32 = 87;

impl RandomGCIntervalTestSetter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).cppgc_random_gc_interval, 0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestWithRandomGCInterval {
    pub base: WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestWithRandomGCInterval_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTestWithRandomGCInterval),
    pub delete: unsafe fn(*mut UnifiedHeapTestWithRandomGCInterval),
    pub SetUp: unsafe fn(*mut UnifiedHeapTestWithRandomGCInterval),
    pub TearDown: unsafe fn(*mut UnifiedHeapTestWithRandomGCInterval),
    pub TestBody: unsafe fn(*mut UnifiedHeapTestWithRandomGCInterval),
    pub Setup: unsafe fn(*mut UnifiedHeapTestWithRandomGCInterval) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapTestWithRandomGCInterval_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTestWithRandomGCInterval_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTestWithRandomGCInterval_vtable {
        destroy: UnifiedHeapTestWithRandomGCInterval::dtor,
        delete: |p0| unsafe {
            UnifiedHeapTestWithRandomGCInterval::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapTestWithRandomGCInterval {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        _ = RandomGCIntervalTestSetter::new();
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_ctor_f1083(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapTestWithRandomGCInterval_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_dtor_17a71(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
        RandomGCIntervalTestSetter::dtor(this as *mut RandomGCIntervalTestSetter);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestWithRandomGCInterval_AllocationTimeout_Test {
    pub base: UnifiedHeapTestWithRandomGCInterval,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestWithRandomGCInterval_AllocationTimeout_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTestWithRandomGCInterval_AllocationTimeout_Test),
    pub delete: unsafe fn(*mut UnifiedHeapTestWithRandomGCInterval_AllocationTimeout_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapTestWithRandomGCInterval_AllocationTimeout_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapTestWithRandomGCInterval_AllocationTimeout_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapTestWithRandomGCInterval_AllocationTimeout_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapTestWithRandomGCInterval_AllocationTimeout_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapTestWithRandomGCInterval_AllocationTimeout_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTestWithRandomGCInterval_AllocationTimeout_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTestWithRandomGCInterval_AllocationTimeout_Test_vtable {
        destroy: UnifiedHeapTestWithRandomGCInterval_AllocationTimeout_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapTestWithRandomGCInterval_AllocationTimeout_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapTestWithRandomGCInterval_AllocationTimeout_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapTestWithRandomGCInterval_AllocationTimeout_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).stress_incremental_marking.to_bool() {
            return;
        }
        if (*v8_flags.p()).stress_concurrent_allocation.to_bool() {
            return;
        }
        let cpp_heap = crate::src::heap::cppgc_js::cpp_heap::CppHeap::From(Heap::cpp_heap(
            crate::src::execution::isolate::Isolate::heap(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            >::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            )),
        ));
        let allocator = HeapBase::object_allocator(cpp_heap as *mut HeapBase);
        let initial_allocation_timeout = ObjectAllocator::get_allocation_timeout_for_testing(allocator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_i32_i32(
                &raw mut gtest_ar,
                c"initial_allocation_timeout".as_ptr(),
                c"0".as_ptr(),
                &raw const initial_allocation_timeout,
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        852,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let current_epoch = GCTracer::CurrentEpoch(Heap::tracer(crate::src::execution::isolate::Isolate::heap(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
        )));
        for _ in 0..initial_allocation_timeout.wrapping_sub(1) {
            cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_f124e(WithUnifiedHeap::<
                WithContextMixin<TestWithHeapInternals>,
            >::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            ));
        }
        // Expect no GC happened so far.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"current_epoch".as_ptr(),
                c"isolate()->heap()->tracer()->CurrentEpoch()".as_ptr(),
                &raw const current_epoch,
                &GCTracer::CurrentEpoch(Heap::tracer(
                    crate::src::execution::isolate::Isolate::heap(WithInternalIsolateMixin::<
                        WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                    >::isolate::<
                        WithCppHeap<WithDefaultPlatformMixin<Test>>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                        >,
                    )),
                )),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        858,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // This allocation must cause a GC.
        cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_f124e(WithUnifiedHeap::<
            WithContextMixin<TestWithHeapInternals>,
        >::allocation_handle(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"current_epoch + 1".as_ptr(),
                c"isolate()->heap()->tracer()->CurrentEpoch()".as_ptr(),
                &current_epoch.wrapping_add(1),
                &GCTracer::CurrentEpoch(Heap::tracer(
                    crate::src::execution::isolate::Isolate::heap(WithInternalIsolateMixin::<
                        WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                    >::isolate::<
                        WithCppHeap<WithDefaultPlatformMixin<Test>>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                        >,
                    )),
                )),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        861,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapTestWithRandomGCInterval::ctor(this as *mut UnifiedHeapTestWithRandomGCInterval);
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapTestWithRandomGCInterval_AllocationTimeout_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapTestWithRandomGCInterval_AllocationTimeout_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapTestWithRandomGCInterval_AllocationTimeout_Test_test_info_() {
    *UnifiedHeapTestWithRandomGCInterval_AllocationTimeout_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0c4d);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"UnifiedHeapTestWithRandomGCInterval".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocationTimeout".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    845,
                );
                t_2.live()
            },
            GetTypeId_f049(),
            SuiteApiResolver::<UnifiedHeapTestWithRandomGCInterval>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                845,
            ),
            SuiteApiResolver::<UnifiedHeapTestWithRandomGCInterval>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                845,
            ),
            unique_ptr_0c4d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<UnifiedHeapTestWithRandomGCInterval_AllocationTimeout_Test>,
                >(TestFactoryImpl::<
                    UnifiedHeapTestWithRandomGCInterval_AllocationTimeout_Test,
                >::internal_new_ae8e1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapTestWithRandomGCInterval_AllocationTimeout_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        UnifiedHeapTestWithRandomGCInterval::dtor(this as *mut UnifiedHeapTestWithRandomGCInterval);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadUsingV8Locker {
    pub base: Thread,
    pub isolate_: *mut Isolate,
    pub heap_: *mut crate::src::heap::cppgc_js::cpp_heap::CppHeap,
    pub holder_: *mut BasicPersistent<Wrappable, StrongPersistentPolicy>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadUsingV8Locker_vtable {
    pub destroy: unsafe fn(*mut ThreadUsingV8Locker),
    pub delete: unsafe fn(*mut ThreadUsingV8Locker),
    pub Run: unsafe fn(*mut ThreadUsingV8Locker),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ThreadUsingV8Locker),
    pub Dispatch: unsafe fn(*mut ThreadUsingV8Locker),
}

pub static ThreadUsingV8Locker_VTABLE: rt::Const<(rt::VTable<ThreadUsingV8Locker_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadUsingV8Locker_vtable {
            destroy: ThreadUsingV8Locker::dtor,
            delete: |p0| unsafe {
                ThreadUsingV8Locker::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ThreadUsingV8Locker::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl ThreadUsingV8Locker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        heap: *mut crate::src::heap::cppgc_js::cpp_heap::CppHeap,
        holder: *mut BasicPersistent<Wrappable, StrongPersistentPolicy>,
    ) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"Thread using V8::Locker.".as_ptr(), 0));
        (*this).base.vptr = &raw const ThreadUsingV8Locker_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).heap_ = heap;
        (*this).holder_ = holder;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(locker, Locker);
        Locker::ctor(locker, (*this).isolate_);
        let _locker = rt::guard(locker);
        let _isolate_scope = rt::scoped(Isolate_Scope::new((*this).isolate_));
        // This should not trigger a DCHECK (when allocating a persistent).
        rt::local!(obj, BasicPersistent<Wrappable, StrongPersistentPolicy>);
        BasicPersistent::<Wrappable, StrongPersistentPolicy>::internal_ctor_Wrappable_ptr_SourceLocation_e7e28(
            obj,
            cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_f124e(HeapBase::object_allocator(
                (*this).heap_ as *mut HeapBase,
            ) as *mut AllocationHandle),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_37657.p() }),
        );
        let _obj = rt::guard(obj);
        // This should not trigger a DCHECK (when invoking prefinalizers).
        InvokeMajorGC(crate::src::heap::cppgc_js::cpp_heap::CppHeap::isolate((*this).heap_));
        // This should not trigger a DCHECK (upon assignment, due to pointer
        // policies).
        BasicPersistent::<Wrappable, StrongPersistentPolicy>::op_assign_BasicPersistent_Wrappable_StrongPersistentPolicy_ref((*this).holder_, obj);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapMinimalTest_UsingV8Locker_Test {
    pub base: WithIsolateMixin_WithCppHeap_TestWithPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapMinimalTest_UsingV8Locker_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapMinimalTest_UsingV8Locker_Test),
    pub delete: unsafe fn(*mut UnifiedHeapMinimalTest_UsingV8Locker_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapMinimalTest_UsingV8Locker_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapMinimalTest_UsingV8Locker_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapMinimalTest_UsingV8Locker_Test),
    pub Setup: unsafe fn(*mut UnifiedHeapMinimalTest_UsingV8Locker_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapMinimalTest_UsingV8Locker_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapMinimalTest_UsingV8Locker_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapMinimalTest_UsingV8Locker_Test_vtable {
        destroy: UnifiedHeapMinimalTest_UsingV8Locker_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapMinimalTest_UsingV8Locker_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapMinimalTest_UsingV8Locker_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapMinimalTest_UsingV8Locker_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        ) as *mut crate::src::execution::isolate::Isolate;
        let cpp_heap = crate::src::heap::cppgc_js::cpp_heap::CppHeap::From(Heap::cpp_heap(
            crate::src::execution::isolate::Isolate::heap(isolate),
        ));
        // The use of v8::Locker in this test should suppress DCHECKs and CHECKS
        // that enforce that the current thread is the creation thread of the heap
        // or of a persistent.
        let mut obj =
            BasicPersistent::<Wrappable, StrongPersistentPolicy>::new(SourceLocation::Current(source_location {
                __ptr_: __Cr_source_location___impl_value_2624d.p(),
            }));
        let _obj = rt::guard(&raw mut obj);
        {
            rt::local!(locker, Locker);
            Locker::ctor(
                locker,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
            );
            let _locker = rt::guard(locker);
            let _isolate_scope =
                rt::scoped(Isolate_Scope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )));
            BasicPersistent::<Wrappable, StrongPersistentPolicy>::op_assign_Wrappable_ptr(
                &raw mut obj,
                cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_f124e(HeapBase::object_allocator(
                    cpp_heap as *mut HeapBase,
                )
                    as *mut AllocationHandle),
            );
        }
        // Exit and unlock the isolate, allowing the thread to lock and enter.
        let mut thread = make_unique_ThreadUsingV8Locker_0(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            cpp_heap,
            &raw mut obj,
        );
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
        Thread::Join(thread.op_arrow() as *mut Thread);
        {
            rt::local!(locker, Locker);
            Locker::ctor(
                locker,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
            );
            let _locker_2 = rt::guard(locker);
            let _isolate_scope_2 =
                rt::scoped(Isolate_Scope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )));
            BasicPersistent::<Wrappable, StrongPersistentPolicy>::internal_Clear_c443d(&raw mut obj);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_ctor_964b7(
            this as *mut WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapMinimalTest_UsingV8Locker_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapMinimalTest_UsingV8Locker_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapMinimalTest_UsingV8Locker_Test_test_info_() {
    *UnifiedHeapMinimalTest_UsingV8Locker_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_57da_757da);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapMinimalTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"UsingV8Locker".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 900);
            t_2.live()
        }, GetTypeId_0f11(), SuiteApiResolver::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 900), SuiteApiResolver::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 900), __Cr_unique_ptr_57da_757da::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapMinimalTest_UsingV8Locker_Test>>(TestFactoryImpl::<UnifiedHeapMinimalTest_UsingV8Locker_Test>::internal_new_585e0());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl UnifiedHeapMinimalTest_UsingV8Locker_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_dtor_c29bf(
            this as *mut WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedWithConservativeGCInCtor {
    pub data_: TracedReference<Private>,
}

impl WrappedWithConservativeGCInCtor {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        isolate: *mut Isolate,
        data: Local<Private>,
        gc: UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test_TestBody_Lambda,
    ) {
        TracedReference::<Private>::ctor_Isolate_ptr(&raw mut (*this).data_, isolate, data);
        // A GC here means that the object is in construction and data_ will be
        // traced conservatively. If we miss out on handling the TracedReference it
        // will be zapped.
        UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test_TestBody_Lambda::call(&raw const gc);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        // For completeness only as GC in ctor won't use the `Trace()` method.
        Visitor::Trace_172::<Private>(visitor, &raw const (*this).data_);
    }

    #[inline]
    pub unsafe fn data(this: *mut Self, isolate: *mut Isolate) -> Local<Private> {
        BasicTracedReference::<Private>::Get(&raw const (*this).data_.base, isolate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test {
    pub base: WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test),
    pub delete: unsafe fn(*mut UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test),
    pub Setup:
        unsafe fn(*mut UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test_vtable {
        destroy: UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        let object = MakeGarbageCollected_39a8(
            WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            ),
            &raw mut isolate,
            &mut Private::New(
                isolate,
                String_::NewFromUtf8Literal_i8_array_ref::<5, 5>(
                    isolate,
                    c"test".as_ptr() as *const [i8; 5],
                    new_string_type::kNormal,
                ),
            ),
            &mut UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test_TestBody_Lambda { this_: this },
        );
        let name = Private::Name(Local::<Private>::op_arrow(&WrappedWithConservativeGCInCtor::data(object, isolate)));
        rt::check!(Value::IsString(Local::<Value>::op_arrow(&raw const name)), V8_Fatal, c"name->IsString()");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_ctor_f1083(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test_test_info_() {
    *UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2b97);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WrappedWithConservativeGCInCtor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    954,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapTest(),
            SuiteApiResolver_UnifiedHeapTest::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                954,
            ),
            SuiteApiResolver_UnifiedHeapTest::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                954,
            ),
            unique_ptr_2b97::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test>>(
                    TestFactoryImpl::<UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test>::internal_new_3d889(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_dtor_17a71(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test_TestBody_Lambda {
    pub this_: *mut UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test,
}

impl UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectGarbageWithEmbedderStack(
            (*this).this_ as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            heap_sweeping_type::kAtomic,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test {
    pub base: WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test),
    pub delete: unsafe fn(*mut UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test),
    pub SetUp: unsafe fn(*mut UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test),
    pub TearDown: unsafe fn(*mut UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test),
    pub TestBody: unsafe fn(*mut UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test),
    pub Setup: unsafe fn(
        *mut UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test_vtable {
        destroy: UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test::dtor,
        delete: |p0| unsafe {
            UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).stress_incremental_marking.to_bool() {
            return;
        }
        if (*v8_flags.p()).stress_concurrent_allocation.to_bool() {
            return;
        }
        // This test should ensure that we trigger GC on cppgc allocations even when
        // incremental marking is disabled.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).incremental_marking, false);
        let initial_gc_count = Heap::ms_count(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        // Set the allocation limits close to current consumption to trigger GC
        // quickly.
        let current_old =
            Heap::OldGenerationConsumedBytes(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        let current_global =
            Heap::GlobalConsumedBytes(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        HeapLimits::SetAllocationLimit(
            Heap::limits(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)),
            current_old.wrapping_add((512 * KB) as usize),
            current_global.wrapping_add((512 * KB) as usize),
            c"TestBody".as_ptr(),
        );
        let mut i: usize = 0;
        while i < UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test_TestBody_kMaxAllocations
            && Heap::ms_count(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)) == initial_gc_count
        {
            MakeGarbageCollected_Wrappable_AdditionalBytes(
                WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                    this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                ),
                AdditionalBytes::new(
                    UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test_TestBody_kAllocationSize as u32,
                ),
            );
            i = i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_i32_i32(
                &raw mut gtest_ar,
                c"heap()->ms_count()".as_ptr(),
                c"initial_gc_count".as_ptr(),
                &Heap::ms_count(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)),
                &raw const initial_gc_count,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = Message::op_shl_i8_array_ref::<98>(t_1.live(), c"GC should have been triggered when allocation limits are reached even without incremental marking".as_ptr() as *const [i8; 98]) as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        992,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_ctor_f1083(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test_test_info_() {
    *UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_b264_ab264);
        <basic_string<i8>>::ctor_0(t_1.p(), c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TriggerGCWithNoIncrementalMarking".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    969,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapTest(),
            SuiteApiResolver_UnifiedHeapTest::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                969,
            ),
            SuiteApiResolver_UnifiedHeapTest::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                969,
            ),
            __Cr_unique_ptr_b264_ab264::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test>>(
                    TestFactoryImpl::<UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test>::internal_new_09aea(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_dtor_17a71(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
    }
}

pub const UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test_TestBody_kAllocationSize: usize = (16 * KB) as usize;

pub const UnifiedHeapTest_TriggerGCWithNoIncrementalMarking_Test_TestBody_kMaxAllocations: usize = KB as usize;
