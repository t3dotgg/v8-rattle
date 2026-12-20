// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc-js/unified-heap-unittest.cc

use crate::include::cppgc::allocation::{
    AdditionalBytes, AllocationDispatcher, AllocationDispatcher_2, CanContainMixins, ConstructWithIsolate, New,
    make_garbage_collected, make_garbage_collected_5, make_garbage_collected_allocation_handle_4,
    make_garbage_collected_allocation_handle_7, make_garbage_collected_with_additional_bytes_2,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::custom_space::{CustomSpace, CustomSpaceIndex};
use crate::include::cppgc::heap::HeapSweepingType;
use crate::include::cppgc::internal::finalizer_trait::DynDestroy;
use crate::include::cppgc::internal::pointer_policies::{StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::testing::StandaloneTestingHeap;
use crate::include::cppgc::visitor::Visitor;
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_cppgc::{CppHeap, CppHeapCreateParams, CustomSpaceStatisticsReceiver, TraceTraitTracedReference};
use crate::include::v8_internal::{KB, ValueHelper};
use crate::include::v8_isolate::{Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_locker::Locker;
use crate::include::v8_object::{Object, Private};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{NewStringType, Primitive, String, undefined};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::{BasicTracedReference, TracedReference, TracedReferenceBase};
use crate::include::v8_value::Value;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    Delete, UniquePtrUnifiedHeapDetachedTestStandAloneCppGCTest,
    UniquePtrUnifiedHeapDetachedTestStandaloneTestingHeapTest, UniquePtrUnifiedHeapMinimalTestUsingV8LockerTest,
    UniquePtrUnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest,
    UniquePtrUnifiedHeapTestFindingV8ToCppReferenceTest,
    UniquePtrUnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest,
    UniquePtrUnifiedHeapTestOnStackReferencesAreTemporaryTest, UniquePtrUnifiedHeapTestOnlyGCTest,
    UniquePtrUnifiedHeapTestResetReferenceInDestructorTest, UniquePtrUnifiedHeapTestTracedReferenceCopyTest,
    UniquePtrUnifiedHeapTestTracedReferenceHandlesDoNotLeakTest, UniquePtrUnifiedHeapTestTracedReferenceMoveTest,
    UniquePtrUnifiedHeapTestTracedReferenceOnStackTest, UniquePtrUnifiedHeapTestTracedReferenceRetainsFromStackTest,
    UniquePtrUnifiedHeapTestTracingInEphemeronsTest, UniquePtrUnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest,
    UniquePtrUnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest,
    UniquePtrUnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest,
    UniquePtrUnifiedHeapTestWrappedWithConservativeGCInCtorTest,
    UniquePtrUnifiedHeapTestWrapperWithTracedReferenceDataTest,
    UniquePtrUnifiedHeapTestWriteBarrierV8ToCppReferenceTest,
    UniquePtrUnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::{VectorCustomSpaceBase, vector};
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, cmp_ne_impl_usize, v8_fatal};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::strong_alias::{PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck};
use crate::src::common::globals::{AllocationSpace, GLOBAL_HANDLE_ZAP_VALUE, GarbageCollectionReason};
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValue, FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, direct_handle_tagged};
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::object_allocator::{AllocationHandle, ObjectAllocator};
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::src::heap::cppgc_js::cpp_heap;
use crate::src::heap::factory::Factory;
use crate::src::heap::gc_tracer::GCTracer;
use crate::src::heap::heap::{
    CompleteSweepingReason, DisableConservativeStackScanningScopeForTesting, EmbedderStackStateOrigin,
    EmbedderStackStateScope, Heap, SweepingForcedFinalizationMode,
};
use crate::src::heap::heap_controller::HeapLimits;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::pump_message_loop;
use crate::src::objects::objects;
use crate::src::objects::casting::cast;
use crate::src::objects::js_collection::{JSWeakCollection, JSWeakMap};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::test_::unittests::copies::lib::memory::make_unique_0_thread_using_v8_locker;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_168_VALUE, SOURCE_LOCATION_IMPL_317_VALUE, SOURCE_LOCATION_IMPL_336_VALUE,
    SOURCE_LOCATION_IMPL_414_VALUE, SOURCE_LOCATION_IMPL_424_VALUE, SOURCE_LOCATION_IMPL_438_VALUE,
    SOURCE_LOCATION_IMPL_448_VALUE, SOURCE_LOCATION_IMPL_553_VALUE, SOURCE_LOCATION_IMPL_557_VALUE,
    SOURCE_LOCATION_IMPL_92_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_gt_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_heap_internals, get_type_id_test_with_platform_with_cpp_heap, get_type_id_unified_heap_test,
    get_type_id_unified_heap_test_with_random_gc_interval,
    get_type_id_with_cpp_heap_with_allocation_before_configure_heap, get_type_id_with_cpp_heap_with_custom_space,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_utils::{UnifiedHeapTest, WithUnifiedHeap, WrapperHelper};
use crate::test_::unittests::heap::heap_utils::{
    ManualGCScope, TestWithHeapInternals, WithCppHeap, WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap,
    WithHeapInternalsWithCppHeapWithCustomSpace, invoke_major_gc, is_new_object_in_correct_generation,
};
use crate::test_::unittests::test_utils::{
    CountersMode, IsolateWrapper, TestWithPlatform, WithContextMixin, WithInternalIsolateMixin,
    WithInternalIsolateMixinWithCppHeap, WithIsolateMixin, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Wrappable {
    pub wrapper: TracedReference<Object>,
}

impl Wrappable {
    #[inline]
    pub unsafe fn new() -> Self { Self { wrapper: TracedReference::<Object>::new() } }
}

rt::forward!(Wrappable as New: new() -> Self = Self::new);

impl Wrappable {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { *DESTRUCTOR_CALLCOUNT.p() = (*DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1); }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_object::<TracedReference<Object>, TraceTraitTracedReference<TracedReference<Object>>>(
            visitor,
            &raw const (*this).wrapper,
        );
    }
}

rt::forward!(Wrappable as DynDestroy: dyn_destroy(this: *mut Self) = Self::destroy);

pub static DESTRUCTOR_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestOnlyGCTest {
    pub base: UnifiedHeapTest,
}

impl UnifiedHeapTestOnlyGCTest {
    pub unsafe fn test_body(this: *mut Self) {
        UnifiedHeapTest::collect_garbage_with_embedder_stack(this as *mut UnifiedHeapTest, HeapSweepingType::Atomic);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"OnlyGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                61,
            ))
            .0,
            get_type_id_unified_heap_test(),
            SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                61,
            ),
            SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                61,
            ),
            UniquePtrUnifiedHeapTestOnlyGCTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<UnifiedHeapTestOnlyGCTest>,
                    UniquePtrUnifiedHeapTestOnlyGCTest,
                >(
                    TestFactoryImpl::<UnifiedHeapTestOnlyGCTest>::new_unified_heap_test_only_gc_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapTestOnlyGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnifiedHeapTest::construct(this as *mut UnifiedHeapTest);
        *(this as *mut *const rt::Table) = rt::table!(UNIFIED_HEAP_TEST_ONLY_GC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnifiedHeapTest::destroy(this as *mut UnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestOnlyGCTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTestOnlyGCTest),
    pub delete: unsafe fn(*mut UnifiedHeapTestOnlyGCTest),
    pub set_up: unsafe fn(*mut UnifiedHeapTestOnlyGCTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapTestOnlyGCTest),
    pub test_body: unsafe fn(*mut UnifiedHeapTestOnlyGCTest),
    pub setup: unsafe fn(*mut UnifiedHeapTestOnlyGCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_TEST_ONLY_GC_TEST_VTABLE: rt::Const<(rt::VTable<UnifiedHeapTestOnlyGCTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnifiedHeapTestOnlyGCTestVtable {
            destroy: UnifiedHeapTestOnlyGCTest::destroy,
            delete: |p0| unsafe {
                UnifiedHeapTestOnlyGCTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UnifiedHeapTestOnlyGCTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestFindingV8ToCppReferenceTest {
    pub base: UnifiedHeapTest,
}

impl UnifiedHeapTestFindingV8ToCppReferenceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let wrappable_object =
            make_garbage_collected::<Wrappable, AllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>, 0>(
                UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
            );
        let api_object = WrapperHelper::create_wrapper(
            Isolate::get_current_context(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )),
            wrappable_object as *mut rt::c_void,
            std::ptr::null::<i8>(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(api_object.base.base.is_empty()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                        68,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"api_object.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // With direct locals, api_object may be invalid after a stackless GC.
        let handle_api_object = Utils::open_indirect_handle_object(Local::<Object>::deref(&raw const api_object));
        *DESTRUCTOR_CALLCOUNT.p() = 0;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &0,
                DESTRUCTOR_CALLCOUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        UnifiedHeapTest::collect_garbage_without_embedder_stack(this as *mut UnifiedHeapTest, HeapSweepingType::Atomic);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &0,
                DESTRUCTOR_CALLCOUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        WrapperHelper::reset_wrappable_connection(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Utils::to_local::<JSReceiver, Object>(handle_api_object),
        );
        UnifiedHeapTest::collect_garbage_without_embedder_stack(this as *mut UnifiedHeapTest, HeapSweepingType::Atomic);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &1,
                DESTRUCTOR_CALLCOUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_TEST_FINDING_V8_TO_CPP_REFERENCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_finding_v8_to_cpp_reference_test_test_info() {
    *UNIFIED_HEAP_TEST_FINDING_V8_TO_CPP_REFERENCE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FindingV8ToCppReference".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 63)).0, get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 63), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 63), UniquePtrUnifiedHeapTestFindingV8ToCppReferenceTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<UnifiedHeapTestFindingV8ToCppReferenceTest>, UniquePtrUnifiedHeapTestFindingV8ToCppReferenceTest>(TestFactoryImpl::<UnifiedHeapTestFindingV8ToCppReferenceTest>::new_unified_heap_test_finding_v8_to_cpp_reference_test())).0) as *mut TestFactoryBase)
    };
}

impl UnifiedHeapTestFindingV8ToCppReferenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnifiedHeapTest::construct(this as *mut UnifiedHeapTest);
        *(this as *mut *const rt::Table) = rt::table!(UNIFIED_HEAP_TEST_FINDING_V8_TO_CPP_REFERENCE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnifiedHeapTest::destroy(this as *mut UnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestFindingV8ToCppReferenceTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTestFindingV8ToCppReferenceTest),
    pub delete: unsafe fn(*mut UnifiedHeapTestFindingV8ToCppReferenceTest),
    pub set_up: unsafe fn(*mut UnifiedHeapTestFindingV8ToCppReferenceTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapTestFindingV8ToCppReferenceTest),
    pub test_body: unsafe fn(*mut UnifiedHeapTestFindingV8ToCppReferenceTest),
    pub setup: unsafe fn(*mut UnifiedHeapTestFindingV8ToCppReferenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_TEST_FINDING_V8_TO_CPP_REFERENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTestFindingV8ToCppReferenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTestFindingV8ToCppReferenceTestVtable {
        destroy: UnifiedHeapTestFindingV8ToCppReferenceTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapTestFindingV8ToCppReferenceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapTestFindingV8ToCppReferenceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestWriteBarrierV8ToCppReferenceTest {
    pub base: UnifiedHeapTest,
}

impl UnifiedHeapTestWriteBarrierV8ToCppReferenceTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() {
            return;
        }
        let wrappable =
            make_garbage_collected::<Wrappable, AllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>, 0>(
                UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
            ) as *mut rt::c_void;
        let api_object = WrapperHelper::create_wrapper(
            Isolate::get_current_context(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null::<i8>(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(api_object.base.base.is_empty()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                        87,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"api_object.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // With direct locals, api_object may be invalid after a stackless GC.
        let handle_api_object = Utils::open_indirect_handle_object(Local::<Object>::deref(&raw const api_object));
        // Create an additional Global that gets picked up by the incremetnal marker
        // as root.
        let _global = rt::scoped(Global::<Object>::with_isolate(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            api_object,
        ));
        *DESTRUCTOR_CALLCOUNT.p() = 0;
        WrapperHelper::reset_wrappable_connection(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            api_object,
        );
        TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, true);
        WrapperHelper::set_wrappable_connection(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Utils::to_local::<JSReceiver, Object>(handle_api_object),
            wrappable,
        );
        UnifiedHeapTest::collect_garbage_without_embedder_stack(this as *mut UnifiedHeapTest, HeapSweepingType::Atomic);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &0,
                DESTRUCTOR_CALLCOUNT.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_TEST_WRITE_BARRIER_V8_TO_CPP_REFERENCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_write_barrier_v8_to_cpp_reference_test_test_info() {
    *UNIFIED_HEAP_TEST_WRITE_BARRIER_V8_TO_CPP_REFERENCE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WriteBarrierV8ToCppReference".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 81)).0, get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 81), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 81), UniquePtrUnifiedHeapTestWriteBarrierV8ToCppReferenceTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<UnifiedHeapTestWriteBarrierV8ToCppReferenceTest>, UniquePtrUnifiedHeapTestWriteBarrierV8ToCppReferenceTest>(TestFactoryImpl::<UnifiedHeapTestWriteBarrierV8ToCppReferenceTest>::new_unified_heap_test_write_barrier_v8_to_cpp_reference_test())).0) as *mut TestFactoryBase)
    };
}

impl UnifiedHeapTestWriteBarrierV8ToCppReferenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnifiedHeapTest::construct(this as *mut UnifiedHeapTest);
        *(this as *mut *const rt::Table) = rt::table!(UNIFIED_HEAP_TEST_WRITE_BARRIER_V8_TO_CPP_REFERENCE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnifiedHeapTest::destroy(this as *mut UnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestWriteBarrierV8ToCppReferenceTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTestWriteBarrierV8ToCppReferenceTest),
    pub delete: unsafe fn(*mut UnifiedHeapTestWriteBarrierV8ToCppReferenceTest),
    pub set_up: unsafe fn(*mut UnifiedHeapTestWriteBarrierV8ToCppReferenceTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapTestWriteBarrierV8ToCppReferenceTest),
    pub test_body: unsafe fn(*mut UnifiedHeapTestWriteBarrierV8ToCppReferenceTest),
    pub setup: unsafe fn(*mut UnifiedHeapTestWriteBarrierV8ToCppReferenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_TEST_WRITE_BARRIER_V8_TO_CPP_REFERENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTestWriteBarrierV8ToCppReferenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTestWriteBarrierV8ToCppReferenceTestVtable {
        destroy: UnifiedHeapTestWriteBarrierV8ToCppReferenceTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapTestWriteBarrierV8ToCppReferenceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapTestWriteBarrierV8ToCppReferenceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestTracedReferenceRetainsFromStackTest {
    pub base: UnifiedHeapTest,
}

impl UnifiedHeapTestTracedReferenceRetainsFromStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut holder = TracedReference::<Object>::new();
        {
            let _inner_handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let local = Object::make(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Value::is_object(Local::<Object>::arrow(
                            &raw const local
                        )
                            as *const Value)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                            141,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"local->IsObject()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            TracedReference::<Object>::reset(
                &raw mut holder,
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                &raw const local,
            );
        }
        UnifiedHeapTest::collect_garbage_with_embedder_stack(this as *mut UnifiedHeapTest, HeapSweepingType::Atomic);
        let local = BasicTracedReference::<Object>::get(
            &raw const holder.base,
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_object(Local::<Object>::arrow(
                        &raw const local
                    )
                        as *const Value)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                        146,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"local->IsObject()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_TEST_TRACED_REFERENCE_RETAINS_FROM_STACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_traced_reference_retains_from_stack_test_test_info() {
    *UNIFIED_HEAP_TEST_TRACED_REFERENCE_RETAINS_FROM_STACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TracedReferenceRetainsFromStack".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 136)).0, get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 136), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 136), UniquePtrUnifiedHeapTestTracedReferenceRetainsFromStackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<UnifiedHeapTestTracedReferenceRetainsFromStackTest>, UniquePtrUnifiedHeapTestTracedReferenceRetainsFromStackTest>(TestFactoryImpl::<UnifiedHeapTestTracedReferenceRetainsFromStackTest>::new_unified_heap_test_traced_reference_retains_from_stack_test())).0) as *mut TestFactoryBase)
    };
}

impl UnifiedHeapTestTracedReferenceRetainsFromStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnifiedHeapTest::construct(this as *mut UnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            rt::table!(UNIFIED_HEAP_TEST_TRACED_REFERENCE_RETAINS_FROM_STACK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnifiedHeapTest::destroy(this as *mut UnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestTracedReferenceRetainsFromStackTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTestTracedReferenceRetainsFromStackTest),
    pub delete: unsafe fn(*mut UnifiedHeapTestTracedReferenceRetainsFromStackTest),
    pub set_up: unsafe fn(*mut UnifiedHeapTestTracedReferenceRetainsFromStackTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapTestTracedReferenceRetainsFromStackTest),
    pub test_body: unsafe fn(*mut UnifiedHeapTestTracedReferenceRetainsFromStackTest),
    pub setup: unsafe fn(*mut UnifiedHeapTestTracedReferenceRetainsFromStackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_TEST_TRACED_REFERENCE_RETAINS_FROM_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTestTracedReferenceRetainsFromStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTestTracedReferenceRetainsFromStackTestVtable {
        destroy: UnifiedHeapTestTracedReferenceRetainsFromStackTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapTestTracedReferenceRetainsFromStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapTestTracedReferenceRetainsFromStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeapWithAllocationBeforeConfigureHeap {
    pub base: TestWithPlatform,
    pub weak_holder: BasicPersistent<Wrappable, WeakPersistentPolicy>,
}

impl WithCppHeapWithAllocationBeforeConfigureHeap {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE);
        BasicPersistent::<Wrappable, WeakPersistentPolicy>::destroy(&raw mut (*this).weak_holder);
        TestWithPlatform::destroy(this as *mut TestWithPlatform);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr = rt::table!(WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE);
        (*this).weak_holder =
            BasicPersistent::<Wrappable, WeakPersistentPolicy>::new(SourceLocation::current(source_location {
                __ptr: SOURCE_LOCATION_IMPL_168_VALUE.p(),
            }));
        rt::scoped!(unique_ptr<CppHeap, default_delete<CppHeap>>, heap = CppHeap::create(V8::get_current_platform(), &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(VectorCustomSpaceBase::new()).0)).0));
        let object =
            make_garbage_collected::<Wrappable, AllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>, 0>(
                CppHeap::get_allocation_handle(heap.arrow()),
            );
        {
            rt::temp!(t, BasicPersistent<Wrappable, WeakPersistentPolicy>);
            BasicPersistent::<Wrappable, WeakPersistentPolicy>::construct_wrappable(
                t.p(),
                object,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_424_VALUE.p() }),
            );
            BasicPersistent::<Wrappable, WeakPersistentPolicy>::assign_move(&raw mut (*this).weak_holder, t.live());
        }
        IsolateWrapper::set_cpp_heap_for_next_isolate(unique_ptr::<CppHeap, default_delete<CppHeap>>::new_move(
            &raw mut heap,
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeapWithAllocationBeforeConfigureHeapVtable {
    pub destroy: unsafe fn(*mut WithCppHeapWithAllocationBeforeConfigureHeap),
    pub delete: unsafe fn(*mut WithCppHeapWithAllocationBeforeConfigureHeap),
    pub set_up: unsafe fn(*mut WithCppHeapWithAllocationBeforeConfigureHeap),
    pub tear_down: unsafe fn(*mut WithCppHeapWithAllocationBeforeConfigureHeap),
    pub test_body: unsafe fn(*mut WithCppHeapWithAllocationBeforeConfigureHeap),
    pub setup: unsafe fn(*mut WithCppHeapWithAllocationBeforeConfigureHeap) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE: rt::Const<(
    rt::VTable<WithCppHeapWithAllocationBeforeConfigureHeapVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithCppHeapWithAllocationBeforeConfigureHeapVtable {
        destroy: WithCppHeapWithAllocationBeforeConfigureHeap::destroy,
        delete: |p0| unsafe {
            WithCppHeapWithAllocationBeforeConfigureHeap::destroy(p0);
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
pub struct UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest {
    pub base: WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap>>,
}

impl UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest {
    pub unsafe fn test_body(this: *mut Self) {
        let js_heap =
            isolate::Isolate::heap_mut(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
                >,
            >::isolate_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<
                        WithIsolateMixin<
                            WithCppHeapWithAllocationBeforeConfigureHeap,
                            { CountersMode::NoCounters as u32 },
                        >,
                    >,
                >,
            ));
        let cpp_heap = cpp_heap::CppHeap::from(Heap::cpp_heap(isolate::Isolate::heap_mut(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
                >,
            >::isolate_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<
                        WithIsolateMixin<
                            WithCppHeapWithAllocationBeforeConfigureHeap,
                            { CountersMode::NoCounters as u32 },
                        >,
                    >,
                >,
            ),
        )));
        rt::object!(
            weak_holder = BasicPersistent::<Wrappable, WeakPersistentPolicy>::construct_move(
                &raw mut (*(this as *mut WithCppHeapWithAllocationBeforeConfigureHeap)).weak_holder
            )
        );
        WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap::invoke_major_gc(
            this as *mut WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap,
        );
        Sweeper::finish_if_running(HeapBase::sweeper_mut(cpp_heap::CppHeap::as_base(cpp_heap)));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new::<BasicPersistent<Wrappable, WeakPersistentPolicy>>(
                        weak_holder
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                        182,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak_holder".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::object!(
                stack_scope = EmbedderStackStateScope::construct(
                    js_heap,
                    EmbedderStackStateOrigin::ExplicitInvocation,
                    EmbedderStackState::NoHeapPointers
                )
            );
            WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap::invoke_major_gc(
                this as *mut WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap,
            );
            Sweeper::finish_if_running(HeapBase::sweeper_mut(cpp_heap::CppHeap::as_base(cpp_heap)));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new::<BasicPersistent<Wrappable, WeakPersistentPolicy>>(
                            weak_holder
                        ),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                            190,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak_holder".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_TEST_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_ALLOCATION_BEFORE_CONFIGURE_HEAP_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_with_allocation_before_configure_heap_allocation_before_configure_heap_test_test_info()
 {
    *UNIFIED_HEAP_TEST_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_ALLOCATION_BEFORE_CONFIGURE_HEAP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"UnifiedHeapTestWithAllocationBeforeConfigureHeap".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AllocationBeforeConfigureHeap".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 175)).0, get_type_id_with_cpp_heap_with_allocation_before_configure_heap(), SuiteApiResolver::<WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap>>>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 175), SuiteApiResolver::<WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap>>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 175), UniquePtrUnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest>, UniquePtrUnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest>(TestFactoryImpl::<UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest>::new_unified_heap_test_with_allocation_before_configure_heap_allocation_before_configure_heap_test())).0) as *mut TestFactoryBase)
    };
}

impl UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap>>::construct(
            this as *mut WithUnifiedHeap<
                WithContextMixin<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap>,
            >,
        );
        *(this as *mut *const rt::Table) = rt::table!(
            UNIFIED_HEAP_TEST_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_ALLOCATION_BEFORE_CONFIGURE_HEAP_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap>>::destroy(
            this as *mut WithUnifiedHeap<
                WithContextMixin<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest),
    pub delete: unsafe fn(*mut UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest),
    pub set_up: unsafe fn(*mut UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest),
    pub test_body: unsafe fn(*mut UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest),
    pub setup: unsafe fn(
        *mut UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_TEST_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_ALLOCATION_BEFORE_CONFIGURE_HEAP_TEST_VTABLE:
    rt::Const<(rt::VTable<UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTestVtable {
            destroy: UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest::destroy,
            delete: |p0| unsafe {
                UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapDetachedTestStandAloneCppGCTest {
    pub base: TestWithHeapInternals,
}

impl UnifiedHeapDetachedTestStandAloneCppGCTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test ensures that stand-alone C++ GC are possible when using CppHeap. This
        // works even in the presence of wrappables using TracedReference as long
        // as the reference is empty.
        rt::scoped!(unique_ptr<CppHeap, default_delete<CppHeap>>, heap = CppHeap::create(V8::get_current_platform(), &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(VectorCustomSpaceBase::new()).0)).0));
        let object =
            make_garbage_collected::<Wrappable, AllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>, 0>(
                CppHeap::get_allocation_handle(heap.arrow()),
            );
        rt::object!(
            weak_holder = BasicPersistent::<Wrappable, WeakPersistentPolicy>::construct_wrappable(
                object,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_336_VALUE.p() })
            )
        );
        CppHeap::enable_detached_garbage_collections_for_testing(heap.arrow());
        CppHeap::collect_garbage_for_testing(heap.arrow(), EmbedderStackState::MayContainHeapPointers);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new::<BasicPersistent<Wrappable, WeakPersistentPolicy>>(
                        weak_holder
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                        208,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak_holder".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        CppHeap::collect_garbage_for_testing(heap.arrow(), EmbedderStackState::NoHeapPointers);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new::<BasicPersistent<Wrappable, WeakPersistentPolicy>>(
                        weak_holder
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                        213,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak_holder".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_DETACHED_TEST_STAND_ALONE_CPP_GC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_detached_test_stand_alone_cpp_gc_test_test_info() {
    *UNIFIED_HEAP_DETACHED_TEST_STAND_ALONE_CPP_GC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"UnifiedHeapDetachedTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"StandAloneCppGC".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 194)).0, get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 194), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 194), UniquePtrUnifiedHeapDetachedTestStandAloneCppGCTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<UnifiedHeapDetachedTestStandAloneCppGCTest>, UniquePtrUnifiedHeapDetachedTestStandAloneCppGCTest>(TestFactoryImpl::<UnifiedHeapDetachedTestStandAloneCppGCTest>::new_unified_heap_detached_test_stand_alone_cpp_gc_test())).0) as *mut TestFactoryBase)
    };
}

impl UnifiedHeapDetachedTestStandAloneCppGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) = rt::table!(UNIFIED_HEAP_DETACHED_TEST_STAND_ALONE_CPP_GC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapDetachedTestStandAloneCppGCTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapDetachedTestStandAloneCppGCTest),
    pub delete: unsafe fn(*mut UnifiedHeapDetachedTestStandAloneCppGCTest),
    pub set_up: unsafe fn(*mut UnifiedHeapDetachedTestStandAloneCppGCTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapDetachedTestStandAloneCppGCTest),
    pub test_body: unsafe fn(*mut UnifiedHeapDetachedTestStandAloneCppGCTest),
    pub setup: unsafe fn(*mut UnifiedHeapDetachedTestStandAloneCppGCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_DETACHED_TEST_STAND_ALONE_CPP_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapDetachedTestStandAloneCppGCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapDetachedTestStandAloneCppGCTestVtable {
        destroy: UnifiedHeapDetachedTestStandAloneCppGCTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapDetachedTestStandAloneCppGCTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapDetachedTestStandAloneCppGCTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapDetachedTestStandaloneTestingHeapTest {
    pub base: TestWithHeapInternals,
}

impl UnifiedHeapDetachedTestStandaloneTestingHeapTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Perform garbage collection through the StandaloneTestingHeap API.
        rt::scoped!(unique_ptr<CppHeap, default_delete<CppHeap>>, cpp_heap = CppHeap::create(V8::get_current_platform(), &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(VectorCustomSpaceBase::new()).0)).0));
        CppHeap::enable_detached_garbage_collections_for_testing(cpp_heap.arrow());
        rt::local!(heap = StandaloneTestingHeap::construct(CppHeap::get_heap_handle(cpp_heap.arrow())));
        StandaloneTestingHeap::start_garbage_collection(heap);
        StandaloneTestingHeap::perform_marking_step(heap, EmbedderStackState::NoHeapPointers);
        StandaloneTestingHeap::finalize_garbage_collection(heap, EmbedderStackState::NoHeapPointers);
    }
}

pub static UNIFIED_HEAP_DETACHED_TEST_STANDALONE_TESTING_HEAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_detached_test_standalone_testing_heap_test_test_info() {
    *UNIFIED_HEAP_DETACHED_TEST_STANDALONE_TESTING_HEAP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"UnifiedHeapDetachedTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"StandaloneTestingHeap".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 217)).0, get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 217), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 217), UniquePtrUnifiedHeapDetachedTestStandaloneTestingHeapTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<UnifiedHeapDetachedTestStandaloneTestingHeapTest>, UniquePtrUnifiedHeapDetachedTestStandaloneTestingHeapTest>(TestFactoryImpl::<UnifiedHeapDetachedTestStandaloneTestingHeapTest>::new_unified_heap_detached_test_standalone_testing_heap_test())).0) as *mut TestFactoryBase)
    };
}

impl UnifiedHeapDetachedTestStandaloneTestingHeapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) = rt::table!(UNIFIED_HEAP_DETACHED_TEST_STANDALONE_TESTING_HEAP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapDetachedTestStandaloneTestingHeapTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapDetachedTestStandaloneTestingHeapTest),
    pub delete: unsafe fn(*mut UnifiedHeapDetachedTestStandaloneTestingHeapTest),
    pub set_up: unsafe fn(*mut UnifiedHeapDetachedTestStandaloneTestingHeapTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapDetachedTestStandaloneTestingHeapTest),
    pub test_body: unsafe fn(*mut UnifiedHeapDetachedTestStandaloneTestingHeapTest),
    pub setup: unsafe fn(*mut UnifiedHeapDetachedTestStandaloneTestingHeapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_DETACHED_TEST_STANDALONE_TESTING_HEAP_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapDetachedTestStandaloneTestingHeapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapDetachedTestStandaloneTestingHeapTestVtable {
        destroy: UnifiedHeapDetachedTestStandaloneTestingHeapTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapDetachedTestStandaloneTestingHeapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapDetachedTestStandaloneTestingHeapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpaceForTest {
    pub base: CustomSpace<CustomSpaceForTest>,
}

impl CustomSpaceForTest {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::new() };
        this.base.base.vptr = rt::table!(CUSTOM_SPACE_FOR_TEST_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CustomSpaceForTestVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CustomSpace::<Self>::destroy(this as *mut CustomSpace<Self>); }
}

rt::forward!(CustomSpaceForTest as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl CustomSpaceForTest {
    pub const SPACE_INDEX: usize = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpaceForTestVtable {
    pub destroy: unsafe fn(*mut CustomSpaceForTest),
    pub delete: unsafe fn(*mut CustomSpaceForTest),
    pub get_custom_space_index: unsafe fn(*const CustomSpaceForTest) -> CustomSpaceIndex,
    pub is_compactable: unsafe fn(*const CustomSpaceForTest) -> bool,
}

pub static CUSTOM_SPACE_FOR_TEST_VTABLE: rt::Const<(rt::VTable<CustomSpaceForTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CustomSpaceForTestVtable {
            destroy: CustomSpaceForTest::destroy,
            delete: |p0| unsafe {
                CustomSpaceForTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_custom_space_index: |p0| unsafe {
                CustomSpace::<CustomSpaceForTest>::get_custom_space_index(p0 as *const CustomSpace<CustomSpaceForTest>)
            },
            is_compactable: |p0| unsafe {
                CustomSpace::<CustomSpaceForTest>::is_compactable(p0 as *const CustomSpace<CustomSpaceForTest>)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatisticsReceiver {
    pub base: CustomSpaceStatisticsReceiver,
    pub expected_space_index: CustomSpaceIndex,
    pub expected_bytes: usize,
}

impl StatisticsReceiver {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const StatisticsReceiverVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CustomSpaceStatisticsReceiver::destroy(this as *mut CustomSpaceStatisticsReceiver);
    }
}

rt::forward!(StatisticsReceiver as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl StatisticsReceiver {
    #[inline]
    pub unsafe fn new(space_index: CustomSpaceIndex, bytes: usize) -> Self {
        let mut this = Self {
            base: CustomSpaceStatisticsReceiver::new(),
            expected_space_index: space_index,
            expected_bytes: bytes,
        };
        this.base.vptr = rt::table!(STATISTICS_RECEIVER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn allocated_bytes(this: *mut Self, space_index: CustomSpaceIndex, bytes: usize) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_space_index_.value".as_ptr(),
                c"space_index.value".as_ptr(),
                &raw const (*this).expected_space_index.value,
                &raw const space_index.value,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        253,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_bytes_".as_ptr(),
                c"bytes".as_ptr(),
                &raw const (*this).expected_bytes,
                &raw const bytes,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        254,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        *NUM_CALLS.p() = (*NUM_CALLS.p()).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatisticsReceiverVtable {
    pub destroy: unsafe fn(*mut StatisticsReceiver),
    pub delete: unsafe fn(*mut StatisticsReceiver),
    pub allocated_bytes: unsafe fn(*mut StatisticsReceiver, usize, usize),
}

pub static STATISTICS_RECEIVER_VTABLE: rt::Const<(rt::VTable<StatisticsReceiverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StatisticsReceiverVtable {
            destroy: StatisticsReceiver::destroy,
            delete: |p0| unsafe {
                StatisticsReceiver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            allocated_bytes: |p0, p1, p2| unsafe { StatisticsReceiver::allocated_bytes(p0, rt::same_bytes(p1), p2) },
        },
    },));

pub static NUM_CALLS: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub data: [i8; KB as usize],
}

impl GCed {
    #[inline]
    pub unsafe fn get_allocated_size() -> usize { size_of::<Self>() + size_of::<HeapObjectHeader>() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeapWithCustomSpace {
    pub base: TestWithPlatform,
}

impl WithCppHeapWithCustomSpace {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithPlatform::destroy(this as *mut TestWithPlatform); }

    #[inline]
    pub unsafe fn get_custom_spaces(ret: *mut VectorCustomSpaceBase) {
        *ret = VectorCustomSpaceBase::new();
        let _custom_spaces = rt::guard(ret);
        VectorCustomSpaceBase::emplace_back_custom_space_for_test(
            ret,
            &mut rt::scoped(make_unique::<
                CustomSpaceForTest,
                unique_ptr<CustomSpaceForTest, default_delete<CustomSpaceForTest>>,
            >(CustomSpaceForTest::new()))
            .0,
        );
        core::mem::forget(_custom_spaces);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr = rt::table!(WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE);
        {
            rt::temp!(t, VectorCustomSpaceBase);
            rt::temp!(t_2, CppHeapCreateParams);
            IsolateWrapper::set_cpp_heap_for_next_isolate(CppHeap::create(V8::get_current_platform(), {
                Self::get_custom_spaces(t.p());
                *t_2.p() = CppHeapCreateParams::new(t.live());
                t_2.live()
            }));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeapWithCustomSpaceVtable {
    pub destroy: unsafe fn(*mut WithCppHeapWithCustomSpace),
    pub delete: unsafe fn(*mut WithCppHeapWithCustomSpace),
    pub set_up: unsafe fn(*mut WithCppHeapWithCustomSpace),
    pub tear_down: unsafe fn(*mut WithCppHeapWithCustomSpace),
    pub test_body: unsafe fn(*mut WithCppHeapWithCustomSpace),
    pub setup: unsafe fn(*mut WithCppHeapWithCustomSpace) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE: rt::Const<(rt::VTable<WithCppHeapWithCustomSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithCppHeapWithCustomSpaceVtable {
            destroy: WithCppHeapWithCustomSpace::destroy,
            delete: |p0| unsafe {
                WithCppHeapWithCustomSpace::destroy(p0);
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
pub struct UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest {
    pub base: WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>,
}

impl UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest {
    pub unsafe fn test_body(this: *mut Self) {
        *NUM_CALLS.p() = 0;
        // Initial state.
        cpp_heap::CppHeap::collect_custom_space_statistics_at_last_gc(
            WithUnifiedHeap::<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>::cpp_heap(
                this as *const WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>,
            ),
            &mut rt::scoped(vector::<CustomSpaceIndex, allocator<CustomSpaceIndex>>::from_initializer_list(
                initializer_list::of(&[CustomSpaceIndex::new(CustomSpaceForTest::SPACE_INDEX)]),
            ))
            .0,
            unique_ptr::<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>::from_unique_ptr::<
                unique_ptr<StatisticsReceiver, default_delete<StatisticsReceiver>>,
                StatisticsReceiver,
            >(
                &mut rt::scoped(make_unique::<
                    StatisticsReceiver,
                    unique_ptr<StatisticsReceiver, default_delete<StatisticsReceiver>>,
                >(StatisticsReceiver::new(
                    CustomSpaceIndex::new(CustomSpaceForTest::SPACE_INDEX),
                    0,
                )))
                .0,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"StatisticsReceiver::num_calls_".as_ptr(),
                &1,
                NUM_CALLS.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        330,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // State unpdated only after GC.
        rt::object!(
            live_obj = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected_allocation_handle_4::<
                    GCed,
                    AllocationDispatcher_2<GCed, CustomSpaceForTest>,
                    { CustomSpaceForTest::SPACE_INDEX },
                >(
                    WithUnifiedHeap::<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>::allocation_handle(
                        this as *mut WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>
                    )
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_92_VALUE.p() })
            )
        );
        make_garbage_collected_allocation_handle_4::<
            GCed,
            AllocationDispatcher_2<GCed, CustomSpaceForTest>,
            { CustomSpaceForTest::SPACE_INDEX },
        >(WithUnifiedHeap::<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>::allocation_handle(
            this as *mut WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>,
        ));
        cpp_heap::CppHeap::collect_custom_space_statistics_at_last_gc(
            WithUnifiedHeap::<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>::cpp_heap(
                this as *const WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>,
            ),
            &mut rt::scoped(vector::<CustomSpaceIndex, allocator<CustomSpaceIndex>>::from_initializer_list(
                initializer_list::of(&[CustomSpaceIndex::new(CustomSpaceForTest::SPACE_INDEX)]),
            ))
            .0,
            unique_ptr::<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>::from_unique_ptr::<
                unique_ptr<StatisticsReceiver, default_delete<StatisticsReceiver>>,
                StatisticsReceiver,
            >(
                &mut rt::scoped(make_unique::<
                    StatisticsReceiver,
                    unique_ptr<StatisticsReceiver, default_delete<StatisticsReceiver>>,
                >(StatisticsReceiver::new(
                    CustomSpaceIndex::new(CustomSpaceForTest::SPACE_INDEX),
                    0,
                )))
                .0,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"StatisticsReceiver::num_calls_".as_ptr(),
                &2,
                NUM_CALLS.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        339,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Check state after GC.
        WithUnifiedHeap::<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>::collect_garbage_without_embedder_stack(this as *mut WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>, HeapSweepingType::Atomic);
        cpp_heap::CppHeap::collect_custom_space_statistics_at_last_gc(
            WithUnifiedHeap::<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>::cpp_heap(
                this as *const WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>,
            ),
            &mut rt::scoped(vector::<CustomSpaceIndex, allocator<CustomSpaceIndex>>::from_initializer_list(
                initializer_list::of(&[CustomSpaceIndex::new(CustomSpaceForTest::SPACE_INDEX)]),
            ))
            .0,
            unique_ptr::<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>::from_unique_ptr::<
                unique_ptr<StatisticsReceiver, default_delete<StatisticsReceiver>>,
                StatisticsReceiver,
            >(
                &mut rt::scoped(make_unique::<
                    StatisticsReceiver,
                    unique_ptr<StatisticsReceiver, default_delete<StatisticsReceiver>>,
                >(StatisticsReceiver::new(
                    CustomSpaceIndex::new(CustomSpaceForTest::SPACE_INDEX),
                    GCed::get_allocated_size(),
                )))
                .0,
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"StatisticsReceiver::num_calls_".as_ptr(),
                &3,
                NUM_CALLS.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        346,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // State callback delayed during sweeping.
        rt::object!(
            another_live_obj = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected_allocation_handle_4::<
                    GCed,
                    AllocationDispatcher_2<GCed, CustomSpaceForTest>,
                    { CustomSpaceForTest::SPACE_INDEX },
                >(
                    WithUnifiedHeap::<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>::allocation_handle(
                        this as *mut WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>
                    )
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_448_VALUE.p() })
            )
        );
        while pump_message_loop(
            V8::get_current_platform(),
            WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>,
            ),
            MessageLoopBehavior::DoNotWait,
        ) {
            // Empty the message loop to avoid finalizing garbage collections through
            // unrelated tasks.
        }
        WithUnifiedHeap::<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>::collect_garbage_without_embedder_stack(this as *mut WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>, HeapSweepingType::IncrementalAndConcurrent);
        cpp_heap::CppHeap::collect_custom_space_statistics_at_last_gc(
            WithUnifiedHeap::<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>::cpp_heap(
                this as *const WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>,
            ),
            &mut rt::scoped(vector::<CustomSpaceIndex, allocator<CustomSpaceIndex>>::from_initializer_list(
                initializer_list::of(&[CustomSpaceIndex::new(CustomSpaceForTest::SPACE_INDEX)]),
            ))
            .0,
            unique_ptr::<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>::from_unique_ptr::<
                unique_ptr<StatisticsReceiver, default_delete<StatisticsReceiver>>,
                StatisticsReceiver,
            >(
                &mut rt::scoped(make_unique::<
                    StatisticsReceiver,
                    unique_ptr<StatisticsReceiver, default_delete<StatisticsReceiver>>,
                >(StatisticsReceiver::new(
                    CustomSpaceIndex::new(CustomSpaceForTest::SPACE_INDEX),
                    2usize.wrapping_mul(GCed::get_allocated_size()),
                )))
                .0,
            ),
        );
        while pump_message_loop(
            V8::get_current_platform(),
            WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>,
            ),
            MessageLoopBehavior::WaitForWork,
        ) {
            if 3 < *NUM_CALLS.p() {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Sweeper::is_sweeping_in_progress(
                                HeapBase::sweeper_mut(WithUnifiedHeap::<
                                    WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>,
                                >::cpp_heap(
                                    this as *const WithUnifiedHeap<
                                        WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>,
                                    >
                                ) as *mut HeapBase)
                            )),
                            expected_result: false
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, string);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                                368,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"cpp_heap().sweeper().IsSweepingInProgress()".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                break;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"StatisticsReceiver::num_calls_".as_ptr(),
                &4,
                NUM_CALLS.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        372,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_WITH_CUSTOM_SPACE_TEST_COLLECT_CUSTOM_SPACE_STATISTICS_AT_LAST_GC_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_with_custom_space_test_collect_custom_space_statistics_at_last_gc_test_test_info() {
    *UNIFIED_HEAP_WITH_CUSTOM_SPACE_TEST_COLLECT_CUSTOM_SPACE_STATISTICS_AT_LAST_GC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"UnifiedHeapWithCustomSpaceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CollectCustomSpaceStatisticsAtLastGC".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 323)).0, get_type_id_with_cpp_heap_with_custom_space(), SuiteApiResolver::<WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 323), SuiteApiResolver::<WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 323), UniquePtrUnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest>, UniquePtrUnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest>(TestFactoryImpl::<UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest>::new_unified_heap_with_custom_space_test_collect_custom_space_statistics_at_last_gc_test())).0) as *mut TestFactoryBase)
    };
}

impl UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>::construct(
            this as *mut WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(UNIFIED_HEAP_WITH_CUSTOM_SPACE_TEST_COLLECT_CUSTOM_SPACE_STATISTICS_AT_LAST_GC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>::destroy(
            this as *mut WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest),
    pub delete: unsafe fn(*mut UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest),
    pub set_up: unsafe fn(*mut UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest),
    pub test_body: unsafe fn(*mut UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest),
    pub setup: unsafe fn(
        *mut UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_WITH_CUSTOM_SPACE_TEST_COLLECT_CUSTOM_SPACE_STATISTICS_AT_LAST_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTestVtable {
        destroy: UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InConstructionObjectReferringToGlobalHandle {
    pub wrapper: TracedReference<Object>,
}

impl InConstructionObjectReferringToGlobalHandle {
    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, wrapper: Local<Object>) {
        TracedReference::<Object>::construct_with_isolate(
            &raw mut (*this).wrapper,
            Heap::isolate(heap) as *mut Isolate,
            wrapper,
        );
        Heap::collect_garbage(
            heap,
            AllocationSpace::OLD_SPACE,
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
        Heap::collect_garbage(
            heap,
            AllocationSpace::OLD_SPACE,
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_object::<TracedReference<Object>, TraceTraitTracedReference<TracedReference<Object>>>(
            visitor,
            &raw const (*this).wrapper,
        );
    }

    #[inline]
    pub unsafe fn get_wrapper(this: *mut Self) -> *mut TracedReference<Object> { &raw mut (*this).wrapper }
}

rt::forward!(InConstructionObjectReferringToGlobalHandle as ConstructWithIsolate<Heap, Local<Object>>: construct(this: *mut Self, heap: *mut Heap, wrapper: Local<Object>) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest {
    pub base: UnifiedHeapTest,
}

impl UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        )));
        {
            let _inner_handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let mut local = Object::make(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ));
            let cpp_obj = make_garbage_collected_5::<
                *mut *mut Heap,
                *mut Local<Object>,
                InConstructionObjectReferringToGlobalHandle,
                *mut Heap,
                *mut Local<Object>,
            >(
                UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
                &mut isolate::Isolate::heap_mut(WithIsolateMixin::<
                    WithCppHeap<TestWithPlatform>,
                    { CountersMode::NoCounters as u32 },
                >::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ) as *mut isolate::Isolate),
                &raw mut local,
            );
            let _cmp = cmp_ne_impl_usize(
                GLOBAL_HANDLE_ZAP_VALUE,
                ValueHelper::value_as_address::<Object>(ValueHelper::handle_as_value_traced_reference(
                    InConstructionObjectReferringToGlobalHandle::get_wrapper(cpp_obj),
                )),
            );
            rt::check!(_cmp, v8_fatal, c"kGlobalHandleZapValue != ValueHelper::ValueAsAddress( ValueHelper::HandleAsValue(cpp_obj->GetWrapper()))");
        }
    }
}

pub static UNIFIED_HEAP_TEST_IN_CONSTRUCTION_OBJECT_REFERRING_TO_GLOBAL_HANDLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_in_construction_object_referring_to_global_handle_test_test_info() {
    *UNIFIED_HEAP_TEST_IN_CONSTRUCTION_OBJECT_REFERRING_TO_GLOBAL_HANDLE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InConstructionObjectReferringToGlobalHandle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                398,
            ))
            .0,
            get_type_id_unified_heap_test(),
            SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                398,
            ),
            SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                398,
            ),
            UniquePtrUnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest>,
                        UniquePtrUnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest,
                    >(TestFactoryImpl::<
                        UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest,
                    >::new_unified_heap_test_in_construction_object_referring_to_global_handle_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnifiedHeapTest::construct(this as *mut UnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            rt::table!(UNIFIED_HEAP_TEST_IN_CONSTRUCTION_OBJECT_REFERRING_TO_GLOBAL_HANDLE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnifiedHeapTest::destroy(this as *mut UnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest),
    pub delete: unsafe fn(*mut UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest),
    pub set_up: unsafe fn(*mut UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest),
    pub test_body: unsafe fn(*mut UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest),
    pub setup: unsafe fn(
        *mut UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_TEST_IN_CONSTRUCTION_OBJECT_REFERRING_TO_GLOBAL_HANDLE_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTestVtable {
        destroy: UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResetReferenceInDestructorObject {
    pub wrapper: TracedReference<Object>,
}

impl ResetReferenceInDestructorObject {
    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, wrapper: Local<Object>) {
        TracedReference::<Object>::construct_with_isolate(
            &raw mut (*this).wrapper,
            Heap::isolate(heap) as *mut Isolate,
            wrapper,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TracedReferenceBase::reset(&raw mut (*this).wrapper.base.base); }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_object::<TracedReference<Object>, TraceTraitTracedReference<TracedReference<Object>>>(
            visitor,
            &raw const (*this).wrapper,
        );
    }
}

rt::forward!(ResetReferenceInDestructorObject as ConstructWithIsolate<Heap, Local<Object>>: construct(this: *mut Self, heap: *mut Heap, wrapper: Local<Object>) = Self::construct);
rt::forward!(ResetReferenceInDestructorObject as DynDestroy: dyn_destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestResetReferenceInDestructorTest {
    pub base: UnifiedHeapTest,
}

impl UnifiedHeapTestResetReferenceInDestructorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        )));
        {
            let _inner_handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let mut local = Object::make(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ));
            make_garbage_collected_5::<
                *mut *mut Heap,
                *mut Local<Object>,
                ResetReferenceInDestructorObject,
                *mut Heap,
                *mut Local<Object>,
            >(
                UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
                &mut isolate::Isolate::heap_mut(WithIsolateMixin::<
                    WithCppHeap<TestWithPlatform>,
                    { CountersMode::NoCounters as u32 },
                >::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ) as *mut isolate::Isolate),
                &raw mut local,
            );
        }
        UnifiedHeapTest::collect_garbage_without_embedder_stack(this as *mut UnifiedHeapTest, HeapSweepingType::Atomic);
    }
}

pub static UNIFIED_HEAP_TEST_RESET_REFERENCE_IN_DESTRUCTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_reset_reference_in_destructor_test_test_info() {
    *UNIFIED_HEAP_TEST_RESET_REFERENCE_IN_DESTRUCTOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ResetReferenceInDestructor".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 430)).0, get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 430), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 430), UniquePtrUnifiedHeapTestResetReferenceInDestructorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<UnifiedHeapTestResetReferenceInDestructorTest>, UniquePtrUnifiedHeapTestResetReferenceInDestructorTest>(TestFactoryImpl::<UnifiedHeapTestResetReferenceInDestructorTest>::new_unified_heap_test_reset_reference_in_destructor_test())).0) as *mut TestFactoryBase)
    };
}

impl UnifiedHeapTestResetReferenceInDestructorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnifiedHeapTest::construct(this as *mut UnifiedHeapTest);
        *(this as *mut *const rt::Table) = rt::table!(UNIFIED_HEAP_TEST_RESET_REFERENCE_IN_DESTRUCTOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnifiedHeapTest::destroy(this as *mut UnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestResetReferenceInDestructorTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTestResetReferenceInDestructorTest),
    pub delete: unsafe fn(*mut UnifiedHeapTestResetReferenceInDestructorTest),
    pub set_up: unsafe fn(*mut UnifiedHeapTestResetReferenceInDestructorTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapTestResetReferenceInDestructorTest),
    pub test_body: unsafe fn(*mut UnifiedHeapTestResetReferenceInDestructorTest),
    pub setup: unsafe fn(*mut UnifiedHeapTestResetReferenceInDestructorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_TEST_RESET_REFERENCE_IN_DESTRUCTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTestResetReferenceInDestructorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTestResetReferenceInDestructorTestVtable {
        destroy: UnifiedHeapTestResetReferenceInDestructorTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapTestResetReferenceInDestructorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapTestResetReferenceInDestructorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestOnStackReferencesAreTemporaryTest {
    pub base: UnifiedHeapTest,
}

impl UnifiedHeapTestOnStackReferencesAreTemporaryTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        rt::scoped!(Global<Object>, observer = Global::<Object>::new());
        {
            let mut stack_ref = TracedReference::<Value>::new();
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let api_object = WrapperHelper::create_wrapper(
                Isolate::get_current_context(WithIsolateMixin::<
                    WithCppHeap<TestWithPlatform>,
                    { CountersMode::NoCounters as u32 },
                >::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                )),
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null::<i8>(),
            );
            TracedReference::<Value>::reset_2::<Object>(
                &raw mut stack_ref,
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                &raw const api_object,
            );
            PersistentBase::<Object>::reset_with_isolate(
                &raw mut observer.base,
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                &raw const api_object,
            );
            PersistentBase::<Object>::set_weak(&raw mut observer.base);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(observer.base.base.is_empty()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                        454,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"observer.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            // Conservative scanning may find stale pointers to on-stack handles.
            // Disable scanning, assuming the slots are overwritten.
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                    isolate::Isolate::heap_mut(WithIsolateMixin::<
                        WithCppHeap<TestWithPlatform>,
                        { CountersMode::NoCounters as u32 },
                    >::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >
                    ) as *mut isolate::Isolate)
                )
            );
            UnifiedHeapTest::collect_garbage_without_embedder_stack(
                this as *mut UnifiedHeapTest,
                HeapSweepingType::Atomic,
            );
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(observer.base.base.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                        462,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"observer.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_TEST_ON_STACK_REFERENCES_ARE_TEMPORARY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_on_stack_references_are_temporary_test_test_info() {
    *UNIFIED_HEAP_TEST_ON_STACK_REFERENCES_ARE_TEMPORARY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"OnStackReferencesAreTemporary".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 442)).0, get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 442), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 442), UniquePtrUnifiedHeapTestOnStackReferencesAreTemporaryTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<UnifiedHeapTestOnStackReferencesAreTemporaryTest>, UniquePtrUnifiedHeapTestOnStackReferencesAreTemporaryTest>(TestFactoryImpl::<UnifiedHeapTestOnStackReferencesAreTemporaryTest>::new_unified_heap_test_on_stack_references_are_temporary_test())).0) as *mut TestFactoryBase)
    };
}

impl UnifiedHeapTestOnStackReferencesAreTemporaryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnifiedHeapTest::construct(this as *mut UnifiedHeapTest);
        *(this as *mut *const rt::Table) = rt::table!(UNIFIED_HEAP_TEST_ON_STACK_REFERENCES_ARE_TEMPORARY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnifiedHeapTest::destroy(this as *mut UnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestOnStackReferencesAreTemporaryTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTestOnStackReferencesAreTemporaryTest),
    pub delete: unsafe fn(*mut UnifiedHeapTestOnStackReferencesAreTemporaryTest),
    pub set_up: unsafe fn(*mut UnifiedHeapTestOnStackReferencesAreTemporaryTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapTestOnStackReferencesAreTemporaryTest),
    pub test_body: unsafe fn(*mut UnifiedHeapTestOnStackReferencesAreTemporaryTest),
    pub setup: unsafe fn(*mut UnifiedHeapTestOnStackReferencesAreTemporaryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_TEST_ON_STACK_REFERENCES_ARE_TEMPORARY_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTestOnStackReferencesAreTemporaryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTestOnStackReferencesAreTemporaryTestVtable {
        destroy: UnifiedHeapTestOnStackReferencesAreTemporaryTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapTestOnStackReferencesAreTemporaryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapTestOnStackReferencesAreTemporaryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestTracedReferenceOnStackTest {
    pub base: UnifiedHeapTest,
}

impl UnifiedHeapTestTracedReferenceOnStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        rt::scoped!(Global<Object>, observer = Global::<Object>::new());
        let mut stack_ref = TracedReference::<Value>::new();
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let object = WrapperHelper::create_wrapper(
                Isolate::get_current_context(WithIsolateMixin::<
                    WithCppHeap<TestWithPlatform>,
                    { CountersMode::NoCounters as u32 },
                >::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                )),
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null::<i8>(),
            );
            TracedReference::<Value>::reset_2::<Object>(
                &raw mut stack_ref,
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                &raw const object,
            );
            PersistentBase::<Object>::reset_with_isolate(
                &raw mut observer.base,
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                &raw const object,
            );
            PersistentBase::<Object>::set_weak(&raw mut observer.base);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(observer.base.base.is_empty()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                        477,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"observer.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(observer.base.base.is_empty()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                        479,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"observer.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_TEST_TRACED_REFERENCE_ON_STACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_traced_reference_on_stack_test_test_info() {
    *UNIFIED_HEAP_TEST_TRACED_REFERENCE_ON_STACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TracedReferenceOnStack".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 465)).0, get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 465), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 465), UniquePtrUnifiedHeapTestTracedReferenceOnStackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<UnifiedHeapTestTracedReferenceOnStackTest>, UniquePtrUnifiedHeapTestTracedReferenceOnStackTest>(TestFactoryImpl::<UnifiedHeapTestTracedReferenceOnStackTest>::new_unified_heap_test_traced_reference_on_stack_test())).0) as *mut TestFactoryBase)
    };
}

impl UnifiedHeapTestTracedReferenceOnStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnifiedHeapTest::construct(this as *mut UnifiedHeapTest);
        *(this as *mut *const rt::Table) = rt::table!(UNIFIED_HEAP_TEST_TRACED_REFERENCE_ON_STACK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnifiedHeapTest::destroy(this as *mut UnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestTracedReferenceOnStackTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTestTracedReferenceOnStackTest),
    pub delete: unsafe fn(*mut UnifiedHeapTestTracedReferenceOnStackTest),
    pub set_up: unsafe fn(*mut UnifiedHeapTestTracedReferenceOnStackTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapTestTracedReferenceOnStackTest),
    pub test_body: unsafe fn(*mut UnifiedHeapTestTracedReferenceOnStackTest),
    pub setup: unsafe fn(*mut UnifiedHeapTestTracedReferenceOnStackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_TEST_TRACED_REFERENCE_ON_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTestTracedReferenceOnStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTestTracedReferenceOnStackTestVtable {
        destroy: UnifiedHeapTestTracedReferenceOnStackTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapTestTracedReferenceOnStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapTestTracedReferenceOnStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Copy,
    Move,
}

#[inline(never)]
pub unsafe fn perform_operation(
    op: Operation,
    target: *mut TracedReference<Value>,
    source: *mut TracedReference<Value>,
) {
    match op {
        Operation::Move => {
            TracedReference::<Value>::assign_move(target, source);
        }
        Operation::Copy => {
            TracedReference::<Value>::assign_rhs(target, source);
            TracedReferenceBase::reset(source as *mut TracedReferenceBase);
        }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TargetHandling {
    NonInitialized,
    InitializedYoungGen,
    InitializedOldGen,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithHeapRef {
    pub heap_handle: TracedReference<Value>,
}

impl GCedWithHeapRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { heap_handle: TracedReference::<Value>::new() } }
}

rt::forward!(GCedWithHeapRef as New: new() -> Self = Self::new);

impl GCedWithHeapRef {
    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_object::<TracedReference<Value>, TraceTraitTracedReference<TracedReference<Value>>>(
            visitor,
            &raw const (*this).heap_handle,
        );
    }
}

#[inline(never)]
pub unsafe fn stack_to_heap_test(v8_isolate: *mut Isolate, op: Operation, target_handling: TargetHandling) {
    let i_isolate = v8_isolate as *mut isolate::Isolate;
    rt::object!(manual_gc_scope = ManualGCScope::construct(i_isolate));
    rt::scoped!(Global<Object>, observer = Global::<Object>::new());
    let mut stack_handle = TracedReference::<Value>::new();
    let cpp_heap = Isolate::get_cpp_heap(v8_isolate);
    rt::object!(
        cpp_heap_obj = BasicPersistent::<GCedWithHeapRef, StrongPersistentPolicy>::construct_g_ced_with_heap_ref(
            make_garbage_collected::<
                GCedWithHeapRef,
                AllocationDispatcher<GCedWithHeapRef, { CanContainMixins::No as i32 }>,
                0,
            >(CppHeap::get_allocation_handle(cpp_heap)),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_557_VALUE.p() })
        )
    );
    if !matches!(target_handling, TargetHandling::NonInitialized) {
        let _scope = rt::scoped(HandleScope::new(v8_isolate));
        let to_object = WrapperHelper::create_wrapper(
            Isolate::get_current_context(v8_isolate),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null::<i8>(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_new_object_in_correct_generation(
                        Utils::open_direct_handle_object(Local::<Object>::deref(&raw const to_object)).deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                        530,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsNewObjectInCorrectGeneration( *v8::Utils::OpenDirectHandle(*to_object))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        if !FlagValues::SINGLE_GENERATION.to_bool() && matches!(target_handling, TargetHandling::InitializedOldGen) {
            invoke_major_gc(i_isolate);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapLayout::in_young_generation_heap_object(
                            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const to_object)).deref().base
                        )),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                            535,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i::HeapLayout::InYoungGeneration( *v8::Utils::OpenDirectHandle(*to_object))"
                                        .as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        TracedReference::<Value>::reset_2::<Object>(
            &raw mut (*BasicPersistent::<GCedWithHeapRef, StrongPersistentPolicy>::arrow(cpp_heap_obj)).heap_handle,
            v8_isolate,
            &raw const to_object,
        );
    }
    {
        let _scope = rt::scoped(HandleScope::new(v8_isolate));
        let object = WrapperHelper::create_wrapper(
            Isolate::get_current_context(v8_isolate),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null::<i8>(),
        );
        TracedReference::<Value>::reset_2::<Object>(&raw mut stack_handle, v8_isolate, &raw const object);
        PersistentBase::<Object>::reset_with_isolate(&raw mut observer.base, v8_isolate, &raw const object);
        PersistentBase::<Object>::set_weak(&raw mut observer.base);
    }
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(observer.base.base.is_empty()),
                expected_result: false
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                    547,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_2.live()
                    }),
                );
                AssertHelper::assign(t_3.live(), a);
            }
        }
    }
    invoke_major_gc(i_isolate);
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(observer.base.base.is_empty()),
                expected_result: false
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                    549,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_2.live()
                    }),
                );
                AssertHelper::assign(t_3.live(), a);
            }
        }
    }
    perform_operation(
        op,
        &raw mut (*BasicPersistent::<GCedWithHeapRef, StrongPersistentPolicy>::arrow(cpp_heap_obj)).heap_handle,
        &raw mut stack_handle,
    );
    invoke_major_gc(i_isolate);
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(observer.base.base.is_empty()),
                expected_result: false
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                    552,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_2.live()
                    }),
                );
                AssertHelper::assign(t_3.live(), a);
            }
        }
    }
    BasicPersistent::<GCedWithHeapRef, StrongPersistentPolicy>::clear(cpp_heap_obj);
    {
        // Conservative scanning may find stale pointers to on-stack handles.
        // Disable scanning, assuming the slots are overwritten.
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap_mut(i_isolate))
        );
        invoke_major_gc(i_isolate);
    }
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(observer.base.base.is_empty()),
                expected_result: true
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::FatalFailure,
                    string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                    561,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_2.live()
                    }),
                );
                AssertHelper::assign(t_3.live(), a);
            }
            return;
        }
    }
}

#[inline(never)]
pub unsafe fn heap_to_stack_test(v8_isolate: *mut Isolate, op: Operation, target_handling: TargetHandling) {
    let i_isolate = v8_isolate as *mut isolate::Isolate;
    rt::object!(manual_gc_scope = ManualGCScope::construct(i_isolate));
    rt::scoped!(Global<Object>, observer = Global::<Object>::new());
    let mut stack_handle = TracedReference::<Value>::new();
    let cpp_heap = Isolate::get_cpp_heap(v8_isolate);
    rt::object!(
        cpp_heap_obj = BasicPersistent::<GCedWithHeapRef, StrongPersistentPolicy>::construct_g_ced_with_heap_ref(
            make_garbage_collected::<
                GCedWithHeapRef,
                AllocationDispatcher<GCedWithHeapRef, { CanContainMixins::No as i32 }>,
                0,
            >(CppHeap::get_allocation_handle(cpp_heap)),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_317_VALUE.p() })
        )
    );
    if !matches!(target_handling, TargetHandling::NonInitialized) {
        let _scope = rt::scoped(HandleScope::new(v8_isolate));
        let to_object = WrapperHelper::create_wrapper(
            Isolate::get_current_context(v8_isolate),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null::<i8>(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_new_object_in_correct_generation(
                        Utils::open_direct_handle_object(Local::<Object>::deref(&raw const to_object)).deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                        579,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsNewObjectInCorrectGeneration( *v8::Utils::OpenDirectHandle(*to_object))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        if !FlagValues::SINGLE_GENERATION.to_bool() && matches!(target_handling, TargetHandling::InitializedOldGen) {
            invoke_major_gc(i_isolate);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapLayout::in_young_generation_heap_object(
                            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const to_object)).deref().base
                        )),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                            584,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i::HeapLayout::InYoungGeneration( *v8::Utils::OpenDirectHandle(*to_object))"
                                        .as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        TracedReference::<Value>::reset_2::<Object>(&raw mut stack_handle, v8_isolate, &raw const to_object);
    }
    {
        let _scope = rt::scoped(HandleScope::new(v8_isolate));
        let object = WrapperHelper::create_wrapper(
            Isolate::get_current_context(v8_isolate),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null::<i8>(),
        );
        TracedReference::<Value>::reset_2::<Object>(
            &raw mut (*BasicPersistent::<GCedWithHeapRef, StrongPersistentPolicy>::arrow(cpp_heap_obj)).heap_handle,
            v8_isolate,
            &raw const object,
        );
        PersistentBase::<Object>::reset_with_isolate(&raw mut observer.base, v8_isolate, &raw const object);
        PersistentBase::<Object>::set_weak(&raw mut observer.base);
    }
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(observer.base.base.is_empty()),
                expected_result: false
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                    596,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_2.live()
                    }),
                );
                AssertHelper::assign(t_3.live(), a);
            }
        }
    }
    invoke_major_gc(i_isolate);
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(observer.base.base.is_empty()),
                expected_result: false
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                    598,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_2.live()
                    }),
                );
                AssertHelper::assign(t_3.live(), a);
            }
        }
    }
    perform_operation(
        op,
        &raw mut stack_handle,
        &raw mut (*BasicPersistent::<GCedWithHeapRef, StrongPersistentPolicy>::arrow(cpp_heap_obj)).heap_handle,
    );
    invoke_major_gc(i_isolate);
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(observer.base.base.is_empty()),
                expected_result: false
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                    601,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_2.live()
                    }),
                );
                AssertHelper::assign(t_3.live(), a);
            }
        }
    }
    TracedReferenceBase::reset(&raw mut stack_handle.base.base);
    {
        // Conservative scanning may find stale pointers to on-stack handles.
        // Disable scanning, assuming the slots are overwritten.
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap_mut(i_isolate))
        );
        invoke_major_gc(i_isolate);
    }
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(observer.base.base.is_empty()),
                expected_result: true
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                    610,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_2.live()
                    }),
                );
                AssertHelper::assign(t_3.live(), a);
            }
        }
    }
}

#[inline(never)]
pub unsafe fn stack_to_stack_test(v8_isolate: *mut Isolate, op: Operation, target_handling: TargetHandling) {
    let i_isolate = v8_isolate as *mut isolate::Isolate;
    rt::object!(manual_gc_scope = ManualGCScope::construct(i_isolate));
    rt::scoped!(Global<Object>, observer = Global::<Object>::new());
    let mut stack_handle1 = TracedReference::<Value>::new();
    let mut stack_handle2 = TracedReference::<Value>::new();
    if !matches!(target_handling, TargetHandling::NonInitialized) {
        let _scope = rt::scoped(HandleScope::new(v8_isolate));
        let to_object = WrapperHelper::create_wrapper(
            Isolate::get_current_context(v8_isolate),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null::<i8>(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_new_object_in_correct_generation(
                        Utils::open_direct_handle_object(Local::<Object>::deref(&raw const to_object)).deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                        625,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsNewObjectInCorrectGeneration( *v8::Utils::OpenDirectHandle(*to_object))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        if !FlagValues::SINGLE_GENERATION.to_bool() && matches!(target_handling, TargetHandling::InitializedOldGen) {
            invoke_major_gc(i_isolate);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapLayout::in_young_generation_heap_object(
                            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const to_object)).deref().base
                        )),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                            630,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i::HeapLayout::InYoungGeneration( *v8::Utils::OpenDirectHandle(*to_object))"
                                        .as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        TracedReference::<Value>::reset_2::<Object>(&raw mut stack_handle2, v8_isolate, &raw const to_object);
    }
    {
        let _scope = rt::scoped(HandleScope::new(v8_isolate));
        let object = WrapperHelper::create_wrapper(
            Isolate::get_current_context(v8_isolate),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null::<i8>(),
        );
        TracedReference::<Value>::reset_2::<Object>(&raw mut stack_handle1, v8_isolate, &raw const object);
        PersistentBase::<Object>::reset_with_isolate(&raw mut observer.base, v8_isolate, &raw const object);
        PersistentBase::<Object>::set_weak(&raw mut observer.base);
    }
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(observer.base.base.is_empty()),
                expected_result: false
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                    642,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_2.live()
                    }),
                );
                AssertHelper::assign(t_3.live(), a);
            }
        }
    }
    invoke_major_gc(i_isolate);
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(observer.base.base.is_empty()),
                expected_result: false
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                    644,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_2.live()
                    }),
                );
                AssertHelper::assign(t_3.live(), a);
            }
        }
    }
    perform_operation(op, &raw mut stack_handle2, &raw mut stack_handle1);
    invoke_major_gc(i_isolate);
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(observer.base.base.is_empty()),
                expected_result: false
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                    647,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"true".as_ptr(),
                            c"false".as_ptr(),
                        );
                        t_2.live()
                    }),
                );
                AssertHelper::assign(t_3.live(), a);
            }
        }
    }
    TracedReferenceBase::reset(&raw mut stack_handle2.base.base);
    {
        // Conservative scanning may find stale pointers to on-stack handles.
        // Disable scanning, assuming the slots are overwritten.
        rt::object!(
            no_stack_scanning =
                DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap_mut(i_isolate))
        );
        invoke_major_gc(i_isolate);
    }
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(observer.base.base.is_empty()),
                expected_result: true
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                    656,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"observer.IsEmpty()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_2.live()
                    }),
                );
                AssertHelper::assign(t_3.live(), a);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestTracedReferenceMoveTest {
    pub base: UnifiedHeapTest,
}

impl UnifiedHeapTestTracedReferenceMoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        stack_to_heap_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Operation::Move,
            TargetHandling::NonInitialized,
        );
        stack_to_heap_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Operation::Move,
            TargetHandling::InitializedYoungGen,
        );
        stack_to_heap_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Operation::Move,
            TargetHandling::InitializedOldGen,
        );
        heap_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Operation::Move,
            TargetHandling::NonInitialized,
        );
        heap_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Operation::Move,
            TargetHandling::InitializedYoungGen,
        );
        heap_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Operation::Move,
            TargetHandling::InitializedOldGen,
        );
        stack_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Operation::Move,
            TargetHandling::NonInitialized,
        );
        stack_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Operation::Move,
            TargetHandling::InitializedYoungGen,
        );
        stack_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Operation::Move,
            TargetHandling::InitializedOldGen,
        );
    }
}

pub static UNIFIED_HEAP_TEST_TRACED_REFERENCE_MOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_traced_reference_move_test_test_info() {
    *UNIFIED_HEAP_TEST_TRACED_REFERENCE_MOVE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TracedReferenceMove".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 661)).0, get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 661), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 661), UniquePtrUnifiedHeapTestTracedReferenceMoveTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<UnifiedHeapTestTracedReferenceMoveTest>, UniquePtrUnifiedHeapTestTracedReferenceMoveTest>(TestFactoryImpl::<UnifiedHeapTestTracedReferenceMoveTest>::new_unified_heap_test_traced_reference_move_test())).0) as *mut TestFactoryBase)
    };
}

impl UnifiedHeapTestTracedReferenceMoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnifiedHeapTest::construct(this as *mut UnifiedHeapTest);
        *(this as *mut *const rt::Table) = rt::table!(UNIFIED_HEAP_TEST_TRACED_REFERENCE_MOVE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnifiedHeapTest::destroy(this as *mut UnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestTracedReferenceMoveTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTestTracedReferenceMoveTest),
    pub delete: unsafe fn(*mut UnifiedHeapTestTracedReferenceMoveTest),
    pub set_up: unsafe fn(*mut UnifiedHeapTestTracedReferenceMoveTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapTestTracedReferenceMoveTest),
    pub test_body: unsafe fn(*mut UnifiedHeapTestTracedReferenceMoveTest),
    pub setup: unsafe fn(*mut UnifiedHeapTestTracedReferenceMoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_TEST_TRACED_REFERENCE_MOVE_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTestTracedReferenceMoveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTestTracedReferenceMoveTestVtable {
        destroy: UnifiedHeapTestTracedReferenceMoveTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapTestTracedReferenceMoveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapTestTracedReferenceMoveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestTracedReferenceCopyTest {
    pub base: UnifiedHeapTest,
}

impl UnifiedHeapTestTracedReferenceCopyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        stack_to_heap_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Operation::Copy,
            TargetHandling::NonInitialized,
        );
        stack_to_heap_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Operation::Copy,
            TargetHandling::InitializedYoungGen,
        );
        stack_to_heap_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Operation::Copy,
            TargetHandling::InitializedOldGen,
        );
        heap_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Operation::Copy,
            TargetHandling::NonInitialized,
        );
        heap_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Operation::Copy,
            TargetHandling::InitializedYoungGen,
        );
        heap_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Operation::Copy,
            TargetHandling::InitializedOldGen,
        );
        stack_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Operation::Copy,
            TargetHandling::NonInitialized,
        );
        stack_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Operation::Copy,
            TargetHandling::InitializedYoungGen,
        );
        stack_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Operation::Copy,
            TargetHandling::InitializedOldGen,
        );
    }
}

pub static UNIFIED_HEAP_TEST_TRACED_REFERENCE_COPY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_traced_reference_copy_test_test_info() {
    *UNIFIED_HEAP_TEST_TRACED_REFERENCE_COPY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TracedReferenceCopy".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 683)).0, get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 683), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 683), UniquePtrUnifiedHeapTestTracedReferenceCopyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<UnifiedHeapTestTracedReferenceCopyTest>, UniquePtrUnifiedHeapTestTracedReferenceCopyTest>(TestFactoryImpl::<UnifiedHeapTestTracedReferenceCopyTest>::new_unified_heap_test_traced_reference_copy_test())).0) as *mut TestFactoryBase)
    };
}

impl UnifiedHeapTestTracedReferenceCopyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnifiedHeapTest::construct(this as *mut UnifiedHeapTest);
        *(this as *mut *const rt::Table) = rt::table!(UNIFIED_HEAP_TEST_TRACED_REFERENCE_COPY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnifiedHeapTest::destroy(this as *mut UnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestTracedReferenceCopyTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTestTracedReferenceCopyTest),
    pub delete: unsafe fn(*mut UnifiedHeapTestTracedReferenceCopyTest),
    pub set_up: unsafe fn(*mut UnifiedHeapTestTracedReferenceCopyTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapTestTracedReferenceCopyTest),
    pub test_body: unsafe fn(*mut UnifiedHeapTestTracedReferenceCopyTest),
    pub setup: unsafe fn(*mut UnifiedHeapTestTracedReferenceCopyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_TEST_TRACED_REFERENCE_COPY_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTestTracedReferenceCopyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTestTracedReferenceCopyTestVtable {
        destroy: UnifiedHeapTestTracedReferenceCopyTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapTestTracedReferenceCopyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapTestTracedReferenceCopyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestTracingInEphemeronsTest {
    pub base: UnifiedHeapTest,
}

impl UnifiedHeapTestTracingInEphemeronsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Tests that wrappers that are part of ephemerons are traced.
        rt::object!(
            manual_gc = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        *DESTRUCTOR_CALLCOUNT.p() = 0;
        let key = Local::<Object>::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Object::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
            ),
        );
        let weak_map = DirectHandle::<JSWeakMap>::from_handle(Factory::new_js_weak_map(
            isolate::Isolate::factory(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >,
            )),
        ));
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            // C++ object that should be traced through ephemeron value.
            let wrappable_object = make_garbage_collected::<
                Wrappable,
                AllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>,
                0,
            >(UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest));
            let value = WrapperHelper::create_wrapper(
                Isolate::get_current_context(WithIsolateMixin::<
                    WithCppHeap<TestWithPlatform>,
                    { CountersMode::NoCounters as u32 },
                >::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                )),
                wrappable_object as *mut rt::c_void,
                std::ptr::null::<i8>(),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(value.base.base.is_empty()),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc"),
                            721,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"value.IsEmpty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            let js_key = direct_handle_tagged::<Tagged<JSObject>, JSObject>(
                cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(
                    Utils::open_direct_handle_object(Local::<Object>::deref(&raw const key)).deref(),
                ),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
            );
            let js_value = Utils::open_direct_handle_object(Local::<Object>::deref(&raw const value));
            let hash = objects::Object::get_or_create_hash(
                TaggedObject::from_tagged_impl(js_key.deref().base.base),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
            )
            .value();
            JSWeakCollection::set(
                DirectHandle::<JSWeakCollection>::from_direct_handle_js_weak_map(weak_map),
                DirectHandle::<objects::Object>::from_direct_handle_js_object(js_key),
                DirectHandle::<objects::Object>::from_direct_handle_js_receiver(js_value),
                hash,
            );
        }
        UnifiedHeapTest::collect_garbage_without_embedder_stack(this as *mut UnifiedHeapTest, HeapSweepingType::Atomic);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"Wrappable::destructor_callcount".as_ptr(),
                c"0u".as_ptr(),
                DESTRUCTOR_CALLCOUNT.p(),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        729,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_TEST_TRACING_IN_EPHEMERONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_tracing_in_ephemerons_test_test_info() {
    *UNIFIED_HEAP_TEST_TRACING_IN_EPHEMERONS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TracingInEphemerons".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 705)).0, get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 705), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 705), UniquePtrUnifiedHeapTestTracingInEphemeronsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<UnifiedHeapTestTracingInEphemeronsTest>, UniquePtrUnifiedHeapTestTracingInEphemeronsTest>(TestFactoryImpl::<UnifiedHeapTestTracingInEphemeronsTest>::new_unified_heap_test_tracing_in_ephemerons_test())).0) as *mut TestFactoryBase)
    };
}

impl UnifiedHeapTestTracingInEphemeronsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnifiedHeapTest::construct(this as *mut UnifiedHeapTest);
        *(this as *mut *const rt::Table) = rt::table!(UNIFIED_HEAP_TEST_TRACING_IN_EPHEMERONS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnifiedHeapTest::destroy(this as *mut UnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestTracingInEphemeronsTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTestTracingInEphemeronsTest),
    pub delete: unsafe fn(*mut UnifiedHeapTestTracingInEphemeronsTest),
    pub set_up: unsafe fn(*mut UnifiedHeapTestTracingInEphemeronsTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapTestTracingInEphemeronsTest),
    pub test_body: unsafe fn(*mut UnifiedHeapTestTracingInEphemeronsTest),
    pub setup: unsafe fn(*mut UnifiedHeapTestTracingInEphemeronsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_TEST_TRACING_IN_EPHEMERONS_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTestTracingInEphemeronsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTestTracingInEphemeronsTestVtable {
        destroy: UnifiedHeapTestTracingInEphemeronsTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapTestTracingInEphemeronsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapTestTracingInEphemeronsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestTracedReferenceHandlesDoNotLeakTest {
    pub base: UnifiedHeapTest,
}

impl UnifiedHeapTestTracedReferenceHandlesDoNotLeakTest {
    pub unsafe fn test_body(this: *mut Self) {
        // TracedReference handles are not cleared by the destructor of the embedder
        // object. To avoid leaks we need to mark these handles during GC.
        // This test checks that unmarked handles do not leak.
        rt::object!(
            manual_gc = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let mut ref_ = TracedReference::<Value>::new();
        TracedReference::<Value>::reset_2::<Primitive>(
            &raw mut ref_,
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            &undefined(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
            ),
        );
        let traced_handles = isolate::Isolate::traced_handles(WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        ));
        let initial_count = TracedHandles::used_node_count(traced_handles);
        UnifiedHeapTest::collect_garbage_without_embedder_stack(this as *mut UnifiedHeapTest, HeapSweepingType::Atomic);
        UnifiedHeapTest::collect_garbage_without_embedder_stack(this as *mut UnifiedHeapTest, HeapSweepingType::Atomic);
        let final_count = TracedHandles::used_node_count(traced_handles);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"initial_count".as_ptr(),
                c"final_count + 1".as_ptr(),
                &raw const initial_count,
                &final_count.wrapping_add(1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        744,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_TEST_TRACED_REFERENCE_HANDLES_DO_NOT_LEAK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_traced_reference_handles_do_not_leak_test_test_info() {
    *UNIFIED_HEAP_TEST_TRACED_REFERENCE_HANDLES_DO_NOT_LEAK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TracedReferenceHandlesDoNotLeak".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 732)).0, get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 732), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 732), UniquePtrUnifiedHeapTestTracedReferenceHandlesDoNotLeakTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<UnifiedHeapTestTracedReferenceHandlesDoNotLeakTest>, UniquePtrUnifiedHeapTestTracedReferenceHandlesDoNotLeakTest>(TestFactoryImpl::<UnifiedHeapTestTracedReferenceHandlesDoNotLeakTest>::new_unified_heap_test_traced_reference_handles_do_not_leak_test())).0) as *mut TestFactoryBase)
    };
}

impl UnifiedHeapTestTracedReferenceHandlesDoNotLeakTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnifiedHeapTest::construct(this as *mut UnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            rt::table!(UNIFIED_HEAP_TEST_TRACED_REFERENCE_HANDLES_DO_NOT_LEAK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnifiedHeapTest::destroy(this as *mut UnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestTracedReferenceHandlesDoNotLeakTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTestTracedReferenceHandlesDoNotLeakTest),
    pub delete: unsafe fn(*mut UnifiedHeapTestTracedReferenceHandlesDoNotLeakTest),
    pub set_up: unsafe fn(*mut UnifiedHeapTestTracedReferenceHandlesDoNotLeakTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapTestTracedReferenceHandlesDoNotLeakTest),
    pub test_body: unsafe fn(*mut UnifiedHeapTestTracedReferenceHandlesDoNotLeakTest),
    pub setup: unsafe fn(*mut UnifiedHeapTestTracedReferenceHandlesDoNotLeakTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_TEST_TRACED_REFERENCE_HANDLES_DO_NOT_LEAK_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTestTracedReferenceHandlesDoNotLeakTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTestTracedReferenceHandlesDoNotLeakTestVtable {
        destroy: UnifiedHeapTestTracedReferenceHandlesDoNotLeakTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapTestTracedReferenceHandlesDoNotLeakTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapTestTracedReferenceHandlesDoNotLeakTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedData {
    pub data: TracedReference<Private>,
}

impl WrappedData {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, data: Local<Private>) {
        (*this).data = TracedReference::<Private>::new();
        TracedReference::<Private>::reset(&raw mut (*this).data, isolate, &raw const data);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_object::<TracedReference<Private>, TraceTraitTracedReference<TracedReference<Private>>>(
            visitor,
            &raw const (*this).data,
        );
    }

    #[inline]
    pub unsafe fn data(this: *mut Self, isolate: *mut Isolate) -> Local<Private> {
        BasicTracedReference::<Private>::get(&raw const (*this).data.base, isolate)
    }
}

rt::forward!(WrappedData as ConstructWithIsolate<Isolate, Local<Private>>: construct(this: *mut Self, isolate: *mut Isolate, data: Local<Private>) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestWrapperWithTracedReferenceDataTest {
    pub base: UnifiedHeapTest,
}

impl UnifiedHeapTestWrapperWithTracedReferenceDataTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            );
        rt::scoped!(BasicPersistent<WrappedData, StrongPersistentPolicy>, live_wrap = BasicPersistent::<WrappedData, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_553_VALUE.p() })));
        BasicPersistent::<WrappedData, StrongPersistentPolicy>::assign_2(
            &raw mut live_wrap,
            make_garbage_collected_5::<
                *mut *mut Isolate,
                *mut Local<Private>,
                WrappedData,
                *mut *mut Isolate,
                Local<Private>,
            >(
                UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
                &raw mut isolate,
                &mut Private::make(
                    isolate,
                    String::new_from_utf8_literal_with_type::<5, 5>(
                        isolate,
                        rt::literal(b"test\0"),
                        NewStringType::Normal,
                    ),
                ),
            ),
        );
        UnifiedHeapTest::collect_garbage_without_embedder_stack(this as *mut UnifiedHeapTest, HeapSweepingType::Atomic);
        let name = Private::name(Local::<Private>::arrow(&WrappedData::data(
            BasicPersistent::<WrappedData, StrongPersistentPolicy>::get(&raw const live_wrap),
            isolate,
        )));
        check!(Value::is_string(Local::<Value>::arrow(&raw const name)), c"name->IsString()");
        check!(
            String::string_equals(
                Local::<String>::arrow(&name.as_string()),
                String::new_from_utf8_literal_with_type::<5, 5>(isolate, rt::literal(b"test\0"), NewStringType::Normal)
            ),
            c"name.As<v8::String>()->StringEquals( v8::String::NewFromUtf8Literal(isolate, \"test\"))"
        );
    }
}

pub static UNIFIED_HEAP_TEST_WRAPPER_WITH_TRACED_REFERENCE_DATA_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_wrapper_with_traced_reference_data_test_test_info() {
    *UNIFIED_HEAP_TEST_WRAPPER_WITH_TRACED_REFERENCE_DATA_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WrapperWithTracedReferenceData".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 776)).0, get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 776), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 776), UniquePtrUnifiedHeapTestWrapperWithTracedReferenceDataTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<UnifiedHeapTestWrapperWithTracedReferenceDataTest>, UniquePtrUnifiedHeapTestWrapperWithTracedReferenceDataTest>(TestFactoryImpl::<UnifiedHeapTestWrapperWithTracedReferenceDataTest>::new_unified_heap_test_wrapper_with_traced_reference_data_test())).0) as *mut TestFactoryBase)
    };
}

impl UnifiedHeapTestWrapperWithTracedReferenceDataTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnifiedHeapTest::construct(this as *mut UnifiedHeapTest);
        *(this as *mut *const rt::Table) = rt::table!(UNIFIED_HEAP_TEST_WRAPPER_WITH_TRACED_REFERENCE_DATA_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnifiedHeapTest::destroy(this as *mut UnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestWrapperWithTracedReferenceDataTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTestWrapperWithTracedReferenceDataTest),
    pub delete: unsafe fn(*mut UnifiedHeapTestWrapperWithTracedReferenceDataTest),
    pub set_up: unsafe fn(*mut UnifiedHeapTestWrapperWithTracedReferenceDataTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapTestWrapperWithTracedReferenceDataTest),
    pub test_body: unsafe fn(*mut UnifiedHeapTestWrapperWithTracedReferenceDataTest),
    pub setup: unsafe fn(*mut UnifiedHeapTestWrapperWithTracedReferenceDataTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_TEST_WRAPPER_WITH_TRACED_REFERENCE_DATA_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTestWrapperWithTracedReferenceDataTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTestWrapperWithTracedReferenceDataTestVtable {
        destroy: UnifiedHeapTestWrapperWithTracedReferenceDataTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapTestWrapperWithTracedReferenceDataTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapTestWrapperWithTracedReferenceDataTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest {
    pub base: UnifiedHeapTest,
}

impl UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.minor_ms.to_bool() {
            return;
        }
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        // Heap verification finalizes sweeping in the atomic pause.
        if FlagValues::VERIFY_HEAP.to_bool() {
            return;
        }
        let single_threaded_gc_flag = V8_FLAGS.single_threaded_gc.to_bool();
        // Single threaded gc force non-concurrent sweeping in cppgc, which makes
        // CppHeap bail out of `finish_sweeping_if_out_of_work`.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).single_threaded_gc, true);
        rt::object!(
            manual_gc = ManualGCScope::construct(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(
                    this as *const WithInternalIsolateMixinWithCppHeap
                )
            )
        );
        let heap =
            isolate::Isolate::heap_mut(WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ));
        let cppheap = cpp_heap::CppHeap::from(Heap::cpp_heap(heap));
        cpp_heap::CppHeap::update_gc_capabilities_from_flags_for_testing(cppheap);
        Heap::collect_garbage(
            heap,
            AllocationSpace::OLD_SPACE,
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
        check!(Heap::sweeping_in_progress(heap), c"heap->sweeping_in_progress()");
        check!(
            Sweeper::is_sweeping_in_progress(HeapBase::sweeper_mut(cppheap as *mut HeapBase)),
            c"cppheap->sweeper().IsSweepingInProgress()"
        );
        Heap::ensure_sweeping_completed(heap, SweepingForcedFinalizationMode::V8Only, CompleteSweepingReason::Testing);
        check!(!Heap::sweeping_in_progress(heap), c"!heap->sweeping_in_progress()");
        check!(
            Sweeper::is_sweeping_in_progress(HeapBase::sweeper_mut(cppheap as *mut HeapBase)),
            c"cppheap->sweeper().IsSweepingInProgress()"
        );
        Heap::collect_garbage(
            heap,
            AllocationSpace::NEW_SPACE,
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
        check!(!Heap::major_sweeping_in_progress(heap), c"!heap->major_sweeping_in_progress()");
        check!(Heap::minor_sweeping_in_progress(heap), c"heap->minor_sweeping_in_progress()");
        check!(
            Sweeper::is_sweeping_in_progress(HeapBase::sweeper_mut(cppheap as *mut HeapBase)),
            c"cppheap->sweeper().IsSweepingInProgress()"
        );
        Sweeper::finish_if_running(HeapBase::sweeper_mut(cppheap as *mut HeapBase));
        check!(!Heap::major_sweeping_in_progress(heap), c"!heap->major_sweeping_in_progress()");
        check!(Heap::minor_sweeping_in_progress(heap), c"heap->minor_sweeping_in_progress()");
        check!(
            !Sweeper::is_sweeping_in_progress(HeapBase::sweeper_mut(cppheap as *mut HeapBase)),
            c"!cppheap->sweeper().IsSweepingInProgress()"
        );
        Heap::ensure_sweeping_completed(
            heap,
            SweepingForcedFinalizationMode::UnifiedHeap,
            CompleteSweepingReason::Testing,
        );
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).single_threaded_gc, single_threaded_gc_flag);
    }
}

pub static UNIFIED_HEAP_TEST_CPPGC_SWEEPING_DURING_MINOR_V8_SWEEPING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_cppgc_sweeping_during_minor_v8_sweeping_test_test_info() {
    *UNIFIED_HEAP_TEST_CPPGC_SWEEPING_DURING_MINOR_V8_SWEEPING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CppgcSweepingDuringMinorV8Sweeping".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                795,
            ))
            .0,
            get_type_id_unified_heap_test(),
            SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                795,
            ),
            SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                795,
            ),
            UniquePtrUnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest>,
                    UniquePtrUnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest,
                >(TestFactoryImpl::<
                    UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest,
                >::new_unified_heap_test_cppgc_sweeping_during_minor_v8_sweeping_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnifiedHeapTest::construct(this as *mut UnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            rt::table!(UNIFIED_HEAP_TEST_CPPGC_SWEEPING_DURING_MINOR_V8_SWEEPING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnifiedHeapTest::destroy(this as *mut UnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest),
    pub delete: unsafe fn(*mut UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest),
    pub set_up: unsafe fn(*mut UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest),
    pub test_body: unsafe fn(*mut UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest),
    pub setup:
        unsafe fn(*mut UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_TEST_CPPGC_SWEEPING_DURING_MINOR_V8_SWEEPING_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTestVtable {
        destroy: UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomGCIntervalTestSetter {
    pub _empty: u8,
}

impl RandomGCIntervalTestSetter {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { _empty: 0 };
        FlagValue::<i32>::set(
            &raw mut (*V8_FLAGS.p()).cppgc_random_gc_interval,
            RANDOM_GC_INTERVAL_TEST_SETTER_INTERVAL,
        );
        this
    }
}

pub const RANDOM_GC_INTERVAL_TEST_SETTER_INTERVAL: i32 = 87;

impl RandomGCIntervalTestSetter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).cppgc_random_gc_interval, 0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestWithRandomGCInterval {
    pub base: UnifiedHeapTest,
}

impl UnifiedHeapTestWithRandomGCInterval {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        _ = RandomGCIntervalTestSetter::new();
        UnifiedHeapTest::construct(this as *mut UnifiedHeapTest);
        *(this as *mut *const rt::Table) = rt::table!(UNIFIED_HEAP_TEST_WITH_RANDOM_GC_INTERVAL_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnifiedHeapTest::destroy(this as *mut UnifiedHeapTest);
        RandomGCIntervalTestSetter::destroy(this as *mut RandomGCIntervalTestSetter);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestWithRandomGCIntervalVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTestWithRandomGCInterval),
    pub delete: unsafe fn(*mut UnifiedHeapTestWithRandomGCInterval),
    pub set_up: unsafe fn(*mut UnifiedHeapTestWithRandomGCInterval),
    pub tear_down: unsafe fn(*mut UnifiedHeapTestWithRandomGCInterval),
    pub test_body: unsafe fn(*mut UnifiedHeapTestWithRandomGCInterval),
    pub setup: unsafe fn(*mut UnifiedHeapTestWithRandomGCInterval) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_TEST_WITH_RANDOM_GC_INTERVAL_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTestWithRandomGCIntervalVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTestWithRandomGCIntervalVtable {
        destroy: UnifiedHeapTestWithRandomGCInterval::destroy,
        delete: |p0| unsafe {
            UnifiedHeapTestWithRandomGCInterval::destroy(p0);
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
pub struct UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest {
    pub base: UnifiedHeapTestWithRandomGCInterval,
}

impl UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.stress_incremental_marking.to_bool() {
            return;
        }
        if V8_FLAGS.stress_concurrent_allocation.to_bool() {
            return;
        }
        let cpp_heap = cpp_heap::CppHeap::from(Heap::cpp_heap(isolate::Isolate::heap_mut(
            WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ),
        )));
        let allocator = HeapBase::object_allocator(cpp_heap as *mut HeapBase);
        let initial_allocation_timeout = ObjectAllocator::get_allocation_timeout_for_testing(allocator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_i32(
                &raw mut gtest_ar,
                c"initial_allocation_timeout".as_ptr(),
                c"0".as_ptr(),
                &raw const initial_allocation_timeout,
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        852,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let current_epoch = GCTracer::current_epoch(Heap::tracer(isolate::Isolate::heap_mut(
            WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ),
        )));
        for _ in 0..initial_allocation_timeout.wrapping_sub(1) {
            make_garbage_collected::<Wrappable, AllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>, 0>(
                UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
            );
        }
        // Expect no GC happened so far.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"current_epoch".as_ptr(),
                c"isolate()->heap()->tracer()->CurrentEpoch()".as_ptr(),
                &raw const current_epoch,
                &GCTracer::current_epoch(Heap::tracer(isolate::Isolate::heap_mut(
                    WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(
                        this as *const WithInternalIsolateMixinWithCppHeap,
                    ),
                ))),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        858,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // This allocation must cause a GC.
        make_garbage_collected::<Wrappable, AllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>, 0>(
            UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"current_epoch + 1".as_ptr(),
                c"isolate()->heap()->tracer()->CurrentEpoch()".as_ptr(),
                &current_epoch.wrapping_add(1),
                &GCTracer::current_epoch(Heap::tracer(isolate::Isolate::heap_mut(
                    WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(
                        this as *const WithInternalIsolateMixinWithCppHeap,
                    ),
                ))),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        861,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_TEST_WITH_RANDOM_GC_INTERVAL_ALLOCATION_TIMEOUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_with_random_gc_interval_allocation_timeout_test_test_info() {
    *UNIFIED_HEAP_TEST_WITH_RANDOM_GC_INTERVAL_ALLOCATION_TIMEOUT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"UnifiedHeapTestWithRandomGCInterval".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AllocationTimeout".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 845)).0, get_type_id_unified_heap_test_with_random_gc_interval(), SuiteApiResolver::<UnifiedHeapTestWithRandomGCInterval>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 845), SuiteApiResolver::<UnifiedHeapTestWithRandomGCInterval>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 845), UniquePtrUnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest>, UniquePtrUnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest>(TestFactoryImpl::<UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest>::new_unified_heap_test_with_random_gc_interval_allocation_timeout_test())).0) as *mut TestFactoryBase)
    };
}

impl UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnifiedHeapTestWithRandomGCInterval::construct(this as *mut UnifiedHeapTestWithRandomGCInterval);
        *(this as *mut *const rt::Table) =
            rt::table!(UNIFIED_HEAP_TEST_WITH_RANDOM_GC_INTERVAL_ALLOCATION_TIMEOUT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnifiedHeapTestWithRandomGCInterval::destroy(this as *mut UnifiedHeapTestWithRandomGCInterval);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest),
    pub delete: unsafe fn(*mut UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest),
    pub set_up: unsafe fn(*mut UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest),
    pub test_body: unsafe fn(*mut UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest),
    pub setup:
        unsafe fn(*mut UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_TEST_WITH_RANDOM_GC_INTERVAL_ALLOCATION_TIMEOUT_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTestVtable {
        destroy: UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadUsingV8Locker {
    pub base: Thread,
    pub isolate: *mut Isolate,
    pub heap: *mut cpp_heap::CppHeap,
    pub holder: *mut BasicPersistent<Wrappable, StrongPersistentPolicy>,
}

impl ThreadUsingV8Locker {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ThreadUsingV8LockerVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }
}

rt::forward!(ThreadUsingV8Locker as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ThreadUsingV8Locker {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        heap: *mut cpp_heap::CppHeap,
        holder: *mut BasicPersistent<Wrappable, StrongPersistentPolicy>,
    ) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"Thread using V8::Locker.".as_ptr(), 0));
        (*this).base.vptr = rt::table!(THREAD_USING_V8_LOCKER_VTABLE);
        (*this).isolate = isolate;
        (*this).heap = heap;
        (*this).holder = holder;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(locker = Locker::construct((*this).isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate));
        // This should not trigger a DCHECK (when allocating a persistent).
        rt::object!(
            obj = BasicPersistent::<Wrappable, StrongPersistentPolicy>::construct_wrappable(
                make_garbage_collected::<Wrappable, AllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>, 0>(
                    HeapBase::object_allocator((*this).heap as *mut HeapBase) as *mut AllocationHandle
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_438_VALUE.p() })
            )
        );
        // This should not trigger a DCHECK (when invoking prefinalizers).
        invoke_major_gc(cpp_heap::CppHeap::isolate((*this).heap));
        // This should not trigger a DCHECK (upon assignment, due to pointer
        // policies).
        BasicPersistent::<Wrappable, StrongPersistentPolicy>::assign_basic_persistent((*this).holder, obj);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadUsingV8LockerVtable {
    pub destroy: unsafe fn(*mut ThreadUsingV8Locker),
    pub delete: unsafe fn(*mut ThreadUsingV8Locker),
    pub run: unsafe fn(*mut ThreadUsingV8Locker),
    pub notify_started_and_dispatch: unsafe fn(*mut ThreadUsingV8Locker),
    pub dispatch: unsafe fn(*mut ThreadUsingV8Locker),
}

pub static THREAD_USING_V8_LOCKER_VTABLE: rt::Const<(rt::VTable<ThreadUsingV8LockerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadUsingV8LockerVtable {
            destroy: ThreadUsingV8Locker::destroy,
            delete: |p0| unsafe {
                ThreadUsingV8Locker::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: ThreadUsingV8Locker::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapMinimalTestUsingV8LockerTest {
    pub base: WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
}

impl UnifiedHeapMinimalTestUsingV8LockerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        ) as *mut isolate::Isolate;
        let cpp_heap = cpp_heap::CppHeap::from(Heap::cpp_heap(isolate::Isolate::heap_mut(isolate)));
        // The use of v8::Locker in this test should suppress DCHECKs and CHECKS
        // that enforce that the current thread is the creation thread of the heap
        // or of a persistent.
        rt::scoped!(BasicPersistent<Wrappable, StrongPersistentPolicy>, obj = BasicPersistent::<Wrappable, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_414_VALUE.p() })));
        {
            rt::object!(
                locker = Locker::construct(WithIsolateMixin::<
                    WithCppHeap<TestWithPlatform>,
                    { CountersMode::NoCounters as u32 },
                >::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>
                ))
            );
            let _isolate_scope = rt::scoped(IsolateScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            BasicPersistent::<Wrappable, StrongPersistentPolicy>::assign_2(
                &raw mut obj,
                make_garbage_collected::<Wrappable, AllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>, 0>(
                    HeapBase::object_allocator(cpp_heap as *mut HeapBase) as *mut AllocationHandle,
                ),
            );
        }
        // Exit and unlock the isolate, allowing the thread to lock and enter.
        rt::scoped!(unique_ptr<ThreadUsingV8Locker, default_delete<ThreadUsingV8Locker>>, thread = make_unique_0_thread_using_v8_locker(WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>), cpp_heap, &raw mut obj));
        check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
        Thread::join(thread.arrow() as *mut Thread);
        {
            rt::object!(
                locker = Locker::construct(WithIsolateMixin::<
                    WithCppHeap<TestWithPlatform>,
                    { CountersMode::NoCounters as u32 },
                >::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>
                ))
            );
            let _isolate_scope = rt::scoped(IsolateScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            BasicPersistent::<Wrappable, StrongPersistentPolicy>::clear(&raw mut obj);
        }
    }
}

pub static UNIFIED_HEAP_MINIMAL_TEST_USING_V8_LOCKER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_minimal_test_using_v8_locker_test_test_info() {
    *UNIFIED_HEAP_MINIMAL_TEST_USING_V8_LOCKER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"UnifiedHeapMinimalTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"UsingV8Locker".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 900)).0, get_type_id_test_with_platform_with_cpp_heap(), SuiteApiResolver::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 900), SuiteApiResolver::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 900), UniquePtrUnifiedHeapMinimalTestUsingV8LockerTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<UnifiedHeapMinimalTestUsingV8LockerTest>, UniquePtrUnifiedHeapMinimalTestUsingV8LockerTest>(TestFactoryImpl::<UnifiedHeapMinimalTestUsingV8LockerTest>::new_unified_heap_minimal_test_using_v8_locker_test())).0) as *mut TestFactoryBase)
    };
}

impl UnifiedHeapMinimalTestUsingV8LockerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::construct_test_with_platform_with_cpp_heap(this as *mut WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>);
        *(this as *mut *const rt::Table) = rt::table!(UNIFIED_HEAP_MINIMAL_TEST_USING_V8_LOCKER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_cpp_heap(this as *mut WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapMinimalTestUsingV8LockerTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapMinimalTestUsingV8LockerTest),
    pub delete: unsafe fn(*mut UnifiedHeapMinimalTestUsingV8LockerTest),
    pub set_up: unsafe fn(*mut UnifiedHeapMinimalTestUsingV8LockerTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapMinimalTestUsingV8LockerTest),
    pub test_body: unsafe fn(*mut UnifiedHeapMinimalTestUsingV8LockerTest),
    pub setup: unsafe fn(*mut UnifiedHeapMinimalTestUsingV8LockerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_MINIMAL_TEST_USING_V8_LOCKER_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapMinimalTestUsingV8LockerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapMinimalTestUsingV8LockerTestVtable {
        destroy: UnifiedHeapMinimalTestUsingV8LockerTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapMinimalTestUsingV8LockerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapMinimalTestUsingV8LockerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedWithConservativeGCInCtor {
    pub data: TracedReference<Private>,
}

impl WrappedWithConservativeGCInCtor {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        data: Local<Private>,
        gc: UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure,
    ) {
        TracedReference::<Private>::construct_with_isolate(&raw mut (*this).data, isolate, data);
        // A GC here means that the object is in construction and data will be
        // traced conservatively. If we miss out on handling the TracedReference it
        // will be zapped.
        UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure::call(&raw const gc);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        // For completeness only as GC in ctor won't use the `Trace()` method.
        Visitor::trace_object::<TracedReference<Private>, TraceTraitTracedReference<TracedReference<Private>>>(
            visitor,
            &raw const (*this).data,
        );
    }

    #[inline]
    pub unsafe fn data(this: *mut Self, isolate: *mut Isolate) -> Local<Private> {
        BasicTracedReference::<Private>::get(&raw const (*this).data.base, isolate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestWrappedWithConservativeGCInCtorTest {
    pub base: UnifiedHeapTest,
}

impl UnifiedHeapTestWrappedWithConservativeGCInCtorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            );
        let object = make_garbage_collected_allocation_handle_7::<
            *mut Isolate,
            Local<Private>,
            UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure,
            WrappedWithConservativeGCInCtor,
            Local<Private>,
            UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure,
        >(
            UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
            &raw mut isolate,
            &mut Private::make(
                isolate,
                String::new_from_utf8_literal_with_type::<5, 5>(isolate, rt::literal(b"test\0"), NewStringType::Normal),
            ),
            &mut UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure { this_: this },
        );
        let name = Private::name(Local::<Private>::arrow(&WrappedWithConservativeGCInCtor::data(object, isolate)));
        check!(Value::is_string(Local::<Value>::arrow(&raw const name)), c"name->IsString()");
    }
}

pub static UNIFIED_HEAP_TEST_WRAPPED_WITH_CONSERVATIVE_GC_IN_CTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_wrapped_with_conservative_gc_in_ctor_test_test_info() {
    *UNIFIED_HEAP_TEST_WRAPPED_WITH_CONSERVATIVE_GC_IN_CTOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WrappedWithConservativeGCInCtor".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 954)).0, get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 954), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(), 954), UniquePtrUnifiedHeapTestWrappedWithConservativeGCInCtorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<UnifiedHeapTestWrappedWithConservativeGCInCtorTest>, UniquePtrUnifiedHeapTestWrappedWithConservativeGCInCtorTest>(TestFactoryImpl::<UnifiedHeapTestWrappedWithConservativeGCInCtorTest>::new_unified_heap_test_wrapped_with_conservative_gc_in_ctor_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure {
    pub this_: *mut UnifiedHeapTestWrappedWithConservativeGCInCtorTest,
}

impl UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        UnifiedHeapTest::collect_garbage_with_embedder_stack(
            (*this).this_ as *mut UnifiedHeapTest,
            HeapSweepingType::Atomic,
        );
    }
}

impl UnifiedHeapTestWrappedWithConservativeGCInCtorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnifiedHeapTest::construct(this as *mut UnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            rt::table!(UNIFIED_HEAP_TEST_WRAPPED_WITH_CONSERVATIVE_GC_IN_CTOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnifiedHeapTest::destroy(this as *mut UnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestWrappedWithConservativeGCInCtorTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTestWrappedWithConservativeGCInCtorTest),
    pub delete: unsafe fn(*mut UnifiedHeapTestWrappedWithConservativeGCInCtorTest),
    pub set_up: unsafe fn(*mut UnifiedHeapTestWrappedWithConservativeGCInCtorTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapTestWrappedWithConservativeGCInCtorTest),
    pub test_body: unsafe fn(*mut UnifiedHeapTestWrappedWithConservativeGCInCtorTest),
    pub setup: unsafe fn(*mut UnifiedHeapTestWrappedWithConservativeGCInCtorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_TEST_WRAPPED_WITH_CONSERVATIVE_GC_IN_CTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTestWrappedWithConservativeGCInCtorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTestWrappedWithConservativeGCInCtorTestVtable {
        destroy: UnifiedHeapTestWrappedWithConservativeGCInCtorTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapTestWrappedWithConservativeGCInCtorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapTestWrappedWithConservativeGCInCtorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest {
    pub base: UnifiedHeapTest,
}

impl UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.stress_incremental_marking.to_bool() {
            return;
        }
        if V8_FLAGS.stress_concurrent_allocation.to_bool() {
            return;
        }
        // This test should ensure that we trigger GC on cppgc allocations even when
        // incremental marking is disabled.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).incremental_marking, false);
        let initial_gc_count = Heap::ms_count(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        // Set the allocation limits close to current consumption to trigger GC
        // quickly.
        let current_old =
            Heap::old_generation_consumed_bytes(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        let current_global =
            Heap::global_consumed_bytes(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        HeapLimits::set_allocation_limit(
            Heap::limits(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)),
            current_old.wrapping_add((512 * KB) as usize),
            current_global.wrapping_add((512 * KB) as usize),
            c"TestBody".as_ptr(),
        );
        let mut i: usize = 0;
        while i < MAX_ALLOCATIONS
            && Heap::ms_count(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)) == initial_gc_count
        {
            make_garbage_collected_with_additional_bytes_2::<Wrappable>(
                UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
                AdditionalBytes::new(ALLOCATION_SIZE as u32),
            );
            i += 1;
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_i32(
                &raw mut gtest_ar,
                c"heap()->ms_count()".as_ptr(),
                c"initial_gc_count".as_ptr(),
                &Heap::ms_count(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)),
                &raw const initial_gc_count,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_i8_array::<98>(t.live(), rt::literal(b"GC should have been triggered when allocation limits are reached even without incremental marking\0")) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                        992,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static UNIFIED_HEAP_TEST_TRIGGER_GC_WITH_NO_INCREMENTAL_MARKING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_trigger_gc_with_no_incremental_marking_test_test_info() {
    *UNIFIED_HEAP_TEST_TRIGGER_GC_WITH_NO_INCREMENTAL_MARKING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"UnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"TriggerGCWithNoIncrementalMarking".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                969,
            ))
            .0,
            get_type_id_unified_heap_test(),
            SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                969,
            ),
            SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".as_ptr(),
                969,
            ),
            UniquePtrUnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest>,
                    UniquePtrUnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest,
                >(TestFactoryImpl::<
                    UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest,
                >::new_unified_heap_test_trigger_gc_with_no_incremental_marking_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub const ALLOCATION_SIZE: usize = (16 * KB) as usize;

pub const MAX_ALLOCATIONS: usize = KB as usize;

impl UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnifiedHeapTest::construct(this as *mut UnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            rt::table!(UNIFIED_HEAP_TEST_TRIGGER_GC_WITH_NO_INCREMENTAL_MARKING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnifiedHeapTest::destroy(this as *mut UnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTestVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest),
    pub delete: unsafe fn(*mut UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest),
    pub set_up: unsafe fn(*mut UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest),
    pub tear_down: unsafe fn(*mut UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest),
    pub test_body: unsafe fn(*mut UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest),
    pub setup:
        unsafe fn(*mut UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIFIED_HEAP_TEST_TRIGGER_GC_WITH_NO_INCREMENTAL_MARKING_TEST_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTestVtable {
        destroy: UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest::destroy,
        delete: |p0| unsafe {
            UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
