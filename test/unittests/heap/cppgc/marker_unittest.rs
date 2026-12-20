// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/marker-unittest.cc

use crate::include::cppgc::allocation::{
    CanContainMixins, MakeGarbageCollectedTraitInternalAllocationDispatcher, make_garbage_collected,
    make_garbage_collected_2, make_garbage_collected_3, make_garbage_collected_allocation_handle_3,
    make_garbage_collected_move,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
use crate::include::cppgc::internal::pointer_policies::{StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::member::{
    BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_6, BasicMemberGCedWeakMemberTag_2,
    BasicMemberGCedWithCallback,
};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::sentinel_pointer::{SENTINEL_POINTER, SENTINEL_POINTER_STATIC, SentinelPointer};
use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::include::cppgc::visitor::{EphemeronPair, Visitor};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrIncrementalMarkingTestIncrementalStepDuringAllocationTest,
    UniquePtrIncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest,
    UniquePtrIncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest,
    UniquePtrIncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest,
    UniquePtrIncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest, UniquePtrMarker, UniquePtrMarkerBase,
    UniquePtrMarkerTestDeepHierarchyIsMarkedTest,
    UniquePtrMarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest,
    UniquePtrMarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest,
    UniquePtrMarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest,
    UniquePtrMarkerTestMarkerProcessesAllEphemeronPairsTest, UniquePtrMarkerTestNestedObjectsOnStackAreMarkedTest,
    UniquePtrMarkerTestObjectReachableFromStackIsMarkedTest,
    UniquePtrMarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest,
    UniquePtrMarkerTestPersistentIsMarkedTest, UniquePtrMarkerTestReachableMemberIsMarkedTest,
    UniquePtrMarkerTestSentinelNotClearedOnWeakPersistentHandlingTest,
    UniquePtrMarkerTestUnreachableMemberIsNotMarkedTest,
    UniquePtrMarkerTestWeakReferenceToReachableObjectIsNotClearedTest,
    UniquePtrMarkerTestWeakReferenceToUnreachableObjectIsClearedTest, UniquePtrVoidPtr, allocator, default_delete,
    make_unique, make_unique_8,
};
use crate::lib::source_location::source_location;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, IsForcedGC, MarkingConfig};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marker::{Marker, MarkerBase};
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::objects::string::New;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_137_VALUE, SOURCE_LOCATION_IMPL_161_VALUE, SOURCE_LOCATION_IMPL_187_VALUE,
    SOURCE_LOCATION_IMPL_226_VALUE, SOURCE_LOCATION_IMPL_251_VALUE, SOURCE_LOCATION_IMPL_28_VALUE,
    SOURCE_LOCATION_IMPL_297_VALUE, SOURCE_LOCATION_IMPL_314_VALUE, SOURCE_LOCATION_IMPL_381_VALUE,
    SOURCE_LOCATION_IMPL_439_VALUE, SOURCE_LOCATION_IMPL_477_VALUE, SOURCE_LOCATION_IMPL_486_VALUE,
    SOURCE_LOCATION_IMPL_487_VALUE, SOURCE_LOCATION_IMPL_501_VALUE, SOURCE_LOCATION_IMPL_50_VALUE,
    SOURCE_LOCATION_IMPL_561_VALUE, SOURCE_LOCATION_IMPL_570_VALUE, SOURCE_LOCATION_IMPL_578_VALUE,
    SOURCE_LOCATION_IMPL_60_VALUE, SOURCE_LOCATION_IMPL_79_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_incremental_marking_test, get_type_id_marker_test,
};
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest;
use crate::test_::unittests::heap::cppgc::tests::{TestWithHeap, TestWithPlatform};
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest {
    pub base: TestWithHeap,
    pub marker: UniquePtrMarker,
}

impl MarkerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const MARKER_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).marker = UniquePtrMarker::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const MARKER_TEST_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrMarker::destroy::<(), (), ()>(&raw mut (*this).marker);
        TestWithHeap::destroy(this as *mut TestWithHeap);
    }

    #[inline]
    pub unsafe fn do_marking(this: *mut Self, stack_state: EmbedderStackState) {
        let config = MarkingConfig {
            collection_type: CollectionType::Major,
            stack_state,
            marking_type: HeapMarkingType::Incremental,
            is_forced_gc: IsForcedGC::NotForced,
        };
        let heap = Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap));
        Self::initialize_marker(
            this,
            heap as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base)).0.get())
                .base
                .base,
            config,
        );
        MarkerBase::finish_marking((*this).marker.arrow() as *mut MarkerBase, stack_state);
        // Pretend do finish sweeping as StatsCollector verifies that Notify*
        // methods are called in the right order.
        StatsCollector::notify_sweeping_completed(
            HeapBase::stats_collector(heap as *mut HeapBase),
            HeapSweepingType::Atomic,
        );
    }

    #[inline]
    pub unsafe fn initialize_marker(
        this: *mut Self,
        heap: *mut HeapBase,
        platform: *mut Platform,
        config: MarkingConfig,
    ) {
        UniquePtrMarker::assign_move::<(), ()>(
            &raw mut (*this).marker,
            &mut rt::scoped(make_unique_8::<HeapBase, *mut Platform, MarkingConfig, Marker>(heap, platform, config)).0,
        );
        MarkerBase::start_marking((*this).marker.arrow() as *mut MarkerBase);
    }

    #[inline]
    pub unsafe fn marker(this: *const Self) -> *mut Marker { (*this).marker.get() }

    #[inline]
    pub unsafe fn reset_marker(this: *mut Self) {
        UniquePtrMarker::reset_marker(&raw mut (*this).marker, std::ptr::null_mut::<Marker>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestVtable {
    pub destroy: unsafe fn(*mut MarkerTest),
    pub delete: unsafe fn(*mut MarkerTest),
    pub set_up: unsafe fn(*mut MarkerTest),
    pub tear_down: unsafe fn(*mut MarkerTest),
    pub test_body: unsafe fn(*mut MarkerTest),
    pub setup: unsafe fn(*mut MarkerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKER_TEST_VTABLE: rt::Const<(rt::VTable<MarkerTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTestVtable {
        destroy: MarkerTest::destroy,
        delete: |p0| unsafe {
            MarkerTest::destroy(p0);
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
pub struct GCed {
    pub child: BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_6,
    pub weak_child: BasicMemberGCedWeakMemberTag_2,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            child: BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_6::new(),
            weak_child: BasicMemberGCedWeakMemberTag_2::new(),
        }
    }
}

impl New for GCed {
    #[inline(always)]
    unsafe fn new() -> Self { GCed::new() }
}

impl GCed {
    #[inline]
    pub unsafe fn set_child(this: *mut Self, child: *mut Self) {
        BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_6::assign_ptr(&raw mut (*this).child, child);
    }

    #[inline]
    pub unsafe fn set_weak_child(this: *mut Self, child: *mut Self) {
        BasicMemberGCedWeakMemberTag_2::assign_ptr(&raw mut (*this).weak_child, child);
    }

    #[inline]
    pub unsafe fn child(this: *const Self) -> *mut Self {
        BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_6::get(&raw const (*this).child)
    }

    #[inline]
    pub unsafe fn weak_child(this: *const Self) -> *mut Self {
        BasicMemberGCedWeakMemberTag_2::get(&raw const (*this).weak_child)
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace::<Self>(visitor, &raw const (*this).child);
        Visitor::trace_g_ced_3(visitor, &raw const (*this).weak_child);
    }
}

#[inline(never)]
pub unsafe fn access(t: *const *mut GCed) -> *mut GCed { rt::load_volatile::<*mut GCed>(t) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestPersistentIsMarkedTest {
    pub base: MarkerTest,
}

impl MarkerTestPersistentIsMarkedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            object = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr_g_ced(
                make_garbage_collected::<
                    GCed,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_439_VALUE.p() })
            )
        );
        let header = HeapObjectHeader::from_object(
            BasicPersistent::<GCed, StrongPersistentPolicy>::to_g_ced_ptr(object) as *mut rt::c_void,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        79,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
        MarkerTest::do_marking(this as *mut MarkerTest, EmbedderStackState::NoHeapPointers);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        81,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkerTestPersistentIsMarkedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PersistentIsMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    76,
                );
                t_2.live()
            },
            get_type_id_marker_test(),
            SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                76,
            ),
            SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                76,
            ),
            UniquePtrMarkerTestPersistentIsMarkedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkerTestPersistentIsMarkedTest>>(TestFactoryImplVtable::<MarkerTestPersistentIsMarkedTest>::new_marker_test_persistent_is_marked_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkerTestPersistentIsMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKER_TEST_PERSISTENT_IS_MARKED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkerTest::destroy(this as *mut MarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestPersistentIsMarkedTestVtable {
    pub destroy: unsafe fn(*mut MarkerTestPersistentIsMarkedTest),
    pub delete: unsafe fn(*mut MarkerTestPersistentIsMarkedTest),
    pub set_up: unsafe fn(*mut MarkerTestPersistentIsMarkedTest),
    pub tear_down: unsafe fn(*mut MarkerTestPersistentIsMarkedTest),
    pub test_body: unsafe fn(*mut MarkerTestPersistentIsMarkedTest),
    pub setup: unsafe fn(*mut MarkerTestPersistentIsMarkedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKER_TEST_PERSISTENT_IS_MARKED_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkerTestPersistentIsMarkedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTestPersistentIsMarkedTestVtable {
        destroy: MarkerTestPersistentIsMarkedTest::destroy,
        delete: |p0| unsafe {
            MarkerTestPersistentIsMarkedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkerTestPersistentIsMarkedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestReachableMemberIsMarkedTest {
    pub base: MarkerTest,
}

impl MarkerTestReachableMemberIsMarkedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr_g_ced(
                make_garbage_collected::<
                    GCed,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_501_VALUE.p() })
            )
        );
        GCed::set_child(
            BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(parent),
            make_garbage_collected::<
                GCed,
                MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                0,
            >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
        );
        let header = HeapObjectHeader::from_object(GCed::child(BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(
            parent,
        )) as *mut rt::c_void);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        88,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
        MarkerTest::do_marking(this as *mut MarkerTest, EmbedderStackState::NoHeapPointers);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        90,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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

pub static MARKER_TEST_REACHABLE_MEMBER_IS_MARKED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_marker_test_reachable_member_is_marked_test_test_info() {
    *MARKER_TEST_REACHABLE_MEMBER_IS_MARKED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkerTestReachableMemberIsMarkedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReachableMemberIsMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    84,
                );
                t_2.live()
            },
            get_type_id_marker_test(),
            SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                84,
            ),
            UniquePtrMarkerTestReachableMemberIsMarkedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkerTestReachableMemberIsMarkedTest>>(TestFactoryImplVtable::<MarkerTestReachableMemberIsMarkedTest>::new_marker_test_reachable_member_is_marked_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkerTestReachableMemberIsMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKER_TEST_REACHABLE_MEMBER_IS_MARKED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkerTest::destroy(this as *mut MarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestReachableMemberIsMarkedTestVtable {
    pub destroy: unsafe fn(*mut MarkerTestReachableMemberIsMarkedTest),
    pub delete: unsafe fn(*mut MarkerTestReachableMemberIsMarkedTest),
    pub set_up: unsafe fn(*mut MarkerTestReachableMemberIsMarkedTest),
    pub tear_down: unsafe fn(*mut MarkerTestReachableMemberIsMarkedTest),
    pub test_body: unsafe fn(*mut MarkerTestReachableMemberIsMarkedTest),
    pub setup: unsafe fn(*mut MarkerTestReachableMemberIsMarkedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKER_TEST_REACHABLE_MEMBER_IS_MARKED_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkerTestReachableMemberIsMarkedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTestReachableMemberIsMarkedTestVtable {
        destroy: MarkerTestReachableMemberIsMarkedTest::destroy,
        delete: |p0| unsafe {
            MarkerTestReachableMemberIsMarkedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkerTestReachableMemberIsMarkedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestUnreachableMemberIsNotMarkedTest {
    pub base: MarkerTest,
}

impl MarkerTestUnreachableMemberIsNotMarkedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            object = BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_6::construct(make_garbage_collected::<
                GCed,
                MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                0,
            >(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
            ))
        );
        let header = HeapObjectHeader::from_object(
            BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_6::to_g_ced_ptr(object) as *mut rt::c_void,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        96,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
        MarkerTest::do_marking(this as *mut MarkerTest, EmbedderStackState::NoHeapPointers);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        98,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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

pub static MARKER_TEST_UNREACHABLE_MEMBER_IS_NOT_MARKED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_marker_test_unreachable_member_is_not_marked_test_test_info() {
    *MARKER_TEST_UNREACHABLE_MEMBER_IS_NOT_MARKED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkerTestUnreachableMemberIsNotMarkedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnreachableMemberIsNotMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    93,
                );
                t_2.live()
            },
            get_type_id_marker_test(),
            SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                93,
            ),
            SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                93,
            ),
            UniquePtrMarkerTestUnreachableMemberIsNotMarkedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkerTestUnreachableMemberIsNotMarkedTest>>(TestFactoryImplVtable::<MarkerTestUnreachableMemberIsNotMarkedTest>::new_marker_test_unreachable_member_is_not_marked_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkerTestUnreachableMemberIsNotMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKER_TEST_UNREACHABLE_MEMBER_IS_NOT_MARKED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkerTest::destroy(this as *mut MarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestUnreachableMemberIsNotMarkedTestVtable {
    pub destroy: unsafe fn(*mut MarkerTestUnreachableMemberIsNotMarkedTest),
    pub delete: unsafe fn(*mut MarkerTestUnreachableMemberIsNotMarkedTest),
    pub set_up: unsafe fn(*mut MarkerTestUnreachableMemberIsNotMarkedTest),
    pub tear_down: unsafe fn(*mut MarkerTestUnreachableMemberIsNotMarkedTest),
    pub test_body: unsafe fn(*mut MarkerTestUnreachableMemberIsNotMarkedTest),
    pub setup: unsafe fn(*mut MarkerTestUnreachableMemberIsNotMarkedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKER_TEST_UNREACHABLE_MEMBER_IS_NOT_MARKED_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkerTestUnreachableMemberIsNotMarkedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTestUnreachableMemberIsNotMarkedTestVtable {
        destroy: MarkerTestUnreachableMemberIsNotMarkedTest::destroy,
        delete: |p0| unsafe {
            MarkerTestUnreachableMemberIsNotMarkedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkerTestUnreachableMemberIsNotMarkedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestObjectReachableFromStackIsMarkedTest {
    pub base: MarkerTest,
}

impl MarkerTestObjectReachableFromStackIsMarkedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        object as *mut rt::c_void
                    ))),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        103,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(object).IsMarked()".as_ptr(),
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
        MarkerTest::do_marking(this as *mut MarkerTest, EmbedderStackState::MayContainHeapPointers);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        object as *mut rt::c_void
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        105,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(object).IsMarked()".as_ptr(),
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
        access(&raw const object);
    }
}

pub static MARKER_TEST_OBJECT_REACHABLE_FROM_STACK_IS_MARKED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marker_test_object_reachable_from_stack_is_marked_test_test_info() {
    *MARKER_TEST_OBJECT_REACHABLE_FROM_STACK_IS_MARKED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkerTestObjectReachableFromStackIsMarkedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ObjectReachableFromStackIsMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            get_type_id_marker_test(),
            SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                101,
            ),
            UniquePtrMarkerTestObjectReachableFromStackIsMarkedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkerTestObjectReachableFromStackIsMarkedTest>>(TestFactoryImplVtable::<MarkerTestObjectReachableFromStackIsMarkedTest>::new_marker_test_object_reachable_from_stack_is_marked_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkerTestObjectReachableFromStackIsMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKER_TEST_OBJECT_REACHABLE_FROM_STACK_IS_MARKED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkerTest::destroy(this as *mut MarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestObjectReachableFromStackIsMarkedTestVtable {
    pub destroy: unsafe fn(*mut MarkerTestObjectReachableFromStackIsMarkedTest),
    pub delete: unsafe fn(*mut MarkerTestObjectReachableFromStackIsMarkedTest),
    pub set_up: unsafe fn(*mut MarkerTestObjectReachableFromStackIsMarkedTest),
    pub tear_down: unsafe fn(*mut MarkerTestObjectReachableFromStackIsMarkedTest),
    pub test_body: unsafe fn(*mut MarkerTestObjectReachableFromStackIsMarkedTest),
    pub setup: unsafe fn(*mut MarkerTestObjectReachableFromStackIsMarkedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKER_TEST_OBJECT_REACHABLE_FROM_STACK_IS_MARKED_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkerTestObjectReachableFromStackIsMarkedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTestObjectReachableFromStackIsMarkedTestVtable {
        destroy: MarkerTestObjectReachableFromStackIsMarkedTest::destroy,
        delete: |p0| unsafe {
            MarkerTestObjectReachableFromStackIsMarkedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkerTestObjectReachableFromStackIsMarkedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest {
    pub base: MarkerTest,
}

impl MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let header = HeapObjectHeader::from_object(object as *mut rt::c_void);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        112,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
        MarkerTest::do_marking(this as *mut MarkerTest, EmbedderStackState::NoHeapPointers);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        114,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
        access(&raw const object);
    }
}

pub static MARKER_TEST_OBJECT_REACHABLE_ONLY_FROM_STACK_IS_NOT_MARKED_IF_STACK_IS_EMPTY_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_marker_test_object_reachable_only_from_stack_is_not_marked_if_stack_is_empty_test_test_info() {
    *MARKER_TEST_OBJECT_REACHABLE_ONLY_FROM_STACK_IS_NOT_MARKED_IF_STACK_IS_EMPTY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            get_type_id_marker_test(),
            SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                109,
            ),
            UniquePtrMarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest>>(TestFactoryImplVtable::<MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest>::new_marker_test_object_reachable_only_from_stack_is_not_marked_if_stack_is_empty_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKER_TEST_OBJECT_REACHABLE_ONLY_FROM_STACK_IS_NOT_MARKED_IF_STACK_IS_EMPTY_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkerTest::destroy(this as *mut MarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTestVtable {
    pub destroy: unsafe fn(*mut MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest),
    pub delete: unsafe fn(*mut MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest),
    pub set_up: unsafe fn(*mut MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest),
    pub tear_down: unsafe fn(*mut MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest),
    pub test_body: unsafe fn(*mut MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest),
    pub setup: unsafe fn(
        *mut MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKER_TEST_OBJECT_REACHABLE_ONLY_FROM_STACK_IS_NOT_MARKED_IF_STACK_IS_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTestVtable {
        destroy: MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest::destroy,
        delete: |p0| unsafe {
            MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestWeakReferenceToUnreachableObjectIsClearedTest {
    pub base: MarkerTest,
}

impl MarkerTestWeakReferenceToUnreachableObjectIsClearedTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(
                weak_object = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr_g_ced(
                    make_garbage_collected::<
                        GCed,
                        MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                        0,
                    >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_79_VALUE.p() })
                )
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new::<BasicPersistent<GCed, WeakPersistentPolicy>>(
                            weak_object
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            122,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak_object".as_ptr(),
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
            MarkerTest::do_marking(this as *mut MarkerTest, EmbedderStackState::NoHeapPointers);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new::<BasicPersistent<GCed, WeakPersistentPolicy>>(
                            weak_object
                        ),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            124,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak_object".as_ptr(),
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
        {
            rt::object!(
                parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr_g_ced(
                    make_garbage_collected::<
                        GCed,
                        MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                        0,
                    >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_60_VALUE.p() })
                )
            );
            GCed::set_weak_child(
                BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(parent),
                make_garbage_collected::<
                    GCed,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_2::<GCed>(GCed::weak_child(BasicPersistent::<
                            GCed,
                            StrongPersistentPolicy,
                        >::arrow(
                            parent
                        ))),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            129,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"parent->weak_child()".as_ptr(),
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
            MarkerTest::do_marking(this as *mut MarkerTest, EmbedderStackState::NoHeapPointers);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_2::<GCed>(GCed::weak_child(BasicPersistent::<
                            GCed,
                            StrongPersistentPolicy,
                        >::arrow(
                            parent
                        ))),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            131,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"parent->weak_child()".as_ptr(),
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

pub static MARKER_TEST_WEAK_REFERENCE_TO_UNREACHABLE_OBJECT_IS_CLEARED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marker_test_weak_reference_to_unreachable_object_is_cleared_test_test_info() {
    *MARKER_TEST_WEAK_REFERENCE_TO_UNREACHABLE_OBJECT_IS_CLEARED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkerTestWeakReferenceToUnreachableObjectIsClearedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WeakReferenceToUnreachableObjectIsCleared".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    118,
                );
                t_2.live()
            },
            get_type_id_marker_test(),
            SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                118,
            ),
            SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                118,
            ),
            UniquePtrMarkerTestWeakReferenceToUnreachableObjectIsClearedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkerTestWeakReferenceToUnreachableObjectIsClearedTest>>(TestFactoryImplVtable::<MarkerTestWeakReferenceToUnreachableObjectIsClearedTest>::new_marker_test_weak_reference_to_unreachable_object_is_cleared_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkerTestWeakReferenceToUnreachableObjectIsClearedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKER_TEST_WEAK_REFERENCE_TO_UNREACHABLE_OBJECT_IS_CLEARED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkerTest::destroy(this as *mut MarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestWeakReferenceToUnreachableObjectIsClearedTestVtable {
    pub destroy: unsafe fn(*mut MarkerTestWeakReferenceToUnreachableObjectIsClearedTest),
    pub delete: unsafe fn(*mut MarkerTestWeakReferenceToUnreachableObjectIsClearedTest),
    pub set_up: unsafe fn(*mut MarkerTestWeakReferenceToUnreachableObjectIsClearedTest),
    pub tear_down: unsafe fn(*mut MarkerTestWeakReferenceToUnreachableObjectIsClearedTest),
    pub test_body: unsafe fn(*mut MarkerTestWeakReferenceToUnreachableObjectIsClearedTest),
    pub setup:
        unsafe fn(*mut MarkerTestWeakReferenceToUnreachableObjectIsClearedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKER_TEST_WEAK_REFERENCE_TO_UNREACHABLE_OBJECT_IS_CLEARED_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkerTestWeakReferenceToUnreachableObjectIsClearedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTestWeakReferenceToUnreachableObjectIsClearedTestVtable {
        destroy: MarkerTestWeakReferenceToUnreachableObjectIsClearedTest::destroy,
        delete: |p0| unsafe {
            MarkerTestWeakReferenceToUnreachableObjectIsClearedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkerTestWeakReferenceToUnreachableObjectIsClearedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestWeakReferenceToReachableObjectIsNotClearedTest {
    pub base: MarkerTest,
}

impl MarkerTestWeakReferenceToReachableObjectIsNotClearedTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Reachable from Persistent
        {
            rt::object!(
                object = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr_g_ced(
                    make_garbage_collected::<
                        GCed,
                        MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                        0,
                    >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_486_VALUE.p() })
                )
            );
            rt::object!(BasicPersistent<GCed, WeakPersistentPolicy>, weak_object = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_with_other_g_ced::<StrongPersistentPolicy>(object, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_137_VALUE.p() })));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new::<BasicPersistent<GCed, WeakPersistentPolicy>>(
                            weak_object
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            140,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak_object".as_ptr(),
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
            MarkerTest::do_marking(this as *mut MarkerTest, EmbedderStackState::NoHeapPointers);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new::<BasicPersistent<GCed, WeakPersistentPolicy>>(
                            weak_object
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            142,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak_object".as_ptr(),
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
        {
            rt::object!(
                object = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr_g_ced(
                    make_garbage_collected::<
                        GCed,
                        MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                        0,
                    >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_578_VALUE.p() })
                )
            );
            rt::object!(
                parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr_g_ced(
                    make_garbage_collected::<
                        GCed,
                        MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                        0,
                    >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_50_VALUE.p() })
                )
            );
            GCed::set_weak_child(
                BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(parent),
                BasicPersistent::<GCed, StrongPersistentPolicy>::to_g_ced_ptr(object),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_2::<GCed>(GCed::weak_child(BasicPersistent::<
                            GCed,
                            StrongPersistentPolicy,
                        >::arrow(
                            parent
                        ))),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            148,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"parent->weak_child()".as_ptr(),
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
            MarkerTest::do_marking(this as *mut MarkerTest, EmbedderStackState::NoHeapPointers);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_2::<GCed>(GCed::weak_child(BasicPersistent::<
                            GCed,
                            StrongPersistentPolicy,
                        >::arrow(
                            parent
                        ))),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            150,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"parent->weak_child()".as_ptr(),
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
        // Reachable from Member
        {
            rt::object!(
                parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr_g_ced(
                    make_garbage_collected::<
                        GCed,
                        MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                        0,
                    >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_487_VALUE.p() })
                )
            );
            rt::object!(
                weak_object = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr_g_ced(
                    make_garbage_collected::<
                        GCed,
                        MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                        0,
                    >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_314_VALUE.p() })
                )
            );
            GCed::set_child(
                BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(parent),
                BasicPersistent::<GCed, WeakPersistentPolicy>::to_g_ced_ptr(weak_object),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new::<BasicPersistent<GCed, WeakPersistentPolicy>>(
                            weak_object
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            158,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak_object".as_ptr(),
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
            MarkerTest::do_marking(this as *mut MarkerTest, EmbedderStackState::NoHeapPointers);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new::<BasicPersistent<GCed, WeakPersistentPolicy>>(
                            weak_object
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            160,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak_object".as_ptr(),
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
        {
            rt::object!(
                parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr_g_ced(
                    make_garbage_collected::<
                        GCed,
                        MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                        0,
                    >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_251_VALUE.p() })
                )
            );
            GCed::set_child(
                BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(parent),
                make_garbage_collected::<
                    GCed,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
            );
            GCed::set_weak_child(
                BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(parent),
                GCed::child(BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(parent)),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_2::<GCed>(GCed::weak_child(BasicPersistent::<
                            GCed,
                            StrongPersistentPolicy,
                        >::arrow(
                            parent
                        ))),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            166,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"parent->weak_child()".as_ptr(),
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
            MarkerTest::do_marking(this as *mut MarkerTest, EmbedderStackState::NoHeapPointers);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_2::<GCed>(GCed::weak_child(BasicPersistent::<
                            GCed,
                            StrongPersistentPolicy,
                        >::arrow(
                            parent
                        ))),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            168,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"parent->weak_child()".as_ptr(),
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
        // Reachable from stack
        {
            let object = make_garbage_collected::<
                GCed,
                MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                0,
            >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
            rt::object!(
                weak_object = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr_g_ced(
                    object,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_477_VALUE.p() })
                )
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new::<BasicPersistent<GCed, WeakPersistentPolicy>>(
                            weak_object
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            174,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak_object".as_ptr(),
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
            MarkerTest::do_marking(this as *mut MarkerTest, EmbedderStackState::MayContainHeapPointers);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new::<BasicPersistent<GCed, WeakPersistentPolicy>>(
                            weak_object
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            176,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak_object".as_ptr(),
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
            access(&raw const object);
        }
        {
            let object = make_garbage_collected::<
                GCed,
                MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                0,
            >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
            rt::object!(
                parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr_g_ced(
                    make_garbage_collected::<
                        GCed,
                        MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                        0,
                    >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_187_VALUE.p() })
                )
            );
            GCed::set_weak_child(BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(parent), object);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_2::<GCed>(GCed::weak_child(BasicPersistent::<
                            GCed,
                            StrongPersistentPolicy,
                        >::arrow(
                            parent
                        ))),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            183,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"parent->weak_child()".as_ptr(),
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
            MarkerTest::do_marking(this as *mut MarkerTest, EmbedderStackState::MayContainHeapPointers);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_2::<GCed>(GCed::weak_child(BasicPersistent::<
                            GCed,
                            StrongPersistentPolicy,
                        >::arrow(
                            parent
                        ))),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            185,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"parent->weak_child()".as_ptr(),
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
            access(&raw const object);
        }
    }
}

pub static MARKER_TEST_WEAK_REFERENCE_TO_REACHABLE_OBJECT_IS_NOT_CLEARED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marker_test_weak_reference_to_reachable_object_is_not_cleared_test_test_info() {
    *MARKER_TEST_WEAK_REFERENCE_TO_REACHABLE_OBJECT_IS_NOT_CLEARED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkerTestWeakReferenceToReachableObjectIsNotClearedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WeakReferenceToReachableObjectIsNotCleared".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    135,
                );
                t_2.live()
            },
            get_type_id_marker_test(),
            SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                135,
            ),
            UniquePtrMarkerTestWeakReferenceToReachableObjectIsNotClearedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkerTestWeakReferenceToReachableObjectIsNotClearedTest>>(TestFactoryImplVtable::<MarkerTestWeakReferenceToReachableObjectIsNotClearedTest>::new_marker_test_weak_reference_to_reachable_object_is_not_cleared_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkerTestWeakReferenceToReachableObjectIsNotClearedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKER_TEST_WEAK_REFERENCE_TO_REACHABLE_OBJECT_IS_NOT_CLEARED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkerTest::destroy(this as *mut MarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestWeakReferenceToReachableObjectIsNotClearedTestVtable {
    pub destroy: unsafe fn(*mut MarkerTestWeakReferenceToReachableObjectIsNotClearedTest),
    pub delete: unsafe fn(*mut MarkerTestWeakReferenceToReachableObjectIsNotClearedTest),
    pub set_up: unsafe fn(*mut MarkerTestWeakReferenceToReachableObjectIsNotClearedTest),
    pub tear_down: unsafe fn(*mut MarkerTestWeakReferenceToReachableObjectIsNotClearedTest),
    pub test_body: unsafe fn(*mut MarkerTestWeakReferenceToReachableObjectIsNotClearedTest),
    pub setup:
        unsafe fn(*mut MarkerTestWeakReferenceToReachableObjectIsNotClearedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKER_TEST_WEAK_REFERENCE_TO_REACHABLE_OBJECT_IS_NOT_CLEARED_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkerTestWeakReferenceToReachableObjectIsNotClearedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTestWeakReferenceToReachableObjectIsNotClearedTestVtable {
        destroy: MarkerTestWeakReferenceToReachableObjectIsNotClearedTest::destroy,
        delete: |p0| unsafe {
            MarkerTestWeakReferenceToReachableObjectIsNotClearedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkerTestWeakReferenceToReachableObjectIsNotClearedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestDeepHierarchyIsMarkedTest {
    pub base: MarkerTest,
}

impl MarkerTestDeepHierarchyIsMarkedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            root = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr_g_ced(
                make_garbage_collected::<
                    GCed,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_161_VALUE.p() })
            )
        );
        let mut parent = BasicPersistent::<GCed, StrongPersistentPolicy>::to_g_ced_ptr(root);
        for _ in 0..HIERARCHY_DEPTH {
            GCed::set_child(
                parent,
                make_garbage_collected::<
                    GCed,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
            );
            GCed::set_weak_child(parent, GCed::child(parent));
            parent = GCed::child(parent);
        }
        MarkerTest::do_marking(this as *mut MarkerTest, EmbedderStackState::NoHeapPointers);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        BasicPersistent::<GCed, StrongPersistentPolicy>::to_g_ced_ptr(root) as *mut rt::c_void
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        200,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(root).IsMarked()".as_ptr(),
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
        parent = BasicPersistent::<GCed, StrongPersistentPolicy>::to_g_ced_ptr(root);
        for _ in 0..HIERARCHY_DEPTH {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                            { AccessMode::NonAtomic as u8 },
                        >(
                            HeapObjectHeader::from_object(GCed::child(parent) as *mut rt::c_void)
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            203,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"HeapObjectHeader::FromObject(parent->child()).IsMarked()".as_ptr(),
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
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_2::<GCed>(GCed::weak_child(parent)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            204,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"parent->weak_child()".as_ptr(),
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
            parent = GCed::child(parent);
        }
    }
}

pub static MARKER_TEST_DEEP_HIERARCHY_IS_MARKED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_marker_test_deep_hierarchy_is_marked_test_test_info() {
    *MARKER_TEST_DEEP_HIERARCHY_IS_MARKED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkerTestDeepHierarchyIsMarkedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeepHierarchyIsMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    190,
                );
                t_2.live()
            },
            get_type_id_marker_test(),
            SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                190,
            ),
            SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                190,
            ),
            UniquePtrMarkerTestDeepHierarchyIsMarkedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkerTestDeepHierarchyIsMarkedTest>>(TestFactoryImplVtable::<MarkerTestDeepHierarchyIsMarkedTest>::new_marker_test_deep_hierarchy_is_marked_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const HIERARCHY_DEPTH: i32 = 10;

impl MarkerTestDeepHierarchyIsMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKER_TEST_DEEP_HIERARCHY_IS_MARKED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkerTest::destroy(this as *mut MarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestDeepHierarchyIsMarkedTestVtable {
    pub destroy: unsafe fn(*mut MarkerTestDeepHierarchyIsMarkedTest),
    pub delete: unsafe fn(*mut MarkerTestDeepHierarchyIsMarkedTest),
    pub set_up: unsafe fn(*mut MarkerTestDeepHierarchyIsMarkedTest),
    pub tear_down: unsafe fn(*mut MarkerTestDeepHierarchyIsMarkedTest),
    pub test_body: unsafe fn(*mut MarkerTestDeepHierarchyIsMarkedTest),
    pub setup: unsafe fn(*mut MarkerTestDeepHierarchyIsMarkedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKER_TEST_DEEP_HIERARCHY_IS_MARKED_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkerTestDeepHierarchyIsMarkedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTestDeepHierarchyIsMarkedTestVtable {
        destroy: MarkerTestDeepHierarchyIsMarkedTest::destroy,
        delete: |p0| unsafe {
            MarkerTestDeepHierarchyIsMarkedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkerTestDeepHierarchyIsMarkedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestNestedObjectsOnStackAreMarkedTest {
    pub base: MarkerTest,
}

impl MarkerTestNestedObjectsOnStackAreMarkedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let root = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        GCed::set_child(
            root,
            make_garbage_collected::<
                GCed,
                MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                0,
            >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
        );
        GCed::set_child(
            GCed::child(root),
            make_garbage_collected::<
                GCed,
                MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                0,
            >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
        );
        MarkerTest::do_marking(this as *mut MarkerTest, EmbedderStackState::MayContainHeapPointers);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        root as *mut rt::c_void
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        214,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(root).IsMarked()".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        GCed::child(root) as *mut rt::c_void
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        215,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(root->child()).IsMarked()".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        GCed::child(GCed::child(root)) as *mut rt::c_void
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        216,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(root->child()->child()).IsMarked()".as_ptr(),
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

pub static MARKER_TEST_NESTED_OBJECTS_ON_STACK_ARE_MARKED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_marker_test_nested_objects_on_stack_are_marked_test_test_info() {
    *MARKER_TEST_NESTED_OBJECTS_ON_STACK_ARE_MARKED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkerTestNestedObjectsOnStackAreMarkedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NestedObjectsOnStackAreMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    209,
                );
                t_2.live()
            },
            get_type_id_marker_test(),
            SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                209,
            ),
            SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                209,
            ),
            UniquePtrMarkerTestNestedObjectsOnStackAreMarkedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkerTestNestedObjectsOnStackAreMarkedTest>>(TestFactoryImplVtable::<MarkerTestNestedObjectsOnStackAreMarkedTest>::new_marker_test_nested_objects_on_stack_are_marked_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkerTestNestedObjectsOnStackAreMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKER_TEST_NESTED_OBJECTS_ON_STACK_ARE_MARKED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkerTest::destroy(this as *mut MarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestNestedObjectsOnStackAreMarkedTestVtable {
    pub destroy: unsafe fn(*mut MarkerTestNestedObjectsOnStackAreMarkedTest),
    pub delete: unsafe fn(*mut MarkerTestNestedObjectsOnStackAreMarkedTest),
    pub set_up: unsafe fn(*mut MarkerTestNestedObjectsOnStackAreMarkedTest),
    pub tear_down: unsafe fn(*mut MarkerTestNestedObjectsOnStackAreMarkedTest),
    pub test_body: unsafe fn(*mut MarkerTestNestedObjectsOnStackAreMarkedTest),
    pub setup: unsafe fn(*mut MarkerTestNestedObjectsOnStackAreMarkedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKER_TEST_NESTED_OBJECTS_ON_STACK_ARE_MARKED_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkerTestNestedObjectsOnStackAreMarkedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTestNestedObjectsOnStackAreMarkedTestVtable {
        destroy: MarkerTestNestedObjectsOnStackAreMarkedTest::destroy,
        delete: |p0| unsafe {
            MarkerTestNestedObjectsOnStackAreMarkedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkerTestNestedObjectsOnStackAreMarkedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithCallback {
    pub gced: BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_6,
}

impl GCedWithCallback {
    #[inline]
    pub unsafe fn construct<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        Callback: Call,
    {
        (*this).gced = BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_6::new();
        <Callback as Call>::call(&raw const callback, this);
    }

    #[inline]
    pub unsafe fn construct_register_in_construction_object_closure(
        this: *mut Self,
        callback: RegisterInConstructionObjectClosure,
        gced: *mut GCed,
    ) {
        BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_6::construct(&raw mut (*this).gced, gced);
        RegisterInConstructionObjectClosure::call(&raw const callback, this);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace::<GCed>(visitor, &raw const (*this).gced);
    }

    #[inline]
    pub unsafe fn gced(this: *const Self) -> *mut GCed {
        BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_6::to_g_ced_ptr(&raw const (*this).gced)
    }
}

impl<Callback: Copy> concurrent_marking_unittest::Construct<Callback> for GCedWithCallback
where
    Callback: Call,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, callback: Callback) { GCedWithCallback::construct::<Callback>(this, callback) }
}

pub trait Construct<T, U, Callback>: Sized {
    unsafe fn construct(this: *mut Self, callback: T, gced: U);
}

impl Construct<RegisterInConstructionObjectClosure, *mut GCed, RegisterInConstructionObjectClosure>
    for GCedWithCallback
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, callback: RegisterInConstructionObjectClosure, gced: *mut GCed) {
        GCedWithCallback::construct_register_in_construction_object_closure(this, callback, gced)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest {
    pub base: MarkerTest,
}

impl MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        MarkerTest::initialize_marker(
            this as *mut MarkerTest,
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            TEST_BODY_CONFIG,
        );
        let object = make_garbage_collected_2::<
            *mut MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTestTestBodyClosure,
            GCedWithCallback,
            MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTestTestBodyClosure,
            { CanContainMixins::No as i32 },
        >(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &mut MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTestTestBodyClosure {
                marker: MarkerTest::marker(this as *const MarkerTest),
            },
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        object as *mut rt::c_void
                    ))),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        252,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(object).IsMarked()".as_ptr(),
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
        MarkerBase::finish_marking(
            MarkerTest::marker(this as *const MarkerTest) as *mut MarkerBase,
            EmbedderStackState::MayContainHeapPointers,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        object as *mut rt::c_void
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        254,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(object).IsMarked()".as_ptr(),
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

pub static MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_EMPTY_STACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marker_test_in_construction_object_is_eventually_marked_empty_stack_test_test_info() {
    *MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_EMPTY_STACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InConstructionObjectIsEventuallyMarkedEmptyStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    243,
                );
                t_2.live()
            },
            get_type_id_marker_test(),
            SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                243,
            ),
            UniquePtrMarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest>>(TestFactoryImplVtable::<MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest>::new_marker_test_in_construction_object_is_eventually_marked_empty_stack_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const TEST_BODY_CONFIG: MarkingConfig = MarkingConfig {
    collection_type: CollectionType::Major,
    stack_state: EmbedderStackState::MayContainHeapPointers,
    marking_type: HeapMarkingType::Incremental,
    is_forced_gc: IsForcedGC::NotForced,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTestTestBodyClosure {
    pub marker: *mut Marker,
}

impl MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut GCedWithCallback) {
        rt::local!(member = BasicMemberGCedWithCallback::construct(obj));
        Visitor::trace::<GCedWithCallback>(MarkerBase::visitor((*this).marker as *mut MarkerBase), member);
    }
}

impl MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_EMPTY_STACK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkerTest::destroy(this as *mut MarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTestVtable {
    pub destroy: unsafe fn(*mut MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest),
    pub delete: unsafe fn(*mut MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest),
    pub set_up: unsafe fn(*mut MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest),
    pub tear_down: unsafe fn(*mut MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest),
    pub test_body: unsafe fn(*mut MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest),
    pub setup: unsafe fn(
        *mut MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_EMPTY_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTestVtable {
        destroy: MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest::destroy,
        delete: |p0| unsafe {
            MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub trait Call: Sized {
    unsafe fn call(this: *const Self, obj: *mut GCedWithCallback);
}

impl Call for MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, obj: *mut GCedWithCallback) {
        MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTestTestBodyClosure::call(this, obj)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest {
    pub base: MarkerTest,
}

impl MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        MarkerTest::initialize_marker(
            this as *mut MarkerTest,
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_NON_EMPTY_STACK_TEST_TEST_BODY_CONFIG,
        );
        make_garbage_collected_2::<
            *mut MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTestTestBodyClosure,
            GCedWithCallback,
            MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTestTestBodyClosure,
            { CanContainMixins::No as i32 },
        >(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &mut MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTestTestBodyClosure {
                marker: MarkerTest::marker(this as *const MarkerTest),
            },
        );
    }
}

pub static MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_NON_EMPTY_STACK_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_marker_test_in_construction_object_is_eventually_marked_non_empty_stack_test_test_info() {
    *MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_NON_EMPTY_STACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InConstructionObjectIsEventuallyMarkedNonEmptyStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    257,
                );
                t_2.live()
            },
            get_type_id_marker_test(),
            SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                257,
            ),
            SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                257,
            ),
            UniquePtrMarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest>>(TestFactoryImplVtable::<MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest>::new_marker_test_in_construction_object_is_eventually_marked_non_empty_stack_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_NON_EMPTY_STACK_TEST_TEST_BODY_CONFIG: MarkingConfig =
    MarkingConfig {
        collection_type: CollectionType::Major,
        stack_state: EmbedderStackState::MayContainHeapPointers,
        marking_type: HeapMarkingType::Incremental,
        is_forced_gc: IsForcedGC::NotForced,
    };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTestTestBodyClosure {
    pub marker: *mut Marker,
}

impl MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut GCedWithCallback) {
        rt::local!(member = BasicMemberGCedWithCallback::construct(obj));
        Visitor::trace::<GCedWithCallback>(MarkerBase::visitor((*this).marker as *mut MarkerBase), member);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        obj as *mut rt::c_void
                    ))),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        265,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(obj).IsMarked()".as_ptr(),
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
        MarkerBase::finish_marking((*this).marker as *mut MarkerBase, EmbedderStackState::MayContainHeapPointers);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        obj as *mut rt::c_void
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        267,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(obj).IsMarked()".as_ptr(),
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

impl MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_NON_EMPTY_STACK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkerTest::destroy(this as *mut MarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTestVtable {
    pub destroy: unsafe fn(*mut MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest),
    pub delete: unsafe fn(*mut MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest),
    pub set_up: unsafe fn(*mut MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest),
    pub tear_down: unsafe fn(*mut MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest),
    pub test_body: unsafe fn(*mut MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest),
    pub setup: unsafe fn(
        *mut MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_NON_EMPTY_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTestVtable {
        destroy: MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest::destroy,
        delete: |p0| unsafe {
            MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, obj: *mut GCedWithCallback) {
        MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTestTestBodyClosure::call(this, obj)
    }
}

/// Storage that can be used to hide a pointer from the GC. Only useful when
/// dealing with the stack separately.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCObliviousObjectStorage {
    pub storage: UniquePtrVoidPtr,
}

impl GCObliviousObjectStorage {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrVoidPtr::destroy_3(&raw mut (*this).storage); }

    #[inline]
    pub unsafe fn new() -> Self { Self { storage: make_unique::<*const rt::c_void>(std::ptr::null::<rt::c_void>()) } }

    #[inline]
    pub unsafe fn set_object(this: *mut Self, t: *mut GCed) {
        *(*this).storage.get() =
            TraceTraitBase::<GCed>::get_trace_descriptor(t as *const rt::c_void).base_object_payload;
    }

    #[inline]
    pub unsafe fn object(self) -> *const rt::c_void { *self.storage.deref() }
}

impl rt::Destroy for GCObliviousObjectStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut GCObliviousObjectStorage) { GCObliviousObjectStorage::destroy(this) }
}

#[inline(never)]
pub unsafe fn register_in_construction_object(
    allocation_handle: *mut AllocationHandle,
    v: *mut Visitor,
    storage: *mut GCObliviousObjectStorage,
) {
    // Create deeper stack to avoid finding any temporary reference in the caller.
    rt::local!(space, [i8; 500]);
    // Initializing store does not trigger a write barrier.
    make_garbage_collected_move::<
        RegisterInConstructionObjectClosure,
        *mut GCed,
        GCedWithCallback,
        RegisterInConstructionObjectClosure,
    >(
        allocation_handle,
        &mut RegisterInConstructionObjectClosure { visitor: v, storage },
        &mut make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(allocation_handle),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterInConstructionObjectClosure {
    pub visitor: *mut Visitor,
    pub storage: *mut GCObliviousObjectStorage,
}

impl RegisterInConstructionObjectClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut GCedWithCallback) {
        rt::local!(member = BasicMemberGCedWithCallback::construct(obj));
        // Adds GCedWithCallback to in-construction objects.
        Visitor::trace::<GCedWithCallback>((*this).visitor, member);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        obj as *mut rt::c_void
                    ))),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        303,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(obj).IsMarked()".as_ptr(),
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
        // The inner object GCed is only found if GCedWithCallback is processed.
        GCObliviousObjectStorage::set_object((*this).storage, GCedWithCallback::gced(obj));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest {
    pub base: MarkerTest,
}

impl MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        MarkerTest::initialize_marker(
            this as *mut MarkerTest,
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_DIFFERENT_NON_EMPTY_STACK_TEST_TEST_BODY_CONFIG,
        );
        rt::scoped!(GCObliviousObjectStorage, storage = GCObliviousObjectStorage::new());
        register_in_construction_object(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            MarkerBase::visitor(MarkerTest::marker(this as *const MarkerTest) as *mut MarkerBase),
            &raw mut storage,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(
                        HeapObjectHeader::from_object_2(storage.object())
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        322,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(storage.object()).IsMarked()".as_ptr(),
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
        MarkerBase::finish_marking(
            MarkerTest::marker(this as *const MarkerTest) as *mut MarkerBase,
            EmbedderStackState::MayContainHeapPointers,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(
                        HeapObjectHeader::from_object_2(storage.object())
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        324,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(storage.object()).IsMarked()".as_ptr(),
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

pub static MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_DIFFERENT_NON_EMPTY_STACK_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_marker_test_in_construction_object_is_eventually_marked_different_non_empty_stack_test_test_info() {
    *MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_DIFFERENT_NON_EMPTY_STACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    314,
                );
                t_2.live()
            },
            get_type_id_marker_test(),
            SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                314,
            ),
            SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                314,
            ),
            UniquePtrMarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest,
                        >::new_marker_test_in_construction_object_is_eventually_marked_different_non_empty_stack_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_DIFFERENT_NON_EMPTY_STACK_TEST_TEST_BODY_CONFIG:
    MarkingConfig = MarkingConfig {
    collection_type: CollectionType::Major,
    stack_state: EmbedderStackState::MayContainHeapPointers,
    marking_type: HeapMarkingType::Incremental,
    is_forced_gc: IsForcedGC::NotForced,
};

impl MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_DIFFERENT_NON_EMPTY_STACK_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkerTest::destroy(this as *mut MarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTestVtable {
    pub destroy: unsafe fn(*mut MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest),
    pub delete: unsafe fn(*mut MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest),
    pub set_up: unsafe fn(*mut MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest),
    pub tear_down: unsafe fn(*mut MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest),
    pub test_body: unsafe fn(*mut MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest),
    pub setup: unsafe fn(
        *mut MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_DIFFERENT_NON_EMPTY_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTestVtable {
        destroy: MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest::destroy,
        delete: |p0| unsafe {
            MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestSentinelNotClearedOnWeakPersistentHandlingTest {
    pub base: MarkerTest,
}

impl MarkerTestSentinelNotClearedOnWeakPersistentHandlingTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            root = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr_g_ced(
                make_garbage_collected::<
                    GCed,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_570_VALUE.p() })
            )
        );
        let tmp = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        GCed::set_weak_child(BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(root), tmp);
        MarkerTest::initialize_marker(
            this as *mut MarkerTest,
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            MARKER_TEST_SENTINEL_NOT_CLEARED_ON_WEAK_PERSISTENT_HANDLING_TEST_TEST_BODY_CONFIG,
        );
        while !MarkerBase::incremental_marking_step_for_testing(
            MarkerTest::marker(this as *const MarkerTest) as *mut MarkerBase,
            EmbedderStackState::NoHeapPointers,
        ) {}
        // {root} object must be marked at this point because we do not allow
        // encountering SENTINEL_POINTER in WeakMember on regular Trace() calls.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        BasicPersistent::<GCed, StrongPersistentPolicy>::get(root) as *mut rt::c_void
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        340,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(root.Get()).IsMarked()".as_ptr(),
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
        GCed::set_weak_child(
            BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(root),
            SENTINEL_POINTER.to_g_ced_ptr::<GCed>(),
        );
        MarkerBase::finish_marking(
            MarkerTest::marker(this as *const MarkerTest) as *mut MarkerBase,
            EmbedderStackState::NoHeapPointers,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<SentinelPointer, *mut GCed>(
                &raw mut gtest_ar,
                c"kSentinelPointer".as_ptr(),
                c"root->weak_child()".as_ptr(),
                SENTINEL_POINTER_STATIC.p(),
                &GCed::weak_child(BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(root)),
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
                        c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                        343,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MARKER_TEST_SENTINEL_NOT_CLEARED_ON_WEAK_PERSISTENT_HANDLING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marker_test_sentinel_not_cleared_on_weak_persistent_handling_test_test_info() {
    *MARKER_TEST_SENTINEL_NOT_CLEARED_ON_WEAK_PERSISTENT_HANDLING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkerTestSentinelNotClearedOnWeakPersistentHandlingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SentinelNotClearedOnWeakPersistentHandling".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    327,
                );
                t_2.live()
            },
            get_type_id_marker_test(),
            SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                327,
            ),
            SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                327,
            ),
            UniquePtrMarkerTestSentinelNotClearedOnWeakPersistentHandlingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkerTestSentinelNotClearedOnWeakPersistentHandlingTest>>(TestFactoryImplVtable::<MarkerTestSentinelNotClearedOnWeakPersistentHandlingTest>::new_marker_test_sentinel_not_cleared_on_weak_persistent_handling_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const MARKER_TEST_SENTINEL_NOT_CLEARED_ON_WEAK_PERSISTENT_HANDLING_TEST_TEST_BODY_CONFIG: MarkingConfig =
    MarkingConfig {
        collection_type: CollectionType::Major,
        stack_state: EmbedderStackState::NoHeapPointers,
        marking_type: HeapMarkingType::Incremental,
        is_forced_gc: IsForcedGC::NotForced,
    };

impl MarkerTestSentinelNotClearedOnWeakPersistentHandlingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKER_TEST_SENTINEL_NOT_CLEARED_ON_WEAK_PERSISTENT_HANDLING_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkerTest::destroy(this as *mut MarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestSentinelNotClearedOnWeakPersistentHandlingTestVtable {
    pub destroy: unsafe fn(*mut MarkerTestSentinelNotClearedOnWeakPersistentHandlingTest),
    pub delete: unsafe fn(*mut MarkerTestSentinelNotClearedOnWeakPersistentHandlingTest),
    pub set_up: unsafe fn(*mut MarkerTestSentinelNotClearedOnWeakPersistentHandlingTest),
    pub tear_down: unsafe fn(*mut MarkerTestSentinelNotClearedOnWeakPersistentHandlingTest),
    pub test_body: unsafe fn(*mut MarkerTestSentinelNotClearedOnWeakPersistentHandlingTest),
    pub setup:
        unsafe fn(*mut MarkerTestSentinelNotClearedOnWeakPersistentHandlingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKER_TEST_SENTINEL_NOT_CLEARED_ON_WEAK_PERSISTENT_HANDLING_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkerTestSentinelNotClearedOnWeakPersistentHandlingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTestSentinelNotClearedOnWeakPersistentHandlingTestVtable {
        destroy: MarkerTestSentinelNotClearedOnWeakPersistentHandlingTest::destroy,
        delete: |p0| unsafe {
            MarkerTestSentinelNotClearedOnWeakPersistentHandlingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkerTestSentinelNotClearedOnWeakPersistentHandlingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectWithEphemeronPair {
    pub ephemeron_pair: EphemeronPair<SimpleObject, SimpleObject>,
}

impl ObjectWithEphemeronPair {
    #[inline]
    pub unsafe fn construct(this: *mut Self, handle: *mut AllocationHandle) {
        EphemeronPair::<SimpleObject, SimpleObject>::construct(
            &raw mut (*this).ephemeron_pair,
            make_garbage_collected_allocation_handle_3::<
                SimpleObject,
                MakeGarbageCollectedTraitInternalAllocationDispatcher<SimpleObject, { CanContainMixins::No as i32 }>,
                0,
            >(handle),
            make_garbage_collected_allocation_handle_3::<
                SimpleObject,
                MakeGarbageCollectedTraitInternalAllocationDispatcher<SimpleObject, { CanContainMixins::No as i32 }>,
                0,
            >(handle),
        );
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        // First trace the ephemeron pair. The key is not yet marked as live, so the
        // pair should be recorded for later processing. Then strongly mark the key.
        // Marking the key will not trigger another worklist processing iteration,
        // as it merely continues the same loop for regular objects and will leave
        // the main marking worklist empty. If recording the ephemeron pair doesn't
        // as well, we will get a crash when destroying the marker.
        Visitor::trace_ephemeron_pair::<SimpleObject, SimpleObject>(visitor, &raw const (*this).ephemeron_pair);
        Visitor::trace_strongly::<SimpleObject>(visitor, &raw const (*this).ephemeron_pair.key);
    }
}

impl unified_heap_snapshot_unittest::Construct<AllocationHandle> for ObjectWithEphemeronPair {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, handle: *mut AllocationHandle) {
        ObjectWithEphemeronPair::construct(this, handle)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestMarkerProcessesAllEphemeronPairsTest {
    pub base: MarkerTest,
}

impl MarkerTestMarkerProcessesAllEphemeronPairsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(obj = BasicPersistent::<ObjectWithEphemeronPair, StrongPersistentPolicy>::construct_object_with_ephemeron_pair(make_garbage_collected_3::<AllocationHandle, ObjectWithEphemeronPair>(TestWithHeap::get_allocation_handle(&raw const (*this).base.base), TestWithHeap::get_allocation_handle(&raw const (*this).base.base)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_297_VALUE.p() })));
        MarkerTest::initialize_marker(
            this as *mut MarkerTest,
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            MARKER_TEST_MARKER_PROCESSES_ALL_EPHEMERON_PAIRS_TEST_TEST_BODY_CONFIG,
        );
        MarkerBase::finish_marking(
            MarkerTest::marker(this as *const MarkerTest) as *mut MarkerBase,
            EmbedderStackState::NoHeapPointers,
        );
        MarkerTest::reset_marker(this as *mut MarkerTest);
    }
}

pub static MARKER_TEST_MARKER_PROCESSES_ALL_EPHEMERON_PAIRS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_marker_test_marker_processes_all_ephemeron_pairs_test_test_info() {
    *MARKER_TEST_MARKER_PROCESSES_ALL_EPHEMERON_PAIRS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMarkerTestMarkerProcessesAllEphemeronPairsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MarkerProcessesAllEphemeronPairs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    377,
                );
                t_2.live()
            },
            get_type_id_marker_test(),
            SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                377,
            ),
            SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                377,
            ),
            UniquePtrMarkerTestMarkerProcessesAllEphemeronPairsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MarkerTestMarkerProcessesAllEphemeronPairsTest>>(TestFactoryImplVtable::<MarkerTestMarkerProcessesAllEphemeronPairsTest>::new_marker_test_marker_processes_all_ephemeron_pairs_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const MARKER_TEST_MARKER_PROCESSES_ALL_EPHEMERON_PAIRS_TEST_TEST_BODY_CONFIG: MarkingConfig = MarkingConfig {
    collection_type: CollectionType::Major,
    stack_state: EmbedderStackState::NoHeapPointers,
    marking_type: HeapMarkingType::Atomic,
    is_forced_gc: IsForcedGC::NotForced,
};

impl MarkerTestMarkerProcessesAllEphemeronPairsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const MARKER_TEST_MARKER_PROCESSES_ALL_EPHEMERON_PAIRS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkerTest::destroy(this as *mut MarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestMarkerProcessesAllEphemeronPairsTestVtable {
    pub destroy: unsafe fn(*mut MarkerTestMarkerProcessesAllEphemeronPairsTest),
    pub delete: unsafe fn(*mut MarkerTestMarkerProcessesAllEphemeronPairsTest),
    pub set_up: unsafe fn(*mut MarkerTestMarkerProcessesAllEphemeronPairsTest),
    pub tear_down: unsafe fn(*mut MarkerTestMarkerProcessesAllEphemeronPairsTest),
    pub test_body: unsafe fn(*mut MarkerTestMarkerProcessesAllEphemeronPairsTest),
    pub setup: unsafe fn(*mut MarkerTestMarkerProcessesAllEphemeronPairsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKER_TEST_MARKER_PROCESSES_ALL_EPHEMERON_PAIRS_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkerTestMarkerProcessesAllEphemeronPairsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerTestMarkerProcessesAllEphemeronPairsTestVtable {
        destroy: MarkerTestMarkerProcessesAllEphemeronPairsTest::destroy,
        delete: |p0| unsafe {
            MarkerTestMarkerProcessesAllEphemeronPairsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MarkerTestMarkerProcessesAllEphemeronPairsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Incremental Marking

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTest {
    pub base: TestWithHeap,
}

impl IncrementalMarkingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const INCREMENTAL_MARKING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }

    pub const INCREMENTAL_PRECISE_MARKING_CONFIG: MarkingConfig = MarkingConfig {
        collection_type: CollectionType::Major,
        stack_state: EmbedderStackState::NoHeapPointers,
        marking_type: HeapMarkingType::Incremental,
        is_forced_gc: IsForcedGC::NotForced,
    };

    #[inline]
    pub unsafe fn finish_steps(this: *mut Self, stack_state: EmbedderStackState) {
        while !Self::single_step(this, stack_state) {}
    }

    #[inline]
    pub unsafe fn finish_marking(this: *mut Self) {
        MarkerBase::finish_marking(
            (*TestWithHeap::get_marker_ref(this as *mut TestWithHeap)).arrow(),
            EmbedderStackState::MayContainHeapPointers,
        );
        // Pretend do finish sweeping as StatsCollector verifies that Notify*
        // methods are called in the right order.
        UniquePtrMarkerBase::reset_marker_base(
            TestWithHeap::get_marker_ref(this as *mut TestWithHeap),
            std::ptr::null_mut::<MarkerBase>(),
        );
        StatsCollector::notify_sweeping_completed(
            HeapBase::stats_collector(Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap)) as *mut HeapBase),
            HeapSweepingType::Incremental,
        );
    }

    #[inline]
    pub unsafe fn initialize_marker(
        this: *mut Self,
        heap: *mut HeapBase,
        platform: *mut Platform,
        config: MarkingConfig,
    ) {
        {
            rt::temp!(t, UniquePtrMarker);
            *t.p() = make_unique_8::<HeapBase, *mut Platform, MarkingConfig, Marker>(heap, platform, config);
            let a = t.live();
            UniquePtrMarkerBase::assign::<Marker, default_delete<Marker>>(
                TestWithHeap::get_marker_ref(this as *mut TestWithHeap),
                a,
            );
        }
        MarkerBase::start_marking((*TestWithHeap::get_marker_ref(this as *mut TestWithHeap)).arrow());
    }

    #[inline]
    pub unsafe fn single_step(this: *mut Self, stack_state: EmbedderStackState) -> bool {
        MarkerBase::incremental_marking_step_for_testing(
            (*TestWithHeap::get_marker_ref(this as *mut TestWithHeap)).arrow(),
            stack_state,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTestVtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingTest),
    pub delete: unsafe fn(*mut IncrementalMarkingTest),
    pub set_up: unsafe fn(*mut IncrementalMarkingTest),
    pub tear_down: unsafe fn(*mut IncrementalMarkingTest),
    pub test_body: unsafe fn(*mut IncrementalMarkingTest),
    pub setup: unsafe fn(*mut IncrementalMarkingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INCREMENTAL_MARKING_TEST_VTABLE: rt::Const<(rt::VTable<IncrementalMarkingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IncrementalMarkingTestVtable {
            destroy: IncrementalMarkingTest::destroy,
            delete: |p0| unsafe {
                IncrementalMarkingTest::destroy(p0);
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
pub struct IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest {
    pub base: IncrementalMarkingTest,
}

impl IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            root = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr_g_ced(
                make_garbage_collected::<
                    GCed,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_28_VALUE.p() })
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        BasicPersistent::<GCed, StrongPersistentPolicy>::to_g_ced_ptr(root) as *mut rt::c_void
                    ))),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        429,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(root).IsMarked()".as_ptr(),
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
        IncrementalMarkingTest::initialize_marker(
            this as *mut IncrementalMarkingTest,
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            IncrementalMarkingTest::INCREMENTAL_PRECISE_MARKING_CONFIG,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        BasicPersistent::<GCed, StrongPersistentPolicy>::to_g_ced_ptr(root) as *mut rt::c_void
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        432,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(root).IsMarked()".as_ptr(),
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
        IncrementalMarkingTest::finish_marking(this as *mut IncrementalMarkingTest);
    }
}

pub static INCREMENTAL_MARKING_TEST_ROOT_IS_MARKED_AFTER_MARKING_STARTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_incremental_marking_test_root_is_marked_after_marking_started_test_test_info() {
    *INCREMENTAL_MARKING_TEST_ROOT_IS_MARKED_AFTER_MARKING_STARTED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IncrementalMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RootIsMarkedAfterMarkingStarted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    427,
                );
                t_2.live()
            },
            get_type_id_incremental_marking_test(),
            SuiteApiResolver::<IncrementalMarkingTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                427,
            ),
            SuiteApiResolver::<IncrementalMarkingTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                427,
            ),
            UniquePtrIncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest>,
                >(TestFactoryImplVtable::<
                    IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest,
                >::new_incremental_marking_test_root_is_marked_after_marking_started_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IncrementalMarkingTest::construct(this as *mut IncrementalMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const INCREMENTAL_MARKING_TEST_ROOT_IS_MARKED_AFTER_MARKING_STARTED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IncrementalMarkingTest::destroy(this as *mut IncrementalMarkingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTestVtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest),
    pub delete: unsafe fn(*mut IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest),
    pub set_up: unsafe fn(*mut IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest),
    pub tear_down: unsafe fn(*mut IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest),
    pub test_body: unsafe fn(*mut IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest),
    pub setup:
        unsafe fn(*mut IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INCREMENTAL_MARKING_TEST_ROOT_IS_MARKED_AFTER_MARKING_STARTED_TEST_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTestVtable {
        destroy: IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest::destroy,
        delete: |p0| unsafe {
            IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest {
    pub base: IncrementalMarkingTest,
}

impl IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            root = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr_g_ced(
                make_garbage_collected::<
                    GCed,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_381_VALUE.p() })
            )
        );
        GCed::set_child(
            BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(root),
            make_garbage_collected::<
                GCed,
                MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                0,
            >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
        );
        let header = HeapObjectHeader::from_object(GCed::child(BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(
            root,
        )) as *mut rt::c_void);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        440,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
        IncrementalMarkingTest::initialize_marker(
            this as *mut IncrementalMarkingTest,
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            IncrementalMarkingTest::INCREMENTAL_PRECISE_MARKING_CONFIG,
        );
        IncrementalMarkingTest::finish_steps(this as *mut IncrementalMarkingTest, EmbedderStackState::NoHeapPointers);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        444,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
        IncrementalMarkingTest::finish_marking(this as *mut IncrementalMarkingTest);
    }
}

pub static INCREMENTAL_MARKING_TEST_MEMBER_IS_MARKED_AFTER_MARKING_STEPS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_incremental_marking_test_member_is_marked_after_marking_steps_test_test_info() {
    *INCREMENTAL_MARKING_TEST_MEMBER_IS_MARKED_AFTER_MARKING_STEPS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IncrementalMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MemberIsMarkedAfterMarkingSteps".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    436,
                );
                t_2.live()
            },
            get_type_id_incremental_marking_test(),
            SuiteApiResolver::<IncrementalMarkingTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                436,
            ),
            SuiteApiResolver::<IncrementalMarkingTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                436,
            ),
            UniquePtrIncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest>,
                >(TestFactoryImplVtable::<
                    IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest,
                >::new_incremental_marking_test_member_is_marked_after_marking_steps_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IncrementalMarkingTest::construct(this as *mut IncrementalMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const INCREMENTAL_MARKING_TEST_MEMBER_IS_MARKED_AFTER_MARKING_STEPS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IncrementalMarkingTest::destroy(this as *mut IncrementalMarkingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTestVtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest),
    pub delete: unsafe fn(*mut IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest),
    pub set_up: unsafe fn(*mut IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest),
    pub tear_down: unsafe fn(*mut IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest),
    pub test_body: unsafe fn(*mut IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest),
    pub setup:
        unsafe fn(*mut IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INCREMENTAL_MARKING_TEST_MEMBER_IS_MARKED_AFTER_MARKING_STEPS_TEST_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTestVtable {
        destroy: IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest::destroy,
        delete: |p0| unsafe {
            IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest {
    pub base: IncrementalMarkingTest,
}

impl IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            root = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr_g_ced(
                make_garbage_collected::<
                    GCed,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_561_VALUE.p() })
            )
        );
        IncrementalMarkingTest::initialize_marker(
            this as *mut IncrementalMarkingTest,
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            IncrementalMarkingTest::INCREMENTAL_PRECISE_MARKING_CONFIG,
        );
        GCed::set_child(
            BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(root),
            make_garbage_collected::<
                GCed,
                MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                0,
            >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
        );
        IncrementalMarkingTest::finish_steps(this as *mut IncrementalMarkingTest, EmbedderStackState::NoHeapPointers);
        let header = HeapObjectHeader::from_object(GCed::child(BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(
            root,
        )) as *mut rt::c_void);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        456,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
        IncrementalMarkingTest::finish_marking(this as *mut IncrementalMarkingTest);
    }
}

pub static INCREMENTAL_MARKING_TEST_MEMBER_WITH_WRITE_BARRIER_IS_MARKED_AFTER_MARKING_STEPS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_incremental_marking_test_member_with_write_barrier_is_marked_after_marking_steps_test_test_info() {
    *INCREMENTAL_MARKING_TEST_MEMBER_WITH_WRITE_BARRIER_IS_MARKED_AFTER_MARKING_STEPS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IncrementalMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MemberWithWriteBarrierIsMarkedAfterMarkingSteps".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    449,
                );
                t_2.live()
            },
            get_type_id_incremental_marking_test(),
            SuiteApiResolver::<IncrementalMarkingTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                449,
            ),
            SuiteApiResolver::<IncrementalMarkingTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                449,
            ),
            UniquePtrIncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest,
                        >::new_incremental_marking_test_member_with_write_barrier_is_marked_after_marking_steps_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IncrementalMarkingTest::construct(this as *mut IncrementalMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const INCREMENTAL_MARKING_TEST_MEMBER_WITH_WRITE_BARRIER_IS_MARKED_AFTER_MARKING_STEPS_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IncrementalMarkingTest::destroy(this as *mut IncrementalMarkingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTestVtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest),
    pub delete: unsafe fn(*mut IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest),
    pub set_up: unsafe fn(*mut IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest),
    pub tear_down: unsafe fn(*mut IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest),
    pub test_body: unsafe fn(*mut IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest),
    pub setup: unsafe fn(
        *mut IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INCREMENTAL_MARKING_TEST_MEMBER_WITH_WRITE_BARRIER_IS_MARKED_AFTER_MARKING_STEPS_TEST_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTestVtable {
        destroy: IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest::destroy,
        delete: |p0| unsafe {
            IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Holder {
    pub member: BasicMemberGCedWithCallback,
}

impl Holder {
    #[inline]
    pub unsafe fn new() -> Self { Self { member: BasicMemberGCedWithCallback::new() } }
}

impl New for Holder {
    #[inline(always)]
    unsafe fn new() -> Self { Holder::new() }
}

impl Holder {
    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace::<GCedWithCallback>(visitor, &raw const (*this).member);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTestIncrementalStepDuringAllocationTest {
    pub base: IncrementalMarkingTest,
}

impl IncrementalMarkingTestIncrementalStepDuringAllocationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            holder = BasicPersistent::<Holder, StrongPersistentPolicy>::construct_holder(
                make_garbage_collected::<
                    Holder,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher<Holder, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_226_VALUE.p() })
            )
        );
        IncrementalMarkingTest::initialize_marker(
            this as *mut IncrementalMarkingTest,
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            IncrementalMarkingTest::INCREMENTAL_PRECISE_MARKING_CONFIG,
        );
        let mut header = std::ptr::null::<HeapObjectHeader>();
        make_garbage_collected_2::<
            *mut IncrementalMarkingTestIncrementalStepDuringAllocationTestTestBodyClosure,
            GCedWithCallback,
            IncrementalMarkingTestIncrementalStepDuringAllocationTestTestBodyClosure,
            { CanContainMixins::No as i32 },
        >(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &mut IncrementalMarkingTestIncrementalStepDuringAllocationTestTestBodyClosure {
                this_: this,
                holder,
                header: &raw mut header,
            },
        );
        IncrementalMarkingTest::finish_steps(this as *mut IncrementalMarkingTest, EmbedderStackState::NoHeapPointers);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(header)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        484,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header->IsMarked()".as_ptr(),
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
        IncrementalMarkingTest::finish_marking(this as *mut IncrementalMarkingTest);
    }
}

pub static INCREMENTAL_MARKING_TEST_INCREMENTAL_STEP_DURING_ALLOCATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_incremental_marking_test_incremental_step_during_allocation_test_test_info() {
    *INCREMENTAL_MARKING_TEST_INCREMENTAL_STEP_DURING_ALLOCATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIncrementalMarkingTestIncrementalStepDuringAllocationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IncrementalMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IncrementalStepDuringAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    469,
                );
                t_2.live()
            },
            get_type_id_incremental_marking_test(),
            SuiteApiResolver::<IncrementalMarkingTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                469,
            ),
            SuiteApiResolver::<IncrementalMarkingTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                469,
            ),
            UniquePtrIncrementalMarkingTestIncrementalStepDuringAllocationTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<IncrementalMarkingTestIncrementalStepDuringAllocationTest>,
                >(TestFactoryImplVtable::<
                    IncrementalMarkingTestIncrementalStepDuringAllocationTest,
                >::new_incremental_marking_test_incremental_step_during_allocation_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTestIncrementalStepDuringAllocationTestTestBodyClosure {
    pub this_: *mut IncrementalMarkingTestIncrementalStepDuringAllocationTest,
    pub holder: *mut BasicPersistent<Holder, StrongPersistentPolicy>,
    pub header: *mut *const HeapObjectHeader,
}

impl IncrementalMarkingTestIncrementalStepDuringAllocationTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut GCedWithCallback) {
        *(*this).header = HeapObjectHeader::from_object(obj as *mut rt::c_void);
        BasicMemberGCedWithCallback::assign_ptr(
            &raw mut (*BasicPersistent::<Holder, StrongPersistentPolicy>::arrow((*this).holder)).member,
            obj,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(*(*this).header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        479,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header->IsMarked()".as_ptr(),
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
        IncrementalMarkingTest::finish_steps(
            (*this).this_ as *mut IncrementalMarkingTest,
            EmbedderStackState::MayContainHeapPointers,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(*(*this).header)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        481,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header->IsMarked()".as_ptr(),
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

impl IncrementalMarkingTestIncrementalStepDuringAllocationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IncrementalMarkingTest::construct(this as *mut IncrementalMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const INCREMENTAL_MARKING_TEST_INCREMENTAL_STEP_DURING_ALLOCATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IncrementalMarkingTest::destroy(this as *mut IncrementalMarkingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTestIncrementalStepDuringAllocationTestVtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingTestIncrementalStepDuringAllocationTest),
    pub delete: unsafe fn(*mut IncrementalMarkingTestIncrementalStepDuringAllocationTest),
    pub set_up: unsafe fn(*mut IncrementalMarkingTestIncrementalStepDuringAllocationTest),
    pub tear_down: unsafe fn(*mut IncrementalMarkingTestIncrementalStepDuringAllocationTest),
    pub test_body: unsafe fn(*mut IncrementalMarkingTestIncrementalStepDuringAllocationTest),
    pub setup:
        unsafe fn(*mut IncrementalMarkingTestIncrementalStepDuringAllocationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INCREMENTAL_MARKING_TEST_INCREMENTAL_STEP_DURING_ALLOCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingTestIncrementalStepDuringAllocationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingTestIncrementalStepDuringAllocationTestVtable {
        destroy: IncrementalMarkingTestIncrementalStepDuringAllocationTest::destroy,
        delete: |p0| unsafe {
            IncrementalMarkingTestIncrementalStepDuringAllocationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IncrementalMarkingTestIncrementalStepDuringAllocationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for IncrementalMarkingTestIncrementalStepDuringAllocationTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, obj: *mut GCedWithCallback) {
        IncrementalMarkingTestIncrementalStepDuringAllocationTestTestBodyClosure::call(this, obj)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest {
    pub base: IncrementalMarkingTest,
}

impl IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest {
    pub unsafe fn test_body(this: *mut Self) {
        IncrementalMarkingTest::initialize_marker(
            this as *mut IncrementalMarkingTest,
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            IncrementalMarkingTest::INCREMENTAL_PRECISE_MARKING_CONFIG,
        );
        IncrementalMarkingTest::finish_steps(this as *mut IncrementalMarkingTest, EmbedderStackState::NoHeapPointers);
        IncrementalMarkingTest::finish_marking(this as *mut IncrementalMarkingTest);
    }
}

pub static INCREMENTAL_MARKING_TEST_MARKING_RUNS_OUT_OF_WORK_EVENTUALLY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_incremental_marking_test_marking_runs_out_of_work_eventually_test_test_info() {
    *INCREMENTAL_MARKING_TEST_MARKING_RUNS_OUT_OF_WORK_EVENTUALLY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IncrementalMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MarkingRunsOutOfWorkEventually".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    488,
                );
                t_2.live()
            },
            get_type_id_incremental_marking_test(),
            SuiteApiResolver::<IncrementalMarkingTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                488,
            ),
            SuiteApiResolver::<IncrementalMarkingTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                488,
            ),
            UniquePtrIncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest>>(TestFactoryImplVtable::<IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest>::new_incremental_marking_test_marking_runs_out_of_work_eventually_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IncrementalMarkingTest::construct(this as *mut IncrementalMarkingTest);
        *(this as *mut *const rt::Table) =
            &raw const INCREMENTAL_MARKING_TEST_MARKING_RUNS_OUT_OF_WORK_EVENTUALLY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { IncrementalMarkingTest::destroy(this as *mut IncrementalMarkingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTestVtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest),
    pub delete: unsafe fn(*mut IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest),
    pub set_up: unsafe fn(*mut IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest),
    pub tear_down: unsafe fn(*mut IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest),
    pub test_body: unsafe fn(*mut IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest),
    pub setup:
        unsafe fn(*mut IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INCREMENTAL_MARKING_TEST_MARKING_RUNS_OUT_OF_WORK_EVENTUALLY_TEST_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTestVtable {
        destroy: IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest::destroy,
        delete: |p0| unsafe {
            IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
