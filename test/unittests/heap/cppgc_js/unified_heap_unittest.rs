// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc-js/unified-heap-unittest.cc

use std::ptr;
use crate::include::v8_isolate;
use crate::include::cppgc::allocation::{
    AdditionalBytes, New, make_garbage_collected, make_garbage_collected_3, make_garbage_collected_allocation_handle,
    make_garbage_collected_with_additional_bytes_2,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::custom_space::{CustomSpace, CustomSpaceIndex};
use crate::include::cppgc::heap::HeapSweepingType;
use crate::include::cppgc::internal::pointer_policies::{StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::testing::StandaloneTestingHeap;
use crate::include::cppgc::visitor::Visitor;
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_cppgc::{CppHeap, CppHeapCreateParams, CustomSpaceStatisticsReceiver, TraceTraitTracedReference};
use crate::include::v8_internal::{KB, ValueHelper};
use crate::include::v8_isolate::IsolateScope;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_locker::Locker;
use crate::include::v8_object::{Object, Private};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{NewStringType, String, undefined};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::{TracedReference, TracedReferenceBase};
use crate::include::v8_value::Value;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrUnifiedHeapDetachedTestStandAloneCppGCTest, UniquePtrUnifiedHeapDetachedTestStandaloneTestingHeapTest,
    UniquePtrUnifiedHeapMinimalTestUsingV8LockerTest, UniquePtrUnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest,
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
use crate::lib::vector::{VectorCustomSpaceBase, vector};
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::strong_alias::{PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck};
use crate::src::common::globals::{AllocationSpace, GLOBAL_HANDLE_ZAP_VALUE, GarbageCollectionReason};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle_2, direct_handle_tagged};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_js::cpp_heap;
use crate::src::heap::heap::{
    CompleteSweepingReason, DisableConservativeStackScanningScopeForTesting, EmbedderStackStateOrigin,
    EmbedderStackStateScope, Heap, SweepingForcedFinalizationMode,
};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::pump_message_loop;
use crate::src::objects::objects;
use crate::src::objects::casting::cast;
use crate::src::objects::js_collection::{JSWeakCollection, JSWeakMap};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::test_::unittests::copies::include::cppgc::custom_space::SUPPORTS_COMPACTION;
use crate::test_::unittests::copies::lib::memory::make_unique_thread_using_v8_locker;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_177_VALUE, SOURCE_LOCATION_IMPL_203_VALUE, SOURCE_LOCATION_IMPL_210_VALUE,
    SOURCE_LOCATION_IMPL_311_VALUE, SOURCE_LOCATION_IMPL_345_VALUE, SOURCE_LOCATION_IMPL_352_VALUE,
    SOURCE_LOCATION_IMPL_411_VALUE, SOURCE_LOCATION_IMPL_419_VALUE, SOURCE_LOCATION_IMPL_472_VALUE,
    SOURCE_LOCATION_IMPL_521_VALUE,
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
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_gt, assert_true_2, expect_eq,
    expect_eq_2, expect_eq_3, expect_false, expect_false_2, expect_false_3, expect_true, expect_true_2, expect_true_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Wrappable {
    pub wrapper: TracedReference<Object>,
}

impl Wrappable {
    #[inline]
    pub unsafe fn new() -> Self { Self { wrapper: TracedReference::new() } }
}

rt::forward!(Wrappable as New: new() -> Self = Self::new);

impl Wrappable {
    #[inline]
    pub unsafe fn destroy(&self) { *DESTRUCTOR_CALLCOUNT.p().m() = (*DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1); }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace_object::<_, TraceTraitTracedReference<TracedReference<Object>>>(self.wrapper.p());
    }
}

pub static DESTRUCTOR_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestOnlyGCTest {
    pub base: UnifiedHeapTest,
}

rt::derives!(UnifiedHeapTestOnlyGCTest, base: UnifiedHeapTest);

impl UnifiedHeapTestOnlyGCTest {
    pub unsafe fn test_body(&self) { self.collect_garbage_with_embedder_stack(HeapSweepingType::Atomic); }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"OnlyGC".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    61,
                ))
                .0,
            ),
            get_type_id_unified_heap_test(),
            SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(),
                61,
            ),
            SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(),
                61,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapTestOnlyGCTest>(
                    TestFactoryImpl::<UnifiedHeapTestOnlyGCTest>::new_unified_heap_test_only_gc_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl UnifiedHeapTestOnlyGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(UNIFIED_HEAP_TEST_ONLY_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: UnifiedHeapTestOnlyGCTestVtable {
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
pub struct UnifiedHeapTestFindingV8ToCppReferenceTest {
    pub base: UnifiedHeapTest,
}

rt::derives!(UnifiedHeapTestFindingV8ToCppReferenceTest, base: UnifiedHeapTest);

impl UnifiedHeapTestFindingV8ToCppReferenceTest {
    pub unsafe fn test_body(&self) {
        let wrappable_object = make_garbage_collected::<Wrappable>(self.allocation_handle());
        let api_object = WrapperHelper::create_wrapper(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
                .get_current_context(),
            wrappable_object.cast(),
            Ptr::null(),
        );
        expect_false!(
            api_object.base.is_empty(),
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            c"api_object.IsEmpty()",
            68
        );
        // With direct locals, api_object may be invalid after a stackless GC.
        let handle_api_object = Utils::open_indirect_handle_object(api_object.deref());
        *DESTRUCTOR_CALLCOUNT.p().m() = 0;
        expect_eq!(
            Ptr::to(&mut 0),
            DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"Wrappable::destructor_callcount",
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            72
        );
        self.collect_garbage_without_embedder_stack(HeapSweepingType::Atomic);
        expect_eq!(
            Ptr::to(&mut 0),
            DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"Wrappable::destructor_callcount",
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            74
        );
        WrapperHelper::reset_wrappable_connection(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Utils::to_local::<JSReceiver, _, Object>(handle_api_object),
        );
        self.collect_garbage_without_embedder_stack(HeapSweepingType::Atomic);
        expect_eq_2!(
            Ptr::to(&mut 1),
            DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"Wrappable::destructor_callcount",
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            78
        );
    }
}

pub static UNIFIED_HEAP_TEST_FINDING_V8_TO_CPP_REFERENCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_finding_v8_to_cpp_reference_test_test_info() {
    *UNIFIED_HEAP_TEST_FINDING_V8_TO_CPP_REFERENCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindingV8ToCppReference".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 63)).0), get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 63), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 63), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapTestFindingV8ToCppReferenceTest>(TestFactoryImpl::<UnifiedHeapTestFindingV8ToCppReferenceTest>::new_unified_heap_test_finding_v8_to_cpp_reference_test())).0).release().cast())
    };
}

impl UnifiedHeapTestFindingV8ToCppReferenceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_TEST_FINDING_V8_TO_CPP_REFERENCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapTestFindingV8ToCppReferenceTestVtable {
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
pub struct UnifiedHeapTestWriteBarrierV8ToCppReferenceTest {
    pub base: UnifiedHeapTest,
}

rt::derives!(UnifiedHeapTestWriteBarrierV8ToCppReferenceTest, base: UnifiedHeapTest);

impl UnifiedHeapTestWriteBarrierV8ToCppReferenceTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        let wrappable = make_garbage_collected::<Wrappable>(self.allocation_handle()).cast::<rt::c_void>();
        let api_object = WrapperHelper::create_wrapper(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
                .get_current_context(),
            Ptr::null(),
            Ptr::null(),
        );
        expect_false!(
            api_object.base.is_empty(),
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            c"api_object.IsEmpty()",
            87
        );
        // With direct locals, api_object may be invalid after a stackless GC.
        let handle_api_object = Utils::open_indirect_handle_object(api_object.deref());
        // Create an additional Global that gets picked up by the incremetnal marker
        // as root.
        let _global = rt::scoped(Global::with_isolate(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            api_object,
        ));
        *DESTRUCTOR_CALLCOUNT.p().m() = 0;
        WrapperHelper::reset_wrappable_connection(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            api_object,
        );
        TestWithHeapInternals::simulate_incremental_marking(self, true);
        WrapperHelper::set_wrappable_connection(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Utils::to_local::<JSReceiver, _, Object>(handle_api_object),
            wrappable,
        );
        self.collect_garbage_without_embedder_stack(HeapSweepingType::Atomic);
        expect_eq_2!(
            Ptr::to(&mut 0),
            DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"Wrappable::destructor_callcount",
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            99
        );
    }
}

pub static UNIFIED_HEAP_TEST_WRITE_BARRIER_V8_TO_CPP_REFERENCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_write_barrier_v8_to_cpp_reference_test_test_info() {
    *UNIFIED_HEAP_TEST_WRITE_BARRIER_V8_TO_CPP_REFERENCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"WriteBarrierV8ToCppReference".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 81)).0), get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 81), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 81), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapTestWriteBarrierV8ToCppReferenceTest>(TestFactoryImpl::<UnifiedHeapTestWriteBarrierV8ToCppReferenceTest>::new_unified_heap_test_write_barrier_v8_to_cpp_reference_test())).0).release().cast())
    };
}

impl UnifiedHeapTestWriteBarrierV8ToCppReferenceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_TEST_WRITE_BARRIER_V8_TO_CPP_REFERENCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapTestWriteBarrierV8ToCppReferenceTestVtable {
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
pub struct UnifiedHeapTestTracedReferenceRetainsFromStackTest {
    pub base: UnifiedHeapTest,
}

rt::derives!(UnifiedHeapTestTracedReferenceRetainsFromStackTest, base: UnifiedHeapTest);

impl UnifiedHeapTestTracedReferenceRetainsFromStackTest {
    pub unsafe fn test_body(&self) {
        let holder = TracedReference::<Object>::new();
        {
            let _inner_handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self)));
            let local = Object::make(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self));
            expect_true!(
                local.is_object(),
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
                c"local->IsObject()",
                141
            );
            holder.reset(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
                local.p(),
            );
        }
        self.collect_garbage_with_embedder_stack(HeapSweepingType::Atomic);
        let local = holder.get(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
        );
        expect_true_2!(
            local.is_object(),
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            c"local->IsObject()",
            146
        );
    }
}

pub static UNIFIED_HEAP_TEST_TRACED_REFERENCE_RETAINS_FROM_STACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_traced_reference_retains_from_stack_test_test_info() {
    *UNIFIED_HEAP_TEST_TRACED_REFERENCE_RETAINS_FROM_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"TracedReferenceRetainsFromStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 136)).0), get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 136), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 136), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapTestTracedReferenceRetainsFromStackTest>(TestFactoryImpl::<UnifiedHeapTestTracedReferenceRetainsFromStackTest>::new_unified_heap_test_traced_reference_retains_from_stack_test())).0).release().cast())
    };
}

impl UnifiedHeapTestTracedReferenceRetainsFromStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_TEST_TRACED_REFERENCE_RETAINS_FROM_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapTestTracedReferenceRetainsFromStackTestVtable {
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
pub struct WithCppHeapWithAllocationBeforeConfigureHeap {
    pub base: TestWithPlatform,
    pub weak_holder: BasicPersistent<Wrappable, WeakPersistentPolicy>,
}

rt::derives!(WithCppHeapWithAllocationBeforeConfigureHeap, base: TestWithPlatform);

impl WithCppHeapWithAllocationBeforeConfigureHeap {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE));
        self.weak_holder.destroy();
        TestWithPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE));
        self.m().weak_holder =
            BasicPersistent::<Wrappable, WeakPersistentPolicy>::new(SourceLocation::current(source_location {
                __ptr: SOURCE_LOCATION_IMPL_472_VALUE.p(),
            }));
        rt::scoped!(unique_ptr<CppHeap, default_delete<CppHeap>>, heap = CppHeap::create(V8::get_current_platform(), Ptr::to(&mut rt::scoped(CppHeapCreateParams::new(Ptr::to(&mut rt::scoped(VectorCustomSpaceBase::new()).0))).0)));
        let object = make_garbage_collected::<Wrappable>(heap.get_allocation_handle());
        {
            rt::object!(
                t = BasicPersistent::<Wrappable, WeakPersistentPolicy>::construct_wrappable(
                    object,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_419_VALUE.p() })
                )
            );
            self.weak_holder.assign_move(t);
        }
        IsolateWrapper::set_cpp_heap_for_next_isolate(unique_ptr::new_move(heap.p()));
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
    type_info: ptr::null(),
    slots: WithCppHeapWithAllocationBeforeConfigureHeapVtable {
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
pub struct UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest {
    pub base: WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap>>,
}

rt::derives!(UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest, base: WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap>>);

impl UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest {
    pub unsafe fn test_body(&self) {
        let js_heap = WithInternalIsolateMixin::<
            WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
            >,
        >::isolate_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(self)
        .heap_mut();
        let cpp_heap = cpp_heap::CppHeap::from(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
                >,
            >::isolate_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(self)
            .heap_mut()
            .cpp_heap(),
        );
        rt::object!(
            weak_holder = BasicPersistent::<Wrappable, WeakPersistentPolicy>::construct_move(self.weak_holder.p())
        );
        {
            self.invoke_major_gc();
            cpp_heap.as_base().sweeper_mut().finish_if_running();
            expect_true_4!(
                weak_holder,
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
                c"weak_holder",
                182
            );
        }
        rt::object!(
            stack_scope = EmbedderStackStateScope::construct(
                js_heap,
                EmbedderStackStateOrigin::ExplicitInvocation,
                EmbedderStackState::NoHeapPointers
            )
        );
        self.invoke_major_gc();
        cpp_heap.as_base().sweeper_mut().finish_if_running();
        expect_false_3!(
            weak_holder,
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            c"weak_holder",
            190
        );
    }
}

pub static UNIFIED_HEAP_TEST_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_ALLOCATION_BEFORE_CONFIGURE_HEAP_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_with_allocation_before_configure_heap_allocation_before_configure_heap_test_test_info()
 {
    *UNIFIED_HEAP_TEST_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_ALLOCATION_BEFORE_CONFIGURE_HEAP_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapTestWithAllocationBeforeConfigureHeap".p(), rt::zeroed!(allocator<i8>))).0), c"AllocationBeforeConfigureHeap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 175)).0), get_type_id_with_cpp_heap_with_allocation_before_configure_heap(), SuiteApiResolver::<WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap>>>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 175), SuiteApiResolver::<WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap>>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 175), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest>(TestFactoryImpl::<UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest>::new_unified_heap_test_with_allocation_before_configure_heap_allocation_before_configure_heap_test())).0).release().cast())
    };
}

impl UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithUnifiedHeap::<WithContextMixin<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap>>::construct(
            self,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            UNIFIED_HEAP_TEST_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_ALLOCATION_BEFORE_CONFIGURE_HEAP_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithUnifiedHeap::<WithContextMixin<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap>>::destroy(
            self,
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
        type_info: ptr::null(),
        slots: UnifiedHeapTestWithAllocationBeforeConfigureHeapAllocationBeforeConfigureHeapTestVtable {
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
pub struct UnifiedHeapDetachedTestStandAloneCppGCTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(UnifiedHeapDetachedTestStandAloneCppGCTest, base: TestWithHeapInternals);

impl UnifiedHeapDetachedTestStandAloneCppGCTest {
    pub unsafe fn test_body(&self) {
        // Test ensures that stand-alone C++ GC are possible when using CppHeap. This
        // works even in the presence of wrappables using TracedReference as long
        // as the reference is empty.
        rt::scoped!(unique_ptr<CppHeap, default_delete<CppHeap>>, heap = CppHeap::create(V8::get_current_platform(), Ptr::to(&mut rt::scoped(CppHeapCreateParams::new(Ptr::to(&mut rt::scoped(VectorCustomSpaceBase::new()).0))).0)));
        let object = make_garbage_collected::<Wrappable>(heap.get_allocation_handle());
        rt::object!(
            weak_holder = BasicPersistent::<Wrappable, WeakPersistentPolicy>::construct_wrappable(
                object,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_210_VALUE.p() })
            )
        );
        heap.enable_detached_garbage_collections_for_testing();
        {
            heap.collect_garbage_for_testing(EmbedderStackState::MayContainHeapPointers);
            expect_true_4!(
                weak_holder,
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
                c"weak_holder",
                208
            );
        }
        heap.collect_garbage_for_testing(EmbedderStackState::NoHeapPointers);
        expect_false_3!(
            weak_holder,
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            c"weak_holder",
            213
        );
    }
}

pub static UNIFIED_HEAP_DETACHED_TEST_STAND_ALONE_CPP_GC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_detached_test_stand_alone_cpp_gc_test_test_info() {
    *UNIFIED_HEAP_DETACHED_TEST_STAND_ALONE_CPP_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapDetachedTest".p(), rt::zeroed!(allocator<i8>))).0), c"StandAloneCppGC".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 194)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 194), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 194), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapDetachedTestStandAloneCppGCTest>(TestFactoryImpl::<UnifiedHeapDetachedTestStandAloneCppGCTest>::new_unified_heap_detached_test_stand_alone_cpp_gc_test())).0).release().cast())
    };
}

impl UnifiedHeapDetachedTestStandAloneCppGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_DETACHED_TEST_STAND_ALONE_CPP_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapDetachedTestStandAloneCppGCTestVtable {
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
pub struct UnifiedHeapDetachedTestStandaloneTestingHeapTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(UnifiedHeapDetachedTestStandaloneTestingHeapTest, base: TestWithHeapInternals);

impl UnifiedHeapDetachedTestStandaloneTestingHeapTest {
    pub unsafe fn test_body(&self) {
        // Perform garbage collection through the StandaloneTestingHeap API.
        rt::scoped!(unique_ptr<CppHeap, default_delete<CppHeap>>, cpp_heap = CppHeap::create(V8::get_current_platform(), Ptr::to(&mut rt::scoped(CppHeapCreateParams::new(Ptr::to(&mut rt::scoped(VectorCustomSpaceBase::new()).0))).0)));
        cpp_heap.enable_detached_garbage_collections_for_testing();
        rt::local!(heap = StandaloneTestingHeap::construct(cpp_heap.get_heap_handle()));
        heap.start_garbage_collection();
        heap.perform_marking_step(EmbedderStackState::NoHeapPointers);
        heap.finalize_garbage_collection(EmbedderStackState::NoHeapPointers);
    }
}

pub static UNIFIED_HEAP_DETACHED_TEST_STANDALONE_TESTING_HEAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_detached_test_standalone_testing_heap_test_test_info() {
    *UNIFIED_HEAP_DETACHED_TEST_STANDALONE_TESTING_HEAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapDetachedTest".p(), rt::zeroed!(allocator<i8>))).0), c"StandaloneTestingHeap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 217)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 217), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 217), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapDetachedTestStandaloneTestingHeapTest>(TestFactoryImpl::<UnifiedHeapDetachedTestStandaloneTestingHeapTest>::new_unified_heap_detached_test_standalone_testing_heap_test())).0).release().cast())
    };
}

impl UnifiedHeapDetachedTestStandaloneTestingHeapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_DETACHED_TEST_STANDALONE_TESTING_HEAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapDetachedTestStandaloneTestingHeapTestVtable {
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
pub struct CustomSpaceForTest {
    pub base: CustomSpace<CustomSpaceForTest>,
}

rt::derives!(CustomSpaceForTest, base: CustomSpace<CustomSpaceForTest>);

impl CustomSpaceForTest {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::new() };
        this.vptr = Ptr::new(rt::table!(CUSTOM_SPACE_FOR_TEST_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CustomSpaceForTestVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CustomSpace::<Self>::destroy(self); }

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
        type_info: ptr::null(),
        slots: CustomSpaceForTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_custom_space_index: |p0| unsafe {
                Ptr::new(p0 as *mut CustomSpace<CustomSpaceForTest>)
                    .get_custom_space_index::<{ CustomSpaceForTest::SPACE_INDEX }>()
            },
            is_compactable: |p0| unsafe {
                Ptr::new(p0 as *mut CustomSpace<CustomSpaceForTest>).is_compactable::<{ SUPPORTS_COMPACTION }>()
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

rt::derives!(StatisticsReceiver, base: CustomSpaceStatisticsReceiver);

impl StatisticsReceiver {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<StatisticsReceiverVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CustomSpaceStatisticsReceiver::destroy(self); }

    #[inline]
    pub unsafe fn new(space_index: CustomSpaceIndex, bytes: usize) -> Self {
        let mut this = Self {
            base: CustomSpaceStatisticsReceiver::new(),
            expected_space_index: space_index,
            expected_bytes: bytes,
        };
        this.vptr = Ptr::new(rt::table!(STATISTICS_RECEIVER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn allocated_bytes(&self, space_index: CustomSpaceIndex, bytes: usize) {
        expect_eq!(
            self.expected_space_index.value.p(),
            space_index.value.p(),
            usize,
            usize,
            c"expected_space_index_.value",
            c"space_index.value",
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            253
        );
        expect_eq!(
            self.expected_bytes.p(),
            bytes.p(),
            usize,
            usize,
            c"expected_bytes_",
            c"bytes",
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            254
        );
        *NUM_CALLS.p().m() = (*NUM_CALLS.p()).wrapping_add(1);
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
        type_info: ptr::null(),
        slots: StatisticsReceiverVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            allocated_bytes: |p0, p1, p2| unsafe { (*p0).allocated_bytes(rt::same_bytes(p1), p2) },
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

rt::derives!(WithCppHeapWithCustomSpace, base: TestWithPlatform);

impl WithCppHeapWithCustomSpace {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }

    #[inline]
    pub unsafe fn get_custom_spaces(ret: Ptr<VectorCustomSpaceBase>) {
        *ret.m() = VectorCustomSpaceBase::new();
        let _custom_spaces = rt::guard(ret);
        ret.emplace_back_with_arg::<unique_ptr<CustomSpaceForTest, default_delete<CustomSpaceForTest>>, Ptr<unique_ptr<CustomSpaceForTest, default_delete<CustomSpaceForTest>>>>(Ptr::to(&mut rt::scoped(make_unique::<_, unique_ptr<CustomSpaceForTest, default_delete<CustomSpaceForTest>>>(CustomSpaceForTest::new())).0));
        core::mem::forget(_custom_spaces);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE));
        let a = V8::get_current_platform();
        rt::object!(VectorCustomSpaceBase, t = Self::get_custom_spaces());
        rt::scoped!(CppHeapCreateParams, t_2 = CppHeapCreateParams::new(t));
        IsolateWrapper::set_cpp_heap_for_next_isolate(CppHeap::create(a, t_2.p()));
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
        type_info: ptr::null(),
        slots: WithCppHeapWithCustomSpaceVtable {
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
pub struct UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest {
    pub base: WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>,
}

rt::derives!(UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest, base: WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>);

impl UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest {
    pub unsafe fn test_body(&self) {
        *NUM_CALLS.p().m() = 0;
        // Initial state.
        self.cpp_heap().collect_custom_space_statistics_at_last_gc(
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[CustomSpaceIndex::new(
                    CustomSpaceForTest::SPACE_INDEX,
                )])))
                .0,
            ),
            unique_ptr::<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>::from_unique_ptr(
                Ptr::to(
                    &mut rt::scoped(
                        make_unique::<_, unique_ptr<StatisticsReceiver, default_delete<StatisticsReceiver>>>(
                            StatisticsReceiver::new(CustomSpaceIndex::new(CustomSpaceForTest::SPACE_INDEX), 0),
                        ),
                    )
                    .0,
                ),
            ),
        );
        expect_eq!(
            Ptr::to(&mut 1),
            NUM_CALLS.p(),
            u32,
            usize,
            c"1u",
            c"StatisticsReceiver::num_calls_",
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            330
        );
        // State unpdated only after GC.
        rt::object!(
            live_obj = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(self.allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_345_VALUE.p() })
            )
        );
        make_garbage_collected::<GCed>(self.allocation_handle());
        self.cpp_heap().collect_custom_space_statistics_at_last_gc(
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[CustomSpaceIndex::new(
                    CustomSpaceForTest::SPACE_INDEX,
                )])))
                .0,
            ),
            unique_ptr::<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>::from_unique_ptr(
                Ptr::to(
                    &mut rt::scoped(
                        make_unique::<_, unique_ptr<StatisticsReceiver, default_delete<StatisticsReceiver>>>(
                            StatisticsReceiver::new(CustomSpaceIndex::new(CustomSpaceForTest::SPACE_INDEX), 0),
                        ),
                    )
                    .0,
                ),
            ),
        );
        expect_eq!(
            Ptr::to(&mut 2),
            NUM_CALLS.p(),
            u32,
            usize,
            c"2u",
            c"StatisticsReceiver::num_calls_",
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            339
        );
        // Check state after GC.
        self.collect_garbage_without_embedder_stack(HeapSweepingType::Atomic);
        self.cpp_heap().collect_custom_space_statistics_at_last_gc(
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[CustomSpaceIndex::new(
                    CustomSpaceForTest::SPACE_INDEX,
                )])))
                .0,
            ),
            unique_ptr::<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>::from_unique_ptr(
                Ptr::to(
                    &mut rt::scoped(
                        make_unique::<_, unique_ptr<StatisticsReceiver, default_delete<StatisticsReceiver>>>(
                            StatisticsReceiver::new(
                                CustomSpaceIndex::new(CustomSpaceForTest::SPACE_INDEX),
                                GCed::get_allocated_size(),
                            ),
                        ),
                    )
                    .0,
                ),
            ),
        );
        expect_eq!(
            Ptr::to(&mut 3),
            NUM_CALLS.p(),
            u32,
            usize,
            c"3u",
            c"StatisticsReceiver::num_calls_",
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            346
        );
        // State callback delayed during sweeping.
        rt::object!(
            another_live_obj = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(self.allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_411_VALUE.p() })
            )
        );
        while pump_message_loop(
            V8::get_current_platform(),
            WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            MessageLoopBehavior::DoNotWait,
        ) {
            // Empty the message loop to avoid finalizing garbage collections through
            // unrelated tasks.
        }
        self.collect_garbage_without_embedder_stack(HeapSweepingType::IncrementalAndConcurrent);
        // DCHECK(cpp_heap().sweeper().is_sweeping_in_progress());
        self.cpp_heap().collect_custom_space_statistics_at_last_gc(
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[CustomSpaceIndex::new(
                    CustomSpaceForTest::SPACE_INDEX,
                )])))
                .0,
            ),
            unique_ptr::<CustomSpaceStatisticsReceiver, default_delete<CustomSpaceStatisticsReceiver>>::from_unique_ptr(
                Ptr::to(
                    &mut rt::scoped(
                        make_unique::<_, unique_ptr<StatisticsReceiver, default_delete<StatisticsReceiver>>>(
                            StatisticsReceiver::new(
                                CustomSpaceIndex::new(CustomSpaceForTest::SPACE_INDEX),
                                2usize.wrapping_mul(GCed::get_allocated_size()),
                            ),
                        ),
                    )
                    .0,
                ),
            ),
        );
        while pump_message_loop(
            V8::get_current_platform(),
            WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            MessageLoopBehavior::WaitForWork,
        ) {
            if 3 < *NUM_CALLS.p() {
                expect_false!(
                    self.cpp_heap().sweeper_mut().is_sweeping_in_progress(),
                    c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
                    c"cpp_heap().sweeper().IsSweepingInProgress()",
                    368
                );
                break;
            }
        }
        expect_eq_2!(
            Ptr::to(&mut 4),
            NUM_CALLS.p(),
            u32,
            usize,
            c"4u",
            c"StatisticsReceiver::num_calls_",
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            372
        );
    }
}

pub static UNIFIED_HEAP_WITH_CUSTOM_SPACE_TEST_COLLECT_CUSTOM_SPACE_STATISTICS_AT_LAST_GC_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_with_custom_space_test_collect_custom_space_statistics_at_last_gc_test_test_info() {
    *UNIFIED_HEAP_WITH_CUSTOM_SPACE_TEST_COLLECT_CUSTOM_SPACE_STATISTICS_AT_LAST_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapWithCustomSpaceTest".p(), rt::zeroed!(allocator<i8>))).0), c"CollectCustomSpaceStatisticsAtLastGC".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 323)).0), get_type_id_with_cpp_heap_with_custom_space(), SuiteApiResolver::<WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 323), SuiteApiResolver::<WithUnifiedHeap<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 323), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest>(TestFactoryImpl::<UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest>::new_unified_heap_with_custom_space_test_collect_custom_space_statistics_at_last_gc_test())).0).release().cast())
    };
}

impl UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithUnifiedHeap::<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            UNIFIED_HEAP_WITH_CUSTOM_SPACE_TEST_COLLECT_CUSTOM_SPACE_STATISTICS_AT_LAST_GC_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithUnifiedHeap::<WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace>>::destroy(self);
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
    type_info: ptr::null(),
    slots: UnifiedHeapWithCustomSpaceTestCollectCustomSpaceStatisticsAtLastGCTestVtable {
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
pub struct InConstructionObjectReferringToGlobalHandle {
    pub wrapper: TracedReference<Object>,
}

impl InConstructionObjectReferringToGlobalHandle {
    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>, wrapper: Local<Object>) {
        self.wrapper.construct_with_isolate(heap.isolate().cast(), wrapper);
        heap.collect_garbage(
            AllocationSpace::OLD_SPACE,
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
        heap.collect_garbage(
            AllocationSpace::OLD_SPACE,
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace_object::<_, TraceTraitTracedReference<TracedReference<Object>>>(self.wrapper.p());
    }

    #[inline]
    pub unsafe fn get_wrapper(&self) -> Ptr<TracedReference<Object>> { self.wrapper.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest {
    pub base: UnifiedHeapTest,
}

rt::derives!(UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest, base: UnifiedHeapTest);

impl UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest {
    pub unsafe fn test_body(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let _inner_handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let mut local = Object::make(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self));
        let cpp_obj = make_garbage_collected_allocation_handle::<InConstructionObjectReferringToGlobalHandle, _, _, _, _>(self.allocation_handle(), Ptr::to(&mut WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self).cast::<Isolate>().heap_mut()), local.p());
        let _cmp = GLOBAL_HANDLE_ZAP_VALUE
            != ValueHelper::value_as_address(ValueHelper::handle_as_value_traced_reference(cpp_obj.get_wrapper()));
        rt::check!(
            _cmp,
            v8_fatal,
            c"kGlobalHandleZapValue != ValueHelper::ValueAsAddress( ValueHelper::HandleAsValue(cpp_obj->GetWrapper()))"
        );
    }
}

pub static UNIFIED_HEAP_TEST_IN_CONSTRUCTION_OBJECT_REFERRING_TO_GLOBAL_HANDLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_in_construction_object_referring_to_global_handle_test_test_info() {
    *UNIFIED_HEAP_TEST_IN_CONSTRUCTION_OBJECT_REFERRING_TO_GLOBAL_HANDLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"InConstructionObjectReferringToGlobalHandle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 398)).0), get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 398), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 398), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest>(TestFactoryImpl::<UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest>::new_unified_heap_test_in_construction_object_referring_to_global_handle_test())).0).release().cast())
    };
}

impl UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_TEST_IN_CONSTRUCTION_OBJECT_REFERRING_TO_GLOBAL_HANDLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapTestInConstructionObjectReferringToGlobalHandleTestVtable {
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
pub struct ResetReferenceInDestructorObject {
    pub wrapper: TracedReference<Object>,
}

impl ResetReferenceInDestructorObject {
    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>, wrapper: Local<Object>) {
        self.wrapper.construct_with_isolate(heap.isolate().cast(), wrapper);
    }

    #[inline]
    pub unsafe fn destroy(&self) { TracedReferenceBase::reset(&self.wrapper); }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace_object::<_, TraceTraitTracedReference<TracedReference<Object>>>(self.wrapper.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestResetReferenceInDestructorTest {
    pub base: UnifiedHeapTest,
}

rt::derives!(UnifiedHeapTestResetReferenceInDestructorTest, base: UnifiedHeapTest);

impl UnifiedHeapTestResetReferenceInDestructorTest {
    pub unsafe fn test_body(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        {
            let _inner_handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self)));
            let mut local = Object::make(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self));
            make_garbage_collected_allocation_handle::<ResetReferenceInDestructorObject, _, _, _, _>(self.allocation_handle(), Ptr::to(&mut WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self).cast::<Isolate>().heap_mut()), local.p());
        }
        self.collect_garbage_without_embedder_stack(HeapSweepingType::Atomic);
    }
}

pub static UNIFIED_HEAP_TEST_RESET_REFERENCE_IN_DESTRUCTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_reset_reference_in_destructor_test_test_info() {
    *UNIFIED_HEAP_TEST_RESET_REFERENCE_IN_DESTRUCTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"ResetReferenceInDestructor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 430)).0), get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 430), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 430), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapTestResetReferenceInDestructorTest>(TestFactoryImpl::<UnifiedHeapTestResetReferenceInDestructorTest>::new_unified_heap_test_reset_reference_in_destructor_test())).0).release().cast())
    };
}

impl UnifiedHeapTestResetReferenceInDestructorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_TEST_RESET_REFERENCE_IN_DESTRUCTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapTestResetReferenceInDestructorTestVtable {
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
pub struct UnifiedHeapTestOnStackReferencesAreTemporaryTest {
    pub base: UnifiedHeapTest,
}

rt::derives!(UnifiedHeapTestOnStackReferencesAreTemporaryTest, base: UnifiedHeapTest);

impl UnifiedHeapTestOnStackReferencesAreTemporaryTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        rt::scoped!(Global<Object>, observer = Global::<Object>::new());
        {
            let stack_ref = TracedReference::<Value>::new();
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self)));
            let api_object = WrapperHelper::create_wrapper(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                )
                .get_current_context(),
                Ptr::null(),
                Ptr::null(),
            );
            stack_ref.reset_2(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
                api_object.p(),
            );
            observer.reset_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
                api_object.p(),
            );
            observer.set_weak();
        }
        expect_false!(
            observer.is_empty(),
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            c"observer.IsEmpty()",
            454
        );
        {
            // Conservative scanning may find stale pointers to on-stack handles.
            // Disable scanning, assuming the slots are overwritten.
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        self
                    )
                    .cast::<Isolate>()
                    .heap_mut()
                )
            );
            self.collect_garbage_without_embedder_stack(HeapSweepingType::Atomic);
        }
        expect_true_2!(
            observer.is_empty(),
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            c"observer.IsEmpty()",
            462
        );
    }
}

pub static UNIFIED_HEAP_TEST_ON_STACK_REFERENCES_ARE_TEMPORARY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_on_stack_references_are_temporary_test_test_info() {
    *UNIFIED_HEAP_TEST_ON_STACK_REFERENCES_ARE_TEMPORARY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"OnStackReferencesAreTemporary".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 442)).0), get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 442), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 442), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapTestOnStackReferencesAreTemporaryTest>(TestFactoryImpl::<UnifiedHeapTestOnStackReferencesAreTemporaryTest>::new_unified_heap_test_on_stack_references_are_temporary_test())).0).release().cast())
    };
}

impl UnifiedHeapTestOnStackReferencesAreTemporaryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_TEST_ON_STACK_REFERENCES_ARE_TEMPORARY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapTestOnStackReferencesAreTemporaryTestVtable {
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
pub struct UnifiedHeapTestTracedReferenceOnStackTest {
    pub base: UnifiedHeapTest,
}

rt::derives!(UnifiedHeapTestTracedReferenceOnStackTest, base: UnifiedHeapTest);

impl UnifiedHeapTestTracedReferenceOnStackTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        rt::scoped!(Global<Object>, observer = Global::<Object>::new());
        let stack_ref = TracedReference::<Value>::new();
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self)));
            let object = WrapperHelper::create_wrapper(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                )
                .get_current_context(),
                Ptr::null(),
                Ptr::null(),
            );
            stack_ref.reset_2(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
                object.p(),
            );
            observer.reset_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
                object.p(),
            );
            observer.set_weak();
        }
        expect_false!(
            observer.is_empty(),
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            c"observer.IsEmpty()",
            477
        );
        TestWithHeapInternals::invoke_major_gc(self);
        expect_false_2!(
            observer.is_empty(),
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            c"observer.IsEmpty()",
            479
        );
    }
}

pub static UNIFIED_HEAP_TEST_TRACED_REFERENCE_ON_STACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_traced_reference_on_stack_test_test_info() {
    *UNIFIED_HEAP_TEST_TRACED_REFERENCE_ON_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"TracedReferenceOnStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 465)).0), get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 465), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 465), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapTestTracedReferenceOnStackTest>(TestFactoryImpl::<UnifiedHeapTestTracedReferenceOnStackTest>::new_unified_heap_test_traced_reference_on_stack_test())).0).release().cast())
    };
}

impl UnifiedHeapTestTracedReferenceOnStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_TEST_TRACED_REFERENCE_ON_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapTestTracedReferenceOnStackTestVtable {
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

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Copy,
    Move,
}

#[inline(never)]
pub unsafe fn perform_operation(
    op: Operation,
    target: Ptr<TracedReference<Value>>,
    source: Ptr<TracedReference<Value>>,
) {
    match op {
        Operation::Move => {
            target.assign_move(source);
        }
        Operation::Copy => {
            target.assign_rhs(source);
            TracedReferenceBase::reset(&*source);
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
    pub unsafe fn new() -> Self { Self { heap_handle: TracedReference::new() } }
}

rt::forward!(GCedWithHeapRef as New: new() -> Self = Self::new);

impl GCedWithHeapRef {
    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace_object::<_, TraceTraitTracedReference<TracedReference<Value>>>(self.heap_handle.p());
    }
}

#[inline(never)]
pub unsafe fn stack_to_heap_test(v8_isolate: Ptr<v8_isolate::Isolate>, op: Operation, target_handling: TargetHandling) {
    let i_isolate = v8_isolate.cast::<Isolate>();
    rt::object!(manual_gc_scope = ManualGCScope::construct(i_isolate));
    rt::scoped!(Global<Object>, observer = Global::<Object>::new());
    let mut stack_handle = TracedReference::<Value>::new();
    let cpp_heap = v8_isolate.get_cpp_heap();
    rt::object!(
        cpp_heap_obj = BasicPersistent::<GCedWithHeapRef, StrongPersistentPolicy>::construct_g_ced_with_heap_ref(
            make_garbage_collected::<GCedWithHeapRef>(cpp_heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_203_VALUE.p() })
        )
    );
    if !matches!(target_handling, TargetHandling::NonInitialized) {
        let _scope = rt::scoped(HandleScope::new(v8_isolate));
        let to_object = WrapperHelper::create_wrapper(v8_isolate.get_current_context(), Ptr::null(), Ptr::null());
        expect_true!(
            is_new_object_in_correct_generation(Utils::open_direct_handle_object(to_object.deref()).deref().base),
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            c"IsNewObjectInCorrectGeneration( *v8::Utils::OpenDirectHandle(*to_object))",
            530
        );
        if !FlagValues::SINGLE_GENERATION.to_value() && matches!(target_handling, TargetHandling::InitializedOldGen) {
            invoke_major_gc(i_isolate);
            expect_false_2!(
                HeapLayout::in_young_generation_heap_object(
                    Utils::open_direct_handle_object(to_object.deref()).deref().base
                ),
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
                c"i::HeapLayout::InYoungGeneration( *v8::Utils::OpenDirectHandle(*to_object))",
                535
            );
        }
        cpp_heap_obj.heap_handle.reset_2(v8_isolate, to_object.p());
    }
    {
        let _scope = rt::scoped(HandleScope::new(v8_isolate));
        let object = WrapperHelper::create_wrapper(v8_isolate.get_current_context(), Ptr::null(), Ptr::null());
        stack_handle.reset_2(v8_isolate, object.p());
        observer.reset_with_isolate(v8_isolate, object.p());
        observer.set_weak();
    }
    expect_false!(
        observer.is_empty(),
        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
        c"observer.IsEmpty()",
        547
    );
    invoke_major_gc(i_isolate);
    expect_false!(
        observer.is_empty(),
        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
        c"observer.IsEmpty()",
        549
    );
    perform_operation(op, cpp_heap_obj.heap_handle.p(), stack_handle.p());
    invoke_major_gc(i_isolate);
    expect_false!(
        observer.is_empty(),
        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
        c"observer.IsEmpty()",
        552
    );
    cpp_heap_obj.clear();
    {
        // Conservative scanning may find stale pointers to on-stack handles.
        // Disable scanning, assuming the slots are overwritten.
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(i_isolate.heap_mut())
        );
        invoke_major_gc(i_isolate);
    }
    assert_true_2!(
        observer.is_empty(),
        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
        c"observer.IsEmpty()",
        561
    );
}

#[inline(never)]
pub unsafe fn heap_to_stack_test(v8_isolate: Ptr<v8_isolate::Isolate>, op: Operation, target_handling: TargetHandling) {
    let i_isolate = v8_isolate.cast::<Isolate>();
    rt::object!(manual_gc_scope = ManualGCScope::construct(i_isolate));
    rt::scoped!(Global<Object>, observer = Global::<Object>::new());
    let mut stack_handle = TracedReference::<Value>::new();
    let cpp_heap = v8_isolate.get_cpp_heap();
    rt::object!(
        cpp_heap_obj = BasicPersistent::<GCedWithHeapRef, StrongPersistentPolicy>::construct_g_ced_with_heap_ref(
            make_garbage_collected::<GCedWithHeapRef>(cpp_heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_177_VALUE.p() })
        )
    );
    if !matches!(target_handling, TargetHandling::NonInitialized) {
        let _scope = rt::scoped(HandleScope::new(v8_isolate));
        let to_object = WrapperHelper::create_wrapper(v8_isolate.get_current_context(), Ptr::null(), Ptr::null());
        expect_true!(
            is_new_object_in_correct_generation(Utils::open_direct_handle_object(to_object.deref()).deref().base),
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            c"IsNewObjectInCorrectGeneration( *v8::Utils::OpenDirectHandle(*to_object))",
            579
        );
        if !FlagValues::SINGLE_GENERATION.to_value() && matches!(target_handling, TargetHandling::InitializedOldGen) {
            invoke_major_gc(i_isolate);
            expect_false_2!(
                HeapLayout::in_young_generation_heap_object(
                    Utils::open_direct_handle_object(to_object.deref()).deref().base
                ),
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
                c"i::HeapLayout::InYoungGeneration( *v8::Utils::OpenDirectHandle(*to_object))",
                584
            );
        }
        stack_handle.reset_2(v8_isolate, to_object.p());
    }
    {
        let _scope = rt::scoped(HandleScope::new(v8_isolate));
        let object = WrapperHelper::create_wrapper(v8_isolate.get_current_context(), Ptr::null(), Ptr::null());
        cpp_heap_obj.heap_handle.reset_2(v8_isolate, object.p());
        observer.reset_with_isolate(v8_isolate, object.p());
        observer.set_weak();
    }
    expect_false!(
        observer.is_empty(),
        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
        c"observer.IsEmpty()",
        596
    );
    invoke_major_gc(i_isolate);
    expect_false!(
        observer.is_empty(),
        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
        c"observer.IsEmpty()",
        598
    );
    perform_operation(op, stack_handle.p(), cpp_heap_obj.heap_handle.p());
    invoke_major_gc(i_isolate);
    expect_false!(
        observer.is_empty(),
        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
        c"observer.IsEmpty()",
        601
    );
    TracedReferenceBase::reset(&stack_handle);
    {
        // Conservative scanning may find stale pointers to on-stack handles.
        // Disable scanning, assuming the slots are overwritten.
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(i_isolate.heap_mut())
        );
        invoke_major_gc(i_isolate);
    }
    expect_true_2!(
        observer.is_empty(),
        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
        c"observer.IsEmpty()",
        610
    );
}

#[inline(never)]
pub unsafe fn stack_to_stack_test(
    v8_isolate: Ptr<v8_isolate::Isolate>,
    op: Operation,
    target_handling: TargetHandling,
) {
    let i_isolate = v8_isolate.cast::<Isolate>();
    rt::object!(manual_gc_scope = ManualGCScope::construct(i_isolate));
    rt::scoped!(Global<Object>, observer = Global::<Object>::new());
    let mut stack_handle1 = TracedReference::<Value>::new();
    let mut stack_handle2 = TracedReference::<Value>::new();
    if !matches!(target_handling, TargetHandling::NonInitialized) {
        let _scope = rt::scoped(HandleScope::new(v8_isolate));
        let to_object = WrapperHelper::create_wrapper(v8_isolate.get_current_context(), Ptr::null(), Ptr::null());
        expect_true!(
            is_new_object_in_correct_generation(Utils::open_direct_handle_object(to_object.deref()).deref().base),
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            c"IsNewObjectInCorrectGeneration( *v8::Utils::OpenDirectHandle(*to_object))",
            625
        );
        if !FlagValues::SINGLE_GENERATION.to_value() && matches!(target_handling, TargetHandling::InitializedOldGen) {
            invoke_major_gc(i_isolate);
            expect_false_2!(
                HeapLayout::in_young_generation_heap_object(
                    Utils::open_direct_handle_object(to_object.deref()).deref().base
                ),
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
                c"i::HeapLayout::InYoungGeneration( *v8::Utils::OpenDirectHandle(*to_object))",
                630
            );
        }
        stack_handle2.reset_2(v8_isolate, to_object.p());
    }
    {
        let _scope = rt::scoped(HandleScope::new(v8_isolate));
        let object = WrapperHelper::create_wrapper(v8_isolate.get_current_context(), Ptr::null(), Ptr::null());
        stack_handle1.reset_2(v8_isolate, object.p());
        observer.reset_with_isolate(v8_isolate, object.p());
        observer.set_weak();
    }
    expect_false!(
        observer.is_empty(),
        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
        c"observer.IsEmpty()",
        642
    );
    invoke_major_gc(i_isolate);
    expect_false!(
        observer.is_empty(),
        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
        c"observer.IsEmpty()",
        644
    );
    perform_operation(op, stack_handle2.p(), stack_handle1.p());
    invoke_major_gc(i_isolate);
    expect_false!(
        observer.is_empty(),
        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
        c"observer.IsEmpty()",
        647
    );
    TracedReferenceBase::reset(&stack_handle2);
    {
        // Conservative scanning may find stale pointers to on-stack handles.
        // Disable scanning, assuming the slots are overwritten.
        rt::object!(
            no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(i_isolate.heap_mut())
        );
        invoke_major_gc(i_isolate);
    }
    expect_true_2!(
        observer.is_empty(),
        c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
        c"observer.IsEmpty()",
        656
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestTracedReferenceMoveTest {
    pub base: UnifiedHeapTest,
}

rt::derives!(UnifiedHeapTestTracedReferenceMoveTest, base: UnifiedHeapTest);

impl UnifiedHeapTestTracedReferenceMoveTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        stack_to_heap_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Operation::Move,
            TargetHandling::NonInitialized,
        );
        stack_to_heap_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Operation::Move,
            TargetHandling::InitializedYoungGen,
        );
        stack_to_heap_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Operation::Move,
            TargetHandling::InitializedOldGen,
        );
        heap_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Operation::Move,
            TargetHandling::NonInitialized,
        );
        heap_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Operation::Move,
            TargetHandling::InitializedYoungGen,
        );
        heap_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Operation::Move,
            TargetHandling::InitializedOldGen,
        );
        stack_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Operation::Move,
            TargetHandling::NonInitialized,
        );
        stack_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Operation::Move,
            TargetHandling::InitializedYoungGen,
        );
        stack_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Operation::Move,
            TargetHandling::InitializedOldGen,
        );
    }
}

pub static UNIFIED_HEAP_TEST_TRACED_REFERENCE_MOVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_traced_reference_move_test_test_info() {
    *UNIFIED_HEAP_TEST_TRACED_REFERENCE_MOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"TracedReferenceMove".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 661)).0), get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 661), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 661), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapTestTracedReferenceMoveTest>(TestFactoryImpl::<UnifiedHeapTestTracedReferenceMoveTest>::new_unified_heap_test_traced_reference_move_test())).0).release().cast())
    };
}

impl UnifiedHeapTestTracedReferenceMoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_TEST_TRACED_REFERENCE_MOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapTestTracedReferenceMoveTestVtable {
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
pub struct UnifiedHeapTestTracedReferenceCopyTest {
    pub base: UnifiedHeapTest,
}

rt::derives!(UnifiedHeapTestTracedReferenceCopyTest, base: UnifiedHeapTest);

impl UnifiedHeapTestTracedReferenceCopyTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        stack_to_heap_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Operation::Copy,
            TargetHandling::NonInitialized,
        );
        stack_to_heap_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Operation::Copy,
            TargetHandling::InitializedYoungGen,
        );
        stack_to_heap_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Operation::Copy,
            TargetHandling::InitializedOldGen,
        );
        heap_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Operation::Copy,
            TargetHandling::NonInitialized,
        );
        heap_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Operation::Copy,
            TargetHandling::InitializedYoungGen,
        );
        heap_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Operation::Copy,
            TargetHandling::InitializedOldGen,
        );
        stack_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Operation::Copy,
            TargetHandling::NonInitialized,
        );
        stack_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Operation::Copy,
            TargetHandling::InitializedYoungGen,
        );
        stack_to_stack_test(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Operation::Copy,
            TargetHandling::InitializedOldGen,
        );
    }
}

pub static UNIFIED_HEAP_TEST_TRACED_REFERENCE_COPY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_traced_reference_copy_test_test_info() {
    *UNIFIED_HEAP_TEST_TRACED_REFERENCE_COPY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"TracedReferenceCopy".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 683)).0), get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 683), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 683), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapTestTracedReferenceCopyTest>(TestFactoryImpl::<UnifiedHeapTestTracedReferenceCopyTest>::new_unified_heap_test_traced_reference_copy_test())).0).release().cast())
    };
}

impl UnifiedHeapTestTracedReferenceCopyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_TEST_TRACED_REFERENCE_COPY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapTestTracedReferenceCopyTestVtable {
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
pub struct UnifiedHeapTestTracingInEphemeronsTest {
    pub base: UnifiedHeapTest,
}

rt::derives!(UnifiedHeapTestTracingInEphemeronsTest, base: UnifiedHeapTest);

impl UnifiedHeapTestTracingInEphemeronsTest {
    pub unsafe fn test_body(&self) {
        // Tests that wrappers that are part of ephemerons are traced.
        rt::object!(
            manual_gc = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        *DESTRUCTOR_CALLCOUNT.p().m() = 0;
        let key = Local::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Object::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        let weak_map =
            <DirectHandle<JSWeakMap>>::from_handle(
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self)
                .factory()
                .new_js_weak_map(),
            );
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self)));
            // C++ object that should be traced through ephemeron value.
            let wrappable_object = make_garbage_collected::<Wrappable>(self.allocation_handle());
            let value = WrapperHelper::create_wrapper(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                )
                .get_current_context(),
                wrappable_object.cast(),
                Ptr::null(),
            );
            expect_false!(
                value.base.is_empty(),
                c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
                c"value.IsEmpty()",
                721
            );
            let js_key = direct_handle_tagged::<JSObject, _, Handle_2<JSObject>>(
                cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(
                    Utils::open_direct_handle_object(key.deref()).deref(),
                ),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
            );
            let js_value = Utils::open_direct_handle_object(value.deref());
            let hash = objects::Object::get_or_create_hash(
                TaggedObject::from_tagged_impl(js_key.deref().base.base),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
            )
            .value();
            JSWeakCollection::set(
                <DirectHandle<JSWeakCollection>>::from_direct_handle_js_weak_map(weak_map),
                DirectHandle::from_direct_handle_js_object(js_key),
                DirectHandle::from_direct_handle_js_receiver(js_value),
                hash,
            );
        }
        self.collect_garbage_without_embedder_stack(HeapSweepingType::Atomic);
        expect_eq_2!(
            DESTRUCTOR_CALLCOUNT.p(),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"Wrappable::destructor_callcount",
            c"0u",
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            729
        );
    }
}

pub static UNIFIED_HEAP_TEST_TRACING_IN_EPHEMERONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_tracing_in_ephemerons_test_test_info() {
    *UNIFIED_HEAP_TEST_TRACING_IN_EPHEMERONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"TracingInEphemerons".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 705)).0), get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 705), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 705), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapTestTracingInEphemeronsTest>(TestFactoryImpl::<UnifiedHeapTestTracingInEphemeronsTest>::new_unified_heap_test_tracing_in_ephemerons_test())).0).release().cast())
    };
}

impl UnifiedHeapTestTracingInEphemeronsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_TEST_TRACING_IN_EPHEMERONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapTestTracingInEphemeronsTestVtable {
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
pub struct UnifiedHeapTestTracedReferenceHandlesDoNotLeakTest {
    pub base: UnifiedHeapTest,
}

rt::derives!(UnifiedHeapTestTracedReferenceHandlesDoNotLeakTest, base: UnifiedHeapTest);

impl UnifiedHeapTestTracedReferenceHandlesDoNotLeakTest {
    pub unsafe fn test_body(&self) {
        // TracedReference handles are not cleared by the destructor of the embedder
        // object. To avoid leaks we need to mark these handles during GC.
        // This test checks that unmarked handles do not leak.
        rt::object!(
            manual_gc = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let ref_ = TracedReference::<Value>::new();
        ref_.reset_2(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::to(&mut undefined(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self))),
        );
        let traced_handles = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self)
        .traced_handles();
        let initial_count = traced_handles.used_node_count();
        self.collect_garbage_without_embedder_stack(HeapSweepingType::Atomic);
        self.collect_garbage_without_embedder_stack(HeapSweepingType::Atomic);
        let final_count = traced_handles.used_node_count();
        expect_eq_2!(
            initial_count.p(),
            Ptr::to(&mut final_count.wrapping_add(1)),
            usize,
            usize,
            c"initial_count",
            c"final_count + 1",
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            744
        );
    }
}

pub static UNIFIED_HEAP_TEST_TRACED_REFERENCE_HANDLES_DO_NOT_LEAK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_traced_reference_handles_do_not_leak_test_test_info() {
    *UNIFIED_HEAP_TEST_TRACED_REFERENCE_HANDLES_DO_NOT_LEAK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"TracedReferenceHandlesDoNotLeak".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 732)).0), get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 732), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 732), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapTestTracedReferenceHandlesDoNotLeakTest>(TestFactoryImpl::<UnifiedHeapTestTracedReferenceHandlesDoNotLeakTest>::new_unified_heap_test_traced_reference_handles_do_not_leak_test())).0).release().cast())
    };
}

impl UnifiedHeapTestTracedReferenceHandlesDoNotLeakTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_TEST_TRACED_REFERENCE_HANDLES_DO_NOT_LEAK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapTestTracedReferenceHandlesDoNotLeakTestVtable {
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
pub struct WrappedData {
    pub data: TracedReference<Private>,
}

impl WrappedData {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<v8_isolate::Isolate>, data: Local<Private>) {
        self.m().data = TracedReference::<Private>::new();
        self.data.reset(isolate, data.p());
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace_object::<_, TraceTraitTracedReference<TracedReference<Private>>>(self.data.p());
    }

    #[inline]
    pub unsafe fn data(&self, isolate: Ptr<v8_isolate::Isolate>) -> Local<Private> { self.data.get(isolate) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestWrapperWithTracedReferenceDataTest {
    pub base: UnifiedHeapTest,
}

rt::derives!(UnifiedHeapTestWrapperWithTracedReferenceDataTest, base: UnifiedHeapTest);

impl UnifiedHeapTestWrapperWithTracedReferenceDataTest {
    pub unsafe fn test_body(&self) {
        let mut isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        rt::scoped!(BasicPersistent<WrappedData, StrongPersistentPolicy>, live_wrap = BasicPersistent::<WrappedData, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_521_VALUE.p() })));
        live_wrap.assign_2(make_garbage_collected_allocation_handle::<WrappedData, _, _, _, _>(
            self.allocation_handle(),
            isolate.p(),
            Ptr::to(&mut Private::make(
                isolate,
                String::new_from_utf8_literal_with_type::<5, 5>(
                    isolate,
                    Ptr::new(rt::literal(b"test\0")),
                    NewStringType::Normal,
                ),
            )),
        ));
        self.collect_garbage_without_embedder_stack(HeapSweepingType::Atomic);
        let name = live_wrap.get().data(isolate).name();
        check!(name.is_string(), c"name->IsString()");
        check!(
            name.as_string().string_equals(String::new_from_utf8_literal_with_type::<5, 5>(
                isolate,
                Ptr::new(rt::literal(b"test\0")),
                NewStringType::Normal
            )),
            c"name.As<v8::String>()->StringEquals( v8::String::NewFromUtf8Literal(isolate, \"test\"))"
        );
    }
}

pub static UNIFIED_HEAP_TEST_WRAPPER_WITH_TRACED_REFERENCE_DATA_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_wrapper_with_traced_reference_data_test_test_info() {
    *UNIFIED_HEAP_TEST_WRAPPER_WITH_TRACED_REFERENCE_DATA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"WrapperWithTracedReferenceData".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 776)).0), get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 776), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 776), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapTestWrapperWithTracedReferenceDataTest>(TestFactoryImpl::<UnifiedHeapTestWrapperWithTracedReferenceDataTest>::new_unified_heap_test_wrapper_with_traced_reference_data_test())).0).release().cast())
    };
}

impl UnifiedHeapTestWrapperWithTracedReferenceDataTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_TEST_WRAPPER_WITH_TRACED_REFERENCE_DATA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapTestWrapperWithTracedReferenceDataTestVtable {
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
pub struct UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest {
    pub base: UnifiedHeapTest,
}

rt::derives!(UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest, base: UnifiedHeapTest);

impl UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.minor_ms.to_value() {
            return;
        }
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        // Heap verification finalizes sweeping in the atomic pause.
        if FlagValues::VERIFY_HEAP.to_value() {
            return;
        }
        let single_threaded_gc_flag = V8_FLAGS.single_threaded_gc.to_value();
        // Single threaded gc force non-concurrent sweeping in cppgc, which makes
        // CppHeap bail out of `finish_sweeping_if_out_of_work`.
        V8_FLAGS.single_threaded_gc.set(true);
        rt::object!(
            manual_gc = ManualGCScope::construct(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self)
            )
        );
        let heap = WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self).heap_mut();
        let cppheap = cpp_heap::CppHeap::from(heap.cpp_heap());
        cppheap.update_gc_capabilities_from_flags_for_testing();
        heap.collect_garbage(
            AllocationSpace::OLD_SPACE,
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
        check!(heap.sweeping_in_progress(), c"heap->sweeping_in_progress()");
        check!(cppheap.sweeper_mut().is_sweeping_in_progress(), c"cppheap->sweeper().IsSweepingInProgress()");
        heap.ensure_sweeping_completed(SweepingForcedFinalizationMode::V8Only, CompleteSweepingReason::Testing);
        check!(!heap.sweeping_in_progress(), c"!heap->sweeping_in_progress()");
        check!(cppheap.sweeper_mut().is_sweeping_in_progress(), c"cppheap->sweeper().IsSweepingInProgress()");
        heap.collect_garbage(
            AllocationSpace::NEW_SPACE,
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
        check!(!heap.major_sweeping_in_progress(), c"!heap->major_sweeping_in_progress()");
        check!(heap.minor_sweeping_in_progress(), c"heap->minor_sweeping_in_progress()");
        check!(cppheap.sweeper_mut().is_sweeping_in_progress(), c"cppheap->sweeper().IsSweepingInProgress()");
        cppheap.sweeper_mut().finish_if_running();
        check!(!heap.major_sweeping_in_progress(), c"!heap->major_sweeping_in_progress()");
        check!(heap.minor_sweeping_in_progress(), c"heap->minor_sweeping_in_progress()");
        check!(!cppheap.sweeper_mut().is_sweeping_in_progress(), c"!cppheap->sweeper().IsSweepingInProgress()");
        heap.ensure_sweeping_completed(SweepingForcedFinalizationMode::UnifiedHeap, CompleteSweepingReason::Testing);
        V8_FLAGS.single_threaded_gc.set(single_threaded_gc_flag);
    }
}

pub static UNIFIED_HEAP_TEST_CPPGC_SWEEPING_DURING_MINOR_V8_SWEEPING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_cppgc_sweeping_during_minor_v8_sweeping_test_test_info() {
    *UNIFIED_HEAP_TEST_CPPGC_SWEEPING_DURING_MINOR_V8_SWEEPING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"CppgcSweepingDuringMinorV8Sweeping".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 795)).0), get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 795), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 795), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest>(TestFactoryImpl::<UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest>::new_unified_heap_test_cppgc_sweeping_during_minor_v8_sweeping_test())).0).release().cast())
    };
}

impl UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_TEST_CPPGC_SWEEPING_DURING_MINOR_V8_SWEEPING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapTestCppgcSweepingDuringMinorV8SweepingTestVtable {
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
pub struct RandomGCIntervalTestSetter {
    pub _empty: u8,
}

impl RandomGCIntervalTestSetter {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { _empty: 0 };
        V8_FLAGS.cppgc_random_gc_interval.set(RANDOM_GC_INTERVAL_TEST_SETTER_INTERVAL);
        this
    }
}

pub const RANDOM_GC_INTERVAL_TEST_SETTER_INTERVAL: i32 = 87;

impl RandomGCIntervalTestSetter {
    #[inline]
    pub unsafe fn destroy(&self) { V8_FLAGS.cppgc_random_gc_interval.set(0); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestWithRandomGCInterval {
    pub base: UnifiedHeapTest,
}

rt::derives!(UnifiedHeapTestWithRandomGCInterval, base: UnifiedHeapTest);

impl UnifiedHeapTestWithRandomGCInterval {
    #[inline]
    pub unsafe fn construct(&self) {
        _ = RandomGCIntervalTestSetter::new();
        UnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(UNIFIED_HEAP_TEST_WITH_RANDOM_GC_INTERVAL_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        UnifiedHeapTest::destroy(self);
        self.p().cast::<RandomGCIntervalTestSetter>().destroy();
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
    type_info: ptr::null(),
    slots: UnifiedHeapTestWithRandomGCIntervalVtable {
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
pub struct UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest {
    pub base: UnifiedHeapTestWithRandomGCInterval,
}

rt::derives!(UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest, base: UnifiedHeapTestWithRandomGCInterval);

impl UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.stress_incremental_marking.to_value() {
            return;
        }
        if V8_FLAGS.stress_concurrent_allocation.to_value() {
            return;
        }
        let cpp_heap = cpp_heap::CppHeap::from(
            WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self).heap_mut().cpp_heap(),
        );
        let allocator = cpp_heap.object_allocator();
        let initial_allocation_timeout = allocator.get_allocation_timeout_for_testing();
        assert_gt!(
            initial_allocation_timeout.p(),
            Ptr::to(&mut 0),
            c"initial_allocation_timeout",
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            852
        );
        let current_epoch = WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self)
            .heap_mut()
            .tracer()
            .current_epoch();
        for _ in 0..initial_allocation_timeout.wrapping_sub(1) {
            make_garbage_collected::<Wrappable>(self.allocation_handle());
        }
        // Expect no GC happened so far.
        expect_eq_3!(
            current_epoch.p(),
            Ptr::to(
                &mut WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self)
                    .heap_mut()
                    .tracer()
                    .current_epoch()
            ),
            c"current_epoch",
            c"isolate()->heap()->tracer()->CurrentEpoch()",
            c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc",
            858
        );
        // This allocation must cause a GC.
        make_garbage_collected::<Wrappable>(self.allocation_handle());
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"current_epoch + 1".p(), c"isolate()->heap()->tracer()->CurrentEpoch()".p(), Ptr::to(&mut current_epoch.wrapping_add(1)), Ptr::to(&mut WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self).heap_mut().tracer().current_epoch())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(),
                    861,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static UNIFIED_HEAP_TEST_WITH_RANDOM_GC_INTERVAL_ALLOCATION_TIMEOUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_with_random_gc_interval_allocation_timeout_test_test_info() {
    *UNIFIED_HEAP_TEST_WITH_RANDOM_GC_INTERVAL_ALLOCATION_TIMEOUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapTestWithRandomGCInterval".p(), rt::zeroed!(allocator<i8>))).0), c"AllocationTimeout".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 845)).0), get_type_id_unified_heap_test_with_random_gc_interval(), SuiteApiResolver::<UnifiedHeapTestWithRandomGCInterval>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 845), SuiteApiResolver::<UnifiedHeapTestWithRandomGCInterval>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 845), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest>(TestFactoryImpl::<UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest>::new_unified_heap_test_with_random_gc_interval_allocation_timeout_test())).0).release().cast())
    };
}

impl UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapTestWithRandomGCInterval::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_TEST_WITH_RANDOM_GC_INTERVAL_ALLOCATION_TIMEOUT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapTestWithRandomGCInterval::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapTestWithRandomGCIntervalAllocationTimeoutTestVtable {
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
pub struct ThreadUsingV8Locker {
    pub base: Thread,
    pub isolate: Ptr<v8_isolate::Isolate>,
    pub heap: Ptr<cpp_heap::CppHeap>,
    pub holder: Ptr<BasicPersistent<Wrappable, StrongPersistentPolicy>>,
}

rt::derives!(ThreadUsingV8Locker, base: Thread);

impl ThreadUsingV8Locker {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ThreadUsingV8LockerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
        heap: Ptr<cpp_heap::CppHeap>,
        holder: Ptr<BasicPersistent<Wrappable, StrongPersistentPolicy>>,
    ) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"Thread using V8::Locker.".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(THREAD_USING_V8_LOCKER_VTABLE));
        self.m().isolate = isolate;
        self.m().heap = heap;
        self.m().holder = holder;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(locker = Locker::construct(self.isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate));
        // This should not trigger a DCHECK (when allocating a persistent).
        rt::object!(
            obj = BasicPersistent::<Wrappable, StrongPersistentPolicy>::construct_wrappable(
                make_garbage_collected::<Wrappable>(self.heap.object_allocator().cast()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_352_VALUE.p() })
            )
        );
        // This should not trigger a DCHECK (when invoking prefinalizers).
        invoke_major_gc(self.heap.isolate());
        // This should not trigger a DCHECK (upon assignment, due to pointer
        // policies).
        self.holder.assign_basic_persistent(obj);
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
        type_info: ptr::null(),
        slots: ThreadUsingV8LockerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapMinimalTestUsingV8LockerTest {
    pub base: WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
}

rt::derives!(UnifiedHeapMinimalTestUsingV8LockerTest, base: WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>);

impl UnifiedHeapMinimalTestUsingV8LockerTest {
    pub unsafe fn test_body(&self) {
        let isolate = self.v8_isolate().cast::<Isolate>();
        let cpp_heap = cpp_heap::CppHeap::from(isolate.heap_mut().cpp_heap());
        // The use of v8::Locker in this test should suppress DCHECKs and CHECKS
        // that enforce that the current thread is the creation thread of the heap
        // or of a persistent.
        rt::scoped!(BasicPersistent<Wrappable, StrongPersistentPolicy>, obj = BasicPersistent::<Wrappable, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_311_VALUE.p() })));
        {
            rt::object!(locker = Locker::construct(self.v8_isolate()));
            let _isolate_scope = rt::scoped(IsolateScope::new(self.v8_isolate()));
            obj.assign_2(make_garbage_collected::<Wrappable>(cpp_heap.object_allocator().cast()));
        }
        // Exit and unlock the isolate, allowing the thread to lock and enter.
        rt::scoped!(unique_ptr<ThreadUsingV8Locker, default_delete<ThreadUsingV8Locker>>, thread = make_unique_thread_using_v8_locker(self.v8_isolate(), cpp_heap, obj.p()));
        check!(thread.start(), c"thread->Start()");
        thread.join();
        rt::object!(locker = Locker::construct(self.v8_isolate()));
        let _isolate_scope = rt::scoped(IsolateScope::new(self.v8_isolate()));
        obj.clear();
    }
}

pub static UNIFIED_HEAP_MINIMAL_TEST_USING_V8_LOCKER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_unified_heap_minimal_test_using_v8_locker_test_test_info() {
    *UNIFIED_HEAP_MINIMAL_TEST_USING_V8_LOCKER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapMinimalTest".p(), rt::zeroed!(allocator<i8>))).0), c"UsingV8Locker".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 900)).0), get_type_id_test_with_platform_with_cpp_heap(), SuiteApiResolver::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 900), SuiteApiResolver::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 900), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapMinimalTestUsingV8LockerTest>(TestFactoryImpl::<UnifiedHeapMinimalTestUsingV8LockerTest>::new_unified_heap_minimal_test_using_v8_locker_test())).0).release().cast())
    };
}

impl UnifiedHeapMinimalTestUsingV8LockerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::construct_test_with_platform_with_cpp_heap(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_MINIMAL_TEST_USING_V8_LOCKER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_cpp_heap(self);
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
    type_info: ptr::null(),
    slots: UnifiedHeapMinimalTestUsingV8LockerTestVtable {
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
pub struct WrappedWithConservativeGCInCtor {
    pub data: TracedReference<Private>,
}

impl WrappedWithConservativeGCInCtor {
    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
        data: Local<Private>,
        gc: UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure,
    ) {
        self.data.construct_with_isolate(isolate, data);
        // A GC here means that the object is in construction and data will be
        // traced conservatively. If we miss out on handling the TracedReference it
        // will be zapped.
        gc.call();
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        // For completeness only as GC in ctor won't use the `Trace()` method.
        visitor.trace_object::<_, TraceTraitTracedReference<TracedReference<Private>>>(self.data.p());
    }

    #[inline]
    pub unsafe fn data(&self, isolate: Ptr<v8_isolate::Isolate>) -> Local<Private> { self.data.get(isolate) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestWrappedWithConservativeGCInCtorTest {
    pub base: UnifiedHeapTest,
}

rt::derives!(UnifiedHeapTestWrappedWithConservativeGCInCtorTest, base: UnifiedHeapTest);

impl UnifiedHeapTestWrappedWithConservativeGCInCtorTest {
    pub unsafe fn test_body(&self) {
        let mut isolate =
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let object = make_garbage_collected_3::<WrappedWithConservativeGCInCtor, _, _, _, _, _>(
            self.allocation_handle(),
            isolate.p(),
            Ptr::to(&mut Private::make(
                isolate,
                String::new_from_utf8_literal_with_type::<5, 5>(
                    isolate,
                    Ptr::new(rt::literal(b"test\0")),
                    NewStringType::Normal,
                ),
            )),
            Ptr::to(&mut UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure { this_: self.p() }),
        );
        let name = object.data(isolate).name();
        check!(name.is_string(), c"name->IsString()");
    }
}

pub static UNIFIED_HEAP_TEST_WRAPPED_WITH_CONSERVATIVE_GC_IN_CTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_wrapped_with_conservative_gc_in_ctor_test_test_info() {
    *UNIFIED_HEAP_TEST_WRAPPED_WITH_CONSERVATIVE_GC_IN_CTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"WrappedWithConservativeGCInCtor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 954)).0), get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 954), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 954), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapTestWrappedWithConservativeGCInCtorTest>(TestFactoryImpl::<UnifiedHeapTestWrappedWithConservativeGCInCtorTest>::new_unified_heap_test_wrapped_with_conservative_gc_in_ctor_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure {
    pub this_: Ptr<UnifiedHeapTestWrappedWithConservativeGCInCtorTest>,
}

impl UnifiedHeapTestWrappedWithConservativeGCInCtorTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) { self.this_.collect_garbage_with_embedder_stack(HeapSweepingType::Atomic); }
}

impl UnifiedHeapTestWrappedWithConservativeGCInCtorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_TEST_WRAPPED_WITH_CONSERVATIVE_GC_IN_CTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapTestWrappedWithConservativeGCInCtorTestVtable {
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
pub struct UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest {
    pub base: UnifiedHeapTest,
}

rt::derives!(UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest, base: UnifiedHeapTest);

impl UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.stress_incremental_marking.to_value() {
            return;
        }
        if V8_FLAGS.stress_concurrent_allocation.to_value() {
            return;
        }
        // This test should ensure that we trigger GC on cppgc allocations even when
        // incremental marking is disabled.
        V8_FLAGS.incremental_marking.set(false);
        let initial_gc_count = TestWithHeapInternals::heap(self).ms_count();
        // Set the allocation limits close to current consumption to trigger GC
        // quickly.
        let current_old = TestWithHeapInternals::heap(self).old_generation_consumed_bytes();
        let current_global = TestWithHeapInternals::heap(self).global_consumed_bytes();
        TestWithHeapInternals::heap(self).limits().set_allocation_limit(
            current_old.wrapping_add((512 * KB) as usize),
            current_global.wrapping_add((512 * KB) as usize),
            c"TestBody".p(),
        );
        let mut i: usize = 0;
        while i < MAX_ALLOCATIONS && TestWithHeapInternals::heap(self).ms_count() == initial_gc_count {
            make_garbage_collected_with_additional_bytes_2::<Wrappable>(
                self.allocation_handle(),
                AdditionalBytes::new(ALLOCATION_SIZE as u32),
            );
            i += 1;
        }
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_gt_i32(c"heap()->ms_count()".p(), c"initial_gc_count".p(), Ptr::to(&mut TestWithHeapInternals::heap(self).ms_count()), initial_gc_count.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            let a = t.shl_i8_array::<98>(Ptr::new(rt::literal(
                b"GC should have been triggered when allocation limits are reached even without incremental marking\0",
            )));
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(),
                    992,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(a);
        }
    }
}

pub static UNIFIED_HEAP_TEST_TRIGGER_GC_WITH_NO_INCREMENTAL_MARKING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unified_heap_test_trigger_gc_with_no_incremental_marking_test_test_info() {
    *UNIFIED_HEAP_TEST_TRIGGER_GC_WITH_NO_INCREMENTAL_MARKING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"TriggerGCWithNoIncrementalMarking".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 969)).0), get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 969), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/unified-heap-unittest.cc".p(), 969), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest>(TestFactoryImpl::<UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest>::new_unified_heap_test_trigger_gc_with_no_incremental_marking_test())).0).release().cast())
    };
}

pub const ALLOCATION_SIZE: usize = (16 * KB) as usize;

pub const MAX_ALLOCATIONS: usize = KB as usize;

impl UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNIFIED_HEAP_TEST_TRIGGER_GC_WITH_NO_INCREMENTAL_MARKING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: UnifiedHeapTestTriggerGCWithNoIncrementalMarkingTestVtable {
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
