// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/marker-unittest.cc

use crate::include::cppgc::allocation::{
    AllocationDispatcher, CanContainMixins, ConstructWithAllocationHandle, ConstructWithCallback,
    ConstructWithCallbackRegisterInConstructionObjectClosure, New, make_garbage_collected, make_garbage_collected_3,
    make_garbage_collected_4, make_garbage_collected_allocation_handle, make_garbage_collected_move,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
use crate::include::cppgc::internal::pointer_policies::{
    DijkstraWriteBarrierPolicy, StrongPersistentPolicy, WeakPersistentPolicy,
};
use crate::include::cppgc::member::BasicMember;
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
    UniquePtrIncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest, UniquePtrMarkerTestDeepHierarchyIsMarkedTest,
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
    UniquePtrMarkerTestWeakReferenceToUnreachableObjectIsClearedTest, allocator, default_delete, make_unique,
    make_unique_8, unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::opaque::{StrongMemberTag, WeakMemberTag};
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, IsForcedGC, MarkingConfig};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marker::{Marker, MarkerBase};
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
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
use crate::test_::unittests::heap::cppgc::tests::{TestWithHeap, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false_2, expect_false_4,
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
pub struct MarkerTest {
    pub base: TestWithHeap,
    pub marker: unique_ptr<Marker, default_delete<Marker>>,
}

impl MarkerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = rt::table!(MARKER_TEST_VTABLE);
        (*this).marker = unique_ptr::<Marker, default_delete<Marker>>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(MARKER_TEST_VTABLE);
        unique_ptr::<Marker, default_delete<Marker>>::destroy::<(), (), ()>(&raw mut (*this).marker);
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
        let heap = Heap::from_mut(TestWithHeap::get_heap(this as *const TestWithHeap));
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
        unique_ptr::<Marker, default_delete<Marker>>::assign_move::<(), (), ()>(
            &raw mut (*this).marker,
            &mut rt::scoped(make_unique_8::<HeapBase, *mut Platform, MarkingConfig, Marker>(heap, platform, config)).0,
        );
        MarkerBase::start_marking((*this).marker.arrow() as *mut MarkerBase);
    }

    #[inline]
    pub unsafe fn marker(this: *const Self) -> *mut Marker { (*this).marker.get() }

    #[inline]
    pub unsafe fn reset_marker(this: *mut Self) {
        unique_ptr::<Marker, default_delete<Marker>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).marker,
            std::ptr::null_mut::<Marker>(),
        );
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
    pub child: BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub weak_child: BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            child: <BasicMember<Self, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new(),
            weak_child: <BasicMember<Self, WeakMemberTag, DijkstraWriteBarrierPolicy>>::new(),
        }
    }
}

rt::forward!(GCed as New: new() -> Self = Self::new);

impl GCed {
    #[inline]
    pub unsafe fn set_child(this: *mut Self, child: *mut Self) {
        <BasicMember<Self, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(&raw mut (*this).child, child);
    }

    #[inline]
    pub unsafe fn set_weak_child(this: *mut Self, child: *mut Self) {
        <BasicMember<Self, WeakMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(&raw mut (*this).weak_child, child);
    }

    #[inline]
    pub unsafe fn child(this: *const Self) -> *mut Self {
        <BasicMember<Self, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(&raw const (*this).child)
    }

    #[inline]
    pub unsafe fn weak_child(this: *const Self) -> *mut Self {
        <BasicMember<Self, WeakMemberTag, DijkstraWriteBarrierPolicy>>::get(&raw const (*this).weak_child)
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
            object = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_439_VALUE.p() })
            )
        );
        let header = HeapObjectHeader::from_object_mut(BasicPersistent::<GCed, StrongPersistentPolicy>::to_g_ced_ptr(
            object,
        ) as *mut rt::c_void);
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        79,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        81,
                        string::to_string_view({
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"PersistentIsMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                76,
            ))
            .0,
            get_type_id_marker_test(),
            SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                76,
            ),
            SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                76,
            ),
            UniquePtrMarkerTestPersistentIsMarkedTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MarkerTestPersistentIsMarkedTest>,
                    UniquePtrMarkerTestPersistentIsMarkedTest,
                >(
                    TestFactoryImpl::<MarkerTestPersistentIsMarkedTest>::new_marker_test_persistent_is_marked_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MarkerTestPersistentIsMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) = rt::table!(MARKER_TEST_PERSISTENT_IS_MARKED_TEST_VTABLE);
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
            parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_501_VALUE.p() })
            )
        );
        GCed::set_child(
            BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(parent),
            make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            ),
        );
        let header = HeapObjectHeader::from_object_mut(GCed::child(
            BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(parent),
        ) as *mut rt::c_void);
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        88,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        90,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ReachableMemberIsMarked".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 84)).0, get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 84), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 84), UniquePtrMarkerTestReachableMemberIsMarkedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkerTestReachableMemberIsMarkedTest>, UniquePtrMarkerTestReachableMemberIsMarkedTest>(TestFactoryImpl::<MarkerTestReachableMemberIsMarkedTest>::new_marker_test_reachable_member_is_marked_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkerTestReachableMemberIsMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) = rt::table!(MARKER_TEST_REACHABLE_MEMBER_IS_MARKED_TEST_VTABLE);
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
        rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, object = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(TestWithHeap::get_allocation_handle(&raw const (*this).base.base))));
        let header = HeapObjectHeader::from_object_mut(
            <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::to_g_ced_ptr(object) as *mut rt::c_void,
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        96,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        98,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"UnreachableMemberIsNotMarked".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 93)).0, get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 93), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 93), UniquePtrMarkerTestUnreachableMemberIsNotMarkedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkerTestUnreachableMemberIsNotMarkedTest>, UniquePtrMarkerTestUnreachableMemberIsNotMarkedTest>(TestFactoryImpl::<MarkerTestUnreachableMemberIsNotMarkedTest>::new_marker_test_unreachable_member_is_not_marked_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkerTestUnreachableMemberIsNotMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) = rt::table!(MARKER_TEST_UNREACHABLE_MEMBER_IS_NOT_MARKED_TEST_VTABLE);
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
        let object = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(
                        HeapObjectHeader::from_object_mut(object as *mut rt::c_void)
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
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        103,
                        string::to_string_view({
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
                    >(
                        HeapObjectHeader::from_object_mut(object as *mut rt::c_void)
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
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        105,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ObjectReachableFromStackIsMarked".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 101)).0, get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 101), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 101), UniquePtrMarkerTestObjectReachableFromStackIsMarkedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkerTestObjectReachableFromStackIsMarkedTest>, UniquePtrMarkerTestObjectReachableFromStackIsMarkedTest>(TestFactoryImpl::<MarkerTestObjectReachableFromStackIsMarkedTest>::new_marker_test_object_reachable_from_stack_is_marked_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkerTestObjectReachableFromStackIsMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) = rt::table!(MARKER_TEST_OBJECT_REACHABLE_FROM_STACK_IS_MARKED_TEST_VTABLE);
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
        let object = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        let header = HeapObjectHeader::from_object_mut(object as *mut rt::c_void);
        expect_false_4!(
            HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(header),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"header.IsMarked()"
        );
        MarkerTest::do_marking(this as *mut MarkerTest, EmbedderStackState::NoHeapPointers);
        expect_false_2!(
            HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(header),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"header.IsMarked()"
        );
        access(&raw const object);
    }
}

pub static MARKER_TEST_OBJECT_REACHABLE_ONLY_FROM_STACK_IS_NOT_MARKED_IF_STACK_IS_EMPTY_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_marker_test_object_reachable_only_from_stack_is_not_marked_if_stack_is_empty_test_test_info() {
    *MARKER_TEST_OBJECT_REACHABLE_ONLY_FROM_STACK_IS_NOT_MARKED_IF_STACK_IS_EMPTY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 109)).0, get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 109), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 109), UniquePtrMarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest>, UniquePtrMarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest>(TestFactoryImpl::<MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest>::new_marker_test_object_reachable_only_from_stack_is_not_marked_if_stack_is_empty_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MARKER_TEST_OBJECT_REACHABLE_ONLY_FROM_STACK_IS_NOT_MARKED_IF_STACK_IS_EMPTY_TEST_VTABLE);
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
                weak_object = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                    make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                        TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                    ),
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                            122,
                            string::to_string_view({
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                            124,
                            string::to_string_view({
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
                parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                    make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                        TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                    ),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_60_VALUE.p() })
                )
            );
            GCed::set_weak_child(
                BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(parent),
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                ),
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                            129,
                            string::to_string_view({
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                            131,
                            string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WeakReferenceToUnreachableObjectIsCleared".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 118)).0, get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 118), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 118), UniquePtrMarkerTestWeakReferenceToUnreachableObjectIsClearedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkerTestWeakReferenceToUnreachableObjectIsClearedTest>, UniquePtrMarkerTestWeakReferenceToUnreachableObjectIsClearedTest>(TestFactoryImpl::<MarkerTestWeakReferenceToUnreachableObjectIsClearedTest>::new_marker_test_weak_reference_to_unreachable_object_is_cleared_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkerTestWeakReferenceToUnreachableObjectIsClearedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MARKER_TEST_WEAK_REFERENCE_TO_UNREACHABLE_OBJECT_IS_CLEARED_TEST_VTABLE);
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
                object = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                    make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                        TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                    ),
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                            140,
                            string::to_string_view({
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                            142,
                            string::to_string_view({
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
                object = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                    make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                        TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                    ),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_578_VALUE.p() })
                )
            );
            rt::object!(
                parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                    make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                        TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                    ),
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                            148,
                            string::to_string_view({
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                            150,
                            string::to_string_view({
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
                parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                    make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                        TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                    ),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_487_VALUE.p() })
                )
            );
            rt::object!(
                weak_object = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                    make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                        TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                    ),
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                            158,
                            string::to_string_view({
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                            160,
                            string::to_string_view({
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
                parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                    make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                        TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                    ),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_251_VALUE.p() })
                )
            );
            GCed::set_child(
                BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(parent),
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                ),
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                            166,
                            string::to_string_view({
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                            168,
                            string::to_string_view({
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
            let object = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            );
            rt::object!(
                weak_object = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                            174,
                            string::to_string_view({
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                            176,
                            string::to_string_view({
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
            let object = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            );
            rt::object!(
                parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                    make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                        TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                    ),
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                            183,
                            string::to_string_view({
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                            185,
                            string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WeakReferenceToReachableObjectIsNotCleared".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 135)).0, get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 135), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 135), UniquePtrMarkerTestWeakReferenceToReachableObjectIsNotClearedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkerTestWeakReferenceToReachableObjectIsNotClearedTest>, UniquePtrMarkerTestWeakReferenceToReachableObjectIsNotClearedTest>(TestFactoryImpl::<MarkerTestWeakReferenceToReachableObjectIsNotClearedTest>::new_marker_test_weak_reference_to_reachable_object_is_not_cleared_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkerTestWeakReferenceToReachableObjectIsNotClearedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MARKER_TEST_WEAK_REFERENCE_TO_REACHABLE_OBJECT_IS_NOT_CLEARED_TEST_VTABLE);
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
            root = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_161_VALUE.p() })
            )
        );
        let mut parent = BasicPersistent::<GCed, StrongPersistentPolicy>::to_g_ced_ptr(root);
        for _ in 0..HIERARCHY_DEPTH {
            GCed::set_child(
                parent,
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                ),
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
                    >(
                        HeapObjectHeader::from_object_mut(
                            BasicPersistent::<GCed, StrongPersistentPolicy>::to_g_ced_ptr(root) as *mut rt::c_void
                        )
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
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        200,
                        string::to_string_view({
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
                            HeapObjectHeader::from_object_mut(GCed::child(parent) as *mut rt::c_void)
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
                            string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                            203,
                            string::to_string_view({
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                            204,
                            string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DeepHierarchyIsMarked".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 190)).0, get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 190), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 190), UniquePtrMarkerTestDeepHierarchyIsMarkedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkerTestDeepHierarchyIsMarkedTest>, UniquePtrMarkerTestDeepHierarchyIsMarkedTest>(TestFactoryImpl::<MarkerTestDeepHierarchyIsMarkedTest>::new_marker_test_deep_hierarchy_is_marked_test())).0) as *mut TestFactoryBase)
    };
}

pub const HIERARCHY_DEPTH: i32 = 10;

impl MarkerTestDeepHierarchyIsMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) = rt::table!(MARKER_TEST_DEEP_HIERARCHY_IS_MARKED_TEST_VTABLE);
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
        let root = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        GCed::set_child(
            root,
            make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            ),
        );
        GCed::set_child(
            GCed::child(root),
            make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            ),
        );
        MarkerTest::do_marking(this as *mut MarkerTest, EmbedderStackState::MayContainHeapPointers);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(
                        HeapObjectHeader::from_object_mut(root as *mut rt::c_void)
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
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        214,
                        string::to_string_view({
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
                    >(
                        HeapObjectHeader::from_object_mut(GCed::child(root) as *mut rt::c_void)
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
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        215,
                        string::to_string_view({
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
                    >(
                        HeapObjectHeader::from_object_mut(GCed::child(GCed::child(root)) as *mut rt::c_void)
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
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        216,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NestedObjectsOnStackAreMarked".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 209)).0, get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 209), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 209), UniquePtrMarkerTestNestedObjectsOnStackAreMarkedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkerTestNestedObjectsOnStackAreMarkedTest>, UniquePtrMarkerTestNestedObjectsOnStackAreMarkedTest>(TestFactoryImpl::<MarkerTestNestedObjectsOnStackAreMarkedTest>::new_marker_test_nested_objects_on_stack_are_marked_test())).0) as *mut TestFactoryBase)
    };
}

impl MarkerTestNestedObjectsOnStackAreMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) = rt::table!(MARKER_TEST_NESTED_OBJECTS_ON_STACK_ARE_MARKED_TEST_VTABLE);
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
    pub gced: BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl GCedWithCallback {
    #[inline]
    pub unsafe fn construct<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        Callback: Call,
    {
        (*this).gced = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new();
        <Callback as Call>::call(&raw const callback, this);
    }

    #[inline]
    pub unsafe fn construct_register_in_construction_object_closure(
        this: *mut Self,
        callback: RegisterInConstructionObjectClosure,
        gced: *mut GCed,
    ) {
        <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(&raw mut (*this).gced, gced);
        RegisterInConstructionObjectClosure::call(&raw const callback, this);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace::<GCed>(visitor, &raw const (*this).gced);
    }

    #[inline]
    pub unsafe fn gced(this: *const Self) -> *mut GCed {
        <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::to_g_ced_ptr(&raw const (*this).gced)
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, obj: *mut GCedWithCallback);
}

impl<Callback: Copy> ConstructWithCallback<Callback> for GCedWithCallback
where
    Callback: Call,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, callback: Callback) { GCedWithCallback::construct::<Callback>(this, callback) }
}

rt::forward!(GCedWithCallback as ConstructWithCallbackRegisterInConstructionObjectClosure<RegisterInConstructionObjectClosure, *mut GCed, RegisterInConstructionObjectClosure>: construct(this: *mut Self, callback: RegisterInConstructionObjectClosure, gced: *mut GCed) = Self::construct_register_in_construction_object_closure);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest {
    pub base: MarkerTest,
}

impl MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        MarkerTest::initialize_marker(
            this as *mut MarkerTest,
            Heap::from_mut(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            TEST_BODY_CONFIG,
        );
        let object = make_garbage_collected_3::<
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
                    >(
                        HeapObjectHeader::from_object_mut(object as *mut rt::c_void)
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
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        252,
                        string::to_string_view({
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
                    >(
                        HeapObjectHeader::from_object_mut(object as *mut rt::c_void)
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
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        254,
                        string::to_string_view({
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InConstructionObjectIsEventuallyMarkedEmptyStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                243,
            ))
            .0,
            get_type_id_marker_test(),
            SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(),
                243,
            ),
            UniquePtrMarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest>,
                        UniquePtrMarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest,
                    >(TestFactoryImpl::<
                        MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest,
                    >::new_marker_test_in_construction_object_is_eventually_marked_empty_stack_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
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
        rt::local!(BasicMember<GCedWithCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCedWithCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(obj));
        Visitor::trace::<GCedWithCallback>(MarkerBase::visitor((*this).marker as *mut MarkerBase), member);
    }
}

impl MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MarkerTest::construct(this as *mut MarkerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_EMPTY_STACK_TEST_VTABLE);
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

rt::forward!(MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTestTestBodyClosure as Call: call(this: *const Self, obj: *mut GCedWithCallback) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest {
    pub base: MarkerTest,
}

impl MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        MarkerTest::initialize_marker(
            this as *mut MarkerTest,
            Heap::from_mut(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_NON_EMPTY_STACK_TEST_TEST_BODY_CONFIG,
        );
        make_garbage_collected_3::<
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InConstructionObjectIsEventuallyMarkedNonEmptyStack".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 257)).0, get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 257), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 257), UniquePtrMarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest>, UniquePtrMarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest>(TestFactoryImpl::<MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest>::new_marker_test_in_construction_object_is_eventually_marked_non_empty_stack_test())).0) as *mut TestFactoryBase)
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
        rt::local!(BasicMember<GCedWithCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCedWithCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(obj));
        Visitor::trace::<GCedWithCallback>(MarkerBase::visitor((*this).marker as *mut MarkerBase), member);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(
                        HeapObjectHeader::from_object_mut(obj as *mut rt::c_void)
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
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        265,
                        string::to_string_view({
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
                    >(
                        HeapObjectHeader::from_object_mut(obj as *mut rt::c_void)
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
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        267,
                        string::to_string_view({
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
            rt::table!(MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_NON_EMPTY_STACK_TEST_VTABLE);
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

rt::forward!(MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTestTestBodyClosure as Call: call(this: *const Self, obj: *mut GCedWithCallback) = Self::call);

/// Storage that can be used to hide a pointer from the GC. Only useful when
/// dealing with the stack separately.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCObliviousObjectStorage {
    pub storage: unique_ptr<*const rt::c_void, default_delete<*const rt::c_void>>,
}

impl GCObliviousObjectStorage {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<*const rt::c_void, default_delete<*const rt::c_void>>::destroy_3(&raw mut (*this).storage);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            storage: make_unique::<*const rt::c_void, unique_ptr<*const rt::c_void, default_delete<*const rt::c_void>>>(
                std::ptr::null::<rt::c_void>(),
            ),
        }
    }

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
        &mut make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            allocation_handle,
        ),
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
        rt::local!(BasicMember<GCedWithCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCedWithCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(obj));
        // Adds GCedWithCallback to in-construction objects.
        Visitor::trace::<GCedWithCallback>((*this).visitor, member);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(
                        HeapObjectHeader::from_object_mut(obj as *mut rt::c_void)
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
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        303,
                        string::to_string_view({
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
            Heap::from_mut(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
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
                    >(HeapObjectHeader::from_object(
                        storage.object()
                    ))),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        322,
                        string::to_string_view({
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
                    >(HeapObjectHeader::from_object(
                        storage.object()
                    ))),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        324,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 314)).0, get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 314), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 314), UniquePtrMarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest>, UniquePtrMarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest>(TestFactoryImpl::<MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest>::new_marker_test_in_construction_object_is_eventually_marked_different_non_empty_stack_test())).0) as *mut TestFactoryBase)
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
            rt::table!(MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_DIFFERENT_NON_EMPTY_STACK_TEST_VTABLE);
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
            root = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_570_VALUE.p() })
            )
        );
        let tmp = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        GCed::set_weak_child(BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(root), tmp);
        MarkerTest::initialize_marker(
            this as *mut MarkerTest,
            Heap::from_mut(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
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
                    >(
                        HeapObjectHeader::from_object_mut(
                            BasicPersistent::<GCed, StrongPersistentPolicy>::get(root) as *mut rt::c_void
                        )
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        340,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SentinelNotClearedOnWeakPersistentHandling".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 327)).0, get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 327), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 327), UniquePtrMarkerTestSentinelNotClearedOnWeakPersistentHandlingTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkerTestSentinelNotClearedOnWeakPersistentHandlingTest>, UniquePtrMarkerTestSentinelNotClearedOnWeakPersistentHandlingTest>(TestFactoryImpl::<MarkerTestSentinelNotClearedOnWeakPersistentHandlingTest>::new_marker_test_sentinel_not_cleared_on_weak_persistent_handling_test())).0) as *mut TestFactoryBase)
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
            rt::table!(MARKER_TEST_SENTINEL_NOT_CLEARED_ON_WEAK_PERSISTENT_HANDLING_TEST_VTABLE);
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
            make_garbage_collected_allocation_handle::<
                SimpleObject,
                AllocationDispatcher<SimpleObject, { CanContainMixins::No as i32 }>,
                0,
            >(handle),
            make_garbage_collected_allocation_handle::<
                SimpleObject,
                AllocationDispatcher<SimpleObject, { CanContainMixins::No as i32 }>,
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

rt::forward!(ObjectWithEphemeronPair as ConstructWithAllocationHandle<AllocationHandle>: construct(this: *mut Self, handle: *mut AllocationHandle) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestMarkerProcessesAllEphemeronPairsTest {
    pub base: MarkerTest,
}

impl MarkerTestMarkerProcessesAllEphemeronPairsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(obj = BasicPersistent::<ObjectWithEphemeronPair, StrongPersistentPolicy>::construct_object_with_ephemeron_pair(make_garbage_collected_4::<AllocationHandle, ObjectWithEphemeronPair>(TestWithHeap::get_allocation_handle(&raw const (*this).base.base), TestWithHeap::get_allocation_handle(&raw const (*this).base.base)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_297_VALUE.p() })));
        MarkerTest::initialize_marker(
            this as *mut MarkerTest,
            Heap::from_mut(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MarkerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MarkerProcessesAllEphemeronPairs".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 377)).0, get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 377), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 377), UniquePtrMarkerTestMarkerProcessesAllEphemeronPairsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MarkerTestMarkerProcessesAllEphemeronPairsTest>, UniquePtrMarkerTestMarkerProcessesAllEphemeronPairsTest>(TestFactoryImpl::<MarkerTestMarkerProcessesAllEphemeronPairsTest>::new_marker_test_marker_processes_all_ephemeron_pairs_test())).0) as *mut TestFactoryBase)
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
        *(this as *mut *const rt::Table) = rt::table!(MARKER_TEST_MARKER_PROCESSES_ALL_EPHEMERON_PAIRS_TEST_VTABLE);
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
        *(this as *mut *const rt::Table) = rt::table!(INCREMENTAL_MARKING_TEST_VTABLE);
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
        unique_ptr::<MarkerBase, default_delete<MarkerBase>>::reset_ptr::<(), (), ()>(
            TestWithHeap::get_marker_ref(this as *mut TestWithHeap),
            std::ptr::null_mut::<MarkerBase>(),
        );
        StatsCollector::notify_sweeping_completed(
            HeapBase::stats_collector(
                Heap::from_mut(TestWithHeap::get_heap(this as *const TestWithHeap)) as *mut HeapBase
            ),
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
            rt::temp!(t, unique_ptr<Marker, default_delete<Marker>>);
            *t.p() = make_unique_8::<HeapBase, *mut Platform, MarkingConfig, Marker>(heap, platform, config);
            let a = t.live();
            unique_ptr::<MarkerBase, default_delete<MarkerBase>>::assign::<Marker, default_delete<Marker>>(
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
            root = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_28_VALUE.p() })
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(
                        HeapObjectHeader::from_object_mut(
                            BasicPersistent::<GCed, StrongPersistentPolicy>::to_g_ced_ptr(root) as *mut rt::c_void
                        )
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
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        429,
                        string::to_string_view({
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
            Heap::from_mut(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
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
                    >(
                        HeapObjectHeader::from_object_mut(
                            BasicPersistent::<GCed, StrongPersistentPolicy>::to_g_ced_ptr(root) as *mut rt::c_void
                        )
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
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        432,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"IncrementalMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RootIsMarkedAfterMarkingStarted".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 427)).0, get_type_id_incremental_marking_test(), SuiteApiResolver::<IncrementalMarkingTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 427), SuiteApiResolver::<IncrementalMarkingTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 427), UniquePtrIncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest>, UniquePtrIncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest>(TestFactoryImpl::<IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest>::new_incremental_marking_test_root_is_marked_after_marking_started_test())).0) as *mut TestFactoryBase)
    };
}

impl IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IncrementalMarkingTest::construct(this as *mut IncrementalMarkingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INCREMENTAL_MARKING_TEST_ROOT_IS_MARKED_AFTER_MARKING_STARTED_TEST_VTABLE);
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
            root = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_381_VALUE.p() })
            )
        );
        GCed::set_child(
            BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(root),
            make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            ),
        );
        let header = HeapObjectHeader::from_object_mut(GCed::child(
            BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(root),
        ) as *mut rt::c_void);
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        440,
                        string::to_string_view({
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
            Heap::from_mut(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        444,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"IncrementalMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MemberIsMarkedAfterMarkingSteps".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 436)).0, get_type_id_incremental_marking_test(), SuiteApiResolver::<IncrementalMarkingTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 436), SuiteApiResolver::<IncrementalMarkingTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 436), UniquePtrIncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest>, UniquePtrIncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest>(TestFactoryImpl::<IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest>::new_incremental_marking_test_member_is_marked_after_marking_steps_test())).0) as *mut TestFactoryBase)
    };
}

impl IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IncrementalMarkingTest::construct(this as *mut IncrementalMarkingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INCREMENTAL_MARKING_TEST_MEMBER_IS_MARKED_AFTER_MARKING_STEPS_TEST_VTABLE);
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
            root = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_561_VALUE.p() })
            )
        );
        IncrementalMarkingTest::initialize_marker(
            this as *mut IncrementalMarkingTest,
            Heap::from_mut(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            IncrementalMarkingTest::INCREMENTAL_PRECISE_MARKING_CONFIG,
        );
        GCed::set_child(
            BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(root),
            make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            ),
        );
        IncrementalMarkingTest::finish_steps(this as *mut IncrementalMarkingTest, EmbedderStackState::NoHeapPointers);
        let header = HeapObjectHeader::from_object_mut(GCed::child(
            BasicPersistent::<GCed, StrongPersistentPolicy>::arrow(root),
        ) as *mut rt::c_void);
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        456,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"IncrementalMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MemberWithWriteBarrierIsMarkedAfterMarkingSteps".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 449)).0, get_type_id_incremental_marking_test(), SuiteApiResolver::<IncrementalMarkingTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 449), SuiteApiResolver::<IncrementalMarkingTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 449), UniquePtrIncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest>, UniquePtrIncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest>(TestFactoryImpl::<IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest>::new_incremental_marking_test_member_with_write_barrier_is_marked_after_marking_steps_test())).0) as *mut TestFactoryBase)
    };
}

impl IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IncrementalMarkingTest::construct(this as *mut IncrementalMarkingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INCREMENTAL_MARKING_TEST_MEMBER_WITH_WRITE_BARRIER_IS_MARKED_AFTER_MARKING_STEPS_TEST_VTABLE);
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
    pub member: BasicMember<GCedWithCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl Holder {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { member: <BasicMember<GCedWithCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new() }
    }
}

rt::forward!(Holder as New: new() -> Self = Self::new);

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
                make_garbage_collected::<Holder, AllocationDispatcher<Holder, { CanContainMixins::No as i32 }>, 0>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_226_VALUE.p() })
            )
        );
        IncrementalMarkingTest::initialize_marker(
            this as *mut IncrementalMarkingTest,
            Heap::from_mut(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
            IncrementalMarkingTest::INCREMENTAL_PRECISE_MARKING_CONFIG,
        );
        let mut header = std::ptr::null::<HeapObjectHeader>();
        make_garbage_collected_3::<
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        484,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"IncrementalMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"IncrementalStepDuringAllocation".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 469)).0, get_type_id_incremental_marking_test(), SuiteApiResolver::<IncrementalMarkingTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 469), SuiteApiResolver::<IncrementalMarkingTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 469), UniquePtrIncrementalMarkingTestIncrementalStepDuringAllocationTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<IncrementalMarkingTestIncrementalStepDuringAllocationTest>, UniquePtrIncrementalMarkingTestIncrementalStepDuringAllocationTest>(TestFactoryImpl::<IncrementalMarkingTestIncrementalStepDuringAllocationTest>::new_incremental_marking_test_incremental_step_during_allocation_test())).0) as *mut TestFactoryBase)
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
        *(*this).header = HeapObjectHeader::from_object_mut(obj as *mut rt::c_void);
        <BasicMember<GCedWithCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        479,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc"),
                        481,
                        string::to_string_view({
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
            rt::table!(INCREMENTAL_MARKING_TEST_INCREMENTAL_STEP_DURING_ALLOCATION_TEST_VTABLE);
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

rt::forward!(IncrementalMarkingTestIncrementalStepDuringAllocationTestTestBodyClosure as Call: call(this: *const Self, obj: *mut GCedWithCallback) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest {
    pub base: IncrementalMarkingTest,
}

impl IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest {
    pub unsafe fn test_body(this: *mut Self) {
        IncrementalMarkingTest::initialize_marker(
            this as *mut IncrementalMarkingTest,
            Heap::from_mut(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"IncrementalMarkingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MarkingRunsOutOfWorkEventually".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 488)).0, get_type_id_incremental_marking_test(), SuiteApiResolver::<IncrementalMarkingTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 488), SuiteApiResolver::<IncrementalMarkingTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".as_ptr(), 488), UniquePtrIncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest>, UniquePtrIncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest>(TestFactoryImpl::<IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest>::new_incremental_marking_test_marking_runs_out_of_work_eventually_test())).0) as *mut TestFactoryBase)
    };
}

impl IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IncrementalMarkingTest::construct(this as *mut IncrementalMarkingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(INCREMENTAL_MARKING_TEST_MARKING_RUNS_OUT_OF_WORK_EVENTUALLY_TEST_VTABLE);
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
