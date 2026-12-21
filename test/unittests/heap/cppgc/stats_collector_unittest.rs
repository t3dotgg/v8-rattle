// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/stats-collector-unittest.cc

use std::ptr;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
use crate::include::cppgc::platform::Platform;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::memory::{
    UniquePtrStatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest,
    UniquePtrStatsCollectorTestAllocatedMemorySizeTest,
    UniquePtrStatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest,
    UniquePtrStatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest,
    UniquePtrStatsCollectorTestAllocatedObjectSizeTest,
    UniquePtrStatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest,
    UniquePtrStatsCollectorTestDiscardedMemorySizeTest, UniquePtrStatsCollectorTestEventPrevGCMarkedObjectSizeTest,
    UniquePtrStatsCollectorTestInitialAllocatedObjectSizeTest, UniquePtrStatsCollectorTestNoMarkedBytesTest,
    UniquePtrStatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest,
    UniquePtrStatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest,
    UniquePtrStatsCollectorTestObserveResetAllocatedObjectSizeTest, UniquePtrStatsCollectorTestObserverTriggersGCTest,
    UniquePtrStatsCollectorTestRegisterUnregisterObserverTest,
    UniquePtrStatsCollectorTestResidentMemorySizeWithDiscardedTest,
    UniquePtrStatsCollectorTestResidentMemorySizeWithoutDiscardedTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::tuple::{TupleMatcher, tuple_1_3};
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, IsForcedGC};
use crate::src::heap::cppgc_internal::stats_collector::{
    ALLOCATION_THRESHOLD_BYTES_STATIC, StatsCollector, StatsCollectorAllocationObserver,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_stats_collector_test;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{FunctionMocker, MockSpec};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_ge_3, expect_lt,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub const NO_MARKED_BYTES: usize = 0;

pub const MIN_REPORTED_SIZE: usize = StatsCollector::ALLOCATION_THRESHOLD_BYTES;

pub static MIN_REPORTED_SIZE_STATIC: rt::Const<usize> = rt::Const::new(MIN_REPORTED_SIZE);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest {
    pub base: Test,
    pub stats: StatsCollector,
}

rt::derives!(StatsCollectorTest, base: Test);

impl StatsCollectorTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(STATS_COLLECTOR_TEST_VTABLE));
        self.stats.destroy();
        Test::destroy(self);
    }
}

pub static NO_PLATFORM: rt::Const<Ptr<Platform>> = rt::Const::new(Ptr::null());

impl StatsCollectorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STATS_COLLECTOR_TEST_VTABLE));
        self.stats.construct(*NO_PLATFORM.p());
    }

    #[inline]
    pub unsafe fn fake_allocate(&self, bytes: usize) {
        self.stats.notify_allocation(bytes);
        self.stats.notify_safe_point_for_conservative_collection();
    }

    #[inline]
    pub unsafe fn fake_free(&self, bytes: usize) {
        self.stats.notify_explicit_free(bytes);
        self.stats.notify_safe_point_for_conservative_collection();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestVtable {
    pub destroy: unsafe fn(*mut StatsCollectorTest),
    pub delete: unsafe fn(*mut StatsCollectorTest),
    pub set_up: unsafe fn(*mut StatsCollectorTest),
    pub tear_down: unsafe fn(*mut StatsCollectorTest),
    pub test_body: unsafe fn(*mut StatsCollectorTest),
    pub setup: unsafe fn(*mut StatsCollectorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATS_COLLECTOR_TEST_VTABLE: rt::Const<(rt::VTable<StatsCollectorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StatsCollectorTestVtable {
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
pub struct StatsCollectorTestNoMarkedBytesTest {
    pub base: StatsCollectorTest,
}

rt::derives!(StatsCollectorTestNoMarkedBytesTest, base: StatsCollectorTest);

impl StatsCollectorTestNoMarkedBytesTest {
    pub unsafe fn test_body(&self) {
        self.stats.notify_marking_started(CollectionType::Major, HeapMarkingType::Atomic, IsForcedGC::NotForced);
        self.stats.notify_marking_completed(NO_MARKED_BYTES);
        self.stats.notify_sweeping_completed(HeapSweepingType::Atomic);
        let event = *self.stats.get_previous_event_for_testing();
        expect_eq_2!(
            Ptr::to(&mut 0),
            event.marked_bytes.p(),
            u32,
            usize,
            c"0u",
            c"event.marked_bytes",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            47
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StatsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoMarkedBytes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 40)).0), get_type_id_stats_collector_test(), SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 40), SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 40), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStatsCollectorTestNoMarkedBytesTest>(TestFactoryImpl::<StatsCollectorTestNoMarkedBytesTest>::new_stats_collector_test_no_marked_bytes_test())).0).release().cast())
    };
}

impl StatsCollectorTestNoMarkedBytesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StatsCollectorTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STATS_COLLECTOR_TEST_NO_MARKED_BYTES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StatsCollectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestNoMarkedBytesTestVtable {
    pub destroy: unsafe fn(*mut StatsCollectorTestNoMarkedBytesTest),
    pub delete: unsafe fn(*mut StatsCollectorTestNoMarkedBytesTest),
    pub set_up: unsafe fn(*mut StatsCollectorTestNoMarkedBytesTest),
    pub tear_down: unsafe fn(*mut StatsCollectorTestNoMarkedBytesTest),
    pub test_body: unsafe fn(*mut StatsCollectorTestNoMarkedBytesTest),
    pub setup: unsafe fn(*mut StatsCollectorTestNoMarkedBytesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATS_COLLECTOR_TEST_NO_MARKED_BYTES_TEST_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTestNoMarkedBytesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StatsCollectorTestNoMarkedBytesTestVtable {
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
pub struct StatsCollectorTestEventPrevGCMarkedObjectSizeTest {
    pub base: StatsCollectorTest,
}

rt::derives!(StatsCollectorTestEventPrevGCMarkedObjectSizeTest, base: StatsCollectorTest);

impl StatsCollectorTestEventPrevGCMarkedObjectSizeTest {
    pub unsafe fn test_body(&self) {
        self.stats.notify_marking_started(CollectionType::Major, HeapMarkingType::Atomic, IsForcedGC::NotForced);
        self.stats.notify_marking_completed(1024);
        self.stats.notify_sweeping_completed(HeapSweepingType::Atomic);
        let event = *self.stats.get_previous_event_for_testing();
        expect_eq_2!(
            Ptr::to(&mut 1024),
            event.marked_bytes.p(),
            u32,
            usize,
            c"1024u",
            c"event.marked_bytes",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            57
        );
    }
}

pub static STATS_COLLECTOR_TEST_EVENT_PREV_GC_MARKED_OBJECT_SIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_event_prev_gc_marked_object_size_test_test_info() {
    *STATS_COLLECTOR_TEST_EVENT_PREV_GC_MARKED_OBJECT_SIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StatsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"EventPrevGCMarkedObjectSize".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 50)).0), get_type_id_stats_collector_test(), SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 50), SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 50), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStatsCollectorTestEventPrevGCMarkedObjectSizeTest>(TestFactoryImpl::<StatsCollectorTestEventPrevGCMarkedObjectSizeTest>::new_stats_collector_test_event_prev_gc_marked_object_size_test())).0).release().cast())
    };
}

impl StatsCollectorTestEventPrevGCMarkedObjectSizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StatsCollectorTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STATS_COLLECTOR_TEST_EVENT_PREV_GC_MARKED_OBJECT_SIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StatsCollectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestEventPrevGCMarkedObjectSizeTestVtable {
    pub destroy: unsafe fn(*mut StatsCollectorTestEventPrevGCMarkedObjectSizeTest),
    pub delete: unsafe fn(*mut StatsCollectorTestEventPrevGCMarkedObjectSizeTest),
    pub set_up: unsafe fn(*mut StatsCollectorTestEventPrevGCMarkedObjectSizeTest),
    pub tear_down: unsafe fn(*mut StatsCollectorTestEventPrevGCMarkedObjectSizeTest),
    pub test_body: unsafe fn(*mut StatsCollectorTestEventPrevGCMarkedObjectSizeTest),
    pub setup: unsafe fn(*mut StatsCollectorTestEventPrevGCMarkedObjectSizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATS_COLLECTOR_TEST_EVENT_PREV_GC_MARKED_OBJECT_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTestEventPrevGCMarkedObjectSizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StatsCollectorTestEventPrevGCMarkedObjectSizeTestVtable {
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
pub struct StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest {
    pub base: StatsCollectorTest,
}

rt::derives!(StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest, base: StatsCollectorTest);

impl StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest {
    pub unsafe fn test_body(&self) {
        let object_size: usize = 17;
        expect_lt!(
            object_size.p(),
            ALLOCATION_THRESHOLD_BYTES_STATIC.p(),
            c"kObjectSize",
            c"StatsCollector::kAllocationThresholdBytes",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            62
        );
        self.fake_allocate(object_size);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.stats.allocated_object_size()),
            u32,
            usize,
            c"0u",
            c"stats.allocated_object_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            64
        );
    }
}

pub static STATS_COLLECTOR_TEST_ALLOCATION_NO_REPORT_BELOW_ALLOCATION_THRESHOLD_BYTES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_allocation_no_report_below_allocation_threshold_bytes_test_test_info() {
    *STATS_COLLECTOR_TEST_ALLOCATION_NO_REPORT_BELOW_ALLOCATION_THRESHOLD_BYTES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StatsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocationNoReportBelowAllocationThresholdBytes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 60)).0), get_type_id_stats_collector_test(), SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 60), SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 60), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest>(TestFactoryImpl::<StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest>::new_stats_collector_test_allocation_no_report_below_allocation_threshold_bytes_test())).0).release().cast())
    };
}

impl StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StatsCollectorTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            STATS_COLLECTOR_TEST_ALLOCATION_NO_REPORT_BELOW_ALLOCATION_THRESHOLD_BYTES_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StatsCollectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTestVtable {
    pub destroy: unsafe fn(*mut StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest),
    pub delete: unsafe fn(*mut StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest),
    pub set_up: unsafe fn(*mut StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest),
    pub tear_down: unsafe fn(*mut StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest),
    pub test_body: unsafe fn(*mut StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest),
    pub setup: unsafe fn(
        *mut StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATS_COLLECTOR_TEST_ALLOCATION_NO_REPORT_BELOW_ALLOCATION_THRESHOLD_BYTES_TEST_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTestVtable {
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
pub struct StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest {
    pub base: StatsCollectorTest,
}

rt::derives!(StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest, base: StatsCollectorTest);

impl StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest {
    pub unsafe fn test_body(&self) {
        let object_size = StatsCollector::ALLOCATION_THRESHOLD_BYTES;
        expect_ge_3!(
            object_size.p(),
            ALLOCATION_THRESHOLD_BYTES_STATIC.p(),
            c"kObjectSize",
            c"StatsCollector::kAllocationThresholdBytes",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            69
        );
        self.fake_allocate(object_size);
        expect_eq_2!(
            object_size.p(),
            Ptr::to(&mut self.stats.allocated_object_size()),
            usize,
            usize,
            c"kObjectSize",
            c"stats.allocated_object_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            71
        );
    }
}

pub static STATS_COLLECTOR_TEST_ALLLOCATION_REPORT_ABOVE_ALLOCATION_THRESHOLD_BYTES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_alllocation_report_above_allocation_threshold_bytes_test_test_info() {
    *STATS_COLLECTOR_TEST_ALLLOCATION_REPORT_ABOVE_ALLOCATION_THRESHOLD_BYTES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StatsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AlllocationReportAboveAllocationThresholdBytes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 67)).0), get_type_id_stats_collector_test(), SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 67), SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 67), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest>(TestFactoryImpl::<StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest>::new_stats_collector_test_alllocation_report_above_allocation_threshold_bytes_test())).0).release().cast())
    };
}

impl StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StatsCollectorTest::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(STATS_COLLECTOR_TEST_ALLLOCATION_REPORT_ABOVE_ALLOCATION_THRESHOLD_BYTES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StatsCollectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTestVtable {
    pub destroy: unsafe fn(*mut StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest),
    pub delete: unsafe fn(*mut StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest),
    pub set_up: unsafe fn(*mut StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest),
    pub tear_down: unsafe fn(*mut StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest),
    pub test_body: unsafe fn(*mut StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest),
    pub setup: unsafe fn(
        *mut StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATS_COLLECTOR_TEST_ALLLOCATION_REPORT_ABOVE_ALLOCATION_THRESHOLD_BYTES_TEST_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTestVtable {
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
pub struct StatsCollectorTestInitialAllocatedObjectSizeTest {
    pub base: StatsCollectorTest,
}

rt::derives!(StatsCollectorTestInitialAllocatedObjectSizeTest, base: StatsCollectorTest);

impl StatsCollectorTestInitialAllocatedObjectSizeTest {
    pub unsafe fn test_body(&self) {
        self.stats.notify_marking_started(CollectionType::Major, HeapMarkingType::Atomic, IsForcedGC::NotForced);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.stats.allocated_object_size()),
            u32,
            usize,
            c"0u",
            c"stats.allocated_object_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            78
        );
        self.stats.notify_marking_completed(NO_MARKED_BYTES);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.stats.allocated_object_size()),
            u32,
            usize,
            c"0u",
            c"stats.allocated_object_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            80
        );
        self.stats.notify_sweeping_completed(HeapSweepingType::Atomic);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.stats.allocated_object_size()),
            u32,
            usize,
            c"0u",
            c"stats.allocated_object_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            82
        );
    }
}

pub static STATS_COLLECTOR_TEST_INITIAL_ALLOCATED_OBJECT_SIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_initial_allocated_object_size_test_test_info() {
    *STATS_COLLECTOR_TEST_INITIAL_ALLOCATED_OBJECT_SIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StatsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"InitialAllocatedObjectSize".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 74)).0), get_type_id_stats_collector_test(), SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 74), SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 74), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStatsCollectorTestInitialAllocatedObjectSizeTest>(TestFactoryImpl::<StatsCollectorTestInitialAllocatedObjectSizeTest>::new_stats_collector_test_initial_allocated_object_size_test())).0).release().cast())
    };
}

impl StatsCollectorTestInitialAllocatedObjectSizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StatsCollectorTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STATS_COLLECTOR_TEST_INITIAL_ALLOCATED_OBJECT_SIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StatsCollectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestInitialAllocatedObjectSizeTestVtable {
    pub destroy: unsafe fn(*mut StatsCollectorTestInitialAllocatedObjectSizeTest),
    pub delete: unsafe fn(*mut StatsCollectorTestInitialAllocatedObjectSizeTest),
    pub set_up: unsafe fn(*mut StatsCollectorTestInitialAllocatedObjectSizeTest),
    pub tear_down: unsafe fn(*mut StatsCollectorTestInitialAllocatedObjectSizeTest),
    pub test_body: unsafe fn(*mut StatsCollectorTestInitialAllocatedObjectSizeTest),
    pub setup: unsafe fn(*mut StatsCollectorTestInitialAllocatedObjectSizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATS_COLLECTOR_TEST_INITIAL_ALLOCATED_OBJECT_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTestInitialAllocatedObjectSizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StatsCollectorTestInitialAllocatedObjectSizeTestVtable {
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
pub struct StatsCollectorTestAllocatedObjectSizeTest {
    pub base: StatsCollectorTest,
}

rt::derives!(StatsCollectorTestAllocatedObjectSizeTest, base: StatsCollectorTest);

impl StatsCollectorTestAllocatedObjectSizeTest {
    pub unsafe fn test_body(&self) {
        self.stats.notify_marking_started(CollectionType::Major, HeapMarkingType::Atomic, IsForcedGC::NotForced);
        self.fake_allocate(MIN_REPORTED_SIZE);
        expect_eq!(
            MIN_REPORTED_SIZE_STATIC.p(),
            Ptr::to(&mut self.stats.allocated_object_size()),
            usize,
            usize,
            c"kMinReportedSize",
            c"stats.allocated_object_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            90
        );
        self.stats.notify_marking_completed(MIN_REPORTED_SIZE);
        expect_eq!(
            MIN_REPORTED_SIZE_STATIC.p(),
            Ptr::to(&mut self.stats.allocated_object_size()),
            usize,
            usize,
            c"kMinReportedSize",
            c"stats.allocated_object_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            92
        );
        self.stats.notify_sweeping_completed(HeapSweepingType::Atomic);
        expect_eq_2!(
            MIN_REPORTED_SIZE_STATIC.p(),
            Ptr::to(&mut self.stats.allocated_object_size()),
            usize,
            usize,
            c"kMinReportedSize",
            c"stats.allocated_object_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            94
        );
    }
}

pub static STATS_COLLECTOR_TEST_ALLOCATED_OBJECT_SIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_allocated_object_size_test_test_info() {
    *STATS_COLLECTOR_TEST_ALLOCATED_OBJECT_SIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StatsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocatedObjectSize".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 85)).0), get_type_id_stats_collector_test(), SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 85), SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 85), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStatsCollectorTestAllocatedObjectSizeTest>(TestFactoryImpl::<StatsCollectorTestAllocatedObjectSizeTest>::new_stats_collector_test_allocated_object_size_test())).0).release().cast())
    };
}

impl StatsCollectorTestAllocatedObjectSizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StatsCollectorTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STATS_COLLECTOR_TEST_ALLOCATED_OBJECT_SIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StatsCollectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestAllocatedObjectSizeTestVtable {
    pub destroy: unsafe fn(*mut StatsCollectorTestAllocatedObjectSizeTest),
    pub delete: unsafe fn(*mut StatsCollectorTestAllocatedObjectSizeTest),
    pub set_up: unsafe fn(*mut StatsCollectorTestAllocatedObjectSizeTest),
    pub tear_down: unsafe fn(*mut StatsCollectorTestAllocatedObjectSizeTest),
    pub test_body: unsafe fn(*mut StatsCollectorTestAllocatedObjectSizeTest),
    pub setup: unsafe fn(*mut StatsCollectorTestAllocatedObjectSizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATS_COLLECTOR_TEST_ALLOCATED_OBJECT_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTestAllocatedObjectSizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StatsCollectorTestAllocatedObjectSizeTestVtable {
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
pub struct StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest {
    pub base: StatsCollectorTest,
}

rt::derives!(StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest, base: StatsCollectorTest);

impl StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest {
    pub unsafe fn test_body(&self) {
        self.stats.notify_marking_started(CollectionType::Major, HeapMarkingType::Atomic, IsForcedGC::NotForced);
        self.fake_allocate(MIN_REPORTED_SIZE);
        expect_eq!(
            MIN_REPORTED_SIZE_STATIC.p(),
            Ptr::to(&mut self.stats.allocated_object_size()),
            usize,
            usize,
            c"kMinReportedSize",
            c"stats.allocated_object_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            102
        );
        self.stats.notify_marking_completed(NO_MARKED_BYTES);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.stats.allocated_object_size()),
            u32,
            usize,
            c"0u",
            c"stats.allocated_object_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            104
        );
        self.stats.notify_sweeping_completed(HeapSweepingType::Atomic);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.stats.allocated_object_size()),
            u32,
            usize,
            c"0u",
            c"stats.allocated_object_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            106
        );
    }
}

pub static STATS_COLLECTOR_TEST_ALLOCATED_OBJECT_SIZE_NO_MARKED_BYTES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_allocated_object_size_no_marked_bytes_test_test_info() {
    *STATS_COLLECTOR_TEST_ALLOCATED_OBJECT_SIZE_NO_MARKED_BYTES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StatsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocatedObjectSizeNoMarkedBytes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 97)).0), get_type_id_stats_collector_test(), SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 97), SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 97), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest>(TestFactoryImpl::<StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest>::new_stats_collector_test_allocated_object_size_no_marked_bytes_test())).0).release().cast())
    };
}

impl StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StatsCollectorTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STATS_COLLECTOR_TEST_ALLOCATED_OBJECT_SIZE_NO_MARKED_BYTES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StatsCollectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTestVtable {
    pub destroy: unsafe fn(*mut StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest),
    pub delete: unsafe fn(*mut StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest),
    pub set_up: unsafe fn(*mut StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest),
    pub tear_down: unsafe fn(*mut StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest),
    pub test_body: unsafe fn(*mut StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest),
    pub setup:
        unsafe fn(*mut StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATS_COLLECTOR_TEST_ALLOCATED_OBJECT_SIZE_NO_MARKED_BYTES_TEST_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTestVtable {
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
pub struct StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest {
    pub base: StatsCollectorTest,
}

rt::derives!(StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest, base: StatsCollectorTest);

impl StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest {
    pub unsafe fn test_body(&self) {
        self.stats.notify_marking_started(CollectionType::Major, HeapMarkingType::Atomic, IsForcedGC::NotForced);
        self.fake_allocate(MIN_REPORTED_SIZE);
        expect_eq!(
            MIN_REPORTED_SIZE_STATIC.p(),
            Ptr::to(&mut self.stats.allocated_object_size()),
            usize,
            usize,
            c"kMinReportedSize",
            c"stats.allocated_object_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            114
        );
        self.stats.notify_marking_completed(MIN_REPORTED_SIZE);
        self.fake_allocate(MIN_REPORTED_SIZE);
        expect_eq!(
            Ptr::to(&mut (2 * MIN_REPORTED_SIZE)),
            Ptr::to(&mut self.stats.allocated_object_size()),
            usize,
            usize,
            c"2 * kMinReportedSize",
            c"stats.allocated_object_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            117
        );
        self.stats.notify_sweeping_completed(HeapSweepingType::Atomic);
        expect_eq_2!(
            Ptr::to(&mut (2 * MIN_REPORTED_SIZE)),
            Ptr::to(&mut self.stats.allocated_object_size()),
            usize,
            usize,
            c"2 * kMinReportedSize",
            c"stats.allocated_object_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            119
        );
    }
}

pub static STATS_COLLECTOR_TEST_ALLOCATED_OBJECT_SIZE_ALLOCATE_AFTER_MARKING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_allocated_object_size_allocate_after_marking_test_test_info() {
    *STATS_COLLECTOR_TEST_ALLOCATED_OBJECT_SIZE_ALLOCATE_AFTER_MARKING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StatsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocatedObjectSizeAllocateAfterMarking".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 109)).0), get_type_id_stats_collector_test(), SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 109), SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 109), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest>(TestFactoryImpl::<StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest>::new_stats_collector_test_allocated_object_size_allocate_after_marking_test())).0).release().cast())
    };
}

impl StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StatsCollectorTest::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(STATS_COLLECTOR_TEST_ALLOCATED_OBJECT_SIZE_ALLOCATE_AFTER_MARKING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StatsCollectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTestVtable {
    pub destroy: unsafe fn(*mut StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest),
    pub delete: unsafe fn(*mut StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest),
    pub set_up: unsafe fn(*mut StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest),
    pub tear_down: unsafe fn(*mut StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest),
    pub test_body: unsafe fn(*mut StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest),
    pub setup: unsafe fn(
        *mut StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATS_COLLECTOR_TEST_ALLOCATED_OBJECT_SIZE_ALLOCATE_AFTER_MARKING_TEST_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTestVtable {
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
pub struct MockAllocationObserver {
    pub base: StatsCollectorAllocationObserver,
    pub gmock01_allocated_object_size_increased_124: FunctionMocker,
    pub gmock01_allocated_object_size_decreased_125: FunctionMocker,
    pub gmock01_reset_allocated_object_size_126: FunctionMocker,
    pub gmock01_allocated_size_increased_127: FunctionMocker,
    pub gmock01_allocated_size_decreased_128: FunctionMocker,
}

rt::derives!(MockAllocationObserver, base: StatsCollectorAllocationObserver);

impl MockAllocationObserver {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<StatsCollectorAllocationObserver>().m() = StatsCollectorAllocationObserver::new();
        self.m().vptr = Ptr::new(rt::table!(MOCK_ALLOCATION_OBSERVER_VTABLE));
        self.gmock01_allocated_object_size_increased_124.construct_19();
        self.gmock01_allocated_object_size_decreased_125.construct_19();
        self.gmock01_reset_allocated_object_size_126.construct_19();
        self.gmock01_allocated_size_increased_127.construct_19();
        self.gmock01_allocated_size_decreased_128.construct_19();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MOCK_ALLOCATION_OBSERVER_VTABLE));
        self.gmock01_allocated_size_decreased_128
            .destroy::<TupleMatcher<Matcher<usize>>, tuple_1_3, function<*const __policy_storage, usize>>();
        self.gmock01_allocated_size_increased_127
            .destroy::<TupleMatcher<Matcher<usize>>, tuple_1_3, function<*const __policy_storage, usize>>();
        self.gmock01_reset_allocated_object_size_126
            .destroy::<TupleMatcher<Matcher<usize>>, tuple_1_3, function<*const __policy_storage, usize>>();
        self.gmock01_allocated_object_size_decreased_125
            .destroy::<TupleMatcher<Matcher<usize>>, tuple_1_3, function<*const __policy_storage, usize>>();
        self.gmock01_allocated_object_size_increased_124
            .destroy::<TupleMatcher<Matcher<usize>>, tuple_1_3, function<*const __policy_storage, usize>>();
    }

    #[inline]
    pub unsafe fn allocated_object_size_increased(&self, gmock_a0: usize) {
        self.gmock01_allocated_object_size_increased_124
            .set_owner_and_name(self.p().cast(), c"AllocatedObjectSizeIncreased".p());
        self.gmock01_allocated_object_size_increased_124.invoke::<_, _, usize>(gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_allocated_object_size_increased(
        &self,
        ret: Ptr<MockSpec<TupleMatcher<Matcher<usize>>>>,
        gmock_a0: Ptr<Matcher<usize>>,
    ) {
        self.gmock01_allocated_object_size_increased_124.register_owner(self.p().cast());
        self.gmock01_allocated_object_size_increased_124
            .with(ret, Ptr::to(&mut rt::scoped(<Matcher<usize>>::new_copy(gmock_a0)).0));
    }

    #[inline]
    pub unsafe fn allocated_object_size_decreased(&self, gmock_a0: usize) {
        self.gmock01_allocated_object_size_decreased_125
            .set_owner_and_name(self.p().cast(), c"AllocatedObjectSizeDecreased".p());
        self.gmock01_allocated_object_size_decreased_125.invoke::<_, _, usize>(gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_allocated_object_size_decreased(
        &self,
        ret: Ptr<MockSpec<TupleMatcher<Matcher<usize>>>>,
        gmock_a0: Ptr<Matcher<usize>>,
    ) {
        self.gmock01_allocated_object_size_decreased_125.register_owner(self.p().cast());
        self.gmock01_allocated_object_size_decreased_125
            .with(ret, Ptr::to(&mut rt::scoped(<Matcher<usize>>::new_copy(gmock_a0)).0));
    }

    #[inline]
    pub unsafe fn reset_allocated_object_size(&self, gmock_a0: usize) {
        self.gmock01_reset_allocated_object_size_126
            .set_owner_and_name(self.p().cast(), c"ResetAllocatedObjectSize".p());
        self.gmock01_reset_allocated_object_size_126.invoke::<_, _, usize>(gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_reset_allocated_object_size(
        &self,
        ret: Ptr<MockSpec<TupleMatcher<Matcher<usize>>>>,
        gmock_a0: Ptr<Matcher<usize>>,
    ) {
        self.gmock01_reset_allocated_object_size_126.register_owner(self.p().cast());
        self.gmock01_reset_allocated_object_size_126
            .with(ret, Ptr::to(&mut rt::scoped(<Matcher<usize>>::new_copy(gmock_a0)).0));
    }

    #[inline]
    pub unsafe fn allocated_size_increased(&self, gmock_a0: usize) {
        self.gmock01_allocated_size_increased_127.set_owner_and_name(self.p().cast(), c"AllocatedSizeIncreased".p());
        self.gmock01_allocated_size_increased_127.invoke::<_, _, usize>(gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_allocated_size_increased(
        &self,
        ret: Ptr<MockSpec<TupleMatcher<Matcher<usize>>>>,
        gmock_a0: Ptr<Matcher<usize>>,
    ) {
        self.gmock01_allocated_size_increased_127.register_owner(self.p().cast());
        self.gmock01_allocated_size_increased_127
            .with(ret, Ptr::to(&mut rt::scoped(<Matcher<usize>>::new_copy(gmock_a0)).0));
    }

    #[inline]
    pub unsafe fn allocated_size_decreased(&self, gmock_a0: usize) {
        self.gmock01_allocated_size_decreased_128.set_owner_and_name(self.p().cast(), c"AllocatedSizeDecreased".p());
        self.gmock01_allocated_size_decreased_128.invoke::<_, _, usize>(gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_allocated_size_decreased(
        &self,
        ret: Ptr<MockSpec<TupleMatcher<Matcher<usize>>>>,
        gmock_a0: Ptr<Matcher<usize>>,
    ) {
        self.gmock01_allocated_size_decreased_128.register_owner(self.p().cast());
        self.gmock01_allocated_size_decreased_128
            .with(ret, Ptr::to(&mut rt::scoped(<Matcher<usize>>::new_copy(gmock_a0)).0));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockAllocationObserverVtable {
    pub allocated_object_size_increased: unsafe fn(*mut MockAllocationObserver, usize),
    pub allocated_object_size_decreased: unsafe fn(*mut MockAllocationObserver, usize),
    pub reset_allocated_object_size: unsafe fn(*mut MockAllocationObserver, usize),
    pub allocated_size_increased: unsafe fn(*mut MockAllocationObserver, usize),
    pub allocated_size_decreased: unsafe fn(*mut MockAllocationObserver, usize),
}

impl rt::Destroy for MockAllocationObserver {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockAllocationObserver) { MockAllocationObserver::destroy(&*this) }
}

pub static MOCK_ALLOCATION_OBSERVER_VTABLE: rt::Const<(rt::VTable<MockAllocationObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MockAllocationObserverVtable {
            allocated_object_size_increased: |p0, p1| unsafe { (*p0).allocated_object_size_increased(p1) },
            allocated_object_size_decreased: |p0, p1| unsafe { (*p0).allocated_object_size_decreased(p1) },
            reset_allocated_object_size: |p0, p1| unsafe { (*p0).reset_allocated_object_size(p1) },
            allocated_size_increased: |p0, p1| unsafe { (*p0).allocated_size_increased(p1) },
            allocated_size_decreased: |p0, p1| unsafe { (*p0).allocated_size_decreased(p1) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestRegisterUnregisterObserverTest {
    pub base: StatsCollectorTest,
}

rt::derives!(StatsCollectorTestRegisterUnregisterObserverTest, base: StatsCollectorTest);

impl StatsCollectorTestRegisterUnregisterObserverTest {
    pub unsafe fn test_body(&self) {
        rt::object!(observer = MockAllocationObserver::construct());
        self.stats.register_observer(observer.cast());
        self.stats.unregister_observer(observer.cast());
    }
}

pub static STATS_COLLECTOR_TEST_REGISTER_UNREGISTER_OBSERVER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_register_unregister_observer_test_test_info() {
    *STATS_COLLECTOR_TEST_REGISTER_UNREGISTER_OBSERVER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StatsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"RegisterUnregisterObserver".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 131)).0), get_type_id_stats_collector_test(), SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 131), SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 131), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStatsCollectorTestRegisterUnregisterObserverTest>(TestFactoryImpl::<StatsCollectorTestRegisterUnregisterObserverTest>::new_stats_collector_test_register_unregister_observer_test())).0).release().cast())
    };
}

impl StatsCollectorTestRegisterUnregisterObserverTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StatsCollectorTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STATS_COLLECTOR_TEST_REGISTER_UNREGISTER_OBSERVER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StatsCollectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestRegisterUnregisterObserverTestVtable {
    pub destroy: unsafe fn(*mut StatsCollectorTestRegisterUnregisterObserverTest),
    pub delete: unsafe fn(*mut StatsCollectorTestRegisterUnregisterObserverTest),
    pub set_up: unsafe fn(*mut StatsCollectorTestRegisterUnregisterObserverTest),
    pub tear_down: unsafe fn(*mut StatsCollectorTestRegisterUnregisterObserverTest),
    pub test_body: unsafe fn(*mut StatsCollectorTestRegisterUnregisterObserverTest),
    pub setup: unsafe fn(*mut StatsCollectorTestRegisterUnregisterObserverTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATS_COLLECTOR_TEST_REGISTER_UNREGISTER_OBSERVER_TEST_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTestRegisterUnregisterObserverTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StatsCollectorTestRegisterUnregisterObserverTestVtable {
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
pub struct StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest {
    pub base: StatsCollectorTest,
}

rt::derives!(StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest, base: StatsCollectorTest);

impl StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest {
    pub unsafe fn test_body(&self) {
        rt::object!(observer = MockAllocationObserver::construct());
        self.stats.register_observer(observer.cast());
        {
            rt::temp!(t, Matcher<usize>);
            t.p().construct_from_value(MIN_REPORTED_SIZE);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<usize>>>);
            observer.gmock_allocated_object_size_increased(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1_3, function<*const __policy_storage, usize>>(
                    c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(),
                    140,
                    c"observer".p(),
                    c"AllocatedObjectSizeIncreased(kMinReportedSize)".p(),
                );
        }
        self.fake_allocate(MIN_REPORTED_SIZE);
        {
            rt::temp!(t, Matcher<usize>);
            t.p().construct_from_value(MIN_REPORTED_SIZE);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<usize>>>);
            observer.gmock_allocated_object_size_decreased(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1_3, function<*const __policy_storage, usize>>(
                    c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(),
                    142,
                    c"observer".p(),
                    c"AllocatedObjectSizeDecreased(kMinReportedSize)".p(),
                );
        }
        self.fake_free(MIN_REPORTED_SIZE);
        self.stats.unregister_observer(observer.cast());
    }
}

pub static STATS_COLLECTOR_TEST_OBSERVE_ALLOCATED_OBJECT_SIZE_INCREASE_AND_DECREASE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_observe_allocated_object_size_increase_and_decrease_test_test_info() {
    *STATS_COLLECTOR_TEST_OBSERVE_ALLOCATED_OBJECT_SIZE_INCREASE_AND_DECREASE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StatsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObserveAllocatedObjectSizeIncreaseAndDecrease".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 137)).0), get_type_id_stats_collector_test(), SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 137), SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 137), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest>(TestFactoryImpl::<StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest>::new_stats_collector_test_observe_allocated_object_size_increase_and_decrease_test())).0).release().cast())
    };
}

impl StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StatsCollectorTest::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(STATS_COLLECTOR_TEST_OBSERVE_ALLOCATED_OBJECT_SIZE_INCREASE_AND_DECREASE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StatsCollectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTestVtable {
    pub destroy: unsafe fn(*mut StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest),
    pub delete: unsafe fn(*mut StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest),
    pub set_up: unsafe fn(*mut StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest),
    pub tear_down: unsafe fn(*mut StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest),
    pub test_body: unsafe fn(*mut StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest),
    pub setup: unsafe fn(
        *mut StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATS_COLLECTOR_TEST_OBSERVE_ALLOCATED_OBJECT_SIZE_INCREASE_AND_DECREASE_TEST_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTestVtable {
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

pub unsafe fn fake_gc(stats: Ptr<StatsCollector>, marked_bytes: usize) {
    stats.notify_marking_started(CollectionType::Major, HeapMarkingType::Atomic, IsForcedGC::NotForced);
    stats.notify_marking_completed(marked_bytes);
    stats.notify_sweeping_completed(HeapSweepingType::Atomic);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestObserveResetAllocatedObjectSizeTest {
    pub base: StatsCollectorTest,
}

rt::derives!(StatsCollectorTestObserveResetAllocatedObjectSizeTest, base: StatsCollectorTest);

impl StatsCollectorTestObserveResetAllocatedObjectSizeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(observer = MockAllocationObserver::construct());
        self.stats.register_observer(observer.cast());
        {
            rt::temp!(t, Matcher<usize>);
            t.p().construct_from_value(MIN_REPORTED_SIZE);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<usize>>>);
            observer.gmock_allocated_object_size_increased(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1_3, function<*const __policy_storage, usize>>(
                    c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(),
                    162,
                    c"observer".p(),
                    c"AllocatedObjectSizeIncreased(kMinReportedSize)".p(),
                );
        }
        self.fake_allocate(MIN_REPORTED_SIZE);
        {
            rt::temp!(t, Matcher<usize>);
            t.p().construct_from_value(64);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<usize>>>);
            observer.gmock_reset_allocated_object_size(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1_3, function<*const __policy_storage, usize>>(
                    c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(),
                    164,
                    c"observer".p(),
                    c"ResetAllocatedObjectSize(64)".p(),
                );
        }
        fake_gc(self.stats.p(), 64);
        self.stats.unregister_observer(observer.cast());
    }
}

pub static STATS_COLLECTOR_TEST_OBSERVE_RESET_ALLOCATED_OBJECT_SIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_observe_reset_allocated_object_size_test_test_info() {
    *STATS_COLLECTOR_TEST_OBSERVE_RESET_ALLOCATED_OBJECT_SIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StatsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObserveResetAllocatedObjectSize".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 159)).0), get_type_id_stats_collector_test(), SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 159), SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 159), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStatsCollectorTestObserveResetAllocatedObjectSizeTest>(TestFactoryImpl::<StatsCollectorTestObserveResetAllocatedObjectSizeTest>::new_stats_collector_test_observe_reset_allocated_object_size_test())).0).release().cast())
    };
}

impl StatsCollectorTestObserveResetAllocatedObjectSizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StatsCollectorTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STATS_COLLECTOR_TEST_OBSERVE_RESET_ALLOCATED_OBJECT_SIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StatsCollectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestObserveResetAllocatedObjectSizeTestVtable {
    pub destroy: unsafe fn(*mut StatsCollectorTestObserveResetAllocatedObjectSizeTest),
    pub delete: unsafe fn(*mut StatsCollectorTestObserveResetAllocatedObjectSizeTest),
    pub set_up: unsafe fn(*mut StatsCollectorTestObserveResetAllocatedObjectSizeTest),
    pub tear_down: unsafe fn(*mut StatsCollectorTestObserveResetAllocatedObjectSizeTest),
    pub test_body: unsafe fn(*mut StatsCollectorTestObserveResetAllocatedObjectSizeTest),
    pub setup:
        unsafe fn(*mut StatsCollectorTestObserveResetAllocatedObjectSizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATS_COLLECTOR_TEST_OBSERVE_RESET_ALLOCATED_OBJECT_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTestObserveResetAllocatedObjectSizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StatsCollectorTestObserveResetAllocatedObjectSizeTestVtable {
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
pub struct StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest {
    pub base: StatsCollectorTest,
}

rt::derives!(StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest, base: StatsCollectorTest);

impl StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest {
    pub unsafe fn test_body(&self) {
        rt::object!(observer = MockAllocationObserver::construct());
        self.stats.register_observer(observer.cast());
        {
            rt::temp!(t, Matcher<usize>);
            t.p().construct_from_value(ALLOCATED_MEMORY_SIZE);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<usize>>>);
            observer.gmock_allocated_size_increased(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1_3, function<*const __policy_storage, usize>>(
                    c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(),
                    173,
                    c"observer".p(),
                    c"AllocatedSizeIncreased(kAllocatedMemorySize)".p(),
                );
        }
        self.stats.notify_allocated_memory(ALLOCATED_MEMORY_SIZE as isize);
        {
            rt::temp!(t, Matcher<usize>);
            t.p().construct_from_value(FREED_MEMORY_SIZE);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<usize>>>);
            observer.gmock_allocated_size_decreased(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1_3, function<*const __policy_storage, usize>>(
                    c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(),
                    176,
                    c"observer".p(),
                    c"AllocatedSizeDecreased(kFreedMemorySize)".p(),
                );
        }
        self.stats.notify_freed_memory(FREED_MEMORY_SIZE as isize);
        self.stats.unregister_observer(observer.cast());
    }
}

pub static STATS_COLLECTOR_TEST_OBSERVE_ALLOCATED_MEMORY_INCREASE_AND_DECREASE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_observe_allocated_memory_increase_and_decrease_test_test_info() {
    *STATS_COLLECTOR_TEST_OBSERVE_ALLOCATED_MEMORY_INCREASE_AND_DECREASE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StatsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObserveAllocatedMemoryIncreaseAndDecrease".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 169)).0), get_type_id_stats_collector_test(), SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 169), SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 169), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest>(TestFactoryImpl::<StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest>::new_stats_collector_test_observe_allocated_memory_increase_and_decrease_test())).0).release().cast())
    };
}

pub const ALLOCATED_MEMORY_SIZE: usize = 4096;

pub const FREED_MEMORY_SIZE: usize = 2048;

impl StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StatsCollectorTest::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(STATS_COLLECTOR_TEST_OBSERVE_ALLOCATED_MEMORY_INCREASE_AND_DECREASE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StatsCollectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTestVtable {
    pub destroy: unsafe fn(*mut StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest),
    pub delete: unsafe fn(*mut StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest),
    pub set_up: unsafe fn(*mut StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest),
    pub tear_down: unsafe fn(*mut StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest),
    pub test_body: unsafe fn(*mut StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest),
    pub setup: unsafe fn(
        *mut StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATS_COLLECTOR_TEST_OBSERVE_ALLOCATED_MEMORY_INCREASE_AND_DECREASE_TEST_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTestVtable {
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
pub struct AllocationObserverTriggeringGC {
    pub base: StatsCollectorAllocationObserver,
    /// // Mock out the rest to trigger warnings if used.
    pub gmock01_allocated_object_size_decreased_198: FunctionMocker,
    pub gmock01_reset_allocated_object_size_199: FunctionMocker,
    pub increase_call_count: usize,
    pub increased_size_bytes: usize,
    pub stats: Ptr<StatsCollector>,
    pub survival_ratio: f64,
}

rt::derives!(AllocationObserverTriggeringGC, base: StatsCollectorAllocationObserver);

impl AllocationObserverTriggeringGC {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.gmock01_reset_allocated_object_size_199
            .destroy::<TupleMatcher<Matcher<usize>>, tuple_1_3, function<*const __policy_storage, usize>>();
        self.gmock01_allocated_object_size_decreased_198
            .destroy::<TupleMatcher<Matcher<usize>>, tuple_1_3, function<*const __policy_storage, usize>>();
    }

    #[inline]
    pub unsafe fn construct(&self, stats: Ptr<StatsCollector>, survival_ratio: f64) {
        *self.p().cast::<StatsCollectorAllocationObserver>().m() = StatsCollectorAllocationObserver::new();
        self.m().vptr = Ptr::new(rt::table!(ALLOCATION_OBSERVER_TRIGGERING_GC_VTABLE));
        self.gmock01_allocated_object_size_decreased_198.construct_19();
        self.gmock01_reset_allocated_object_size_199.construct_19();
        self.m().increase_call_count = 0;
        self.m().increased_size_bytes = 0;
        self.m().stats = stats;
        self.m().survival_ratio = survival_ratio;
    }

    #[inline]
    pub unsafe fn allocated_object_size_increased(&self, bytes: usize) {
        self.m().increase_call_count = self.increase_call_count.wrapping_add(1);
        self.m().increased_size_bytes = self.increased_size_bytes.wrapping_add(bytes);
        if self.increase_call_count == 1 {
            fake_gc(self.stats, rt::f64_to_usize(bytes as f64 * self.survival_ratio));
        }
    }

    /// // Mock out the rest to trigger warnings if used.
    #[inline]
    pub unsafe fn allocated_object_size_decreased(&self, gmock_a0: usize) {
        // // Mock out the rest to trigger warnings if used.
        self.gmock01_allocated_object_size_decreased_198
            .set_owner_and_name(self.p().cast(), c"AllocatedObjectSizeDecreased".p());
        self.gmock01_allocated_object_size_decreased_198.invoke::<_, _, usize>(gmock_a0);
    }

    #[inline]
    pub unsafe fn reset_allocated_object_size(&self, gmock_a0: usize) {
        self.gmock01_reset_allocated_object_size_199
            .set_owner_and_name(self.p().cast(), c"ResetAllocatedObjectSize".p());
        self.gmock01_reset_allocated_object_size_199.invoke::<_, _, usize>(gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_reset_allocated_object_size(
        &self,
        ret: Ptr<MockSpec<TupleMatcher<Matcher<usize>>>>,
        gmock_a0: Ptr<Matcher<usize>>,
    ) {
        self.gmock01_reset_allocated_object_size_199.register_owner(self.p().cast());
        self.gmock01_reset_allocated_object_size_199
            .with(ret, Ptr::to(&mut rt::scoped(<Matcher<usize>>::new_copy(gmock_a0)).0));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTriggeringGCVtable {
    pub allocated_object_size_increased: unsafe fn(*mut AllocationObserverTriggeringGC, usize),
    pub allocated_object_size_decreased: unsafe fn(*mut AllocationObserverTriggeringGC, usize),
    pub reset_allocated_object_size: unsafe fn(*mut AllocationObserverTriggeringGC, usize),
    pub allocated_size_increased: unsafe fn(*mut AllocationObserverTriggeringGC, usize),
    pub allocated_size_decreased: unsafe fn(*mut AllocationObserverTriggeringGC, usize),
}

impl rt::Destroy for AllocationObserverTriggeringGC {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationObserverTriggeringGC) { AllocationObserverTriggeringGC::destroy(&*this) }
}

pub static ALLOCATION_OBSERVER_TRIGGERING_GC_VTABLE: rt::Const<(rt::VTable<AllocationObserverTriggeringGCVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AllocationObserverTriggeringGCVtable {
            allocated_object_size_increased: |p0, p1| unsafe { (*p0).allocated_object_size_increased(p1) },
            allocated_object_size_decreased: |p0, p1| unsafe { (*p0).allocated_object_size_decreased(p1) },
            reset_allocated_object_size: |p0, p1| unsafe { (*p0).reset_allocated_object_size(p1) },
            allocated_size_increased: |p0, p1| unsafe {
                Ptr::new(p0 as *mut StatsCollectorAllocationObserver).allocated_size_increased(p1)
            },
            allocated_size_decreased: |p0, p1| unsafe {
                Ptr::new(p0 as *mut StatsCollectorAllocationObserver).allocated_size_decreased(p1)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestObserverTriggersGCTest {
    pub base: StatsCollectorTest,
}

rt::derives!(StatsCollectorTestObserverTriggersGCTest, base: StatsCollectorTest);

impl StatsCollectorTestObserverTriggersGCTest {
    pub unsafe fn test_body(&self) {
        let survival_ratio: f64 = 0.5;
        rt::object!(gc_observer = AllocationObserverTriggeringGC::construct(self.stats.p(), survival_ratio));
        rt::object!(mock_observer = MockAllocationObserver::construct());
        // Internal detail: First registered observer is also notified first.
        self.stats.register_observer(gc_observer.cast());
        self.stats.register_observer(mock_observer.cast());
        // Both observers see the exact allocated object size byte count.
        {
            rt::temp!(t, Matcher<usize>);
            t.p().construct_from_value(rt::f64_to_usize(MIN_REPORTED_SIZE as f64 * survival_ratio));
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<usize>>>);
            mock_observer.gmock_reset_allocated_object_size(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1_3, function<*const __policy_storage, usize>>(
                    c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(),
                    219,
                    c"mock_observer".p(),
                    c"ResetAllocatedObjectSize(kMinReportedSize * kSurvivalRatio)".p(),
                );
        }
        {
            rt::temp!(t, Matcher<usize>);
            t.p().construct_from_value(rt::f64_to_usize(MIN_REPORTED_SIZE as f64 * survival_ratio));
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<usize>>>);
            gc_observer.gmock_reset_allocated_object_size(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1_3, function<*const __policy_storage, usize>>(
                    c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(),
                    221,
                    c"gc_observer".p(),
                    c"ResetAllocatedObjectSize(kMinReportedSize * kSurvivalRatio)".p(),
                );
        }
        // Since the GC clears counters, mock_observer should see an increase call
        // with a delta of zero bytes. This expectation makes use of the internal
        // detail that first registered observer triggers GC.
        {
            rt::temp!(t, Matcher<usize>);
            t.p().construct_from_value(0);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<usize>>>);
            mock_observer.gmock_allocated_object_size_increased(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1_3, function<*const __policy_storage, usize>>(
                    c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(),
                    226,
                    c"mock_observer".p(),
                    c"AllocatedObjectSizeIncreased(0)".p(),
                );
        }
        // Trigger scenario.
        self.fake_allocate(MIN_REPORTED_SIZE);
        expect_eq!(
            Ptr::to(&mut 1),
            gc_observer.increase_call_count.p(),
            u32,
            usize,
            c"1u",
            c"gc_observer.increase_call_count",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            231
        );
        expect_eq!(
            MIN_REPORTED_SIZE_STATIC.p(),
            gc_observer.increased_size_bytes.p(),
            usize,
            usize,
            c"kMinReportedSize",
            c"gc_observer.increased_size_bytes",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            232
        );
        self.stats.unregister_observer(gc_observer.cast());
        self.stats.unregister_observer(mock_observer.cast());
    }
}

pub static STATS_COLLECTOR_TEST_OBSERVER_TRIGGERS_GC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_observer_triggers_gc_test_test_info() {
    *STATS_COLLECTOR_TEST_OBSERVER_TRIGGERS_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StatsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObserverTriggersGC".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 209)).0), get_type_id_stats_collector_test(), SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 209), SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 209), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStatsCollectorTestObserverTriggersGCTest>(TestFactoryImpl::<StatsCollectorTestObserverTriggersGCTest>::new_stats_collector_test_observer_triggers_gc_test())).0).release().cast())
    };
}

impl StatsCollectorTestObserverTriggersGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StatsCollectorTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STATS_COLLECTOR_TEST_OBSERVER_TRIGGERS_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StatsCollectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestObserverTriggersGCTestVtable {
    pub destroy: unsafe fn(*mut StatsCollectorTestObserverTriggersGCTest),
    pub delete: unsafe fn(*mut StatsCollectorTestObserverTriggersGCTest),
    pub set_up: unsafe fn(*mut StatsCollectorTestObserverTriggersGCTest),
    pub tear_down: unsafe fn(*mut StatsCollectorTestObserverTriggersGCTest),
    pub test_body: unsafe fn(*mut StatsCollectorTestObserverTriggersGCTest),
    pub setup: unsafe fn(*mut StatsCollectorTestObserverTriggersGCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATS_COLLECTOR_TEST_OBSERVER_TRIGGERS_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTestObserverTriggersGCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StatsCollectorTestObserverTriggersGCTestVtable {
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
pub struct StatsCollectorTestAllocatedMemorySizeTest {
    pub base: StatsCollectorTest,
}

rt::derives!(StatsCollectorTestAllocatedMemorySizeTest, base: StatsCollectorTest);

impl StatsCollectorTestAllocatedMemorySizeTest {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.stats.allocated_memory_size()),
            u32,
            usize,
            c"0u",
            c"stats.allocated_memory_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            239
        );
        self.stats.notify_allocated_memory(1024);
        expect_eq!(
            Ptr::to(&mut 1024),
            Ptr::to(&mut self.stats.allocated_memory_size()),
            u32,
            usize,
            c"1024u",
            c"stats.allocated_memory_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            241
        );
        self.stats.notify_freed_memory(1024);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.stats.allocated_memory_size()),
            u32,
            usize,
            c"0u",
            c"stats.allocated_memory_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            243
        );
    }
}

pub static STATS_COLLECTOR_TEST_ALLOCATED_MEMORY_SIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_allocated_memory_size_test_test_info() {
    *STATS_COLLECTOR_TEST_ALLOCATED_MEMORY_SIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StatsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocatedMemorySize".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 238)).0), get_type_id_stats_collector_test(), SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 238), SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 238), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStatsCollectorTestAllocatedMemorySizeTest>(TestFactoryImpl::<StatsCollectorTestAllocatedMemorySizeTest>::new_stats_collector_test_allocated_memory_size_test())).0).release().cast())
    };
}

impl StatsCollectorTestAllocatedMemorySizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StatsCollectorTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STATS_COLLECTOR_TEST_ALLOCATED_MEMORY_SIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StatsCollectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestAllocatedMemorySizeTestVtable {
    pub destroy: unsafe fn(*mut StatsCollectorTestAllocatedMemorySizeTest),
    pub delete: unsafe fn(*mut StatsCollectorTestAllocatedMemorySizeTest),
    pub set_up: unsafe fn(*mut StatsCollectorTestAllocatedMemorySizeTest),
    pub tear_down: unsafe fn(*mut StatsCollectorTestAllocatedMemorySizeTest),
    pub test_body: unsafe fn(*mut StatsCollectorTestAllocatedMemorySizeTest),
    pub setup: unsafe fn(*mut StatsCollectorTestAllocatedMemorySizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATS_COLLECTOR_TEST_ALLOCATED_MEMORY_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTestAllocatedMemorySizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StatsCollectorTestAllocatedMemorySizeTestVtable {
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
pub struct StatsCollectorTestDiscardedMemorySizeTest {
    pub base: StatsCollectorTest,
}

rt::derives!(StatsCollectorTestDiscardedMemorySizeTest, base: StatsCollectorTest);

impl StatsCollectorTestDiscardedMemorySizeTest {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.stats.discarded_memory_size()),
            u32,
            usize,
            c"0u",
            c"stats.discarded_memory_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            247
        );
        self.stats.increment_discarded_memory(1024);
        expect_eq!(
            Ptr::to(&mut 1024),
            Ptr::to(&mut self.stats.discarded_memory_size()),
            u32,
            usize,
            c"1024u",
            c"stats.discarded_memory_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            249
        );
        self.stats.decrement_discarded_memory(1024);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.stats.discarded_memory_size()),
            u32,
            usize,
            c"0u",
            c"stats.discarded_memory_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            251
        );
    }
}

pub static STATS_COLLECTOR_TEST_DISCARDED_MEMORY_SIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_discarded_memory_size_test_test_info() {
    *STATS_COLLECTOR_TEST_DISCARDED_MEMORY_SIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StatsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DiscardedMemorySize".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 246)).0), get_type_id_stats_collector_test(), SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 246), SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 246), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStatsCollectorTestDiscardedMemorySizeTest>(TestFactoryImpl::<StatsCollectorTestDiscardedMemorySizeTest>::new_stats_collector_test_discarded_memory_size_test())).0).release().cast())
    };
}

impl StatsCollectorTestDiscardedMemorySizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StatsCollectorTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STATS_COLLECTOR_TEST_DISCARDED_MEMORY_SIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StatsCollectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestDiscardedMemorySizeTestVtable {
    pub destroy: unsafe fn(*mut StatsCollectorTestDiscardedMemorySizeTest),
    pub delete: unsafe fn(*mut StatsCollectorTestDiscardedMemorySizeTest),
    pub set_up: unsafe fn(*mut StatsCollectorTestDiscardedMemorySizeTest),
    pub tear_down: unsafe fn(*mut StatsCollectorTestDiscardedMemorySizeTest),
    pub test_body: unsafe fn(*mut StatsCollectorTestDiscardedMemorySizeTest),
    pub setup: unsafe fn(*mut StatsCollectorTestDiscardedMemorySizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATS_COLLECTOR_TEST_DISCARDED_MEMORY_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTestDiscardedMemorySizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StatsCollectorTestDiscardedMemorySizeTestVtable {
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
pub struct StatsCollectorTestResidentMemorySizeWithoutDiscardedTest {
    pub base: StatsCollectorTest,
}

rt::derives!(StatsCollectorTestResidentMemorySizeWithoutDiscardedTest, base: StatsCollectorTest);

impl StatsCollectorTestResidentMemorySizeWithoutDiscardedTest {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.stats.resident_memory_size()),
            u32,
            usize,
            c"0u",
            c"stats.resident_memory_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            255
        );
        self.stats.notify_allocated_memory(1024);
        expect_eq!(
            Ptr::to(&mut 1024),
            Ptr::to(&mut self.stats.resident_memory_size()),
            u32,
            usize,
            c"1024u",
            c"stats.resident_memory_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            257
        );
        self.stats.notify_freed_memory(1024);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.stats.resident_memory_size()),
            u32,
            usize,
            c"0u",
            c"stats.resident_memory_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            259
        );
    }
}

pub static STATS_COLLECTOR_TEST_RESIDENT_MEMORY_SIZE_WITHOUT_DISCARDED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_resident_memory_size_without_discarded_test_test_info() {
    *STATS_COLLECTOR_TEST_RESIDENT_MEMORY_SIZE_WITHOUT_DISCARDED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StatsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ResidentMemorySizeWithoutDiscarded".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 254)).0), get_type_id_stats_collector_test(), SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 254), SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 254), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStatsCollectorTestResidentMemorySizeWithoutDiscardedTest>(TestFactoryImpl::<StatsCollectorTestResidentMemorySizeWithoutDiscardedTest>::new_stats_collector_test_resident_memory_size_without_discarded_test())).0).release().cast())
    };
}

impl StatsCollectorTestResidentMemorySizeWithoutDiscardedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StatsCollectorTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STATS_COLLECTOR_TEST_RESIDENT_MEMORY_SIZE_WITHOUT_DISCARDED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StatsCollectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestResidentMemorySizeWithoutDiscardedTestVtable {
    pub destroy: unsafe fn(*mut StatsCollectorTestResidentMemorySizeWithoutDiscardedTest),
    pub delete: unsafe fn(*mut StatsCollectorTestResidentMemorySizeWithoutDiscardedTest),
    pub set_up: unsafe fn(*mut StatsCollectorTestResidentMemorySizeWithoutDiscardedTest),
    pub tear_down: unsafe fn(*mut StatsCollectorTestResidentMemorySizeWithoutDiscardedTest),
    pub test_body: unsafe fn(*mut StatsCollectorTestResidentMemorySizeWithoutDiscardedTest),
    pub setup:
        unsafe fn(*mut StatsCollectorTestResidentMemorySizeWithoutDiscardedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATS_COLLECTOR_TEST_RESIDENT_MEMORY_SIZE_WITHOUT_DISCARDED_TEST_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTestResidentMemorySizeWithoutDiscardedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StatsCollectorTestResidentMemorySizeWithoutDiscardedTestVtable {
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
pub struct StatsCollectorTestResidentMemorySizeWithDiscardedTest {
    pub base: StatsCollectorTest,
}

rt::derives!(StatsCollectorTestResidentMemorySizeWithDiscardedTest, base: StatsCollectorTest);

impl StatsCollectorTestResidentMemorySizeWithDiscardedTest {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.stats.resident_memory_size()),
            u32,
            usize,
            c"0u",
            c"stats.resident_memory_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            263
        );
        self.stats.notify_allocated_memory(8192);
        expect_eq!(
            Ptr::to(&mut 8192),
            Ptr::to(&mut self.stats.resident_memory_size()),
            u32,
            usize,
            c"8192u",
            c"stats.resident_memory_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            265
        );
        self.stats.increment_discarded_memory(4096);
        expect_eq!(
            Ptr::to(&mut 4096),
            Ptr::to(&mut self.stats.resident_memory_size()),
            u32,
            usize,
            c"4096u",
            c"stats.resident_memory_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            267
        );
        self.stats.decrement_discarded_memory(4096);
        expect_eq!(
            Ptr::to(&mut 8192),
            Ptr::to(&mut self.stats.resident_memory_size()),
            u32,
            usize,
            c"8192u",
            c"stats.resident_memory_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            269
        );
        self.stats.notify_freed_memory(8192);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.stats.resident_memory_size()),
            u32,
            usize,
            c"0u",
            c"stats.resident_memory_size()",
            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc",
            271
        );
    }
}

pub static STATS_COLLECTOR_TEST_RESIDENT_MEMORY_SIZE_WITH_DISCARDED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_resident_memory_size_with_discarded_test_test_info() {
    *STATS_COLLECTOR_TEST_RESIDENT_MEMORY_SIZE_WITH_DISCARDED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StatsCollectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ResidentMemorySizeWithDiscarded".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 262)).0), get_type_id_stats_collector_test(), SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 262), SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".p(), 262), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStatsCollectorTestResidentMemorySizeWithDiscardedTest>(TestFactoryImpl::<StatsCollectorTestResidentMemorySizeWithDiscardedTest>::new_stats_collector_test_resident_memory_size_with_discarded_test())).0).release().cast())
    };
}

impl StatsCollectorTestResidentMemorySizeWithDiscardedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        StatsCollectorTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STATS_COLLECTOR_TEST_RESIDENT_MEMORY_SIZE_WITH_DISCARDED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { StatsCollectorTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestResidentMemorySizeWithDiscardedTestVtable {
    pub destroy: unsafe fn(*mut StatsCollectorTestResidentMemorySizeWithDiscardedTest),
    pub delete: unsafe fn(*mut StatsCollectorTestResidentMemorySizeWithDiscardedTest),
    pub set_up: unsafe fn(*mut StatsCollectorTestResidentMemorySizeWithDiscardedTest),
    pub tear_down: unsafe fn(*mut StatsCollectorTestResidentMemorySizeWithDiscardedTest),
    pub test_body: unsafe fn(*mut StatsCollectorTestResidentMemorySizeWithDiscardedTest),
    pub setup:
        unsafe fn(*mut StatsCollectorTestResidentMemorySizeWithDiscardedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATS_COLLECTOR_TEST_RESIDENT_MEMORY_SIZE_WITH_DISCARDED_TEST_VTABLE: rt::Const<(
    rt::VTable<StatsCollectorTestResidentMemorySizeWithDiscardedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StatsCollectorTestResidentMemorySizeWithDiscardedTestVtable {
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
