// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/marker-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::{
    ConstructWithCallback, New, make_garbage_collected, make_garbage_collected_4,
    make_garbage_collected_allocation_handle,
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
    unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::opaque::{StrongMemberTag, WeakMemberTag};
use crate::src::copies::lib::memory::make_unique_marker;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, IsForcedGC, MarkingConfig};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marker::{Marker, MarkerBase};
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_191_VALUE, SOURCE_LOCATION_IMPL_262_VALUE, SOURCE_LOCATION_IMPL_334_VALUE,
    SOURCE_LOCATION_IMPL_33_VALUE, SOURCE_LOCATION_IMPL_355_VALUE, SOURCE_LOCATION_IMPL_399_VALUE,
    SOURCE_LOCATION_IMPL_430_VALUE, SOURCE_LOCATION_IMPL_460_VALUE, SOURCE_LOCATION_IMPL_494_VALUE,
    SOURCE_LOCATION_IMPL_49_VALUE, SOURCE_LOCATION_IMPL_527_VALUE, SOURCE_LOCATION_IMPL_531_VALUE,
    SOURCE_LOCATION_IMPL_536_VALUE, SOURCE_LOCATION_IMPL_547_VALUE, SOURCE_LOCATION_IMPL_550_VALUE,
    SOURCE_LOCATION_IMPL_555_VALUE, SOURCE_LOCATION_IMPL_557_VALUE, SOURCE_LOCATION_IMPL_604_VALUE,
    SOURCE_LOCATION_IMPL_614_VALUE, SOURCE_LOCATION_IMPL_615_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_incremental_marking_test, get_type_id_marker_test,
};
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, expect_false, expect_false_2,
    expect_false_3, expect_false_5, expect_true, expect_true_2, expect_true_3, expect_true_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTest {
    pub base: TestWithHeap,
    pub marker: unique_ptr<Marker, default_delete<Marker>>,
}

rt::derives!(MarkerTest, base: TestWithHeap);

impl MarkerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MARKER_TEST_VTABLE));
        self.m().marker = unique_ptr::<Marker, default_delete<Marker>>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MARKER_TEST_VTABLE));
        self.marker.destroy::<(), (), (), ()>();
        TestWithHeap::destroy(self);
    }

    #[inline]
    pub unsafe fn do_marking(&self, stack_state: EmbedderStackState) {
        let config = MarkingConfig {
            collection_type: CollectionType::Major,
            stack_state,
            marking_type: HeapMarkingType::Incremental,
            is_forced_gc: IsForcedGC::NotForced,
        };
        let heap = Heap::from_mut(self.get_heap());
        self.initialize_marker(heap.cast(), rt::scoped(self.get_platform_handle()).0.get().cast(), config);
        self.marker.finish_marking(stack_state);
        // Pretend do finish sweeping as StatsCollector verifies that Notify*
        // methods are called in the right order.
        heap.stats_collector().notify_sweeping_completed(HeapSweepingType::Atomic);
    }

    #[inline]
    pub unsafe fn initialize_marker(&self, heap: Ptr<HeapBase>, platform: Ptr<Platform>, config: MarkingConfig) {
        self.marker.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_marker(heap, platform, config)).0));
        self.marker.start_marking();
    }

    #[inline]
    pub unsafe fn marker(&self) -> Ptr<Marker> { self.marker.get() }

    #[inline]
    pub unsafe fn reset_marker(&self) { self.marker.reset::<(), (), (), ()>(Ptr::null()); }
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
    type_info: ptr::null(),
    slots: MarkerTestVtable {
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
pub struct GCed {
    pub child: BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub weak_child: BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self { Self { child: BasicMember::new(), weak_child: BasicMember::new() } }
}

rt::forward!(GCed as New: new() -> Self = Self::new);

impl GCed {
    #[inline]
    pub unsafe fn set_child(&self, child: Ptr<Self>) { self.child.assign_ptr(child); }

    #[inline]
    pub unsafe fn set_weak_child(&self, child: Ptr<Self>) { self.weak_child.assign_ptr(child); }

    #[inline]
    pub unsafe fn child(&self) -> Ptr<Self> { self.child.get() }

    #[inline]
    pub unsafe fn weak_child(&self) -> Ptr<Self> { self.weak_child.get() }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace(self.child.p());
        visitor.trace_g_ced_3(self.weak_child.p());
    }
}

#[inline(never)]
pub unsafe fn access(t: Ptr<Ptr<GCed>>) -> Ptr<GCed> { rt::load_volatile::<Ptr<GCed>>(t) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestPersistentIsMarkedTest {
    pub base: MarkerTest,
}

rt::derives!(MarkerTestPersistentIsMarkedTest, base: MarkerTest);

impl MarkerTestPersistentIsMarkedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            object = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_604_VALUE.p() })
            )
        );
        let header = HeapObjectHeader::from_object_mut(object.to_ptr().cast());
        expect_false!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"header.IsMarked()",
            79
        );
        self.do_marking(EmbedderStackState::NoHeapPointers);
        expect_true_2!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"header.IsMarked()",
            81
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MarkerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"PersistentIsMarked".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    76,
                ))
                .0,
            ),
            get_type_id_marker_test(),
            SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(),
                76,
            ),
            SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(),
                76,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMarkerTestPersistentIsMarkedTest>(
                    TestFactoryImpl::<MarkerTestPersistentIsMarkedTest>::new_marker_test_persistent_is_marked_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MarkerTestPersistentIsMarkedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MARKER_TEST_PERSISTENT_IS_MARKED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkerTestPersistentIsMarkedTestVtable {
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
pub struct MarkerTestReachableMemberIsMarkedTest {
    pub base: MarkerTest,
}

rt::derives!(MarkerTestReachableMemberIsMarkedTest, base: MarkerTest);

impl MarkerTestReachableMemberIsMarkedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_555_VALUE.p() })
            )
        );
        parent.set_child(make_garbage_collected::<GCed>(self.get_allocation_handle()));
        let header = HeapObjectHeader::from_object_mut(parent.child().cast());
        expect_false!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"header.IsMarked()",
            88
        );
        self.do_marking(EmbedderStackState::NoHeapPointers);
        expect_true_2!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"header.IsMarked()",
            90
        );
    }
}

pub static MARKER_TEST_REACHABLE_MEMBER_IS_MARKED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_marker_test_reachable_member_is_marked_test_test_info() {
    *MARKER_TEST_REACHABLE_MEMBER_IS_MARKED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReachableMemberIsMarked".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 84)).0), get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 84), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 84), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkerTestReachableMemberIsMarkedTest>(TestFactoryImpl::<MarkerTestReachableMemberIsMarkedTest>::new_marker_test_reachable_member_is_marked_test())).0).release().cast())
    };
}

impl MarkerTestReachableMemberIsMarkedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKER_TEST_REACHABLE_MEMBER_IS_MARKED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkerTestReachableMemberIsMarkedTestVtable {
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
pub struct MarkerTestUnreachableMemberIsNotMarkedTest {
    pub base: MarkerTest,
}

rt::derives!(MarkerTestUnreachableMemberIsNotMarkedTest, base: MarkerTest);

impl MarkerTestUnreachableMemberIsNotMarkedTest {
    pub unsafe fn test_body(&self) {
        rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, object = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed>(self.get_allocation_handle())));
        let header = HeapObjectHeader::from_object_mut(object.to_ptr().cast());
        expect_false!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"header.IsMarked()",
            96
        );
        self.do_marking(EmbedderStackState::NoHeapPointers);
        expect_false_2!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"header.IsMarked()",
            98
        );
    }
}

pub static MARKER_TEST_UNREACHABLE_MEMBER_IS_NOT_MARKED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_marker_test_unreachable_member_is_not_marked_test_test_info() {
    *MARKER_TEST_UNREACHABLE_MEMBER_IS_NOT_MARKED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkerTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnreachableMemberIsNotMarked".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 93)).0), get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 93), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 93), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkerTestUnreachableMemberIsNotMarkedTest>(TestFactoryImpl::<MarkerTestUnreachableMemberIsNotMarkedTest>::new_marker_test_unreachable_member_is_not_marked_test())).0).release().cast())
    };
}

impl MarkerTestUnreachableMemberIsNotMarkedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKER_TEST_UNREACHABLE_MEMBER_IS_NOT_MARKED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkerTestUnreachableMemberIsNotMarkedTestVtable {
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
pub struct MarkerTestObjectReachableFromStackIsMarkedTest {
    pub base: MarkerTest,
}

rt::derives!(MarkerTestObjectReachableFromStackIsMarkedTest, base: MarkerTest);

impl MarkerTestObjectReachableFromStackIsMarkedTest {
    pub unsafe fn test_body(&self) {
        let object = make_garbage_collected::<GCed>(self.get_allocation_handle());
        expect_false!(
            HeapObjectHeader::from_object_mut(object.cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"HeapObjectHeader::FromObject(object).IsMarked()",
            103
        );
        self.do_marking(EmbedderStackState::MayContainHeapPointers);
        expect_true!(
            HeapObjectHeader::from_object_mut(object.cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"HeapObjectHeader::FromObject(object).IsMarked()",
            105
        );
        access(object.p());
    }
}

pub static MARKER_TEST_OBJECT_REACHABLE_FROM_STACK_IS_MARKED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marker_test_object_reachable_from_stack_is_marked_test_test_info() {
    *MARKER_TEST_OBJECT_REACHABLE_FROM_STACK_IS_MARKED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectReachableFromStackIsMarked".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 101)).0), get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 101), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 101), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkerTestObjectReachableFromStackIsMarkedTest>(TestFactoryImpl::<MarkerTestObjectReachableFromStackIsMarkedTest>::new_marker_test_object_reachable_from_stack_is_marked_test())).0).release().cast())
    };
}

impl MarkerTestObjectReachableFromStackIsMarkedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKER_TEST_OBJECT_REACHABLE_FROM_STACK_IS_MARKED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkerTestObjectReachableFromStackIsMarkedTestVtable {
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
pub struct MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest {
    pub base: MarkerTest,
}

rt::derives!(MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest, base: MarkerTest);

impl MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest {
    pub unsafe fn test_body(&self) {
        let object = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let header = HeapObjectHeader::from_object_mut(object.cast());
        expect_false!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"header.IsMarked()",
            112
        );
        self.do_marking(EmbedderStackState::NoHeapPointers);
        expect_false!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"header.IsMarked()",
            114
        );
        access(object.p());
    }
}

pub static MARKER_TEST_OBJECT_REACHABLE_ONLY_FROM_STACK_IS_NOT_MARKED_IF_STACK_IS_EMPTY_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_marker_test_object_reachable_only_from_stack_is_not_marked_if_stack_is_empty_test_test_info() {
    *MARKER_TEST_OBJECT_REACHABLE_ONLY_FROM_STACK_IS_NOT_MARKED_IF_STACK_IS_EMPTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmpty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 109)).0), get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 109), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 109), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest>(TestFactoryImpl::<MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest>::new_marker_test_object_reachable_only_from_stack_is_not_marked_if_stack_is_empty_test())).0).release().cast())
    };
}

impl MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MARKER_TEST_OBJECT_REACHABLE_ONLY_FROM_STACK_IS_NOT_MARKED_IF_STACK_IS_EMPTY_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkerTestObjectReachableOnlyFromStackIsNotMarkedIfStackIsEmptyTestVtable {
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
pub struct MarkerTestWeakReferenceToUnreachableObjectIsClearedTest {
    pub base: MarkerTest,
}

rt::derives!(MarkerTestWeakReferenceToUnreachableObjectIsClearedTest, base: MarkerTest);

impl MarkerTestWeakReferenceToUnreachableObjectIsClearedTest {
    pub unsafe fn test_body(&self) {
        {
            rt::object!(
                weak_object = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                    make_garbage_collected::<GCed>(self.get_allocation_handle()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_536_VALUE.p() })
                )
            );
            expect_true!(weak_object, 122);
            self.do_marking(EmbedderStackState::NoHeapPointers);
            expect_false_3!(weak_object, c"../../test/unittests/heap/cppgc/marker-unittest.cc", c"weak_object", 124);
        }
        rt::object!(
            parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_550_VALUE.p() })
            )
        );
        parent.set_weak_child(make_garbage_collected::<GCed>(self.get_allocation_handle()));
        expect_true_3!(
            parent.weak_child(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"parent->weak_child()",
            129
        );
        self.do_marking(EmbedderStackState::NoHeapPointers);
        expect_false_5!(
            parent.weak_child(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"parent->weak_child()",
            131
        );
    }
}

pub static MARKER_TEST_WEAK_REFERENCE_TO_UNREACHABLE_OBJECT_IS_CLEARED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marker_test_weak_reference_to_unreachable_object_is_cleared_test_test_info() {
    *MARKER_TEST_WEAK_REFERENCE_TO_UNREACHABLE_OBJECT_IS_CLEARED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkerTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakReferenceToUnreachableObjectIsCleared".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 118)).0), get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 118), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 118), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkerTestWeakReferenceToUnreachableObjectIsClearedTest>(TestFactoryImpl::<MarkerTestWeakReferenceToUnreachableObjectIsClearedTest>::new_marker_test_weak_reference_to_unreachable_object_is_cleared_test())).0).release().cast())
    };
}

impl MarkerTestWeakReferenceToUnreachableObjectIsClearedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKER_TEST_WEAK_REFERENCE_TO_UNREACHABLE_OBJECT_IS_CLEARED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkerTestWeakReferenceToUnreachableObjectIsClearedTestVtable {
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
pub struct MarkerTestWeakReferenceToReachableObjectIsNotClearedTest {
    pub base: MarkerTest,
}

rt::derives!(MarkerTestWeakReferenceToReachableObjectIsNotClearedTest, base: MarkerTest);

impl MarkerTestWeakReferenceToReachableObjectIsNotClearedTest {
    pub unsafe fn test_body(&self) {
        // Reachable from Persistent
        {
            rt::object!(
                object = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                    make_garbage_collected::<GCed>(self.get_allocation_handle()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_334_VALUE.p() })
                )
            );
            rt::object!(BasicPersistent<GCed, WeakPersistentPolicy>, weak_object = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_with_other_g_ced::<StrongPersistentPolicy>(object, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_399_VALUE.p() })));
            expect_true!(weak_object, 140);
            self.do_marking(EmbedderStackState::NoHeapPointers);
            expect_true_4!(weak_object, c"../../test/unittests/heap/cppgc/marker-unittest.cc", c"weak_object", 142);
        }
        {
            rt::object!(
                object = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                    make_garbage_collected::<GCed>(self.get_allocation_handle()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_557_VALUE.p() })
                )
            );
            rt::object!(
                parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                    make_garbage_collected::<GCed>(self.get_allocation_handle()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_262_VALUE.p() })
                )
            );
            parent.set_weak_child(object.to_ptr());
            expect_true_3!(
                parent.weak_child(),
                c"../../test/unittests/heap/cppgc/marker-unittest.cc",
                c"parent->weak_child()",
                148
            );
            self.do_marking(EmbedderStackState::NoHeapPointers);
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_2(parent.weak_child()),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"parent->weak_child()".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        150,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // Reachable from Member
        {
            rt::object!(
                parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                    make_garbage_collected::<GCed>(self.get_allocation_handle()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_355_VALUE.p() })
                )
            );
            rt::object!(
                weak_object = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                    make_garbage_collected::<GCed>(self.get_allocation_handle()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_191_VALUE.p() })
                )
            );
            parent.set_child(weak_object.to_ptr());
            expect_true!(weak_object, 158);
            self.do_marking(EmbedderStackState::NoHeapPointers);
            expect_true_4!(weak_object, c"../../test/unittests/heap/cppgc/marker-unittest.cc", c"weak_object", 160);
        }
        {
            rt::object!(
                parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                    make_garbage_collected::<GCed>(self.get_allocation_handle()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_33_VALUE.p() })
                )
            );
            parent.set_child(make_garbage_collected::<GCed>(self.get_allocation_handle()));
            parent.set_weak_child(parent.child());
            expect_true_3!(
                parent.weak_child(),
                c"../../test/unittests/heap/cppgc/marker-unittest.cc",
                c"parent->weak_child()",
                166
            );
            self.do_marking(EmbedderStackState::NoHeapPointers);
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_2(parent.weak_child()),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/heap/cppgc/marker-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"parent->weak_child()".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        168,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // Reachable from stack
        {
            let object = make_garbage_collected::<GCed>(self.get_allocation_handle());
            rt::object!(
                weak_object = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                    object,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_460_VALUE.p() })
                )
            );
            expect_true!(weak_object, 174);
            self.do_marking(EmbedderStackState::MayContainHeapPointers);
            expect_true!(weak_object, 176);
            access(object.p());
        }
        let object = make_garbage_collected::<GCed>(self.get_allocation_handle());
        rt::object!(
            parent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_614_VALUE.p() })
            )
        );
        parent.set_weak_child(object);
        expect_true_3!(
            parent.weak_child(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"parent->weak_child()",
            183
        );
        self.do_marking(EmbedderStackState::MayContainHeapPointers);
        expect_true_3!(
            parent.weak_child(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"parent->weak_child()",
            185
        );
        access(object.p());
    }
}

pub static MARKER_TEST_WEAK_REFERENCE_TO_REACHABLE_OBJECT_IS_NOT_CLEARED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marker_test_weak_reference_to_reachable_object_is_not_cleared_test_test_info() {
    *MARKER_TEST_WEAK_REFERENCE_TO_REACHABLE_OBJECT_IS_NOT_CLEARED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkerTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakReferenceToReachableObjectIsNotCleared".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 135)).0), get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 135), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 135), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkerTestWeakReferenceToReachableObjectIsNotClearedTest>(TestFactoryImpl::<MarkerTestWeakReferenceToReachableObjectIsNotClearedTest>::new_marker_test_weak_reference_to_reachable_object_is_not_cleared_test())).0).release().cast())
    };
}

impl MarkerTestWeakReferenceToReachableObjectIsNotClearedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKER_TEST_WEAK_REFERENCE_TO_REACHABLE_OBJECT_IS_NOT_CLEARED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkerTestWeakReferenceToReachableObjectIsNotClearedTestVtable {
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
pub struct MarkerTestDeepHierarchyIsMarkedTest {
    pub base: MarkerTest,
}

rt::derives!(MarkerTestDeepHierarchyIsMarkedTest, base: MarkerTest);

impl MarkerTestDeepHierarchyIsMarkedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            root = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_49_VALUE.p() })
            )
        );
        let mut parent = root.to_ptr();
        for _ in 0..HIERARCHY_DEPTH {
            parent.set_child(make_garbage_collected::<GCed>(self.get_allocation_handle()));
            parent.set_weak_child(parent.child());
            parent = parent.child();
        }
        self.do_marking(EmbedderStackState::NoHeapPointers);
        expect_true!(
            HeapObjectHeader::from_object_mut(root.to_ptr().cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"HeapObjectHeader::FromObject(root).IsMarked()",
            200
        );
        parent = root.to_ptr();
        for _ in 0..HIERARCHY_DEPTH {
            expect_true!(
                HeapObjectHeader::from_object_mut(parent.child().cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
                c"../../test/unittests/heap/cppgc/marker-unittest.cc",
                c"HeapObjectHeader::FromObject(parent->child()).IsMarked()",
                203
            );
            expect_true_3!(
                parent.weak_child(),
                c"../../test/unittests/heap/cppgc/marker-unittest.cc",
                c"parent->weak_child()",
                204
            );
            parent = parent.child();
        }
    }
}

pub static MARKER_TEST_DEEP_HIERARCHY_IS_MARKED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_marker_test_deep_hierarchy_is_marked_test_test_info() {
    *MARKER_TEST_DEEP_HIERARCHY_IS_MARKED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkerTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeepHierarchyIsMarked".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 190)).0), get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 190), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 190), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkerTestDeepHierarchyIsMarkedTest>(TestFactoryImpl::<MarkerTestDeepHierarchyIsMarkedTest>::new_marker_test_deep_hierarchy_is_marked_test())).0).release().cast())
    };
}

pub const HIERARCHY_DEPTH: i32 = 10;

impl MarkerTestDeepHierarchyIsMarkedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MARKER_TEST_DEEP_HIERARCHY_IS_MARKED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkerTestDeepHierarchyIsMarkedTestVtable {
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
pub struct MarkerTestNestedObjectsOnStackAreMarkedTest {
    pub base: MarkerTest,
}

rt::derives!(MarkerTestNestedObjectsOnStackAreMarkedTest, base: MarkerTest);

impl MarkerTestNestedObjectsOnStackAreMarkedTest {
    pub unsafe fn test_body(&self) {
        let root = make_garbage_collected::<GCed>(self.get_allocation_handle());
        root.set_child(make_garbage_collected::<GCed>(self.get_allocation_handle()));
        root.child().set_child(make_garbage_collected::<GCed>(self.get_allocation_handle()));
        self.do_marking(EmbedderStackState::MayContainHeapPointers);
        expect_true!(
            HeapObjectHeader::from_object_mut(root.cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"HeapObjectHeader::FromObject(root).IsMarked()",
            214
        );
        expect_true!(
            HeapObjectHeader::from_object_mut(root.child().cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"HeapObjectHeader::FromObject(root->child()).IsMarked()",
            215
        );
        expect_true_2!(
            HeapObjectHeader::from_object_mut(root.child().child().cast())
                .is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"HeapObjectHeader::FromObject(root->child()->child()).IsMarked()",
            216
        );
    }
}

pub static MARKER_TEST_NESTED_OBJECTS_ON_STACK_ARE_MARKED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_marker_test_nested_objects_on_stack_are_marked_test_test_info() {
    *MARKER_TEST_NESTED_OBJECTS_ON_STACK_ARE_MARKED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkerTest".p(), rt::zeroed!(allocator<i8>))).0), c"NestedObjectsOnStackAreMarked".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 209)).0), get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 209), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 209), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkerTestNestedObjectsOnStackAreMarkedTest>(TestFactoryImpl::<MarkerTestNestedObjectsOnStackAreMarkedTest>::new_marker_test_nested_objects_on_stack_are_marked_test())).0).release().cast())
    };
}

impl MarkerTestNestedObjectsOnStackAreMarkedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKER_TEST_NESTED_OBJECTS_ON_STACK_ARE_MARKED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkerTestNestedObjectsOnStackAreMarkedTestVtable {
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
pub struct GCedWithCallback {
    pub gced: BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl GCedWithCallback {
    #[inline]
    pub unsafe fn construct(
        &self,
        callback: MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTestTestBodyClosure,
    ) {
        self.m().gced = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new();
        callback.call(self.p());
    }

    #[inline]
    pub unsafe fn construct_2(
        &self,
        callback: MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTestTestBodyClosure,
    ) {
        self.m().gced = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new();
        callback.call(self.p());
    }

    #[inline]
    pub unsafe fn construct_3(
        &self,
        callback: IncrementalMarkingTestIncrementalStepDuringAllocationTestTestBodyClosure,
    ) {
        self.m().gced = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new();
        callback.call(self.p());
    }

    #[inline]
    pub unsafe fn construct_register_in_construction_object_closure(
        &self,
        callback: RegisterInConstructionObjectClosure,
        gced: Ptr<GCed>,
    ) {
        self.gced.construct(gced);
        callback.call(self.p());
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace(self.gced.p()); }

    #[inline]
    pub unsafe fn gced(&self) -> Ptr<GCed> { self.gced.to_ptr() }
}

rt::forward!(GCedWithCallback as ConstructWithCallback<MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTestTestBodyClosure>: construct(&self, callback: MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTestTestBodyClosure) = Self::construct);
rt::forward!(GCedWithCallback as ConstructWithCallback<MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTestTestBodyClosure>: construct(&self, callback: MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTestTestBodyClosure) = Self::construct_2);
rt::forward!(GCedWithCallback as ConstructWithCallback<IncrementalMarkingTestIncrementalStepDuringAllocationTestTestBodyClosure>: construct(&self, callback: IncrementalMarkingTestIncrementalStepDuringAllocationTestTestBodyClosure) = Self::construct_3);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest {
    pub base: MarkerTest,
}

rt::derives!(MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest, base: MarkerTest);

impl MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest {
    pub unsafe fn test_body(&self) {
        self.initialize_marker(
            Heap::from_mut(self.get_heap()).cast(),
            rt::scoped(self.get_platform_handle()).0.get().cast(),
            TEST_BODY_CONFIG,
        );
        let object = make_garbage_collected_4::<GCedWithCallback, _, _>(
            self.get_allocation_handle(),
            Ptr::to(&mut MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTestTestBodyClosure {
                marker: self.marker(),
            }),
        );
        expect_false!(
            HeapObjectHeader::from_object_mut(object.cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"HeapObjectHeader::FromObject(object).IsMarked()",
            252
        );
        self.marker().finish_marking(EmbedderStackState::MayContainHeapPointers);
        expect_true_2!(
            HeapObjectHeader::from_object_mut(object.cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"HeapObjectHeader::FromObject(object).IsMarked()",
            254
        );
    }
}

pub static MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_EMPTY_STACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marker_test_in_construction_object_is_eventually_marked_empty_stack_test_test_info() {
    *MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_EMPTY_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkerTest".p(), rt::zeroed!(allocator<i8>))).0), c"InConstructionObjectIsEventuallyMarkedEmptyStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 243)).0), get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 243), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 243), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest>(TestFactoryImpl::<MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest>::new_marker_test_in_construction_object_is_eventually_marked_empty_stack_test())).0).release().cast())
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
    pub marker: Ptr<Marker>,
}

impl MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, obj: Ptr<GCedWithCallback>) {
        rt::local!(BasicMember<GCedWithCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCedWithCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(obj));
        MarkerBase::visitor(&*self.marker).trace(member);
    }
}

impl MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_EMPTY_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkerTestInConstructionObjectIsEventuallyMarkedEmptyStackTestVtable {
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
pub struct MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest {
    pub base: MarkerTest,
}

rt::derives!(MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest, base: MarkerTest);

impl MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest {
    pub unsafe fn test_body(&self) {
        self.initialize_marker(
            Heap::from_mut(self.get_heap()).cast(),
            rt::scoped(self.get_platform_handle()).0.get().cast(),
            MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_NON_EMPTY_STACK_TEST_TEST_BODY_CONFIG,
        );
        make_garbage_collected_4::<GCedWithCallback, _, _>(
            self.get_allocation_handle(),
            Ptr::to(&mut MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTestTestBodyClosure {
                marker: self.marker(),
            }),
        );
    }
}

pub static MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_NON_EMPTY_STACK_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_marker_test_in_construction_object_is_eventually_marked_non_empty_stack_test_test_info() {
    *MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_NON_EMPTY_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkerTest".p(), rt::zeroed!(allocator<i8>))).0), c"InConstructionObjectIsEventuallyMarkedNonEmptyStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 257)).0), get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 257), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 257), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest>(TestFactoryImpl::<MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest>::new_marker_test_in_construction_object_is_eventually_marked_non_empty_stack_test())).0).release().cast())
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
    pub marker: Ptr<Marker>,
}

impl MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, obj: Ptr<GCedWithCallback>) {
        rt::local!(BasicMember<GCedWithCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCedWithCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(obj));
        MarkerBase::visitor(&*self.marker).trace(member);
        expect_false!(
            HeapObjectHeader::from_object_mut(obj.cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"HeapObjectHeader::FromObject(obj).IsMarked()",
            265
        );
        self.marker.finish_marking(EmbedderStackState::MayContainHeapPointers);
        expect_true_2!(
            HeapObjectHeader::from_object_mut(obj.cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"HeapObjectHeader::FromObject(obj).IsMarked()",
            267
        );
    }
}

impl MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MarkerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_NON_EMPTY_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkerTestInConstructionObjectIsEventuallyMarkedNonEmptyStackTestVtable {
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

/// Storage that can be used to hide a pointer from the GC. Only useful when
/// dealing with the stack separately.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCObliviousObjectStorage {
    pub storage: unique_ptr<Ptr<rt::c_void>, default_delete<Ptr<rt::c_void>>>,
}

impl GCObliviousObjectStorage {
    #[inline]
    pub unsafe fn destroy(&self) { self.storage.destroy_2(); }

    #[inline]
    pub unsafe fn new() -> Self { Self { storage: make_unique::<Ptr<rt::c_void>, _>(Ptr::null()) } }

    #[inline]
    pub unsafe fn set_object(&self, t: Ptr<GCed>) {
        *self.storage.get().m() = TraceTraitBase::<GCed>::get_trace_descriptor(t.cast()).base_object_payload;
    }

    #[inline]
    pub unsafe fn object(self) -> Ptr<rt::c_void> { *self.storage.deref() }
}

impl rt::Destroy for GCObliviousObjectStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut GCObliviousObjectStorage) { GCObliviousObjectStorage::destroy(&*this) }
}

#[inline(never)]
pub unsafe fn register_in_construction_object(
    allocation_handle: Ptr<AllocationHandle>,
    v: Ptr<Visitor>,
    storage: Ptr<GCObliviousObjectStorage>,
) {
    // Create deeper stack to avoid finding any temporary reference in the caller.
    rt::local!(space, [i8; 500]);
    // Initializing store does not trigger a write barrier.
    make_garbage_collected_allocation_handle::<GCedWithCallback, _, _, _, _>(
        allocation_handle,
        Ptr::to(&mut RegisterInConstructionObjectClosure { visitor: v, storage }),
        Ptr::to(&mut make_garbage_collected::<GCed>(allocation_handle)),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterInConstructionObjectClosure {
    pub visitor: Ptr<Visitor>,
    pub storage: Ptr<GCObliviousObjectStorage>,
}

impl RegisterInConstructionObjectClosure {
    #[inline]
    pub unsafe fn call(&self, obj: Ptr<GCedWithCallback>) {
        rt::local!(BasicMember<GCedWithCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCedWithCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(obj));
        // Adds GCedWithCallback to in-construction objects.
        self.visitor.trace(member);
        expect_false!(
            HeapObjectHeader::from_object_mut(obj.cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"HeapObjectHeader::FromObject(obj).IsMarked()",
            303
        );
        // The inner object GCed is only found if GCedWithCallback is processed.
        self.storage.set_object(obj.gced());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest {
    pub base: MarkerTest,
}

rt::derives!(MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest, base: MarkerTest);

impl MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest {
    pub unsafe fn test_body(&self) {
        self.initialize_marker(
            Heap::from_mut(self.get_heap()).cast(),
            rt::scoped(self.get_platform_handle()).0.get().cast(),
            MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_DIFFERENT_NON_EMPTY_STACK_TEST_TEST_BODY_CONFIG,
        );
        rt::scoped!(GCObliviousObjectStorage, storage = GCObliviousObjectStorage::new());
        register_in_construction_object(
            self.get_allocation_handle(),
            MarkerBase::visitor(&*self.marker()),
            storage.p(),
        );
        expect_false!(
            HeapObjectHeader::from_object(storage.object()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"HeapObjectHeader::FromObject(storage.object()).IsMarked()",
            322
        );
        self.marker().finish_marking(EmbedderStackState::MayContainHeapPointers);
        expect_true_2!(
            HeapObjectHeader::from_object(storage.object()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"HeapObjectHeader::FromObject(storage.object()).IsMarked()",
            324
        );
    }
}

pub static MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_DIFFERENT_NON_EMPTY_STACK_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_marker_test_in_construction_object_is_eventually_marked_different_non_empty_stack_test_test_info() {
    *MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_DIFFERENT_NON_EMPTY_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkerTest".p(), rt::zeroed!(allocator<i8>))).0), c"InConstructionObjectIsEventuallyMarkedDifferentNonEmptyStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 314)).0), get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 314), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 314), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest>(TestFactoryImpl::<MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTest>::new_marker_test_in_construction_object_is_eventually_marked_different_non_empty_stack_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        MarkerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MARKER_TEST_IN_CONSTRUCTION_OBJECT_IS_EVENTUALLY_MARKED_DIFFERENT_NON_EMPTY_STACK_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkerTestInConstructionObjectIsEventuallyMarkedDifferentNonEmptyStackTestVtable {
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
pub struct MarkerTestSentinelNotClearedOnWeakPersistentHandlingTest {
    pub base: MarkerTest,
}

rt::derives!(MarkerTestSentinelNotClearedOnWeakPersistentHandlingTest, base: MarkerTest);

impl MarkerTestSentinelNotClearedOnWeakPersistentHandlingTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            root = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_531_VALUE.p() })
            )
        );
        let tmp = make_garbage_collected::<GCed>(self.get_allocation_handle());
        root.set_weak_child(tmp);
        self.initialize_marker(
            Heap::from_mut(self.get_heap()).cast(),
            rt::scoped(self.get_platform_handle()).0.get().cast(),
            MARKER_TEST_SENTINEL_NOT_CLEARED_ON_WEAK_PERSISTENT_HANDLING_TEST_TEST_BODY_CONFIG,
        );
        while !self.marker().incremental_marking_step_for_testing(EmbedderStackState::NoHeapPointers) {}
        // {root} object must be marked at this point because we do not allow
        // encountering SENTINEL_POINTER in WeakMember on regular Trace() calls.
        assert_true!(
            HeapObjectHeader::from_object_mut(root.get().cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"HeapObjectHeader::FromObject(root.Get()).IsMarked()",
            340
        );
        root.set_weak_child(SENTINEL_POINTER.to_ptr::<GCed>());
        self.marker().finish_marking(EmbedderStackState::NoHeapPointers);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<SentinelPointer, Ptr<GCed>, ()>(c"kSentinelPointer".p(), c"root->weak_child()".p(), SENTINEL_POINTER_STATIC.p(), Ptr::to(&mut root.weak_child())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(),
                    343,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static MARKER_TEST_SENTINEL_NOT_CLEARED_ON_WEAK_PERSISTENT_HANDLING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marker_test_sentinel_not_cleared_on_weak_persistent_handling_test_test_info() {
    *MARKER_TEST_SENTINEL_NOT_CLEARED_ON_WEAK_PERSISTENT_HANDLING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SentinelNotClearedOnWeakPersistentHandling".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 327)).0), get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 327), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 327), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkerTestSentinelNotClearedOnWeakPersistentHandlingTest>(TestFactoryImpl::<MarkerTestSentinelNotClearedOnWeakPersistentHandlingTest>::new_marker_test_sentinel_not_cleared_on_weak_persistent_handling_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        MarkerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKER_TEST_SENTINEL_NOT_CLEARED_ON_WEAK_PERSISTENT_HANDLING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkerTestSentinelNotClearedOnWeakPersistentHandlingTestVtable {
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
    pub unsafe fn construct(&self, handle: Ptr<AllocationHandle>) {
        self.ephemeron_pair
            .construct(make_garbage_collected::<SimpleObject>(handle), make_garbage_collected::<SimpleObject>(handle));
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        // First trace the ephemeron pair. The key is not yet marked as live, so the
        // pair should be recorded for later processing. Then strongly mark the key.
        // Marking the key will not trigger another worklist processing iteration,
        // as it merely continues the same loop for regular objects and will leave
        // the main marking worklist empty. If recording the ephemeron pair doesn't
        // as well, we will get a crash when destroying the marker.
        visitor.trace_ephemeron_pair(self.ephemeron_pair.p());
        visitor.trace_strongly(self.ephemeron_pair.key.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerTestMarkerProcessesAllEphemeronPairsTest {
    pub base: MarkerTest,
}

rt::derives!(MarkerTestMarkerProcessesAllEphemeronPairsTest, base: MarkerTest);

impl MarkerTestMarkerProcessesAllEphemeronPairsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(obj = BasicPersistent::<ObjectWithEphemeronPair, StrongPersistentPolicy>::construct_object_with_ephemeron_pair(make_garbage_collected_4::<ObjectWithEphemeronPair, _, _>(self.get_allocation_handle(), self.get_allocation_handle()), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_430_VALUE.p() })));
        self.initialize_marker(
            Heap::from_mut(self.get_heap()).cast(),
            rt::scoped(self.get_platform_handle()).0.get().cast(),
            MARKER_TEST_MARKER_PROCESSES_ALL_EPHEMERON_PAIRS_TEST_TEST_BODY_CONFIG,
        );
        self.marker().finish_marking(EmbedderStackState::NoHeapPointers);
        self.reset_marker();
    }
}

pub static MARKER_TEST_MARKER_PROCESSES_ALL_EPHEMERON_PAIRS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marker_test_marker_processes_all_ephemeron_pairs_test_test_info() {
    *MARKER_TEST_MARKER_PROCESSES_ALL_EPHEMERON_PAIRS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkerTest".p(), rt::zeroed!(allocator<i8>))).0), c"MarkerProcessesAllEphemeronPairs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 377)).0), get_type_id_marker_test(), SuiteApiResolver::<MarkerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 377), SuiteApiResolver::<MarkerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 377), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkerTestMarkerProcessesAllEphemeronPairsTest>(TestFactoryImpl::<MarkerTestMarkerProcessesAllEphemeronPairsTest>::new_marker_test_marker_processes_all_ephemeron_pairs_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        MarkerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKER_TEST_MARKER_PROCESSES_ALL_EPHEMERON_PAIRS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MarkerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MarkerTestMarkerProcessesAllEphemeronPairsTestVtable {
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

// Incremental Marking

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTest {
    pub base: TestWithHeap,
}

rt::derives!(IncrementalMarkingTest, base: TestWithHeap);

impl IncrementalMarkingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INCREMENTAL_MARKING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }

    pub const INCREMENTAL_PRECISE_MARKING_CONFIG: MarkingConfig = MarkingConfig {
        collection_type: CollectionType::Major,
        stack_state: EmbedderStackState::NoHeapPointers,
        marking_type: HeapMarkingType::Incremental,
        is_forced_gc: IsForcedGC::NotForced,
    };

    #[inline]
    pub unsafe fn finish_steps(&self, stack_state: EmbedderStackState) { while !self.single_step(stack_state) {} }

    #[inline]
    pub unsafe fn finish_marking(&self) {
        self.get_marker_ref().finish_marking(EmbedderStackState::MayContainHeapPointers);
        // Pretend do finish sweeping as StatsCollector verifies that Notify*
        // methods are called in the right order.
        self.get_marker_ref().reset::<(), (), (), ()>(Ptr::null());
        Heap::from_mut(self.get_heap()).stats_collector().notify_sweeping_completed(HeapSweepingType::Incremental);
    }

    #[inline]
    pub unsafe fn initialize_marker(&self, heap: Ptr<HeapBase>, platform: Ptr<Platform>, config: MarkingConfig) {
        {
            rt::scoped!(unique_ptr<Marker, default_delete<Marker>>, t = make_unique_marker(heap, platform, config));
            self.get_marker_ref().assign(t.p());
        }
        self.get_marker_ref().start_marking();
    }

    #[inline]
    pub unsafe fn single_step(&self, stack_state: EmbedderStackState) -> bool {
        self.get_marker_ref().incremental_marking_step_for_testing(stack_state)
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
        type_info: ptr::null(),
        slots: IncrementalMarkingTestVtable {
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
pub struct IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest {
    pub base: IncrementalMarkingTest,
}

rt::derives!(IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest, base: IncrementalMarkingTest);

impl IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            root = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_494_VALUE.p() })
            )
        );
        expect_false!(
            HeapObjectHeader::from_object_mut(root.to_ptr().cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"HeapObjectHeader::FromObject(root).IsMarked()",
            429
        );
        self.initialize_marker(
            Heap::from_mut(self.get_heap()).cast(),
            rt::scoped(self.get_platform_handle()).0.get().cast(),
            IncrementalMarkingTest::INCREMENTAL_PRECISE_MARKING_CONFIG,
        );
        expect_true!(
            HeapObjectHeader::from_object_mut(root.to_ptr().cast()).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"HeapObjectHeader::FromObject(root).IsMarked()",
            432
        );
        self.finish_marking();
    }
}

pub static INCREMENTAL_MARKING_TEST_ROOT_IS_MARKED_AFTER_MARKING_STARTED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_incremental_marking_test_root_is_marked_after_marking_started_test_test_info() {
    *INCREMENTAL_MARKING_TEST_ROOT_IS_MARKED_AFTER_MARKING_STARTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IncrementalMarkingTest".p(), rt::zeroed!(allocator<i8>))).0), c"RootIsMarkedAfterMarkingStarted".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 427)).0), get_type_id_incremental_marking_test(), SuiteApiResolver::<IncrementalMarkingTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 427), SuiteApiResolver::<IncrementalMarkingTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 427), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest>(TestFactoryImpl::<IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest>::new_incremental_marking_test_root_is_marked_after_marking_started_test())).0).release().cast())
    };
}

impl IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IncrementalMarkingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INCREMENTAL_MARKING_TEST_ROOT_IS_MARKED_AFTER_MARKING_STARTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IncrementalMarkingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: IncrementalMarkingTestRootIsMarkedAfterMarkingStartedTestVtable {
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
pub struct IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest {
    pub base: IncrementalMarkingTest,
}

rt::derives!(IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest, base: IncrementalMarkingTest);

impl IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            root = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_527_VALUE.p() })
            )
        );
        root.set_child(make_garbage_collected::<GCed>(self.get_allocation_handle()));
        let header = HeapObjectHeader::from_object_mut(root.child().cast());
        expect_false!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"header.IsMarked()",
            440
        );
        self.initialize_marker(
            Heap::from_mut(self.get_heap()).cast(),
            rt::scoped(self.get_platform_handle()).0.get().cast(),
            IncrementalMarkingTest::INCREMENTAL_PRECISE_MARKING_CONFIG,
        );
        self.finish_steps(EmbedderStackState::NoHeapPointers);
        expect_true!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"header.IsMarked()",
            444
        );
        self.finish_marking();
    }
}

pub static INCREMENTAL_MARKING_TEST_MEMBER_IS_MARKED_AFTER_MARKING_STEPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_incremental_marking_test_member_is_marked_after_marking_steps_test_test_info() {
    *INCREMENTAL_MARKING_TEST_MEMBER_IS_MARKED_AFTER_MARKING_STEPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IncrementalMarkingTest".p(), rt::zeroed!(allocator<i8>))).0), c"MemberIsMarkedAfterMarkingSteps".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 436)).0), get_type_id_incremental_marking_test(), SuiteApiResolver::<IncrementalMarkingTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 436), SuiteApiResolver::<IncrementalMarkingTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 436), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest>(TestFactoryImpl::<IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest>::new_incremental_marking_test_member_is_marked_after_marking_steps_test())).0).release().cast())
    };
}

impl IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IncrementalMarkingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INCREMENTAL_MARKING_TEST_MEMBER_IS_MARKED_AFTER_MARKING_STEPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IncrementalMarkingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: IncrementalMarkingTestMemberIsMarkedAfterMarkingStepsTestVtable {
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
pub struct IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest {
    pub base: IncrementalMarkingTest,
}

rt::derives!(IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest, base: IncrementalMarkingTest);

impl IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            root = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_547_VALUE.p() })
            )
        );
        self.initialize_marker(
            Heap::from_mut(self.get_heap()).cast(),
            rt::scoped(self.get_platform_handle()).0.get().cast(),
            IncrementalMarkingTest::INCREMENTAL_PRECISE_MARKING_CONFIG,
        );
        root.set_child(make_garbage_collected::<GCed>(self.get_allocation_handle()));
        self.finish_steps(EmbedderStackState::NoHeapPointers);
        let header = HeapObjectHeader::from_object_mut(root.child().cast());
        expect_true!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"header.IsMarked()",
            456
        );
        self.finish_marking();
    }
}

pub static INCREMENTAL_MARKING_TEST_MEMBER_WITH_WRITE_BARRIER_IS_MARKED_AFTER_MARKING_STEPS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_incremental_marking_test_member_with_write_barrier_is_marked_after_marking_steps_test_test_info() {
    *INCREMENTAL_MARKING_TEST_MEMBER_WITH_WRITE_BARRIER_IS_MARKED_AFTER_MARKING_STEPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IncrementalMarkingTest".p(), rt::zeroed!(allocator<i8>))).0), c"MemberWithWriteBarrierIsMarkedAfterMarkingSteps".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 449)).0), get_type_id_incremental_marking_test(), SuiteApiResolver::<IncrementalMarkingTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 449), SuiteApiResolver::<IncrementalMarkingTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 449), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest>(TestFactoryImpl::<IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest>::new_incremental_marking_test_member_with_write_barrier_is_marked_after_marking_steps_test())).0).release().cast())
    };
}

impl IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IncrementalMarkingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            INCREMENTAL_MARKING_TEST_MEMBER_WITH_WRITE_BARRIER_IS_MARKED_AFTER_MARKING_STEPS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IncrementalMarkingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: IncrementalMarkingTestMemberWithWriteBarrierIsMarkedAfterMarkingStepsTestVtable {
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
pub struct Holder {
    pub member: BasicMember<GCedWithCallback, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl Holder {
    #[inline]
    pub unsafe fn new() -> Self { Self { member: BasicMember::new() } }
}

rt::forward!(Holder as New: new() -> Self = Self::new);

impl Holder {
    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace(self.member.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTestIncrementalStepDuringAllocationTest {
    pub base: IncrementalMarkingTest,
}

rt::derives!(IncrementalMarkingTestIncrementalStepDuringAllocationTest, base: IncrementalMarkingTest);

impl IncrementalMarkingTestIncrementalStepDuringAllocationTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            holder = BasicPersistent::<Holder, StrongPersistentPolicy>::construct_holder(
                make_garbage_collected::<Holder>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_615_VALUE.p() })
            )
        );
        self.initialize_marker(
            Heap::from_mut(self.get_heap()).cast(),
            rt::scoped(self.get_platform_handle()).0.get().cast(),
            IncrementalMarkingTest::INCREMENTAL_PRECISE_MARKING_CONFIG,
        );
        let mut header = Ptr::<HeapObjectHeader>::null();
        make_garbage_collected_4::<GCedWithCallback, _, _>(
            self.get_allocation_handle(),
            Ptr::to(&mut IncrementalMarkingTestIncrementalStepDuringAllocationTestTestBodyClosure {
                this_: self.p(),
                holder,
                header: header.p(),
            }),
        );
        self.finish_steps(EmbedderStackState::NoHeapPointers);
        expect_true!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"header->IsMarked()",
            484
        );
        self.finish_marking();
    }
}

pub static INCREMENTAL_MARKING_TEST_INCREMENTAL_STEP_DURING_ALLOCATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_incremental_marking_test_incremental_step_during_allocation_test_test_info() {
    *INCREMENTAL_MARKING_TEST_INCREMENTAL_STEP_DURING_ALLOCATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IncrementalMarkingTest".p(), rt::zeroed!(allocator<i8>))).0), c"IncrementalStepDuringAllocation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 469)).0), get_type_id_incremental_marking_test(), SuiteApiResolver::<IncrementalMarkingTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 469), SuiteApiResolver::<IncrementalMarkingTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 469), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIncrementalMarkingTestIncrementalStepDuringAllocationTest>(TestFactoryImpl::<IncrementalMarkingTestIncrementalStepDuringAllocationTest>::new_incremental_marking_test_incremental_step_during_allocation_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTestIncrementalStepDuringAllocationTestTestBodyClosure {
    pub this_: Ptr<IncrementalMarkingTestIncrementalStepDuringAllocationTest>,
    pub holder: Ptr<BasicPersistent<Holder, StrongPersistentPolicy>>,
    pub header: Ptr<Ptr<HeapObjectHeader>>,
}

impl IncrementalMarkingTestIncrementalStepDuringAllocationTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, obj: Ptr<GCedWithCallback>) {
        *self.header.m() = HeapObjectHeader::from_object_mut(obj.cast());
        self.holder.member.assign_ptr(obj);
        expect_false!(
            (*self.header).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"header->IsMarked()",
            479
        );
        self.this_.finish_steps(EmbedderStackState::MayContainHeapPointers);
        expect_false_2!(
            (*self.header).is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/marker-unittest.cc",
            c"header->IsMarked()",
            481
        );
    }
}

impl IncrementalMarkingTestIncrementalStepDuringAllocationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IncrementalMarkingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INCREMENTAL_MARKING_TEST_INCREMENTAL_STEP_DURING_ALLOCATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IncrementalMarkingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: IncrementalMarkingTestIncrementalStepDuringAllocationTestVtable {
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
pub struct IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest {
    pub base: IncrementalMarkingTest,
}

rt::derives!(IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest, base: IncrementalMarkingTest);

impl IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest {
    pub unsafe fn test_body(&self) {
        self.initialize_marker(
            Heap::from_mut(self.get_heap()).cast(),
            rt::scoped(self.get_platform_handle()).0.get().cast(),
            IncrementalMarkingTest::INCREMENTAL_PRECISE_MARKING_CONFIG,
        );
        self.finish_steps(EmbedderStackState::NoHeapPointers);
        self.finish_marking();
    }
}

pub static INCREMENTAL_MARKING_TEST_MARKING_RUNS_OUT_OF_WORK_EVENTUALLY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_incremental_marking_test_marking_runs_out_of_work_eventually_test_test_info() {
    *INCREMENTAL_MARKING_TEST_MARKING_RUNS_OUT_OF_WORK_EVENTUALLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IncrementalMarkingTest".p(), rt::zeroed!(allocator<i8>))).0), c"MarkingRunsOutOfWorkEventually".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 488)).0), get_type_id_incremental_marking_test(), SuiteApiResolver::<IncrementalMarkingTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 488), SuiteApiResolver::<IncrementalMarkingTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/marker-unittest.cc".p(), 488), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest>(TestFactoryImpl::<IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest>::new_incremental_marking_test_marking_runs_out_of_work_eventually_test())).0).release().cast())
    };
}

impl IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IncrementalMarkingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INCREMENTAL_MARKING_TEST_MARKING_RUNS_OUT_OF_WORK_EVENTUALLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IncrementalMarkingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: IncrementalMarkingTestMarkingRunsOutOfWorkEventuallyTestVtable {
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
