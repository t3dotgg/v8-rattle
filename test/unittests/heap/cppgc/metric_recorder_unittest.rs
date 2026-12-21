// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/metric-recorder-unittest.cc

use std::ptr;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
use crate::lib::math::abs_f64;
use crate::lib::memory::{
    UniquePtrMetricRecorderTestCycleEndHistogramReportsCorrectValuesTest,
    UniquePtrMetricRecorderTestCycleEndMetricsReportedOnGcEndTest,
    UniquePtrMetricRecorderTestIncrementalScopesReportedImmediatelyTest,
    UniquePtrMetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest,
    UniquePtrMetricRecorderTestObjectSizeMetricsNoAllocationsTest,
    UniquePtrMetricRecorderTestObjectSizeMetricsWithAllocationsTest, allocator, default_delete, make_unique,
    unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::platform::time::TimeDelta;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, IsForcedGC};
use crate::src::heap::cppgc_internal::metric_recorder::{
    GCCycle, MainThreadIncrementalMark, MainThreadIncrementalSweep, MetricRecorder,
};
use crate::src::heap::cppgc_internal::stats_collector::{
    ConcurrentScopeId, InternalScope, ScopeContext, StatsCollector, StatsCollectorScopeId, TraceCategory,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_lt_f64, cmp_helper_lt_isize_u32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_metric_recorder_test;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_double_eq, expect_eq, expect_eq_2, expect_ge,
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
pub struct MetricRecorderImpl {
    pub base: MetricRecorder,
}

rt::derives!(MetricRecorderImpl, base: MetricRecorder);

impl MetricRecorderImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MetricRecorder::new() };
        this.vptr = Ptr::new(rt::table!(METRIC_RECORDER_IMPL_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MetricRecorderImplVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { MetricRecorder::destroy(self); }

    #[inline]
    pub unsafe fn add_main_thread_event(&self, event: Ptr<GCCycle>) {
        *GC_CYCLE_EVENT.p().m() = *event;
        *GC_CYCLE_CALLCOUNT.p().m() = (*GC_CYCLE_CALLCOUNT.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn add_main_thread_event_main_thread_incremental_mark(&self, event: Ptr<MainThreadIncrementalMark>) {
        *MAIN_THREAD_INCREMENTAL_MARK_EVENT.p().m() = *event;
        *MAIN_THREAD_INCREMENTAL_MARK_CALLCOUNT.p().m() = (*MAIN_THREAD_INCREMENTAL_MARK_CALLCOUNT.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn add_main_thread_event_main_thread_incremental_sweep(&self, event: Ptr<MainThreadIncrementalSweep>) {
        *MAIN_THREAD_INCREMENTAL_SWEEP_EVENT.p().m() = *event;
        *MAIN_THREAD_INCREMENTAL_SWEEP_CALLCOUNT.p().m() =
            (*MAIN_THREAD_INCREMENTAL_SWEEP_CALLCOUNT.p()).wrapping_add(1);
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
        type_info: ptr::null(),
        slots: MetricRecorderImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            add_main_thread_event: |p0, p1| unsafe { (*p0).add_main_thread_event(Ptr::new(p1)) },
            add_main_thread_event_2: |p0, p1| unsafe {
                (*p0).add_main_thread_event_main_thread_incremental_mark(Ptr::new(p1))
            },
            add_main_thread_event_3: |p0, p1| unsafe {
                (*p0).add_main_thread_event_main_thread_incremental_sweep(Ptr::new(p1))
            },
        },
    },));

pub static GC_CYCLE_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

pub static GC_CYCLE_EVENT: rt::Global<GCCycle> = rt::Global::zeroed();

pub unsafe fn start_gc_cycle_event() { GC_CYCLE_EVENT.p().construct(); }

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
    pub stats: Ptr<StatsCollector>,
}

rt::derives!(MetricRecorderTest, base: TestWithHeap);

impl MetricRecorderTest {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(METRIC_RECORDER_TEST_VTABLE));
        self.m().stats = Heap::from_mut(self.get_heap()).stats_collector();
        self.stats.set_metric_recorder(unique_ptr::<MetricRecorder, default_delete<MetricRecorder>>::from_unique_ptr(
            Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<MetricRecorderImpl, default_delete<MetricRecorderImpl>>>(
                    MetricRecorderImpl::new(),
                ))
                .0,
            ),
        ));
    }

    #[inline]
    pub unsafe fn start_gc(&self) {
        self.stats.notify_marking_started(CollectionType::Major, HeapMarkingType::Incremental, IsForcedGC::NotForced);
    }

    #[inline]
    pub unsafe fn end_gc(&self, marked_bytes: usize) {
        self.stats.notify_marking_completed(marked_bytes);
        self.stats.notify_sweeping_completed(HeapSweepingType::Incremental);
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
        type_info: ptr::null(),
        slots: MetricRecorderTestVtable {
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
pub struct MetricRecorderTestIncrementalScopesReportedImmediatelyTest {
    pub base: MetricRecorderTest,
}

rt::derives!(MetricRecorderTestIncrementalScopesReportedImmediatelyTest, base: MetricRecorderTest);

impl MetricRecorderTestIncrementalScopesReportedImmediatelyTest {
    pub unsafe fn test_body(&self) {
        *GC_CYCLE_CALLCOUNT.p().m() = 0;
        *MAIN_THREAD_INCREMENTAL_MARK_CALLCOUNT.p().m() = 0;
        *MAIN_THREAD_INCREMENTAL_SWEEP_CALLCOUNT.p().m() = 0;
        self.start_gc();
        {
            expect_eq!(
                Ptr::to(&mut 0),
                MAIN_THREAD_INCREMENTAL_MARK_CALLCOUNT.p(),
                u32,
                usize,
                c"0u",
                c"MetricRecorderImpl::MainThreadIncrementalMark_callcount",
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
                73
            );
            {
                rt::scoped!(InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>, scope = <InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::new(Heap::from_mut(self.get_heap()).stats_collector(), StatsCollectorScopeId::IncrementalMark));
                scope.decrease_start_time_for_testing(TimeDelta::from_milliseconds(1));
            }
            expect_eq!(
                Ptr::to(&mut 1),
                MAIN_THREAD_INCREMENTAL_MARK_CALLCOUNT.p(),
                u32,
                usize,
                c"1u",
                c"MetricRecorderImpl::MainThreadIncrementalMark_callcount",
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
                81
            );
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_isize_u32(c"0u".p(), c"MetricRecorderImpl::MainThreadIncrementalMark_event.duration_us".p(), Ptr::to(&mut 0), MAIN_THREAD_INCREMENTAL_MARK_EVENT.p().duration_us.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".p(),
                        83,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            expect_eq!(
                Ptr::to(&mut 0),
                MAIN_THREAD_INCREMENTAL_SWEEP_CALLCOUNT.p(),
                u32,
                usize,
                c"0u",
                c"MetricRecorderImpl::MainThreadIncrementalSweep_callcount",
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
                86
            );
            {
                rt::scoped!(InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>, scope = <InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::new(Heap::from_mut(self.get_heap()).stats_collector(), StatsCollectorScopeId::IncrementalSweep));
                scope.decrease_start_time_for_testing(TimeDelta::from_milliseconds(1));
            }
            expect_eq!(
                Ptr::to(&mut 1),
                MAIN_THREAD_INCREMENTAL_SWEEP_CALLCOUNT.p(),
                u32,
                usize,
                c"1u",
                c"MetricRecorderImpl::MainThreadIncrementalSweep_callcount",
                c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
                94
            );
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_isize_u32(c"0u".p(), c"MetricRecorderImpl::MainThreadIncrementalSweep_event.duration_us".p(), Ptr::to(&mut 0), MAIN_THREAD_INCREMENTAL_SWEEP_EVENT.p().duration_us.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".p(),
                        96,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 0),
            GC_CYCLE_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"MetricRecorderImpl::GCCycle_callcount",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            98
        );
        self.end_gc(0);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MetricRecorderTest".p(), rt::zeroed!(allocator<i8>))).0), c"IncrementalScopesReportedImmediately".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 67)).0), get_type_id_metric_recorder_test(), SuiteApiResolver::<MetricRecorderTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".p(), 67), SuiteApiResolver::<MetricRecorderTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".p(), 67), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMetricRecorderTestIncrementalScopesReportedImmediatelyTest>(TestFactoryImpl::<MetricRecorderTestIncrementalScopesReportedImmediatelyTest>::new_metric_recorder_test_incremental_scopes_reported_immediately_test())).0).release().cast())
    };
}

impl MetricRecorderTestIncrementalScopesReportedImmediatelyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MetricRecorderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(METRIC_RECORDER_TEST_INCREMENTAL_SCOPES_REPORTED_IMMEDIATELY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MetricRecorderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MetricRecorderTestIncrementalScopesReportedImmediatelyTestVtable {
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
pub struct MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest {
    pub base: MetricRecorderTest,
}

rt::derives!(MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest, base: MetricRecorderTest);

impl MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest {
    pub unsafe fn test_body(&self) {
        *GC_CYCLE_CALLCOUNT.p().m() = 0;
        *MAIN_THREAD_INCREMENTAL_MARK_CALLCOUNT.p().m() = 0;
        *MAIN_THREAD_INCREMENTAL_SWEEP_CALLCOUNT.p().m() = 0;
        self.start_gc();
        {
            let _scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                Heap::from_mut(self.get_heap()).stats_collector(),
                StatsCollectorScopeId::AtomicMark,
            ));
        }
        {
            let _scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                Heap::from_mut(self.get_heap()).stats_collector(),
                StatsCollectorScopeId::AtomicWeak,
            ));
        }
        {
            let _scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                Heap::from_mut(self.get_heap()).stats_collector(),
                StatsCollectorScopeId::AtomicCompact,
            ));
        }
        {
            let _scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                Heap::from_mut(self.get_heap()).stats_collector(),
                StatsCollectorScopeId::AtomicSweep,
            ));
        }
        {
            let _scope = rt::scoped(InternalScope::<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::ConcurrentThread as u32 },
                ConcurrentScopeId,
            >::new(
                Heap::from_mut(self.get_heap()).stats_collector(),
                ConcurrentScopeId::ConcurrentMark,
            ));
        }
        {
            let _scope = rt::scoped(InternalScope::<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::ConcurrentThread as u32 },
                ConcurrentScopeId,
            >::new(
                Heap::from_mut(self.get_heap()).stats_collector(),
                ConcurrentScopeId::ConcurrentSweep,
            ));
        }
        expect_eq!(
            Ptr::to(&mut 0),
            MAIN_THREAD_INCREMENTAL_MARK_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"MetricRecorderImpl::MainThreadIncrementalMark_callcount",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            133
        );
        expect_eq!(
            Ptr::to(&mut 0),
            MAIN_THREAD_INCREMENTAL_SWEEP_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"MetricRecorderImpl::MainThreadIncrementalSweep_callcount",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            134
        );
        expect_eq!(
            Ptr::to(&mut 0),
            GC_CYCLE_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"MetricRecorderImpl::GCCycle_callcount",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            135
        );
        self.end_gc(0);
    }
}

pub static METRIC_RECORDER_TEST_NON_INCREMENTAL_SCOPES_NOT_REPORTED_IMMEDIATELY_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_metric_recorder_test_non_incremental_scopes_not_reported_immediately_test_test_info() {
    *METRIC_RECORDER_TEST_NON_INCREMENTAL_SCOPES_NOT_REPORTED_IMMEDIATELY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MetricRecorderTest".p(), rt::zeroed!(allocator<i8>))).0), c"NonIncrementalScopesNotReportedImmediately".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 102)).0), get_type_id_metric_recorder_test(), SuiteApiResolver::<MetricRecorderTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".p(), 102), SuiteApiResolver::<MetricRecorderTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".p(), 102), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest>(TestFactoryImpl::<MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest>::new_metric_recorder_test_non_incremental_scopes_not_reported_immediately_test())).0).release().cast())
    };
}

impl MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MetricRecorderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(METRIC_RECORDER_TEST_NON_INCREMENTAL_SCOPES_NOT_REPORTED_IMMEDIATELY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MetricRecorderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MetricRecorderTestNonIncrementalScopesNotReportedImmediatelyTestVtable {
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
pub struct MetricRecorderTestCycleEndMetricsReportedOnGcEndTest {
    pub base: MetricRecorderTest,
}

rt::derives!(MetricRecorderTestCycleEndMetricsReportedOnGcEndTest, base: MetricRecorderTest);

impl MetricRecorderTestCycleEndMetricsReportedOnGcEndTest {
    pub unsafe fn test_body(&self) {
        *GC_CYCLE_CALLCOUNT.p().m() = 0;
        *MAIN_THREAD_INCREMENTAL_MARK_CALLCOUNT.p().m() = 0;
        *MAIN_THREAD_INCREMENTAL_SWEEP_CALLCOUNT.p().m() = 0;
        self.start_gc();
        self.end_gc(0);
        expect_eq!(
            Ptr::to(&mut 0),
            MAIN_THREAD_INCREMENTAL_MARK_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"MetricRecorderImpl::MainThreadIncrementalMark_callcount",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            145
        );
        expect_eq!(
            Ptr::to(&mut 0),
            MAIN_THREAD_INCREMENTAL_SWEEP_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"MetricRecorderImpl::MainThreadIncrementalSweep_callcount",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            146
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            GC_CYCLE_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"MetricRecorderImpl::GCCycle_callcount",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            147
        );
    }
}

pub static METRIC_RECORDER_TEST_CYCLE_END_METRICS_REPORTED_ON_GC_END_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_metric_recorder_test_cycle_end_metrics_reported_on_gc_end_test_test_info() {
    *METRIC_RECORDER_TEST_CYCLE_END_METRICS_REPORTED_ON_GC_END_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MetricRecorderTest".p(), rt::zeroed!(allocator<i8>))).0), c"CycleEndMetricsReportedOnGcEnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 139)).0), get_type_id_metric_recorder_test(), SuiteApiResolver::<MetricRecorderTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".p(), 139), SuiteApiResolver::<MetricRecorderTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".p(), 139), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMetricRecorderTestCycleEndMetricsReportedOnGcEndTest>(TestFactoryImpl::<MetricRecorderTestCycleEndMetricsReportedOnGcEndTest>::new_metric_recorder_test_cycle_end_metrics_reported_on_gc_end_test())).0).release().cast())
    };
}

impl MetricRecorderTestCycleEndMetricsReportedOnGcEndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MetricRecorderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(METRIC_RECORDER_TEST_CYCLE_END_METRICS_REPORTED_ON_GC_END_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MetricRecorderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MetricRecorderTestCycleEndMetricsReportedOnGcEndTestVtable {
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
pub struct MetricRecorderTestCycleEndHistogramReportsCorrectValuesTest {
    pub base: MetricRecorderTest,
}

rt::derives!(MetricRecorderTestCycleEndHistogramReportsCorrectValuesTest, base: MetricRecorderTest);

impl MetricRecorderTestCycleEndHistogramReportsCorrectValuesTest {
    pub unsafe fn test_body(&self) {
        self.start_gc();
        {
            // Warmup scope to make sure everything is loaded in memory and reduce noise
            // in timing measurements.
            let _scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                Heap::from_mut(self.get_heap()).stats_collector(),
                StatsCollectorScopeId::IncrementalMark,
            ));
        }
        self.end_gc(1000);
        self.start_gc();
        {
            rt::scoped!(InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>, scope = <InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::new(Heap::from_mut(self.get_heap()).stats_collector(), StatsCollectorScopeId::IncrementalMark));
            scope.decrease_start_time_for_testing(TimeDelta::from_milliseconds(10));
        }
        {
            rt::scoped!(InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>, scope = <InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::new(Heap::from_mut(self.get_heap()).stats_collector(), StatsCollectorScopeId::IncrementalSweep));
            scope.decrease_start_time_for_testing(TimeDelta::from_milliseconds(20));
        }
        {
            rt::scoped!(InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>, scope = <InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::new(Heap::from_mut(self.get_heap()).stats_collector(), StatsCollectorScopeId::AtomicMark));
            scope.decrease_start_time_for_testing(TimeDelta::from_milliseconds(30));
        }
        {
            rt::scoped!(InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>, scope = <InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::new(Heap::from_mut(self.get_heap()).stats_collector(), StatsCollectorScopeId::AtomicWeak));
            scope.decrease_start_time_for_testing(TimeDelta::from_milliseconds(50));
        }
        {
            rt::scoped!(InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>, scope = <InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::new(Heap::from_mut(self.get_heap()).stats_collector(), StatsCollectorScopeId::AtomicCompact));
            scope.decrease_start_time_for_testing(TimeDelta::from_milliseconds(60));
        }
        {
            rt::scoped!(InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>, scope = <InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::new(Heap::from_mut(self.get_heap()).stats_collector(), StatsCollectorScopeId::AtomicSweep));
            scope.decrease_start_time_for_testing(TimeDelta::from_milliseconds(70));
        }
        {
            rt::scoped!(InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::ConcurrentThread as u32 }, ConcurrentScopeId>, scope = InternalScope::<{ TraceCategory::Enabled as u32 }, { ScopeContext::ConcurrentThread as u32 }, ConcurrentScopeId>::new(Heap::from_mut(self.get_heap()).stats_collector(), ConcurrentScopeId::ConcurrentMark));
            scope.decrease_start_time_for_testing(TimeDelta::from_milliseconds(80));
        }
        {
            rt::scoped!(InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::ConcurrentThread as u32 }, ConcurrentScopeId>, scope = InternalScope::<{ TraceCategory::Enabled as u32 }, { ScopeContext::ConcurrentThread as u32 }, ConcurrentScopeId>::new(Heap::from_mut(self.get_heap()).stats_collector(), ConcurrentScopeId::ConcurrentSweep));
            scope.decrease_start_time_for_testing(TimeDelta::from_milliseconds(100));
        }
        self.end_gc(300);
        // Check durations.
        expect_ge!(
            GC_CYCLE_EVENT.p().main_thread_incremental.mark_duration_us.p(),
            Ptr::to(&mut 10000),
            c"MetricRecorderImpl::GCCycle_event.main_thread_incremental .mark_duration_us",
            c"10000",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            214
        );
        expect_ge!(
            GC_CYCLE_EVENT.p().main_thread_incremental.sweep_duration_us.p(),
            Ptr::to(&mut 20000),
            c"MetricRecorderImpl::GCCycle_event.main_thread_incremental .sweep_duration_us",
            c"20000",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            217
        );
        expect_ge!(
            GC_CYCLE_EVENT.p().main_thread_atomic.mark_duration_us.p(),
            Ptr::to(&mut 30000),
            c"MetricRecorderImpl::GCCycle_event.main_thread_atomic.mark_duration_us",
            c"30000",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            220
        );
        expect_ge!(
            GC_CYCLE_EVENT.p().main_thread_atomic.weak_duration_us.p(),
            Ptr::to(&mut 50000),
            c"MetricRecorderImpl::GCCycle_event.main_thread_atomic.weak_duration_us",
            c"50000",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            223
        );
        expect_ge!(
            GC_CYCLE_EVENT.p().main_thread_atomic.compact_duration_us.p(),
            Ptr::to(&mut 60000),
            c"MetricRecorderImpl::GCCycle_event.main_thread_atomic.compact_duration_us",
            c"60000",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            226
        );
        expect_ge!(
            GC_CYCLE_EVENT.p().main_thread_atomic.sweep_duration_us.p(),
            Ptr::to(&mut 70000),
            c"MetricRecorderImpl::GCCycle_event.main_thread_atomic.sweep_duration_us",
            c"70000",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            229
        );
        expect_ge!(
            GC_CYCLE_EVENT.p().main_thread.mark_duration_us.p(),
            Ptr::to(&mut 40000),
            c"MetricRecorderImpl::GCCycle_event.main_thread.mark_duration_us",
            c"40000",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            231
        );
        expect_ge!(
            GC_CYCLE_EVENT.p().main_thread.weak_duration_us.p(),
            Ptr::to(&mut 50000),
            c"MetricRecorderImpl::GCCycle_event.main_thread.weak_duration_us",
            c"50000",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            233
        );
        expect_ge!(
            GC_CYCLE_EVENT.p().main_thread.compact_duration_us.p(),
            Ptr::to(&mut 60000),
            c"MetricRecorderImpl::GCCycle_event.main_thread.compact_duration_us",
            c"60000",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            235
        );
        expect_ge!(
            GC_CYCLE_EVENT.p().main_thread.sweep_duration_us.p(),
            Ptr::to(&mut 90000),
            c"MetricRecorderImpl::GCCycle_event.main_thread.sweep_duration_us",
            c"90000",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            237
        );
        expect_ge!(
            GC_CYCLE_EVENT.p().total.mark_duration_us.p(),
            Ptr::to(&mut 120000),
            c"MetricRecorderImpl::GCCycle_event.total.mark_duration_us",
            c"120000",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            238
        );
        expect_ge!(
            GC_CYCLE_EVENT.p().total.weak_duration_us.p(),
            Ptr::to(&mut 50000),
            c"MetricRecorderImpl::GCCycle_event.total.weak_duration_us",
            c"50000",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            239
        );
        expect_ge!(
            GC_CYCLE_EVENT.p().total.compact_duration_us.p(),
            Ptr::to(&mut 60000),
            c"MetricRecorderImpl::GCCycle_event.total.compact_duration_us",
            c"60000",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            240
        );
        expect_ge!(
            GC_CYCLE_EVENT.p().total.sweep_duration_us.p(),
            Ptr::to(&mut 190000),
            c"MetricRecorderImpl::GCCycle_event.total.sweep_duration_us",
            c"190000",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            241
        );
        // Check collection rate and efficiency.
        expect_double_eq!(
            0.7,
            GC_CYCLE_EVENT.collection_rate_in_percent,
            c"0.7",
            c"MetricRecorderImpl::GCCycle_event.collection_rate_in_percent",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            244
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_f64(c"std::abs(MetricRecorderImpl::GCCycle_event.efficiency_in_bytes_per_us - (700.0 / (120000 + 50000 + 60000 + 190000)))".p(), c"kEfficiencyComparisonTolerance".p(), Ptr::to(&mut abs_f64(GC_CYCLE_EVENT.efficiency_in_bytes_per_us - 700.0 / (120000i32 + 50000 + 60000 + 190000) as f64)), EFFICIENCY_COMPARISON_TOLERANCE_STATIC.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".p(),
                        249,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_f64(c"std::abs(MetricRecorderImpl::GCCycle_event .main_thread_efficiency_in_bytes_per_us - (700.0 / (40000 + 50000 + 60000 + 90000)))".p(), c"kEfficiencyComparisonTolerance".p(), Ptr::to(&mut abs_f64(GC_CYCLE_EVENT.main_thread_efficiency_in_bytes_per_us - 700.0 / (40000i32 + 50000 + 60000 + 90000) as f64)), EFFICIENCY_COMPARISON_TOLERANCE_STATIC.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".p(),
                    253,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static METRIC_RECORDER_TEST_CYCLE_END_HISTOGRAM_REPORTS_CORRECT_VALUES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_metric_recorder_test_cycle_end_histogram_reports_correct_values_test_test_info() {
    *METRIC_RECORDER_TEST_CYCLE_END_HISTOGRAM_REPORTS_CORRECT_VALUES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MetricRecorderTest".p(), rt::zeroed!(allocator<i8>))).0), c"CycleEndHistogramReportsCorrectValues".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 150)).0), get_type_id_metric_recorder_test(), SuiteApiResolver::<MetricRecorderTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".p(), 150), SuiteApiResolver::<MetricRecorderTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".p(), 150), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMetricRecorderTestCycleEndHistogramReportsCorrectValuesTest>(TestFactoryImpl::<MetricRecorderTestCycleEndHistogramReportsCorrectValuesTest>::new_metric_recorder_test_cycle_end_histogram_reports_correct_values_test())).0).release().cast())
    };
}

pub const EFFICIENCY_COMPARISON_TOLERANCE: f64 = 0.0005;

pub static EFFICIENCY_COMPARISON_TOLERANCE_STATIC: rt::Const<f64> = rt::Const::new(EFFICIENCY_COMPARISON_TOLERANCE);

impl MetricRecorderTestCycleEndHistogramReportsCorrectValuesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MetricRecorderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(METRIC_RECORDER_TEST_CYCLE_END_HISTOGRAM_REPORTS_CORRECT_VALUES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MetricRecorderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MetricRecorderTestCycleEndHistogramReportsCorrectValuesTestVtable {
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
pub struct MetricRecorderTestObjectSizeMetricsNoAllocationsTest {
    pub base: MetricRecorderTest,
}

rt::derives!(MetricRecorderTestObjectSizeMetricsNoAllocationsTest, base: MetricRecorderTest);

impl MetricRecorderTestObjectSizeMetricsNoAllocationsTest {
    pub unsafe fn test_body(&self) {
        // Populate previous event.
        self.start_gc();
        self.end_gc(1000);
        // Populate current event.
        self.start_gc();
        self.end_gc(800);
        expect_eq!(
            Ptr::to(&mut 1000),
            GC_CYCLE_EVENT.p().objects.before_bytes.p(),
            u32,
            isize,
            c"1000u",
            c"MetricRecorderImpl::GCCycle_event.objects.before_bytes",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            263
        );
        expect_eq!(
            Ptr::to(&mut 800),
            GC_CYCLE_EVENT.p().objects.after_bytes.p(),
            u32,
            isize,
            c"800u",
            c"MetricRecorderImpl::GCCycle_event.objects.after_bytes",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            264
        );
        expect_eq!(
            Ptr::to(&mut 200),
            GC_CYCLE_EVENT.p().objects.freed_bytes.p(),
            u32,
            isize,
            c"200u",
            c"MetricRecorderImpl::GCCycle_event.objects.freed_bytes",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            265
        );
        expect_eq!(
            Ptr::to(&mut 0),
            GC_CYCLE_EVENT.p().memory.before_bytes.p(),
            u32,
            isize,
            c"0u",
            c"MetricRecorderImpl::GCCycle_event.memory.before_bytes",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            266
        );
        expect_eq!(
            Ptr::to(&mut 0),
            GC_CYCLE_EVENT.p().memory.after_bytes.p(),
            u32,
            isize,
            c"0u",
            c"MetricRecorderImpl::GCCycle_event.memory.after_bytes",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            267
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            GC_CYCLE_EVENT.p().memory.freed_bytes.p(),
            u32,
            isize,
            c"0u",
            c"MetricRecorderImpl::GCCycle_event.memory.freed_bytes",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            268
        );
    }
}

pub static METRIC_RECORDER_TEST_OBJECT_SIZE_METRICS_NO_ALLOCATIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_metric_recorder_test_object_size_metrics_no_allocations_test_test_info() {
    *METRIC_RECORDER_TEST_OBJECT_SIZE_METRICS_NO_ALLOCATIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MetricRecorderTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectSizeMetricsNoAllocations".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 256)).0), get_type_id_metric_recorder_test(), SuiteApiResolver::<MetricRecorderTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".p(), 256), SuiteApiResolver::<MetricRecorderTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".p(), 256), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMetricRecorderTestObjectSizeMetricsNoAllocationsTest>(TestFactoryImpl::<MetricRecorderTestObjectSizeMetricsNoAllocationsTest>::new_metric_recorder_test_object_size_metrics_no_allocations_test())).0).release().cast())
    };
}

impl MetricRecorderTestObjectSizeMetricsNoAllocationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MetricRecorderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(METRIC_RECORDER_TEST_OBJECT_SIZE_METRICS_NO_ALLOCATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MetricRecorderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MetricRecorderTestObjectSizeMetricsNoAllocationsTestVtable {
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
pub struct MetricRecorderTestObjectSizeMetricsWithAllocationsTest {
    pub base: MetricRecorderTest,
}

rt::derives!(MetricRecorderTestObjectSizeMetricsWithAllocationsTest, base: MetricRecorderTest);

impl MetricRecorderTestObjectSizeMetricsWithAllocationsTest {
    pub unsafe fn test_body(&self) {
        // Populate previous event.
        self.start_gc();
        self.end_gc(1000);
        // Populate current event.
        self.start_gc();
        self.stats.notify_allocation(300);
        self.stats.notify_allocated_memory(1400);
        self.stats.notify_freed_memory(700);
        self.stats.notify_marking_completed(800);
        self.stats.notify_allocation(150);
        self.stats.notify_allocated_memory(1000);
        self.stats.notify_freed_memory(400);
        self.stats.notify_sweeping_completed(HeapSweepingType::Atomic);
        expect_eq!(
            Ptr::to(&mut 1300),
            GC_CYCLE_EVENT.p().objects.before_bytes.p(),
            u32,
            isize,
            c"1300u",
            c"MetricRecorderImpl::GCCycle_event.objects.before_bytes",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            285
        );
        expect_eq!(
            Ptr::to(&mut 800),
            GC_CYCLE_EVENT.p().objects.after_bytes.p(),
            i32,
            isize,
            c"800",
            c"MetricRecorderImpl::GCCycle_event.objects.after_bytes",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            286
        );
        expect_eq!(
            Ptr::to(&mut 500),
            GC_CYCLE_EVENT.p().objects.freed_bytes.p(),
            u32,
            isize,
            c"500u",
            c"MetricRecorderImpl::GCCycle_event.objects.freed_bytes",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            287
        );
        expect_eq!(
            Ptr::to(&mut 700),
            GC_CYCLE_EVENT.p().memory.before_bytes.p(),
            u32,
            isize,
            c"700u",
            c"MetricRecorderImpl::GCCycle_event.memory.before_bytes",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            288
        );
        expect_eq!(
            Ptr::to(&mut 300),
            GC_CYCLE_EVENT.p().memory.after_bytes.p(),
            u32,
            isize,
            c"300u",
            c"MetricRecorderImpl::GCCycle_event.memory.after_bytes",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            289
        );
        expect_eq_2!(
            Ptr::to(&mut 400),
            GC_CYCLE_EVENT.p().memory.freed_bytes.p(),
            u32,
            isize,
            c"400u",
            c"MetricRecorderImpl::GCCycle_event.memory.freed_bytes",
            c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc",
            290
        );
    }
}

pub static METRIC_RECORDER_TEST_OBJECT_SIZE_METRICS_WITH_ALLOCATIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_metric_recorder_test_object_size_metrics_with_allocations_test_test_info() {
    *METRIC_RECORDER_TEST_OBJECT_SIZE_METRICS_WITH_ALLOCATIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MetricRecorderTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectSizeMetricsWithAllocations".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 271)).0), get_type_id_metric_recorder_test(), SuiteApiResolver::<MetricRecorderTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".p(), 271), SuiteApiResolver::<MetricRecorderTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/metric-recorder-unittest.cc".p(), 271), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMetricRecorderTestObjectSizeMetricsWithAllocationsTest>(TestFactoryImpl::<MetricRecorderTestObjectSizeMetricsWithAllocationsTest>::new_metric_recorder_test_object_size_metrics_with_allocations_test())).0).release().cast())
    };
}

impl MetricRecorderTestObjectSizeMetricsWithAllocationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MetricRecorderTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(METRIC_RECORDER_TEST_OBJECT_SIZE_METRICS_WITH_ALLOCATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MetricRecorderTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MetricRecorderTestObjectSizeMetricsWithAllocationsTestVtable {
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
