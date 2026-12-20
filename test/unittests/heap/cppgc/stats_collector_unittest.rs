// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/stats-collector-unittest.cc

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
use crate::lib::string::basic_string;
use crate::lib::tuple::tuple;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, IsForcedGC};
use crate::src::heap::cppgc_internal::stats_collector::{
    ALLOCATION_THRESHOLD_BYTES_STATIC, StatsCollector, StatsCollectorAllocationObserver,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_usize_usize, cmp_helper_lt_usize_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_stats_collector_test;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    FunctionMocker, MockSpec_6, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub const NO_MARKED_BYTES: usize = 0;

pub const MIN_REPORTED_SIZE: usize = StatsCollector::ALLOCATION_THRESHOLD_BYTES;

pub static MIN_REPORTED_SIZE_STATIC: rt::Const<usize> = rt::Const::new(MIN_REPORTED_SIZE);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTest {
    pub base: Test,
    pub stats: StatsCollector,
}

impl StatsCollectorTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const STATS_COLLECTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        StatsCollector::destroy(&raw mut (*this).stats);
        Test::destroy(this as *mut Test);
    }
}

pub static NO_PLATFORM: rt::Const<*mut Platform> = rt::Const::new(std::ptr::null_mut::<Platform>());

impl StatsCollectorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const STATS_COLLECTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        StatsCollector::construct(&raw mut (*this).stats, *NO_PLATFORM.p());
    }

    #[inline]
    pub unsafe fn fake_allocate(this: *mut Self, bytes: usize) {
        StatsCollector::notify_allocation(&raw mut (*this).stats, bytes);
        StatsCollector::notify_safe_point_for_conservative_collection(&raw mut (*this).stats);
    }

    #[inline]
    pub unsafe fn fake_free(this: *mut Self, bytes: usize) {
        StatsCollector::notify_explicit_free(&raw mut (*this).stats, bytes);
        StatsCollector::notify_safe_point_for_conservative_collection(&raw mut (*this).stats);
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
        type_info: std::ptr::null(),
        slots: StatsCollectorTestVtable {
            destroy: StatsCollectorTest::destroy,
            delete: |p0| unsafe {
                StatsCollectorTest::destroy(p0);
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
pub struct StatsCollectorTestNoMarkedBytesTest {
    pub base: StatsCollectorTest,
}

impl StatsCollectorTestNoMarkedBytesTest {
    pub unsafe fn test_body(this: *mut Self) {
        StatsCollector::notify_marking_started(
            &raw mut (*this).base.stats,
            CollectionType::Major,
            HeapMarkingType::Atomic,
            IsForcedGC::NotForced,
        );
        StatsCollector::notify_marking_completed(&raw mut (*this).base.stats, NO_MARKED_BYTES);
        StatsCollector::notify_sweeping_completed(&raw mut (*this).base.stats, HeapSweepingType::Atomic);
        let event = *StatsCollector::get_previous_event_for_testing(&raw const (*this).base.stats);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"event.marked_bytes".as_ptr(),
                &0,
                &raw const event.marked_bytes,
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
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
        rt::temp!(t_4, UniquePtrStatsCollectorTestNoMarkedBytesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NoMarkedBytes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    40,
                );
                t_2.live()
            },
            get_type_id_stats_collector_test(),
            SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                40,
            ),
            SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                40,
            ),
            UniquePtrStatsCollectorTestNoMarkedBytesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StatsCollectorTestNoMarkedBytesTest>>(TestFactoryImplVtable::<StatsCollectorTestNoMarkedBytesTest>::new_stats_collector_test_no_marked_bytes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTestNoMarkedBytesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StatsCollectorTest::construct(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const STATS_COLLECTOR_TEST_NO_MARKED_BYTES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StatsCollectorTest::destroy(this as *mut StatsCollectorTest); }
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
    type_info: std::ptr::null(),
    slots: StatsCollectorTestNoMarkedBytesTestVtable {
        destroy: StatsCollectorTestNoMarkedBytesTest::destroy,
        delete: |p0| unsafe {
            StatsCollectorTestNoMarkedBytesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StatsCollectorTestNoMarkedBytesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestEventPrevGCMarkedObjectSizeTest {
    pub base: StatsCollectorTest,
}

impl StatsCollectorTestEventPrevGCMarkedObjectSizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        StatsCollector::notify_marking_started(
            &raw mut (*this).base.stats,
            CollectionType::Major,
            HeapMarkingType::Atomic,
            IsForcedGC::NotForced,
        );
        StatsCollector::notify_marking_completed(&raw mut (*this).base.stats, 1024);
        StatsCollector::notify_sweeping_completed(&raw mut (*this).base.stats, HeapSweepingType::Atomic);
        let event = *StatsCollector::get_previous_event_for_testing(&raw const (*this).base.stats);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1024u".as_ptr(),
                c"event.marked_bytes".as_ptr(),
                &1024,
                &raw const event.marked_bytes,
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STATS_COLLECTOR_TEST_EVENT_PREV_GC_MARKED_OBJECT_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_event_prev_gc_marked_object_size_test_test_info() {
    *STATS_COLLECTOR_TEST_EVENT_PREV_GC_MARKED_OBJECT_SIZE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStatsCollectorTestEventPrevGCMarkedObjectSizeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EventPrevGCMarkedObjectSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    50,
                );
                t_2.live()
            },
            get_type_id_stats_collector_test(),
            SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                50,
            ),
            SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                50,
            ),
            UniquePtrStatsCollectorTestEventPrevGCMarkedObjectSizeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StatsCollectorTestEventPrevGCMarkedObjectSizeTest>>(TestFactoryImplVtable::<StatsCollectorTestEventPrevGCMarkedObjectSizeTest>::new_stats_collector_test_event_prev_gc_marked_object_size_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTestEventPrevGCMarkedObjectSizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StatsCollectorTest::construct(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const STATS_COLLECTOR_TEST_EVENT_PREV_GC_MARKED_OBJECT_SIZE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StatsCollectorTest::destroy(this as *mut StatsCollectorTest); }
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
    type_info: std::ptr::null(),
    slots: StatsCollectorTestEventPrevGCMarkedObjectSizeTestVtable {
        destroy: StatsCollectorTestEventPrevGCMarkedObjectSizeTest::destroy,
        delete: |p0| unsafe {
            StatsCollectorTestEventPrevGCMarkedObjectSizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StatsCollectorTestEventPrevGCMarkedObjectSizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest {
    pub base: StatsCollectorTest,
}

impl StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object_size: usize = 17;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_usize_usize(
                &raw mut gtest_ar,
                c"kObjectSize".as_ptr(),
                c"StatsCollector::kAllocationThresholdBytes".as_ptr(),
                &raw const object_size,
                ALLOCATION_THRESHOLD_BYTES_STATIC.p(),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        StatsCollectorTest::fake_allocate(this as *mut StatsCollectorTest, object_size);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                &0,
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STATS_COLLECTOR_TEST_ALLOCATION_NO_REPORT_BELOW_ALLOCATION_THRESHOLD_BYTES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_allocation_no_report_below_allocation_threshold_bytes_test_test_info() {
    *STATS_COLLECTOR_TEST_ALLOCATION_NO_REPORT_BELOW_ALLOCATION_THRESHOLD_BYTES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocationNoReportBelowAllocationThresholdBytes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    60,
                );
                t_2.live()
            },
            get_type_id_stats_collector_test(),
            SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                60,
            ),
            SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                60,
            ),
            UniquePtrStatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest>>(TestFactoryImplVtable::<StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest>::new_stats_collector_test_allocation_no_report_below_allocation_threshold_bytes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StatsCollectorTest::construct(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const STATS_COLLECTOR_TEST_ALLOCATION_NO_REPORT_BELOW_ALLOCATION_THRESHOLD_BYTES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StatsCollectorTest::destroy(this as *mut StatsCollectorTest); }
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
    type_info: std::ptr::null(),
    slots: StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTestVtable {
        destroy: StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest::destroy,
        delete: |p0| unsafe {
            StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StatsCollectorTestAllocationNoReportBelowAllocationThresholdBytesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest {
    pub base: StatsCollectorTest,
}

impl StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object_size = StatsCollector::ALLOCATION_THRESHOLD_BYTES;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_usize_usize(
                &raw mut gtest_ar,
                c"kObjectSize".as_ptr(),
                c"StatsCollector::kAllocationThresholdBytes".as_ptr(),
                &raw const object_size,
                ALLOCATION_THRESHOLD_BYTES_STATIC.p(),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        StatsCollectorTest::fake_allocate(this as *mut StatsCollectorTest, object_size);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kObjectSize".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                &raw const object_size,
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STATS_COLLECTOR_TEST_ALLLOCATION_REPORT_ABOVE_ALLOCATION_THRESHOLD_BYTES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_alllocation_report_above_allocation_threshold_bytes_test_test_info() {
    *STATS_COLLECTOR_TEST_ALLLOCATION_REPORT_ABOVE_ALLOCATION_THRESHOLD_BYTES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AlllocationReportAboveAllocationThresholdBytes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    67,
                );
                t_2.live()
            },
            get_type_id_stats_collector_test(),
            SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                67,
            ),
            SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                67,
            ),
            UniquePtrStatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest>>(TestFactoryImplVtable::<StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest>::new_stats_collector_test_alllocation_report_above_allocation_threshold_bytes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StatsCollectorTest::construct(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const STATS_COLLECTOR_TEST_ALLLOCATION_REPORT_ABOVE_ALLOCATION_THRESHOLD_BYTES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StatsCollectorTest::destroy(this as *mut StatsCollectorTest); }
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
    type_info: std::ptr::null(),
    slots: StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTestVtable {
        destroy: StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest::destroy,
        delete: |p0| unsafe {
            StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StatsCollectorTestAlllocationReportAboveAllocationThresholdBytesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestInitialAllocatedObjectSizeTest {
    pub base: StatsCollectorTest,
}

impl StatsCollectorTestInitialAllocatedObjectSizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        StatsCollector::notify_marking_started(
            &raw mut (*this).base.stats,
            CollectionType::Major,
            HeapMarkingType::Atomic,
            IsForcedGC::NotForced,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                &0,
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        StatsCollector::notify_marking_completed(&raw mut (*this).base.stats, NO_MARKED_BYTES);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                &0,
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        StatsCollector::notify_sweeping_completed(&raw mut (*this).base.stats, HeapSweepingType::Atomic);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                &0,
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STATS_COLLECTOR_TEST_INITIAL_ALLOCATED_OBJECT_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_initial_allocated_object_size_test_test_info() {
    *STATS_COLLECTOR_TEST_INITIAL_ALLOCATED_OBJECT_SIZE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStatsCollectorTestInitialAllocatedObjectSizeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InitialAllocatedObjectSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    74,
                );
                t_2.live()
            },
            get_type_id_stats_collector_test(),
            SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                74,
            ),
            SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                74,
            ),
            UniquePtrStatsCollectorTestInitialAllocatedObjectSizeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StatsCollectorTestInitialAllocatedObjectSizeTest>>(TestFactoryImplVtable::<StatsCollectorTestInitialAllocatedObjectSizeTest>::new_stats_collector_test_initial_allocated_object_size_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTestInitialAllocatedObjectSizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StatsCollectorTest::construct(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const STATS_COLLECTOR_TEST_INITIAL_ALLOCATED_OBJECT_SIZE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StatsCollectorTest::destroy(this as *mut StatsCollectorTest); }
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
    type_info: std::ptr::null(),
    slots: StatsCollectorTestInitialAllocatedObjectSizeTestVtable {
        destroy: StatsCollectorTestInitialAllocatedObjectSizeTest::destroy,
        delete: |p0| unsafe {
            StatsCollectorTestInitialAllocatedObjectSizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StatsCollectorTestInitialAllocatedObjectSizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestAllocatedObjectSizeTest {
    pub base: StatsCollectorTest,
}

impl StatsCollectorTestAllocatedObjectSizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        StatsCollector::notify_marking_started(
            &raw mut (*this).base.stats,
            CollectionType::Major,
            HeapMarkingType::Atomic,
            IsForcedGC::NotForced,
        );
        StatsCollectorTest::fake_allocate(this as *mut StatsCollectorTest, MIN_REPORTED_SIZE);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kMinReportedSize".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                MIN_REPORTED_SIZE_STATIC.p(),
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        StatsCollector::notify_marking_completed(&raw mut (*this).base.stats, MIN_REPORTED_SIZE);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kMinReportedSize".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                MIN_REPORTED_SIZE_STATIC.p(),
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        92,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        StatsCollector::notify_sweeping_completed(&raw mut (*this).base.stats, HeapSweepingType::Atomic);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kMinReportedSize".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                MIN_REPORTED_SIZE_STATIC.p(),
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STATS_COLLECTOR_TEST_ALLOCATED_OBJECT_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_allocated_object_size_test_test_info() {
    *STATS_COLLECTOR_TEST_ALLOCATED_OBJECT_SIZE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStatsCollectorTestAllocatedObjectSizeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocatedObjectSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    85,
                );
                t_2.live()
            },
            get_type_id_stats_collector_test(),
            SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                85,
            ),
            UniquePtrStatsCollectorTestAllocatedObjectSizeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StatsCollectorTestAllocatedObjectSizeTest>>(TestFactoryImplVtable::<StatsCollectorTestAllocatedObjectSizeTest>::new_stats_collector_test_allocated_object_size_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTestAllocatedObjectSizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StatsCollectorTest::construct(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const STATS_COLLECTOR_TEST_ALLOCATED_OBJECT_SIZE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StatsCollectorTest::destroy(this as *mut StatsCollectorTest); }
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
    type_info: std::ptr::null(),
    slots: StatsCollectorTestAllocatedObjectSizeTestVtable {
        destroy: StatsCollectorTestAllocatedObjectSizeTest::destroy,
        delete: |p0| unsafe {
            StatsCollectorTestAllocatedObjectSizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StatsCollectorTestAllocatedObjectSizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest {
    pub base: StatsCollectorTest,
}

impl StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest {
    pub unsafe fn test_body(this: *mut Self) {
        StatsCollector::notify_marking_started(
            &raw mut (*this).base.stats,
            CollectionType::Major,
            HeapMarkingType::Atomic,
            IsForcedGC::NotForced,
        );
        StatsCollectorTest::fake_allocate(this as *mut StatsCollectorTest, MIN_REPORTED_SIZE);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kMinReportedSize".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                MIN_REPORTED_SIZE_STATIC.p(),
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        StatsCollector::notify_marking_completed(&raw mut (*this).base.stats, NO_MARKED_BYTES);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                &0,
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        StatsCollector::notify_sweeping_completed(&raw mut (*this).base.stats, HeapSweepingType::Atomic);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                &0,
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STATS_COLLECTOR_TEST_ALLOCATED_OBJECT_SIZE_NO_MARKED_BYTES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_allocated_object_size_no_marked_bytes_test_test_info() {
    *STATS_COLLECTOR_TEST_ALLOCATED_OBJECT_SIZE_NO_MARKED_BYTES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocatedObjectSizeNoMarkedBytes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            get_type_id_stats_collector_test(),
            SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                97,
            ),
            UniquePtrStatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest>>(TestFactoryImplVtable::<StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest>::new_stats_collector_test_allocated_object_size_no_marked_bytes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StatsCollectorTest::construct(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const STATS_COLLECTOR_TEST_ALLOCATED_OBJECT_SIZE_NO_MARKED_BYTES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StatsCollectorTest::destroy(this as *mut StatsCollectorTest); }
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
    type_info: std::ptr::null(),
    slots: StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTestVtable {
        destroy: StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest::destroy,
        delete: |p0| unsafe {
            StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StatsCollectorTestAllocatedObjectSizeNoMarkedBytesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest {
    pub base: StatsCollectorTest,
}

impl StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest {
    pub unsafe fn test_body(this: *mut Self) {
        StatsCollector::notify_marking_started(
            &raw mut (*this).base.stats,
            CollectionType::Major,
            HeapMarkingType::Atomic,
            IsForcedGC::NotForced,
        );
        StatsCollectorTest::fake_allocate(this as *mut StatsCollectorTest, MIN_REPORTED_SIZE);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kMinReportedSize".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                MIN_REPORTED_SIZE_STATIC.p(),
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        114,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        StatsCollector::notify_marking_completed(&raw mut (*this).base.stats, MIN_REPORTED_SIZE);
        StatsCollectorTest::fake_allocate(this as *mut StatsCollectorTest, MIN_REPORTED_SIZE);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"2 * kMinReportedSize".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                &(2 * MIN_REPORTED_SIZE),
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        StatsCollector::notify_sweeping_completed(&raw mut (*this).base.stats, HeapSweepingType::Atomic);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"2 * kMinReportedSize".as_ptr(),
                c"stats.allocated_object_size()".as_ptr(),
                &(2 * MIN_REPORTED_SIZE),
                &StatsCollector::allocated_object_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STATS_COLLECTOR_TEST_ALLOCATED_OBJECT_SIZE_ALLOCATE_AFTER_MARKING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_allocated_object_size_allocate_after_marking_test_test_info() {
    *STATS_COLLECTOR_TEST_ALLOCATED_OBJECT_SIZE_ALLOCATE_AFTER_MARKING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocatedObjectSizeAllocateAfterMarking".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            get_type_id_stats_collector_test(),
            SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                109,
            ),
            UniquePtrStatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest>>(TestFactoryImplVtable::<StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest>::new_stats_collector_test_allocated_object_size_allocate_after_marking_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StatsCollectorTest::construct(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const STATS_COLLECTOR_TEST_ALLOCATED_OBJECT_SIZE_ALLOCATE_AFTER_MARKING_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StatsCollectorTest::destroy(this as *mut StatsCollectorTest); }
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
    type_info: std::ptr::null(),
    slots: StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTestVtable {
        destroy: StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest::destroy,
        delete: |p0| unsafe {
            StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StatsCollectorTestAllocatedObjectSizeAllocateAfterMarkingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl MockAllocationObserver {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut StatsCollectorAllocationObserver) = StatsCollectorAllocationObserver::new();
        (*this).base.vptr = &raw const MOCK_ALLOCATION_OBSERVER_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::construct_19(&raw mut (*this).gmock01_allocated_object_size_increased_124);
        FunctionMocker::construct_19(&raw mut (*this).gmock01_allocated_object_size_decreased_125);
        FunctionMocker::construct_19(&raw mut (*this).gmock01_reset_allocated_object_size_126);
        FunctionMocker::construct_19(&raw mut (*this).gmock01_allocated_size_increased_127);
        FunctionMocker::construct_19(&raw mut (*this).gmock01_allocated_size_decreased_128);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MOCK_ALLOCATION_OBSERVER_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::destroy_19(&raw mut (*this).gmock01_allocated_size_decreased_128);
        FunctionMocker::destroy_19(&raw mut (*this).gmock01_allocated_size_increased_127);
        FunctionMocker::destroy_19(&raw mut (*this).gmock01_reset_allocated_object_size_126);
        FunctionMocker::destroy_19(&raw mut (*this).gmock01_allocated_object_size_decreased_125);
        FunctionMocker::destroy_19(&raw mut (*this).gmock01_allocated_object_size_increased_124);
    }

    #[inline]
    pub unsafe fn allocated_object_size_increased(this: *mut Self, gmock_a0: usize) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock01_allocated_object_size_increased_124.base,
            this as *const rt::c_void,
            c"AllocatedObjectSizeIncreased".as_ptr(),
        );
        FunctionMocker::invoke::<usize>(&raw mut (*this).gmock01_allocated_object_size_increased_124, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_allocated_object_size_increased(
        ret: *mut MockSpec_6,
        this: *mut Self,
        gmock_a0: *const Matcher<usize>,
    ) {
        UntypedFunctionMockerBase::register_owner(
            &raw mut (*this).gmock01_allocated_object_size_increased_124.base,
            this as *const rt::c_void,
        );
        FunctionMocker::with::<usize>(
            ret,
            &raw mut (*this).gmock01_allocated_object_size_increased_124,
            &mut rt::scoped(<Matcher<usize>>::new_copy(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn allocated_object_size_decreased(this: *mut Self, gmock_a0: usize) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock01_allocated_object_size_decreased_125.base,
            this as *const rt::c_void,
            c"AllocatedObjectSizeDecreased".as_ptr(),
        );
        FunctionMocker::invoke::<usize>(&raw mut (*this).gmock01_allocated_object_size_decreased_125, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_allocated_object_size_decreased(
        ret: *mut MockSpec_6,
        this: *mut Self,
        gmock_a0: *const Matcher<usize>,
    ) {
        UntypedFunctionMockerBase::register_owner(
            &raw mut (*this).gmock01_allocated_object_size_decreased_125.base,
            this as *const rt::c_void,
        );
        FunctionMocker::with::<usize>(
            ret,
            &raw mut (*this).gmock01_allocated_object_size_decreased_125,
            &mut rt::scoped(<Matcher<usize>>::new_copy(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn reset_allocated_object_size(this: *mut Self, gmock_a0: usize) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock01_reset_allocated_object_size_126.base,
            this as *const rt::c_void,
            c"ResetAllocatedObjectSize".as_ptr(),
        );
        FunctionMocker::invoke::<usize>(&raw mut (*this).gmock01_reset_allocated_object_size_126, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_reset_allocated_object_size(
        ret: *mut MockSpec_6,
        this: *mut Self,
        gmock_a0: *const Matcher<usize>,
    ) {
        UntypedFunctionMockerBase::register_owner(
            &raw mut (*this).gmock01_reset_allocated_object_size_126.base,
            this as *const rt::c_void,
        );
        FunctionMocker::with::<usize>(
            ret,
            &raw mut (*this).gmock01_reset_allocated_object_size_126,
            &mut rt::scoped(<Matcher<usize>>::new_copy(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn allocated_size_increased(this: *mut Self, gmock_a0: usize) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock01_allocated_size_increased_127.base,
            this as *const rt::c_void,
            c"AllocatedSizeIncreased".as_ptr(),
        );
        FunctionMocker::invoke::<usize>(&raw mut (*this).gmock01_allocated_size_increased_127, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_allocated_size_increased(
        ret: *mut MockSpec_6,
        this: *mut Self,
        gmock_a0: *const Matcher<usize>,
    ) {
        UntypedFunctionMockerBase::register_owner(
            &raw mut (*this).gmock01_allocated_size_increased_127.base,
            this as *const rt::c_void,
        );
        FunctionMocker::with::<usize>(
            ret,
            &raw mut (*this).gmock01_allocated_size_increased_127,
            &mut rt::scoped(<Matcher<usize>>::new_copy(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn allocated_size_decreased(this: *mut Self, gmock_a0: usize) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock01_allocated_size_decreased_128.base,
            this as *const rt::c_void,
            c"AllocatedSizeDecreased".as_ptr(),
        );
        FunctionMocker::invoke::<usize>(&raw mut (*this).gmock01_allocated_size_decreased_128, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_allocated_size_decreased(
        ret: *mut MockSpec_6,
        this: *mut Self,
        gmock_a0: *const Matcher<usize>,
    ) {
        UntypedFunctionMockerBase::register_owner(
            &raw mut (*this).gmock01_allocated_size_decreased_128.base,
            this as *const rt::c_void,
        );
        FunctionMocker::with::<usize>(
            ret,
            &raw mut (*this).gmock01_allocated_size_decreased_128,
            &mut rt::scoped(<Matcher<usize>>::new_copy(gmock_a0)).0,
        );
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
    unsafe fn destroy(this: *mut MockAllocationObserver) { MockAllocationObserver::destroy(this) }
}

pub static MOCK_ALLOCATION_OBSERVER_VTABLE: rt::Const<(rt::VTable<MockAllocationObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockAllocationObserverVtable {
            allocated_object_size_increased: MockAllocationObserver::allocated_object_size_increased,
            allocated_object_size_decreased: MockAllocationObserver::allocated_object_size_decreased,
            reset_allocated_object_size: MockAllocationObserver::reset_allocated_object_size,
            allocated_size_increased: MockAllocationObserver::allocated_size_increased,
            allocated_size_decreased: MockAllocationObserver::allocated_size_decreased,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestRegisterUnregisterObserverTest {
    pub base: StatsCollectorTest,
}

impl StatsCollectorTestRegisterUnregisterObserverTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(observer = MockAllocationObserver::construct());
        StatsCollector::register_observer(
            &raw mut (*this).base.stats,
            observer as *mut StatsCollectorAllocationObserver,
        );
        StatsCollector::unregister_observer(
            &raw mut (*this).base.stats,
            observer as *mut StatsCollectorAllocationObserver,
        );
    }
}

pub static STATS_COLLECTOR_TEST_REGISTER_UNREGISTER_OBSERVER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_register_unregister_observer_test_test_info() {
    *STATS_COLLECTOR_TEST_REGISTER_UNREGISTER_OBSERVER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStatsCollectorTestRegisterUnregisterObserverTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RegisterUnregisterObserver".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    131,
                );
                t_2.live()
            },
            get_type_id_stats_collector_test(),
            SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                131,
            ),
            SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                131,
            ),
            UniquePtrStatsCollectorTestRegisterUnregisterObserverTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StatsCollectorTestRegisterUnregisterObserverTest>>(TestFactoryImplVtable::<StatsCollectorTestRegisterUnregisterObserverTest>::new_stats_collector_test_register_unregister_observer_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTestRegisterUnregisterObserverTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StatsCollectorTest::construct(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const STATS_COLLECTOR_TEST_REGISTER_UNREGISTER_OBSERVER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StatsCollectorTest::destroy(this as *mut StatsCollectorTest); }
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
    type_info: std::ptr::null(),
    slots: StatsCollectorTestRegisterUnregisterObserverTestVtable {
        destroy: StatsCollectorTestRegisterUnregisterObserverTest::destroy,
        delete: |p0| unsafe {
            StatsCollectorTestRegisterUnregisterObserverTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StatsCollectorTestRegisterUnregisterObserverTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest {
    pub base: StatsCollectorTest,
}

impl StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(observer = MockAllocationObserver::construct());
        StatsCollector::register_observer(
            &raw mut (*this).base.stats,
            observer as *mut StatsCollectorAllocationObserver,
        );
        {
            rt::temp!(t, Matcher<usize>);
            rt::temp!(t_2, MockSpec_6);
            MockAllocationObserver::gmock_allocated_object_size_increased(t_2.p(), observer, {
                <Matcher<usize>>::construct_from_value(t.p(), MIN_REPORTED_SIZE);
                t.live()
            });
            MockSpec_6::internal_expected_at::<tuple<usize>, function<*const __policy_storage, usize>>(
                MockSpec_6::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                140,
                c"observer".as_ptr(),
                c"AllocatedObjectSizeIncreased(kMinReportedSize)".as_ptr(),
            );
        }
        StatsCollectorTest::fake_allocate(this as *mut StatsCollectorTest, MIN_REPORTED_SIZE);
        {
            rt::temp!(t, Matcher<usize>);
            rt::temp!(t_2, MockSpec_6);
            MockAllocationObserver::gmock_allocated_object_size_decreased(t_2.p(), observer, {
                <Matcher<usize>>::construct_from_value(t.p(), MIN_REPORTED_SIZE);
                t.live()
            });
            MockSpec_6::internal_expected_at::<tuple<usize>, function<*const __policy_storage, usize>>(
                MockSpec_6::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                142,
                c"observer".as_ptr(),
                c"AllocatedObjectSizeDecreased(kMinReportedSize)".as_ptr(),
            );
        }
        StatsCollectorTest::fake_free(this as *mut StatsCollectorTest, MIN_REPORTED_SIZE);
        StatsCollector::unregister_observer(
            &raw mut (*this).base.stats,
            observer as *mut StatsCollectorAllocationObserver,
        );
    }
}

pub static STATS_COLLECTOR_TEST_OBSERVE_ALLOCATED_OBJECT_SIZE_INCREASE_AND_DECREASE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_observe_allocated_object_size_increase_and_decrease_test_test_info() {
    *STATS_COLLECTOR_TEST_OBSERVE_ALLOCATED_OBJECT_SIZE_INCREASE_AND_DECREASE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ObserveAllocatedObjectSizeIncreaseAndDecrease".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    137,
                );
                t_2.live()
            },
            get_type_id_stats_collector_test(),
            SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                137,
            ),
            SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                137,
            ),
            UniquePtrStatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest>>(TestFactoryImplVtable::<StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest>::new_stats_collector_test_observe_allocated_object_size_increase_and_decrease_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StatsCollectorTest::construct(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const STATS_COLLECTOR_TEST_OBSERVE_ALLOCATED_OBJECT_SIZE_INCREASE_AND_DECREASE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StatsCollectorTest::destroy(this as *mut StatsCollectorTest); }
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
    type_info: std::ptr::null(),
    slots: StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTestVtable {
        destroy: StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest::destroy,
        delete: |p0| unsafe {
            StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StatsCollectorTestObserveAllocatedObjectSizeIncreaseAndDecreaseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn fake_gc(stats: *mut StatsCollector, marked_bytes: usize) {
    StatsCollector::notify_marking_started(
        stats,
        CollectionType::Major,
        HeapMarkingType::Atomic,
        IsForcedGC::NotForced,
    );
    StatsCollector::notify_marking_completed(stats, marked_bytes);
    StatsCollector::notify_sweeping_completed(stats, HeapSweepingType::Atomic);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestObserveResetAllocatedObjectSizeTest {
    pub base: StatsCollectorTest,
}

impl StatsCollectorTestObserveResetAllocatedObjectSizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(observer = MockAllocationObserver::construct());
        StatsCollector::register_observer(
            &raw mut (*this).base.stats,
            observer as *mut StatsCollectorAllocationObserver,
        );
        {
            rt::temp!(t, Matcher<usize>);
            rt::temp!(t_2, MockSpec_6);
            MockAllocationObserver::gmock_allocated_object_size_increased(t_2.p(), observer, {
                <Matcher<usize>>::construct_from_value(t.p(), MIN_REPORTED_SIZE);
                t.live()
            });
            MockSpec_6::internal_expected_at::<tuple<usize>, function<*const __policy_storage, usize>>(
                MockSpec_6::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                162,
                c"observer".as_ptr(),
                c"AllocatedObjectSizeIncreased(kMinReportedSize)".as_ptr(),
            );
        }
        StatsCollectorTest::fake_allocate(this as *mut StatsCollectorTest, MIN_REPORTED_SIZE);
        {
            rt::temp!(t, Matcher<usize>);
            rt::temp!(t_2, MockSpec_6);
            MockAllocationObserver::gmock_reset_allocated_object_size(t_2.p(), observer, {
                <Matcher<usize>>::construct_from_value(t.p(), 64);
                t.live()
            });
            MockSpec_6::internal_expected_at::<tuple<usize>, function<*const __policy_storage, usize>>(
                MockSpec_6::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                164,
                c"observer".as_ptr(),
                c"ResetAllocatedObjectSize(64)".as_ptr(),
            );
        }
        fake_gc(&raw mut (*this).base.stats, 64);
        StatsCollector::unregister_observer(
            &raw mut (*this).base.stats,
            observer as *mut StatsCollectorAllocationObserver,
        );
    }
}

pub static STATS_COLLECTOR_TEST_OBSERVE_RESET_ALLOCATED_OBJECT_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_observe_reset_allocated_object_size_test_test_info() {
    *STATS_COLLECTOR_TEST_OBSERVE_RESET_ALLOCATED_OBJECT_SIZE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStatsCollectorTestObserveResetAllocatedObjectSizeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ObserveResetAllocatedObjectSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    159,
                );
                t_2.live()
            },
            get_type_id_stats_collector_test(),
            SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                159,
            ),
            SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                159,
            ),
            UniquePtrStatsCollectorTestObserveResetAllocatedObjectSizeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StatsCollectorTestObserveResetAllocatedObjectSizeTest>>(TestFactoryImplVtable::<StatsCollectorTestObserveResetAllocatedObjectSizeTest>::new_stats_collector_test_observe_reset_allocated_object_size_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTestObserveResetAllocatedObjectSizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StatsCollectorTest::construct(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const STATS_COLLECTOR_TEST_OBSERVE_RESET_ALLOCATED_OBJECT_SIZE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StatsCollectorTest::destroy(this as *mut StatsCollectorTest); }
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
    type_info: std::ptr::null(),
    slots: StatsCollectorTestObserveResetAllocatedObjectSizeTestVtable {
        destroy: StatsCollectorTestObserveResetAllocatedObjectSizeTest::destroy,
        delete: |p0| unsafe {
            StatsCollectorTestObserveResetAllocatedObjectSizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StatsCollectorTestObserveResetAllocatedObjectSizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest {
    pub base: StatsCollectorTest,
}

impl StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(observer = MockAllocationObserver::construct());
        StatsCollector::register_observer(
            &raw mut (*this).base.stats,
            observer as *mut StatsCollectorAllocationObserver,
        );
        {
            rt::temp!(t, Matcher<usize>);
            rt::temp!(t_2, MockSpec_6);
            MockAllocationObserver::gmock_allocated_size_increased(t_2.p(), observer, {
                <Matcher<usize>>::construct_from_value(t.p(), ALLOCATED_MEMORY_SIZE);
                t.live()
            });
            MockSpec_6::internal_expected_at::<tuple<usize>, function<*const __policy_storage, usize>>(
                MockSpec_6::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                173,
                c"observer".as_ptr(),
                c"AllocatedSizeIncreased(kAllocatedMemorySize)".as_ptr(),
            );
        }
        StatsCollector::notify_allocated_memory(&raw mut (*this).base.stats, ALLOCATED_MEMORY_SIZE as isize);
        {
            rt::temp!(t, Matcher<usize>);
            rt::temp!(t_2, MockSpec_6);
            MockAllocationObserver::gmock_allocated_size_decreased(t_2.p(), observer, {
                <Matcher<usize>>::construct_from_value(t.p(), FREED_MEMORY_SIZE);
                t.live()
            });
            MockSpec_6::internal_expected_at::<tuple<usize>, function<*const __policy_storage, usize>>(
                MockSpec_6::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                176,
                c"observer".as_ptr(),
                c"AllocatedSizeDecreased(kFreedMemorySize)".as_ptr(),
            );
        }
        StatsCollector::notify_freed_memory(&raw mut (*this).base.stats, FREED_MEMORY_SIZE as isize);
        StatsCollector::unregister_observer(
            &raw mut (*this).base.stats,
            observer as *mut StatsCollectorAllocationObserver,
        );
    }
}

pub static STATS_COLLECTOR_TEST_OBSERVE_ALLOCATED_MEMORY_INCREASE_AND_DECREASE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_observe_allocated_memory_increase_and_decrease_test_test_info() {
    *STATS_COLLECTOR_TEST_OBSERVE_ALLOCATED_MEMORY_INCREASE_AND_DECREASE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ObserveAllocatedMemoryIncreaseAndDecrease".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    169,
                );
                t_2.live()
            },
            get_type_id_stats_collector_test(),
            SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                169,
            ),
            SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                169,
            ),
            UniquePtrStatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest>>(TestFactoryImplVtable::<StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest>::new_stats_collector_test_observe_allocated_memory_increase_and_decrease_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const ALLOCATED_MEMORY_SIZE: usize = 4096;

pub const FREED_MEMORY_SIZE: usize = 2048;

impl StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StatsCollectorTest::construct(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const STATS_COLLECTOR_TEST_OBSERVE_ALLOCATED_MEMORY_INCREASE_AND_DECREASE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StatsCollectorTest::destroy(this as *mut StatsCollectorTest); }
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
    type_info: std::ptr::null(),
    slots: StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTestVtable {
        destroy: StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest::destroy,
        delete: |p0| unsafe {
            StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StatsCollectorTestObserveAllocatedMemoryIncreaseAndDecreaseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    pub stats: *mut StatsCollector,
    pub survival_ratio: f64,
}

impl AllocationObserverTriggeringGC {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FunctionMocker::destroy_19(&raw mut (*this).gmock01_reset_allocated_object_size_199);
        FunctionMocker::destroy_19(&raw mut (*this).gmock01_allocated_object_size_decreased_198);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, stats: *mut StatsCollector, survival_ratio: f64) {
        *(this as *mut StatsCollectorAllocationObserver) = StatsCollectorAllocationObserver::new();
        (*this).base.vptr = &raw const ALLOCATION_OBSERVER_TRIGGERING_GC_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::construct_19(&raw mut (*this).gmock01_allocated_object_size_decreased_198);
        FunctionMocker::construct_19(&raw mut (*this).gmock01_reset_allocated_object_size_199);
        (*this).increase_call_count = 0;
        (*this).increased_size_bytes = 0;
        (*this).stats = stats;
        (*this).survival_ratio = survival_ratio;
    }

    #[inline]
    pub unsafe fn allocated_object_size_increased(this: *mut Self, bytes: usize) {
        (*this).increase_call_count = (*this).increase_call_count.wrapping_add(1);
        (*this).increased_size_bytes = (*this).increased_size_bytes.wrapping_add(bytes);
        if (*this).increase_call_count == 1 {
            fake_gc((*this).stats, rt::f64_to_usize(bytes as f64 * (*this).survival_ratio));
        }
    }

    /// // Mock out the rest to trigger warnings if used.
    #[inline]
    pub unsafe fn allocated_object_size_decreased(this: *mut Self, gmock_a0: usize) {
        // // Mock out the rest to trigger warnings if used.
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock01_allocated_object_size_decreased_198.base,
            this as *const rt::c_void,
            c"AllocatedObjectSizeDecreased".as_ptr(),
        );
        FunctionMocker::invoke::<usize>(&raw mut (*this).gmock01_allocated_object_size_decreased_198, gmock_a0);
    }

    #[inline]
    pub unsafe fn reset_allocated_object_size(this: *mut Self, gmock_a0: usize) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock01_reset_allocated_object_size_199.base,
            this as *const rt::c_void,
            c"ResetAllocatedObjectSize".as_ptr(),
        );
        FunctionMocker::invoke::<usize>(&raw mut (*this).gmock01_reset_allocated_object_size_199, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_reset_allocated_object_size(
        ret: *mut MockSpec_6,
        this: *mut Self,
        gmock_a0: *const Matcher<usize>,
    ) {
        UntypedFunctionMockerBase::register_owner(
            &raw mut (*this).gmock01_reset_allocated_object_size_199.base,
            this as *const rt::c_void,
        );
        FunctionMocker::with::<usize>(
            ret,
            &raw mut (*this).gmock01_reset_allocated_object_size_199,
            &mut rt::scoped(<Matcher<usize>>::new_copy(gmock_a0)).0,
        );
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
    unsafe fn destroy(this: *mut AllocationObserverTriggeringGC) { AllocationObserverTriggeringGC::destroy(this) }
}

pub static ALLOCATION_OBSERVER_TRIGGERING_GC_VTABLE: rt::Const<(rt::VTable<AllocationObserverTriggeringGCVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AllocationObserverTriggeringGCVtable {
            allocated_object_size_increased: AllocationObserverTriggeringGC::allocated_object_size_increased,
            allocated_object_size_decreased: AllocationObserverTriggeringGC::allocated_object_size_decreased,
            reset_allocated_object_size: AllocationObserverTriggeringGC::reset_allocated_object_size,
            allocated_size_increased: |p0, p1| unsafe {
                StatsCollectorAllocationObserver::allocated_size_increased(
                    p0 as *mut StatsCollectorAllocationObserver,
                    p1,
                )
            },
            allocated_size_decreased: |p0, p1| unsafe {
                StatsCollectorAllocationObserver::allocated_size_decreased(
                    p0 as *mut StatsCollectorAllocationObserver,
                    p1,
                )
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestObserverTriggersGCTest {
    pub base: StatsCollectorTest,
}

impl StatsCollectorTestObserverTriggersGCTest {
    pub unsafe fn test_body(this: *mut Self) {
        let survival_ratio: f64 = 0.5;
        rt::object!(
            gc_observer = AllocationObserverTriggeringGC::construct(&raw mut (*this).base.stats, survival_ratio)
        );
        rt::object!(mock_observer = MockAllocationObserver::construct());
        // Internal detail: First registered observer is also notified first.
        StatsCollector::register_observer(
            &raw mut (*this).base.stats,
            gc_observer as *mut StatsCollectorAllocationObserver,
        );
        StatsCollector::register_observer(
            &raw mut (*this).base.stats,
            mock_observer as *mut StatsCollectorAllocationObserver,
        );
        // Both observers see the exact allocated object size byte count.
        {
            rt::temp!(t, Matcher<usize>);
            rt::temp!(t_2, MockSpec_6);
            MockAllocationObserver::gmock_reset_allocated_object_size(t_2.p(), mock_observer, {
                <Matcher<usize>>::construct_from_value(
                    t.p(),
                    rt::f64_to_usize(MIN_REPORTED_SIZE as f64 * survival_ratio),
                );
                t.live()
            });
            MockSpec_6::internal_expected_at::<tuple<usize>, function<*const __policy_storage, usize>>(
                MockSpec_6::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                219,
                c"mock_observer".as_ptr(),
                c"ResetAllocatedObjectSize(kMinReportedSize * kSurvivalRatio)".as_ptr(),
            );
        }
        {
            rt::temp!(t, Matcher<usize>);
            rt::temp!(t_2, MockSpec_6);
            AllocationObserverTriggeringGC::gmock_reset_allocated_object_size(t_2.p(), gc_observer, {
                <Matcher<usize>>::construct_from_value(
                    t.p(),
                    rt::f64_to_usize(MIN_REPORTED_SIZE as f64 * survival_ratio),
                );
                t.live()
            });
            MockSpec_6::internal_expected_at::<tuple<usize>, function<*const __policy_storage, usize>>(
                MockSpec_6::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                221,
                c"gc_observer".as_ptr(),
                c"ResetAllocatedObjectSize(kMinReportedSize * kSurvivalRatio)".as_ptr(),
            );
        }
        // Since the GC clears counters, mock_observer should see an increase call
        // with a delta of zero bytes. This expectation makes use of the internal
        // detail that first registered observer triggers GC.
        {
            rt::temp!(t, Matcher<usize>);
            rt::temp!(t_2, MockSpec_6);
            MockAllocationObserver::gmock_allocated_object_size_increased(t_2.p(), mock_observer, {
                <Matcher<usize>>::construct_from_value(t.p(), 0);
                t.live()
            });
            MockSpec_6::internal_expected_at::<tuple<usize>, function<*const __policy_storage, usize>>(
                MockSpec_6::call(t_2.live(), WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                226,
                c"mock_observer".as_ptr(),
                c"AllocatedObjectSizeIncreased(0)".as_ptr(),
            );
        }
        // Trigger scenario.
        StatsCollectorTest::fake_allocate(this as *mut StatsCollectorTest, MIN_REPORTED_SIZE);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"gc_observer.increase_call_count".as_ptr(),
                &1,
                &raw const (*gc_observer).increase_call_count,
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        231,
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
                c"kMinReportedSize".as_ptr(),
                c"gc_observer.increased_size_bytes".as_ptr(),
                MIN_REPORTED_SIZE_STATIC.p(),
                &raw const (*gc_observer).increased_size_bytes,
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        232,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        StatsCollector::unregister_observer(
            &raw mut (*this).base.stats,
            gc_observer as *mut StatsCollectorAllocationObserver,
        );
        StatsCollector::unregister_observer(
            &raw mut (*this).base.stats,
            mock_observer as *mut StatsCollectorAllocationObserver,
        );
    }
}

pub static STATS_COLLECTOR_TEST_OBSERVER_TRIGGERS_GC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_observer_triggers_gc_test_test_info() {
    *STATS_COLLECTOR_TEST_OBSERVER_TRIGGERS_GC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStatsCollectorTestObserverTriggersGCTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ObserverTriggersGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    209,
                );
                t_2.live()
            },
            get_type_id_stats_collector_test(),
            SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                209,
            ),
            SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                209,
            ),
            UniquePtrStatsCollectorTestObserverTriggersGCTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StatsCollectorTestObserverTriggersGCTest>>(TestFactoryImplVtable::<StatsCollectorTestObserverTriggersGCTest>::new_stats_collector_test_observer_triggers_gc_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTestObserverTriggersGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StatsCollectorTest::construct(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const STATS_COLLECTOR_TEST_OBSERVER_TRIGGERS_GC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StatsCollectorTest::destroy(this as *mut StatsCollectorTest); }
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
    type_info: std::ptr::null(),
    slots: StatsCollectorTestObserverTriggersGCTestVtable {
        destroy: StatsCollectorTestObserverTriggersGCTest::destroy,
        delete: |p0| unsafe {
            StatsCollectorTestObserverTriggersGCTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StatsCollectorTestObserverTriggersGCTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestAllocatedMemorySizeTest {
    pub base: StatsCollectorTest,
}

impl StatsCollectorTestAllocatedMemorySizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.allocated_memory_size()".as_ptr(),
                &0,
                &StatsCollector::allocated_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        StatsCollector::notify_allocated_memory(&raw mut (*this).base.stats, 1024);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1024u".as_ptr(),
                c"stats.allocated_memory_size()".as_ptr(),
                &1024,
                &StatsCollector::allocated_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        StatsCollector::notify_freed_memory(&raw mut (*this).base.stats, 1024);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.allocated_memory_size()".as_ptr(),
                &0,
                &StatsCollector::allocated_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        243,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STATS_COLLECTOR_TEST_ALLOCATED_MEMORY_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_allocated_memory_size_test_test_info() {
    *STATS_COLLECTOR_TEST_ALLOCATED_MEMORY_SIZE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStatsCollectorTestAllocatedMemorySizeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocatedMemorySize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    238,
                );
                t_2.live()
            },
            get_type_id_stats_collector_test(),
            SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                238,
            ),
            SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                238,
            ),
            UniquePtrStatsCollectorTestAllocatedMemorySizeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StatsCollectorTestAllocatedMemorySizeTest>>(TestFactoryImplVtable::<StatsCollectorTestAllocatedMemorySizeTest>::new_stats_collector_test_allocated_memory_size_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTestAllocatedMemorySizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StatsCollectorTest::construct(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const STATS_COLLECTOR_TEST_ALLOCATED_MEMORY_SIZE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StatsCollectorTest::destroy(this as *mut StatsCollectorTest); }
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
    type_info: std::ptr::null(),
    slots: StatsCollectorTestAllocatedMemorySizeTestVtable {
        destroy: StatsCollectorTestAllocatedMemorySizeTest::destroy,
        delete: |p0| unsafe {
            StatsCollectorTestAllocatedMemorySizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StatsCollectorTestAllocatedMemorySizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestDiscardedMemorySizeTest {
    pub base: StatsCollectorTest,
}

impl StatsCollectorTestDiscardedMemorySizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.discarded_memory_size()".as_ptr(),
                &0,
                &StatsCollector::discarded_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        247,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        StatsCollector::increment_discarded_memory(&raw mut (*this).base.stats, 1024);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1024u".as_ptr(),
                c"stats.discarded_memory_size()".as_ptr(),
                &1024,
                &StatsCollector::discarded_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        249,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        StatsCollector::decrement_discarded_memory(&raw mut (*this).base.stats, 1024);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.discarded_memory_size()".as_ptr(),
                &0,
                &StatsCollector::discarded_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        251,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STATS_COLLECTOR_TEST_DISCARDED_MEMORY_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_discarded_memory_size_test_test_info() {
    *STATS_COLLECTOR_TEST_DISCARDED_MEMORY_SIZE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStatsCollectorTestDiscardedMemorySizeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DiscardedMemorySize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    246,
                );
                t_2.live()
            },
            get_type_id_stats_collector_test(),
            SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                246,
            ),
            SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                246,
            ),
            UniquePtrStatsCollectorTestDiscardedMemorySizeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StatsCollectorTestDiscardedMemorySizeTest>>(TestFactoryImplVtable::<StatsCollectorTestDiscardedMemorySizeTest>::new_stats_collector_test_discarded_memory_size_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTestDiscardedMemorySizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StatsCollectorTest::construct(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const STATS_COLLECTOR_TEST_DISCARDED_MEMORY_SIZE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StatsCollectorTest::destroy(this as *mut StatsCollectorTest); }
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
    type_info: std::ptr::null(),
    slots: StatsCollectorTestDiscardedMemorySizeTestVtable {
        destroy: StatsCollectorTestDiscardedMemorySizeTest::destroy,
        delete: |p0| unsafe {
            StatsCollectorTestDiscardedMemorySizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StatsCollectorTestDiscardedMemorySizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestResidentMemorySizeWithoutDiscardedTest {
    pub base: StatsCollectorTest,
}

impl StatsCollectorTestResidentMemorySizeWithoutDiscardedTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.resident_memory_size()".as_ptr(),
                &0,
                &StatsCollector::resident_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        255,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        StatsCollector::notify_allocated_memory(&raw mut (*this).base.stats, 1024);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1024u".as_ptr(),
                c"stats.resident_memory_size()".as_ptr(),
                &1024,
                &StatsCollector::resident_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        257,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        StatsCollector::notify_freed_memory(&raw mut (*this).base.stats, 1024);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.resident_memory_size()".as_ptr(),
                &0,
                &StatsCollector::resident_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STATS_COLLECTOR_TEST_RESIDENT_MEMORY_SIZE_WITHOUT_DISCARDED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_resident_memory_size_without_discarded_test_test_info() {
    *STATS_COLLECTOR_TEST_RESIDENT_MEMORY_SIZE_WITHOUT_DISCARDED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStatsCollectorTestResidentMemorySizeWithoutDiscardedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ResidentMemorySizeWithoutDiscarded".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    254,
                );
                t_2.live()
            },
            get_type_id_stats_collector_test(),
            SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                254,
            ),
            SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                254,
            ),
            UniquePtrStatsCollectorTestResidentMemorySizeWithoutDiscardedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StatsCollectorTestResidentMemorySizeWithoutDiscardedTest>>(TestFactoryImplVtable::<StatsCollectorTestResidentMemorySizeWithoutDiscardedTest>::new_stats_collector_test_resident_memory_size_without_discarded_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTestResidentMemorySizeWithoutDiscardedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StatsCollectorTest::construct(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const STATS_COLLECTOR_TEST_RESIDENT_MEMORY_SIZE_WITHOUT_DISCARDED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StatsCollectorTest::destroy(this as *mut StatsCollectorTest); }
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
    type_info: std::ptr::null(),
    slots: StatsCollectorTestResidentMemorySizeWithoutDiscardedTestVtable {
        destroy: StatsCollectorTestResidentMemorySizeWithoutDiscardedTest::destroy,
        delete: |p0| unsafe {
            StatsCollectorTestResidentMemorySizeWithoutDiscardedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StatsCollectorTestResidentMemorySizeWithoutDiscardedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorTestResidentMemorySizeWithDiscardedTest {
    pub base: StatsCollectorTest,
}

impl StatsCollectorTestResidentMemorySizeWithDiscardedTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.resident_memory_size()".as_ptr(),
                &0,
                &StatsCollector::resident_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        StatsCollector::notify_allocated_memory(&raw mut (*this).base.stats, 8192);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"8192u".as_ptr(),
                c"stats.resident_memory_size()".as_ptr(),
                &8192,
                &StatsCollector::resident_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        265,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        StatsCollector::increment_discarded_memory(&raw mut (*this).base.stats, 4096);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"4096u".as_ptr(),
                c"stats.resident_memory_size()".as_ptr(),
                &4096,
                &StatsCollector::resident_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        267,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        StatsCollector::decrement_discarded_memory(&raw mut (*this).base.stats, 4096);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"8192u".as_ptr(),
                c"stats.resident_memory_size()".as_ptr(),
                &8192,
                &StatsCollector::resident_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        269,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        StatsCollector::notify_freed_memory(&raw mut (*this).base.stats, 8192);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stats.resident_memory_size()".as_ptr(),
                &0,
                &StatsCollector::resident_memory_size(&raw const (*this).base.stats),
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
                        c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                        271,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STATS_COLLECTOR_TEST_RESIDENT_MEMORY_SIZE_WITH_DISCARDED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_stats_collector_test_resident_memory_size_with_discarded_test_test_info() {
    *STATS_COLLECTOR_TEST_RESIDENT_MEMORY_SIZE_WITH_DISCARDED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStatsCollectorTestResidentMemorySizeWithDiscardedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StatsCollectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ResidentMemorySizeWithDiscarded".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    262,
                );
                t_2.live()
            },
            get_type_id_stats_collector_test(),
            SuiteApiResolver::<StatsCollectorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                262,
            ),
            SuiteApiResolver::<StatsCollectorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stats-collector-unittest.cc".as_ptr(),
                262,
            ),
            UniquePtrStatsCollectorTestResidentMemorySizeWithDiscardedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StatsCollectorTestResidentMemorySizeWithDiscardedTest>>(TestFactoryImplVtable::<StatsCollectorTestResidentMemorySizeWithDiscardedTest>::new_stats_collector_test_resident_memory_size_with_discarded_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatsCollectorTestResidentMemorySizeWithDiscardedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StatsCollectorTest::construct(this as *mut StatsCollectorTest);
        (*this).base.base.vptr =
            &raw const STATS_COLLECTOR_TEST_RESIDENT_MEMORY_SIZE_WITH_DISCARDED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StatsCollectorTest::destroy(this as *mut StatsCollectorTest); }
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
    type_info: std::ptr::null(),
    slots: StatsCollectorTestResidentMemorySizeWithDiscardedTestVtable {
        destroy: StatsCollectorTestResidentMemorySizeWithDiscardedTest::destroy,
        delete: |p0| unsafe {
            StatsCollectorTestResidentMemorySizeWithDiscardedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StatsCollectorTestResidentMemorySizeWithDiscardedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
