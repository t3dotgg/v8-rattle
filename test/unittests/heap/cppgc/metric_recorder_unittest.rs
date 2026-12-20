// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/metric-recorder-unittest.cc

use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
use crate::lib::math::abs_f64;
use crate::lib::memory::{
    UniquePtrMetricRecorder, UniquePtrMetricRecorderImpl,
    UniquePtrMetricRecorderTestCycleEndHistogramReportsCorrectValuesTest,
    UniquePtrMetricRecorderTestCycleEndMetricsReportedOnGcEndTest,
    UniquePtrMetricRecorderTestIncrementalScopesReportedImmediatelyTest,
    UniquePtrMetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest,
    UniquePtrMetricRecorderTestObjectSizeMetricsNoAllocationsTest,
    UniquePtrMetricRecorderTestObjectSizeMetricsWithAllocationsTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::platform::time::TimeDelta;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, IsForcedGC};
use crate::src::heap::cppgc_internal::metric_recorder::{
    GCCycle, MainThreadIncrementalMark, MainThreadIncrementalSweep, MetricRecorder,
};
use crate::src::heap::cppgc_internal::stats_collector::{
    ConcurrentScopeId, ScopeContext, StatsCollector, StatsCollectorInternalScope, StatsCollectorInternalScopeEnabled,
    StatsCollectorScopeId, TraceCategory,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_isize, cmp_helper_lt_f64, cmp_helper_lt_isize_u32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_metric_recorder_test;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_floating_point_eq,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderImpl {
    pub base: MetricRecorder,
}

impl MetricRecorderImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MetricRecorder::new() };
        this.base.vptr = &raw const METRIC_RECORDER_IMPL_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MetricRecorder::destroy(this as *mut MetricRecorder); }

    #[inline]
    pub unsafe fn add_main_thread_event(this: *mut Self, event: *const GCCycle) {
        *GC_CYCLE_EVENT.p() = *event;
        *GC_CYCLE_CALLCOUNT.p() = (*GC_CYCLE_CALLCOUNT.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn add_main_thread_event_main_thread_incremental_mark(
        this: *mut Self,
        event: *const MainThreadIncrementalMark,
    ) {
        *MAIN_THREAD_INCREMENTAL_MARK_EVENT.p() = *event;
        *MAIN_THREAD_INCREMENTAL_MARK_CALLCOUNT.p() = (*MAIN_THREAD_INCREMENTAL_MARK_CALLCOUNT.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn add_main_thread_event_main_thread_incremental_sweep(
        this: *mut Self,
        event: *const MainThreadIncrementalSweep,
    ) {
        *MAIN_THREAD_INCREMENTAL_SWEEP_EVENT.p() = *event;
        *MAIN_THREAD_INCREMENTAL_SWEEP_CALLCOUNT.p() = (*MAIN_THREAD_INCREMENTAL_SWEEP_CALLCOUNT.p()).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderImplVtable {
    pub destroy: unsafe fn(*mut MetricRecorderImpl),
    pub delete: unsafe fn(*mut MetricRecorderImpl),
    pub add_main_thread_event: unsafe fn(*mut MetricRecorderImpl, *const GCCycle),
    pub add_main_thread_event_2: unsafe fn(*mut MetricRecorderImpl, *const MainThreadIncrementalMark),
    pub add_main_thread_event_3: unsafe fn(*mut MetricRecorderImpl, *const MainThreadIncrementalSweep),
}

pub static METRIC_RECORDER_IMPL_VTABLE: rt::Const<(rt::VTable<MetricRecorderImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MetricRecorderImplVtable {
            destroy: MetricRecorderImpl::destroy,
            delete: |p0| unsafe {
                MetricRecorderImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            add_main_thread_event: MetricRecorderImpl::add_main_thread_event,
            add_main_thread_event_2: MetricRecorderImpl::add_main_thread_event_main_thread_incremental_mark,
            add_main_thread_event_3: MetricRecorderImpl::add_main_thread_event_main_thread_incremental_sweep,
        },
    },));

pub static GC_CYCLE_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

pub static GC_CYCLE_EVENT: rt::Global<GCCycle> = rt::Global::zeroed();

pub unsafe fn start_gc_cycle_event() { GCCycle::construct(GC_CYCLE_EVENT.p()); }

pub static MAIN_THREAD_INCREMENTAL_MARK_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

pub static MAIN_THREAD_INCREMENTAL_MARK_EVENT: rt::Global<MainThreadIncrementalMark> =
    rt::Global::new(MainThreadIncrementalMark { duration_us: -1 });

pub static MAIN_THREAD_INCREMENTAL_SWEEP_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

pub static MAIN_THREAD_INCREMENTAL_SWEEP_EVENT: rt::Global<MainThreadIncrementalSweep> =
    rt::Global::new(MainThreadIncrementalSweep { duration_us: -1 });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTest {
    pub base: TestWithHeap,
    pub stats: *mut StatsCollector,
}

impl MetricRecorderTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const METRIC_RECORDER_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).stats =
            HeapBase::stats_collector(Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap)) as *mut HeapBase);
        StatsCollector::set_metric_recorder(
            (*this).stats,
            UniquePtrMetricRecorder::from_unique_ptr::<UniquePtrMetricRecorderImpl, MetricRecorderImpl>(
                &mut rt::scoped(make_unique::<MetricRecorderImpl>(MetricRecorderImpl::new())).0,
            ),
        );
    }

    #[inline]
    pub unsafe fn start_gc(this: *mut Self) {
        StatsCollector::notify_marking_started(
            (*this).stats,
            CollectionType::Major,
            HeapMarkingType::Incremental,
            IsForcedGC::NotForced,
        );
    }

    #[inline]
    pub unsafe fn end_gc(this: *mut Self, marked_bytes: usize) {
        StatsCollector::notify_marking_completed((*this).stats, marked_bytes);
        StatsCollector::notify_sweeping_completed((*this).stats, HeapSweepingType::Incremental);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTestVtable {
    pub destroy: unsafe fn(*mut MetricRecorderTest),
    pub delete: unsafe fn(*mut MetricRecorderTest),
    pub set_up: unsafe fn(*mut MetricRecorderTest),
    pub tear_down: unsafe fn(*mut MetricRecorderTest),
    pub test_body: unsafe fn(*mut MetricRecorderTest),
    pub setup: unsafe fn(*mut MetricRecorderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static METRIC_RECORDER_TEST_VTABLE: rt::Const<(rt::VTable<MetricRecorderTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MetricRecorderTestVtable {
            destroy: MetricRecorderTest::destroy,
            delete: |p0| unsafe {
                MetricRecorderTest::destroy(p0);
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
pub struct MetricRecorderTestIncrementalScopesReportedImmediatelyTest {
    pub base: MetricRecorderTest,
}

impl MetricRecorderTestIncrementalScopesReportedImmediatelyTest {
    pub unsafe fn test_body(this: *mut Self) {
        *GC_CYCLE_CALLCOUNT.p() = 0;
        *MAIN_THREAD_INCREMENTAL_MARK_CALLCOUNT.p() = 0;
        *MAIN_THREAD_INCREMENTAL_SWEEP_CALLCOUNT.p() = 0;
        MetricRecorderTest::start_gc(this as *mut MetricRecorderTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::MainThreadIncrementalMark_callcount".as_ptr(),
                &0,
                MAIN_THREAD_INCREMENTAL_MARK_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>, scope = <StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::new(HeapBase::stats_collector(Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase), StatsCollectorScopeId::IncrementalMark));
            <StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::decrease_start_time_for_testing(&raw mut scope, TimeDelta::from_milliseconds(1));
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"MetricRecorderImpl::MainThreadIncrementalMark_callcount".as_ptr(),
                &1,
                MAIN_THREAD_INCREMENTAL_MARK_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_isize_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::MainThreadIncrementalMark_event.duration_us".as_ptr(),
                &0,
                &raw const (*MAIN_THREAD_INCREMENTAL_MARK_EVENT.p()).duration_us,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::MainThreadIncrementalSweep_callcount".as_ptr(),
                &0,
                MAIN_THREAD_INCREMENTAL_SWEEP_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>, scope = <StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::new(HeapBase::stats_collector(Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase), StatsCollectorScopeId::IncrementalSweep));
            <StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::decrease_start_time_for_testing(&raw mut scope, TimeDelta::from_milliseconds(1));
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"MetricRecorderImpl::MainThreadIncrementalSweep_callcount".as_ptr(),
                &1,
                MAIN_THREAD_INCREMENTAL_SWEEP_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_isize_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::MainThreadIncrementalSweep_event.duration_us".as_ptr(),
                &0,
                &raw const (*MAIN_THREAD_INCREMENTAL_SWEEP_EVENT.p()).duration_us,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_callcount".as_ptr(),
                &0,
                GC_CYCLE_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        MetricRecorderTest::end_gc(this as *mut MetricRecorderTest, 0);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMetricRecorderTestIncrementalScopesReportedImmediatelyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MetricRecorderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IncrementalScopesReportedImmediately".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    67,
                );
                t_2.live()
            },
            get_type_id_metric_recorder_test(),
            SuiteApiResolver::<MetricRecorderTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                67,
            ),
            SuiteApiResolver::<MetricRecorderTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                67,
            ),
            UniquePtrMetricRecorderTestIncrementalScopesReportedImmediatelyTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<MetricRecorderTestIncrementalScopesReportedImmediatelyTest>,
                >(TestFactoryImplVtable::<
                    MetricRecorderTestIncrementalScopesReportedImmediatelyTest,
                >::new_metric_recorder_test_incremental_scopes_reported_immediately_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MetricRecorderTestIncrementalScopesReportedImmediatelyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MetricRecorderTest::construct(this as *mut MetricRecorderTest);
        *(this as *mut *const rt::Table) =
            &raw const METRIC_RECORDER_TEST_INCREMENTAL_SCOPES_REPORTED_IMMEDIATELY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MetricRecorderTest::destroy(this as *mut MetricRecorderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTestIncrementalScopesReportedImmediatelyTestVtable {
    pub destroy: unsafe fn(*mut MetricRecorderTestIncrementalScopesReportedImmediatelyTest),
    pub delete: unsafe fn(*mut MetricRecorderTestIncrementalScopesReportedImmediatelyTest),
    pub set_up: unsafe fn(*mut MetricRecorderTestIncrementalScopesReportedImmediatelyTest),
    pub tear_down: unsafe fn(*mut MetricRecorderTestIncrementalScopesReportedImmediatelyTest),
    pub test_body: unsafe fn(*mut MetricRecorderTestIncrementalScopesReportedImmediatelyTest),
    pub setup: unsafe fn(
        *mut MetricRecorderTestIncrementalScopesReportedImmediatelyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static METRIC_RECORDER_TEST_INCREMENTAL_SCOPES_REPORTED_IMMEDIATELY_TEST_VTABLE: rt::Const<(
    rt::VTable<MetricRecorderTestIncrementalScopesReportedImmediatelyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MetricRecorderTestIncrementalScopesReportedImmediatelyTestVtable {
        destroy: MetricRecorderTestIncrementalScopesReportedImmediatelyTest::destroy,
        delete: |p0| unsafe {
            MetricRecorderTestIncrementalScopesReportedImmediatelyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MetricRecorderTestIncrementalScopesReportedImmediatelyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest {
    pub base: MetricRecorderTest,
}

impl MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest {
    pub unsafe fn test_body(this: *mut Self) {
        *GC_CYCLE_CALLCOUNT.p() = 0;
        *MAIN_THREAD_INCREMENTAL_MARK_CALLCOUNT.p() = 0;
        *MAIN_THREAD_INCREMENTAL_SWEEP_CALLCOUNT.p() = 0;
        MetricRecorderTest::start_gc(this as *mut MetricRecorderTest);
        {
            let _scope = rt::scoped(<StatsCollectorInternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                HeapBase::stats_collector(
                    Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase
                ),
                StatsCollectorScopeId::AtomicMark,
            ));
        }
        {
            let _scope = rt::scoped(<StatsCollectorInternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                HeapBase::stats_collector(
                    Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase
                ),
                StatsCollectorScopeId::AtomicWeak,
            ));
        }
        {
            let _scope = rt::scoped(<StatsCollectorInternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                HeapBase::stats_collector(
                    Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase
                ),
                StatsCollectorScopeId::AtomicCompact,
            ));
        }
        {
            let _scope = rt::scoped(<StatsCollectorInternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                HeapBase::stats_collector(
                    Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase
                ),
                StatsCollectorScopeId::AtomicSweep,
            ));
        }
        {
            let _scope = rt::scoped(StatsCollectorInternalScopeEnabled::new(
                HeapBase::stats_collector(
                    Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase
                ),
                ConcurrentScopeId::ConcurrentMark,
            ));
        }
        {
            let _scope = rt::scoped(StatsCollectorInternalScopeEnabled::new(
                HeapBase::stats_collector(
                    Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase
                ),
                ConcurrentScopeId::ConcurrentSweep,
            ));
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::MainThreadIncrementalMark_callcount".as_ptr(),
                &0,
                MAIN_THREAD_INCREMENTAL_MARK_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::MainThreadIncrementalSweep_callcount".as_ptr(),
                &0,
                MAIN_THREAD_INCREMENTAL_SWEEP_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_callcount".as_ptr(),
                &0,
                GC_CYCLE_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        MetricRecorderTest::end_gc(this as *mut MetricRecorderTest, 0);
    }
}

pub static METRIC_RECORDER_TEST_NON_INCREMENTAL_SCOPES_NOT_REPORTED_IMMEDIATELY_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_metric_recorder_test_non_incremental_scopes_not_reported_immediately_test_test_info() {
    *METRIC_RECORDER_TEST_NON_INCREMENTAL_SCOPES_NOT_REPORTED_IMMEDIATELY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MetricRecorderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NonIncrementalScopesNotReportedImmediately".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    102,
                );
                t_2.live()
            },
            get_type_id_metric_recorder_test(),
            SuiteApiResolver::<MetricRecorderTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                102,
            ),
            SuiteApiResolver::<MetricRecorderTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                102,
            ),
            UniquePtrMetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest>>(TestFactoryImplVtable::<MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest>::new_metric_recorder_test_non_incremental_scopes_not_reported_immediately_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MetricRecorderTest::construct(this as *mut MetricRecorderTest);
        *(this as *mut *const rt::Table) =
            &raw const METRIC_RECORDER_TEST_NON_INCREMENTAL_SCOPES_NOT_REPORTED_IMMEDIATELY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MetricRecorderTest::destroy(this as *mut MetricRecorderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTestVtable {
    pub destroy: unsafe fn(*mut MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest),
    pub delete: unsafe fn(*mut MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest),
    pub set_up: unsafe fn(*mut MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest),
    pub tear_down: unsafe fn(*mut MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest),
    pub test_body: unsafe fn(*mut MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest),
    pub setup: unsafe fn(
        *mut MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static METRIC_RECORDER_TEST_NON_INCREMENTAL_SCOPES_NOT_REPORTED_IMMEDIATELY_TEST_VTABLE: rt::Const<(
    rt::VTable<MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTestVtable {
        destroy: MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest::destroy,
        delete: |p0| unsafe {
            MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTestCycleEndMetricsReportedOnGcEndTest {
    pub base: MetricRecorderTest,
}

impl MetricRecorderTestCycleEndMetricsReportedOnGcEndTest {
    pub unsafe fn test_body(this: *mut Self) {
        *GC_CYCLE_CALLCOUNT.p() = 0;
        *MAIN_THREAD_INCREMENTAL_MARK_CALLCOUNT.p() = 0;
        *MAIN_THREAD_INCREMENTAL_SWEEP_CALLCOUNT.p() = 0;
        MetricRecorderTest::start_gc(this as *mut MetricRecorderTest);
        MetricRecorderTest::end_gc(this as *mut MetricRecorderTest, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::MainThreadIncrementalMark_callcount".as_ptr(),
                &0,
                MAIN_THREAD_INCREMENTAL_MARK_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::MainThreadIncrementalSweep_callcount".as_ptr(),
                &0,
                MAIN_THREAD_INCREMENTAL_SWEEP_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_callcount".as_ptr(),
                &1,
                GC_CYCLE_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static METRIC_RECORDER_TEST_CYCLE_END_METRICS_REPORTED_ON_GC_END_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_metric_recorder_test_cycle_end_metrics_reported_on_gc_end_test_test_info() {
    *METRIC_RECORDER_TEST_CYCLE_END_METRICS_REPORTED_ON_GC_END_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMetricRecorderTestCycleEndMetricsReportedOnGcEndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MetricRecorderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CycleEndMetricsReportedOnGcEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    139,
                );
                t_2.live()
            },
            get_type_id_metric_recorder_test(),
            SuiteApiResolver::<MetricRecorderTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                139,
            ),
            SuiteApiResolver::<MetricRecorderTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                139,
            ),
            UniquePtrMetricRecorderTestCycleEndMetricsReportedOnGcEndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MetricRecorderTestCycleEndMetricsReportedOnGcEndTest>>(TestFactoryImplVtable::<MetricRecorderTestCycleEndMetricsReportedOnGcEndTest>::new_metric_recorder_test_cycle_end_metrics_reported_on_gc_end_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MetricRecorderTestCycleEndMetricsReportedOnGcEndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MetricRecorderTest::construct(this as *mut MetricRecorderTest);
        *(this as *mut *const rt::Table) =
            &raw const METRIC_RECORDER_TEST_CYCLE_END_METRICS_REPORTED_ON_GC_END_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MetricRecorderTest::destroy(this as *mut MetricRecorderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTestCycleEndMetricsReportedOnGcEndTestVtable {
    pub destroy: unsafe fn(*mut MetricRecorderTestCycleEndMetricsReportedOnGcEndTest),
    pub delete: unsafe fn(*mut MetricRecorderTestCycleEndMetricsReportedOnGcEndTest),
    pub set_up: unsafe fn(*mut MetricRecorderTestCycleEndMetricsReportedOnGcEndTest),
    pub tear_down: unsafe fn(*mut MetricRecorderTestCycleEndMetricsReportedOnGcEndTest),
    pub test_body: unsafe fn(*mut MetricRecorderTestCycleEndMetricsReportedOnGcEndTest),
    pub setup:
        unsafe fn(*mut MetricRecorderTestCycleEndMetricsReportedOnGcEndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static METRIC_RECORDER_TEST_CYCLE_END_METRICS_REPORTED_ON_GC_END_TEST_VTABLE: rt::Const<(
    rt::VTable<MetricRecorderTestCycleEndMetricsReportedOnGcEndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MetricRecorderTestCycleEndMetricsReportedOnGcEndTestVtable {
        destroy: MetricRecorderTestCycleEndMetricsReportedOnGcEndTest::destroy,
        delete: |p0| unsafe {
            MetricRecorderTestCycleEndMetricsReportedOnGcEndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MetricRecorderTestCycleEndMetricsReportedOnGcEndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTestCycleEndHistogramReportsCorrectValuesTest {
    pub base: MetricRecorderTest,
}

impl MetricRecorderTestCycleEndHistogramReportsCorrectValuesTest {
    pub unsafe fn test_body(this: *mut Self) {
        MetricRecorderTest::start_gc(this as *mut MetricRecorderTest);
        {
            // Warmup scope to make sure everything is loaded in memory and reduce noise
            // in timing measurements.
            let _scope = rt::scoped(<StatsCollectorInternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                HeapBase::stats_collector(
                    Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase
                ),
                StatsCollectorScopeId::IncrementalMark,
            ));
        }
        MetricRecorderTest::end_gc(this as *mut MetricRecorderTest, 1000);
        MetricRecorderTest::start_gc(this as *mut MetricRecorderTest);
        {
            rt::scoped!(StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>, scope = <StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::new(HeapBase::stats_collector(Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase), StatsCollectorScopeId::IncrementalMark));
            <StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::decrease_start_time_for_testing(&raw mut scope, TimeDelta::from_milliseconds(10));
        }
        {
            rt::scoped!(StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>, scope = <StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::new(HeapBase::stats_collector(Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase), StatsCollectorScopeId::IncrementalSweep));
            <StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::decrease_start_time_for_testing(&raw mut scope, TimeDelta::from_milliseconds(20));
        }
        {
            rt::scoped!(StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>, scope = <StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::new(HeapBase::stats_collector(Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase), StatsCollectorScopeId::AtomicMark));
            <StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::decrease_start_time_for_testing(&raw mut scope, TimeDelta::from_milliseconds(30));
        }
        {
            rt::scoped!(StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>, scope = <StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::new(HeapBase::stats_collector(Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase), StatsCollectorScopeId::AtomicWeak));
            <StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::decrease_start_time_for_testing(&raw mut scope, TimeDelta::from_milliseconds(50));
        }
        {
            rt::scoped!(StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>, scope = <StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::new(HeapBase::stats_collector(Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase), StatsCollectorScopeId::AtomicCompact));
            <StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::decrease_start_time_for_testing(&raw mut scope, TimeDelta::from_milliseconds(60));
        }
        {
            rt::scoped!(StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>, scope = <StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::new(HeapBase::stats_collector(Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase), StatsCollectorScopeId::AtomicSweep));
            <StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::decrease_start_time_for_testing(&raw mut scope, TimeDelta::from_milliseconds(70));
        }
        {
            rt::scoped!(
                StatsCollectorInternalScopeEnabled,
                scope = StatsCollectorInternalScopeEnabled::new(
                    HeapBase::stats_collector(
                        Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase
                    ),
                    ConcurrentScopeId::ConcurrentMark
                )
            );
            StatsCollectorInternalScopeEnabled::decrease_start_time_for_testing(
                &raw mut scope,
                TimeDelta::from_milliseconds(80),
            );
        }
        {
            rt::scoped!(
                StatsCollectorInternalScopeEnabled,
                scope = StatsCollectorInternalScopeEnabled::new(
                    HeapBase::stats_collector(
                        Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase
                    ),
                    ConcurrentScopeId::ConcurrentSweep
                )
            );
            StatsCollectorInternalScopeEnabled::decrease_start_time_for_testing(
                &raw mut scope,
                TimeDelta::from_milliseconds(100),
            );
        }
        MetricRecorderTest::end_gc(this as *mut MetricRecorderTest, 300);
        // Check durations.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_isize(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.main_thread_incremental .mark_duration_us".as_ptr(),
                c"10000".as_ptr(),
                &raw const (*GC_CYCLE_EVENT.p()).main_thread_incremental.mark_duration_us,
                &10000,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        214,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_isize(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.main_thread_incremental .sweep_duration_us".as_ptr(),
                c"20000".as_ptr(),
                &raw const (*GC_CYCLE_EVENT.p()).main_thread_incremental.sweep_duration_us,
                &20000,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        217,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_isize(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.main_thread_atomic.mark_duration_us".as_ptr(),
                c"30000".as_ptr(),
                &raw const (*GC_CYCLE_EVENT.p()).main_thread_atomic.base.mark_duration_us,
                &30000,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_isize(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.main_thread_atomic.weak_duration_us".as_ptr(),
                c"50000".as_ptr(),
                &raw const (*GC_CYCLE_EVENT.p()).main_thread_atomic.weak_duration_us,
                &50000,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_isize(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.main_thread_atomic.compact_duration_us".as_ptr(),
                c"60000".as_ptr(),
                &raw const (*GC_CYCLE_EVENT.p()).main_thread_atomic.compact_duration_us,
                &60000,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_isize(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.main_thread_atomic.sweep_duration_us".as_ptr(),
                c"70000".as_ptr(),
                &raw const (*GC_CYCLE_EVENT.p()).main_thread_atomic.base.sweep_duration_us,
                &70000,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_isize(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.main_thread.mark_duration_us".as_ptr(),
                c"40000".as_ptr(),
                &raw const (*GC_CYCLE_EVENT.p()).main_thread.base.mark_duration_us,
                &40000,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_isize(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.main_thread.weak_duration_us".as_ptr(),
                c"50000".as_ptr(),
                &raw const (*GC_CYCLE_EVENT.p()).main_thread.weak_duration_us,
                &50000,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        233,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_isize(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.main_thread.compact_duration_us".as_ptr(),
                c"60000".as_ptr(),
                &raw const (*GC_CYCLE_EVENT.p()).main_thread.compact_duration_us,
                &60000,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        235,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_isize(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.main_thread.sweep_duration_us".as_ptr(),
                c"90000".as_ptr(),
                &raw const (*GC_CYCLE_EVENT.p()).main_thread.base.sweep_duration_us,
                &90000,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_isize(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.total.mark_duration_us".as_ptr(),
                c"120000".as_ptr(),
                &raw const (*GC_CYCLE_EVENT.p()).total.base.mark_duration_us,
                &120000,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_isize(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.total.weak_duration_us".as_ptr(),
                c"50000".as_ptr(),
                &raw const (*GC_CYCLE_EVENT.p()).total.weak_duration_us,
                &50000,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_isize(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.total.compact_duration_us".as_ptr(),
                c"60000".as_ptr(),
                &raw const (*GC_CYCLE_EVENT.p()).total.compact_duration_us,
                &60000,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_isize(
                &raw mut gtest_ar,
                c"MetricRecorderImpl::GCCycle_event.total.sweep_duration_us".as_ptr(),
                c"190000".as_ptr(),
                &raw const (*GC_CYCLE_EVENT.p()).total.base.sweep_duration_us,
                &190000,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Check collection rate and efficiency.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(
                &raw mut gtest_ar,
                c"0.7".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.collection_rate_in_percent".as_ptr(),
                0.7,
                (*GC_CYCLE_EVENT.p()).collection_rate_in_percent,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        244,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_f64(&raw mut gtest_ar, c"std::abs(MetricRecorderImpl::GCCycle_event.efficiency_in_bytes_per_us - (700.0 / (120000 + 50000 + 60000 + 190000)))".as_ptr(), c"kEfficiencyComparisonTolerance".as_ptr(), &abs_f64((*GC_CYCLE_EVENT.p()).efficiency_in_bytes_per_us - 700.0 / (120000i32 + 50000 + 60000 + 190000) as f64), EFFICIENCY_COMPARISON_TOLERANCE_STATIC.p());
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        249,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_f64(&raw mut gtest_ar, c"std::abs(MetricRecorderImpl::GCCycle_event .main_thread_efficiency_in_bytes_per_us - (700.0 / (40000 + 50000 + 60000 + 90000)))".as_ptr(), c"kEfficiencyComparisonTolerance".as_ptr(), &abs_f64((*GC_CYCLE_EVENT.p()).main_thread_efficiency_in_bytes_per_us - 700.0 / (40000i32 + 50000 + 60000 + 90000) as f64), EFFICIENCY_COMPARISON_TOLERANCE_STATIC.p());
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        253,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static METRIC_RECORDER_TEST_CYCLE_END_HISTOGRAM_REPORTS_CORRECT_VALUES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_metric_recorder_test_cycle_end_histogram_reports_correct_values_test_test_info() {
    *METRIC_RECORDER_TEST_CYCLE_END_HISTOGRAM_REPORTS_CORRECT_VALUES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMetricRecorderTestCycleEndHistogramReportsCorrectValuesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MetricRecorderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CycleEndHistogramReportsCorrectValues".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    150,
                );
                t_2.live()
            },
            get_type_id_metric_recorder_test(),
            SuiteApiResolver::<MetricRecorderTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver::<MetricRecorderTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                150,
            ),
            UniquePtrMetricRecorderTestCycleEndHistogramReportsCorrectValuesTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<MetricRecorderTestCycleEndHistogramReportsCorrectValuesTest>,
                >(TestFactoryImplVtable::<
                    MetricRecorderTestCycleEndHistogramReportsCorrectValuesTest,
                >::new_metric_recorder_test_cycle_end_histogram_reports_correct_values_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const EFFICIENCY_COMPARISON_TOLERANCE: f64 = 0.0005;

pub static EFFICIENCY_COMPARISON_TOLERANCE_STATIC: rt::Const<f64> = rt::Const::new(EFFICIENCY_COMPARISON_TOLERANCE);

impl MetricRecorderTestCycleEndHistogramReportsCorrectValuesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MetricRecorderTest::construct(this as *mut MetricRecorderTest);
        *(this as *mut *const rt::Table) =
            &raw const METRIC_RECORDER_TEST_CYCLE_END_HISTOGRAM_REPORTS_CORRECT_VALUES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MetricRecorderTest::destroy(this as *mut MetricRecorderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTestCycleEndHistogramReportsCorrectValuesTestVtable {
    pub destroy: unsafe fn(*mut MetricRecorderTestCycleEndHistogramReportsCorrectValuesTest),
    pub delete: unsafe fn(*mut MetricRecorderTestCycleEndHistogramReportsCorrectValuesTest),
    pub set_up: unsafe fn(*mut MetricRecorderTestCycleEndHistogramReportsCorrectValuesTest),
    pub tear_down: unsafe fn(*mut MetricRecorderTestCycleEndHistogramReportsCorrectValuesTest),
    pub test_body: unsafe fn(*mut MetricRecorderTestCycleEndHistogramReportsCorrectValuesTest),
    pub setup: unsafe fn(
        *mut MetricRecorderTestCycleEndHistogramReportsCorrectValuesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static METRIC_RECORDER_TEST_CYCLE_END_HISTOGRAM_REPORTS_CORRECT_VALUES_TEST_VTABLE: rt::Const<(
    rt::VTable<MetricRecorderTestCycleEndHistogramReportsCorrectValuesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MetricRecorderTestCycleEndHistogramReportsCorrectValuesTestVtable {
        destroy: MetricRecorderTestCycleEndHistogramReportsCorrectValuesTest::destroy,
        delete: |p0| unsafe {
            MetricRecorderTestCycleEndHistogramReportsCorrectValuesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MetricRecorderTestCycleEndHistogramReportsCorrectValuesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTestObjectSizeMetricsNoAllocationsTest {
    pub base: MetricRecorderTest,
}

impl MetricRecorderTestObjectSizeMetricsNoAllocationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Populate previous event.
        MetricRecorderTest::start_gc(this as *mut MetricRecorderTest);
        MetricRecorderTest::end_gc(this as *mut MetricRecorderTest, 1000);
        // Populate current event.
        MetricRecorderTest::start_gc(this as *mut MetricRecorderTest);
        MetricRecorderTest::end_gc(this as *mut MetricRecorderTest, 800);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, isize>(
                &raw mut gtest_ar,
                c"1000u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.objects.before_bytes".as_ptr(),
                &1000,
                &raw const (*GC_CYCLE_EVENT.p()).objects.before_bytes,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, isize>(
                &raw mut gtest_ar,
                c"800u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.objects.after_bytes".as_ptr(),
                &800,
                &raw const (*GC_CYCLE_EVENT.p()).objects.after_bytes,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        264,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, isize>(
                &raw mut gtest_ar,
                c"200u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.objects.freed_bytes".as_ptr(),
                &200,
                &raw const (*GC_CYCLE_EVENT.p()).objects.freed_bytes,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        265,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, isize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.memory.before_bytes".as_ptr(),
                &0,
                &raw const (*GC_CYCLE_EVENT.p()).memory.before_bytes,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        266,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, isize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.memory.after_bytes".as_ptr(),
                &0,
                &raw const (*GC_CYCLE_EVENT.p()).memory.after_bytes,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        267,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, isize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.memory.freed_bytes".as_ptr(),
                &0,
                &raw const (*GC_CYCLE_EVENT.p()).memory.freed_bytes,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        268,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static METRIC_RECORDER_TEST_OBJECT_SIZE_METRICS_NO_ALLOCATIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_metric_recorder_test_object_size_metrics_no_allocations_test_test_info() {
    *METRIC_RECORDER_TEST_OBJECT_SIZE_METRICS_NO_ALLOCATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMetricRecorderTestObjectSizeMetricsNoAllocationsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MetricRecorderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ObjectSizeMetricsNoAllocations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    256,
                );
                t_2.live()
            },
            get_type_id_metric_recorder_test(),
            SuiteApiResolver::<MetricRecorderTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver::<MetricRecorderTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                256,
            ),
            UniquePtrMetricRecorderTestObjectSizeMetricsNoAllocationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MetricRecorderTestObjectSizeMetricsNoAllocationsTest>>(TestFactoryImplVtable::<MetricRecorderTestObjectSizeMetricsNoAllocationsTest>::new_metric_recorder_test_object_size_metrics_no_allocations_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MetricRecorderTestObjectSizeMetricsNoAllocationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MetricRecorderTest::construct(this as *mut MetricRecorderTest);
        *(this as *mut *const rt::Table) =
            &raw const METRIC_RECORDER_TEST_OBJECT_SIZE_METRICS_NO_ALLOCATIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MetricRecorderTest::destroy(this as *mut MetricRecorderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTestObjectSizeMetricsNoAllocationsTestVtable {
    pub destroy: unsafe fn(*mut MetricRecorderTestObjectSizeMetricsNoAllocationsTest),
    pub delete: unsafe fn(*mut MetricRecorderTestObjectSizeMetricsNoAllocationsTest),
    pub set_up: unsafe fn(*mut MetricRecorderTestObjectSizeMetricsNoAllocationsTest),
    pub tear_down: unsafe fn(*mut MetricRecorderTestObjectSizeMetricsNoAllocationsTest),
    pub test_body: unsafe fn(*mut MetricRecorderTestObjectSizeMetricsNoAllocationsTest),
    pub setup:
        unsafe fn(*mut MetricRecorderTestObjectSizeMetricsNoAllocationsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static METRIC_RECORDER_TEST_OBJECT_SIZE_METRICS_NO_ALLOCATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<MetricRecorderTestObjectSizeMetricsNoAllocationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MetricRecorderTestObjectSizeMetricsNoAllocationsTestVtable {
        destroy: MetricRecorderTestObjectSizeMetricsNoAllocationsTest::destroy,
        delete: |p0| unsafe {
            MetricRecorderTestObjectSizeMetricsNoAllocationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MetricRecorderTestObjectSizeMetricsNoAllocationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTestObjectSizeMetricsWithAllocationsTest {
    pub base: MetricRecorderTest,
}

impl MetricRecorderTestObjectSizeMetricsWithAllocationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Populate previous event.
        MetricRecorderTest::start_gc(this as *mut MetricRecorderTest);
        MetricRecorderTest::end_gc(this as *mut MetricRecorderTest, 1000);
        // Populate current event.
        MetricRecorderTest::start_gc(this as *mut MetricRecorderTest);
        StatsCollector::notify_allocation((*this).base.stats, 300);
        StatsCollector::notify_allocated_memory((*this).base.stats, 1400);
        StatsCollector::notify_freed_memory((*this).base.stats, 700);
        StatsCollector::notify_marking_completed((*this).base.stats, 800);
        StatsCollector::notify_allocation((*this).base.stats, 150);
        StatsCollector::notify_allocated_memory((*this).base.stats, 1000);
        StatsCollector::notify_freed_memory((*this).base.stats, 400);
        StatsCollector::notify_sweeping_completed((*this).base.stats, HeapSweepingType::Atomic);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, isize>(
                &raw mut gtest_ar,
                c"1300u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.objects.before_bytes".as_ptr(),
                &1300,
                &raw const (*GC_CYCLE_EVENT.p()).objects.before_bytes,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        285,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"800".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.objects.after_bytes".as_ptr(),
                &800,
                &raw const (*GC_CYCLE_EVENT.p()).objects.after_bytes,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        286,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, isize>(
                &raw mut gtest_ar,
                c"500u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.objects.freed_bytes".as_ptr(),
                &500,
                &raw const (*GC_CYCLE_EVENT.p()).objects.freed_bytes,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        287,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, isize>(
                &raw mut gtest_ar,
                c"700u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.memory.before_bytes".as_ptr(),
                &700,
                &raw const (*GC_CYCLE_EVENT.p()).memory.before_bytes,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        288,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, isize>(
                &raw mut gtest_ar,
                c"300u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.memory.after_bytes".as_ptr(),
                &300,
                &raw const (*GC_CYCLE_EVENT.p()).memory.after_bytes,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        289,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, isize>(
                &raw mut gtest_ar,
                c"400u".as_ptr(),
                c"MetricRecorderImpl::GCCycle_event.memory.freed_bytes".as_ptr(),
                &400,
                &raw const (*GC_CYCLE_EVENT.p()).memory.freed_bytes,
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
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                        290,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static METRIC_RECORDER_TEST_OBJECT_SIZE_METRICS_WITH_ALLOCATIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_metric_recorder_test_object_size_metrics_with_allocations_test_test_info() {
    *METRIC_RECORDER_TEST_OBJECT_SIZE_METRICS_WITH_ALLOCATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMetricRecorderTestObjectSizeMetricsWithAllocationsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MetricRecorderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ObjectSizeMetricsWithAllocations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    271,
                );
                t_2.live()
            },
            get_type_id_metric_recorder_test(),
            SuiteApiResolver::<MetricRecorderTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                271,
            ),
            SuiteApiResolver::<MetricRecorderTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".as_ptr(),
                271,
            ),
            UniquePtrMetricRecorderTestObjectSizeMetricsWithAllocationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MetricRecorderTestObjectSizeMetricsWithAllocationsTest>>(TestFactoryImplVtable::<MetricRecorderTestObjectSizeMetricsWithAllocationsTest>::new_metric_recorder_test_object_size_metrics_with_allocations_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MetricRecorderTestObjectSizeMetricsWithAllocationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MetricRecorderTest::construct(this as *mut MetricRecorderTest);
        *(this as *mut *const rt::Table) =
            &raw const METRIC_RECORDER_TEST_OBJECT_SIZE_METRICS_WITH_ALLOCATIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MetricRecorderTest::destroy(this as *mut MetricRecorderTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetricRecorderTestObjectSizeMetricsWithAllocationsTestVtable {
    pub destroy: unsafe fn(*mut MetricRecorderTestObjectSizeMetricsWithAllocationsTest),
    pub delete: unsafe fn(*mut MetricRecorderTestObjectSizeMetricsWithAllocationsTest),
    pub set_up: unsafe fn(*mut MetricRecorderTestObjectSizeMetricsWithAllocationsTest),
    pub tear_down: unsafe fn(*mut MetricRecorderTestObjectSizeMetricsWithAllocationsTest),
    pub test_body: unsafe fn(*mut MetricRecorderTestObjectSizeMetricsWithAllocationsTest),
    pub setup:
        unsafe fn(*mut MetricRecorderTestObjectSizeMetricsWithAllocationsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static METRIC_RECORDER_TEST_OBJECT_SIZE_METRICS_WITH_ALLOCATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<MetricRecorderTestObjectSizeMetricsWithAllocationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MetricRecorderTestObjectSizeMetricsWithAllocationsTestVtable {
        destroy: MetricRecorderTestObjectSizeMetricsWithAllocationsTest::destroy,
        delete: |p0| unsafe {
            MetricRecorderTestObjectSizeMetricsWithAllocationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MetricRecorderTestObjectSizeMetricsWithAllocationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
