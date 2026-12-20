// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/gc-tracer-unittest.cc

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::imports::exp2;
use crate::include::v8_isolate;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
use crate::include::v8_isolate::IsolatePriority;
use crate::lib::map::MapGcHistogram;
use crate::lib::memory::{
    UniquePtrGCTracerTestBackgroundMajorMCScopeTest, UniquePtrGCTracerTestBackgroundMinorMSScopeTest,
    UniquePtrGCTracerTestBackgroundScavengerScopeTest, UniquePtrGCTracerTestCyclePrioritiesTest,
    UniquePtrGCTracerTestHighAllocationRateWithEmbedderAllocationTest,
    UniquePtrGCTracerTestIncrementalMarkingDetailsTest, UniquePtrGCTracerTestIncrementalMarkingSpeedTest,
    UniquePtrGCTracerTestIncrementalScopeTest, UniquePtrGCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest,
    UniquePtrGCTracerTestMultithreadedBackgroundScopeTest, UniquePtrGCTracerTestMutatorUtilizationTest,
    UniquePtrGCTracerTestPerGenerationAllocationThroughputTest, UniquePtrGCTracerTestRecordMarkCompactHistogramsTest,
    UniquePtrGCTracerTestRecordScavengerHistogramsTest, UniquePtrGCTracerTestRegularScopeTest, UniquePtrGcHistogram,
    allocator, make_unique,
};
use crate::lib::optional::optional;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorI32Allocator;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::common::globals::{GarbageCollectionReason, GarbageCollector, ThreadKind};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, IsForcedGC};
use crate::src::heap::cppgc_internal::object_allocator::ObjectAllocator;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::gc_tracer::{GCTracer, GCTracerMarkingType, GCTracerScope, RecordGCPhasesInfoMode, ScopeId};
use crate::src::heap::heap::Heap;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_isolate_priority;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_usize_usize, cmp_helper_gt_f64, cmp_helper_gt_usize_f64, cmp_helper_le_time_delta,
    cmp_helper_le_usize, cmp_helper_lt_usize_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_floating_point_eq,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

pub unsafe fn sample_allocation(tracer: *mut GCTracer, time: TimeTicks, per_space_counter_bytes: usize) {
    // Increment counters of all spaces.
    GCTracer::sample_allocation(
        tracer,
        time,
        per_space_counter_bytes,
        per_space_counter_bytes,
        per_space_counter_bytes,
        per_space_counter_bytes,
    );
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StartTracingMode {
    Atomic,
    Incremental,
    IncrementalStart,
    IncrementalEnterPause,
}

pub unsafe fn start_tracing(
    tracer: *mut GCTracer,
    collector: GarbageCollector,
    mode: StartTracingMode,
    time: optional<TimeTicks>,
) {
    // Start the cycle for incremental marking.
    if matches!(mode, StartTracingMode::Incremental | StartTracingMode::IncrementalStart) {
        GCTracer::start_cycle(
            tracer,
            collector,
            GarbageCollectionReason::Testing,
            c"collector unittest".as_ptr(),
            GCTracerMarkingType::Incremental,
        );
    }
    // If just that was requested, no more to be done.
    if matches!(mode, StartTracingMode::IncrementalStart) {
        return;
    }
    // Else, we enter the observable pause.
    GCTracer::start_observable_pause(tracer, optional::<TimeTicks>::value_or(&raw const time, &mut TimeTicks::now()));
    // Start an atomic GC cycle.
    if matches!(mode, StartTracingMode::Atomic) {
        GCTracer::start_cycle(
            tracer,
            collector,
            GarbageCollectionReason::Testing,
            c"collector unittest".as_ptr(),
            GCTracerMarkingType::Atomic,
        );
    }
    // We enter the atomic pause.
    GCTracer::start_atomic_pause(tracer);
    // Update the current event for an incremental GC cycle.
    if !matches!(mode, StartTracingMode::Atomic) {
        GCTracer::update_current_event(tracer, GarbageCollectionReason::Testing, c"collector unittest".as_ptr());
    }
}

pub unsafe fn stop_tracing(heap: *mut Heap, collector: GarbageCollector, time: optional<TimeTicks>) {
    let tracer = Heap::tracer(heap);
    GCTracer::stop_atomic_pause(tracer);
    GCTracer::stop_observable_pause(
        tracer,
        collector,
        optional::<TimeTicks>::value_or(&raw const time, &mut TimeTicks::now()),
    );
    match collector {
        GarbageCollector::SCAVENGER | GarbageCollector::MINOR_MARK_SWEEPER => {
            GCTracer::notify_young_sweeping_completed_and_stop_cycle_if_finished(tracer);
        }
        GarbageCollector::MARK_COMPACTOR => {
            let cpp_heap = CppHeap::from(Heap::cpp_heap(heap));
            ObjectAllocator::reset_linear_allocation_buffers(HeapBase::object_allocator(cpp_heap as *mut HeapBase));
            let stats_collector = HeapBase::stats_collector(cpp_heap as *mut HeapBase);
            StatsCollector::notify_marking_started(
                stats_collector,
                CollectionType::Major,
                HeapMarkingType::Atomic,
                IsForcedGC::NotForced,
            );
            StatsCollector::notify_marking_completed(stats_collector, 0);
            StatsCollector::notify_sweeping_completed(stats_collector, HeapSweepingType::Atomic);
            GCTracer::notify_full_sweeping_completed_and_stop_cycle_if_finished(tracer);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestPerGenerationAllocationThroughputTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl GCTracerTestPerGenerationAllocationThroughputTest {
    pub unsafe fn test_body(this: *mut Self) {
        if (*V8_FLAGS.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let tracer = Heap::tracer(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        GCTracer::reset_for_testing(tracer);
        (*tracer).allocation_time = TimeTicks::new();
        let time1: i32 = 100;
        let counter1: usize = 1000;
        sample_allocation(tracer, TimeTicks::from_ms_ticks_for_testing(time1 as isize), counter1);
        let time2: i32 = 200;
        let counter2: usize = 2000;
        sample_allocation(tracer, TimeTicks::from_ms_ticks_for_testing(time2 as isize), counter2);
        let expected_throughput1: usize = rt::f64_to_usize((counter2 / time2 as usize) as f64 * (1.0 - exp2(-2.0)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_throughput1".as_ptr(),
                c"static_cast<size_t>( tracer->NewSpaceAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput1,
                &rt::f64_to_usize(GCTracer::new_space_allocation_throughput_in_bytes_per_millisecond(tracer)),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        120,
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
                c"expected_throughput1".as_ptr(),
                c"static_cast<size_t>( tracer->OldGenerationAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput1,
                &rt::f64_to_usize(GCTracer::old_generation_allocation_throughput_in_bytes_per_millisecond(tracer)),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        124,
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
                c"expected_throughput1".as_ptr(),
                c"static_cast<size_t>( tracer->EmbedderAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput1,
                &rt::f64_to_usize(GCTracer::embedder_allocation_throughput_in_bytes_per_millisecond(tracer)),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        127,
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
                c"expected_throughput1".as_ptr(),
                c"static_cast<size_t>( tracer->ExternalAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput1,
                &rt::f64_to_usize(GCTracer::external_allocation_throughput_in_bytes_per_millisecond(tracer)),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let time3: i32 = 1000;
        let counter3: usize = 30000;
        sample_allocation(tracer, TimeTicks::from_ms_ticks_for_testing(time3 as isize), counter3);
        let expected_throughput2: usize = rt::f64_to_usize(
            ((counter3 - counter2) / (time3 - time2) as usize) as f64 * (1.0 - exp2(-8.0))
                + exp2(-8.0) * expected_throughput1 as f64,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_usize_usize(
                &raw mut gtest_ar,
                c"expected_throughput2".as_ptr(),
                c"expected_throughput1".as_ptr(),
                &raw const expected_throughput2,
                &raw const expected_throughput1,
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_usize(
                &raw mut gtest_ar,
                c"expected_throughput2".as_ptr(),
                c"(counter3 - counter2) / (time3 - time2)".as_ptr(),
                &raw const expected_throughput2,
                &((counter3 - counter2) / (time3 - time2) as usize),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        139,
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
                c"expected_throughput2".as_ptr(),
                c"static_cast<size_t>( tracer->NewSpaceAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput2,
                &rt::f64_to_usize(GCTracer::new_space_allocation_throughput_in_bytes_per_millisecond(tracer)),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        142,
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
                c"expected_throughput2".as_ptr(),
                c"static_cast<size_t>( tracer->OldGenerationAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput2,
                &rt::f64_to_usize(GCTracer::old_generation_allocation_throughput_in_bytes_per_millisecond(tracer)),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        146,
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
                c"expected_throughput2".as_ptr(),
                c"static_cast<size_t>( tracer->EmbedderAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput2,
                &rt::f64_to_usize(GCTracer::embedder_allocation_throughput_in_bytes_per_millisecond(tracer)),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        149,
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
                c"expected_throughput2".as_ptr(),
                c"static_cast<size_t>( tracer->ExternalAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput2,
                &rt::f64_to_usize(GCTracer::external_allocation_throughput_in_bytes_per_millisecond(tracer)),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        152,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let time4: i32 = 2000;
        let counter4: usize = 31000;
        sample_allocation(tracer, TimeTicks::from_ms_ticks_for_testing(time4 as isize), counter4);
        // rate4 = 1 byte/ms, which is less than expected_throughput2 (~34),
        // so we use decrease_decay = 1000ms.
        // decay_exponent = -1000/1000 = -1.0
        let rate4 = (counter4 - counter3) as f64 / (time4 - time3) as f64;
        // Decrease allocation throughput now to 1 byte/ms.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"rate4".as_ptr(),
                c"1.0".as_ptr(),
                &raw const rate4,
                &1.0,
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Decrease decay is 1s, so exponent is -1s/1s = -1.0.
        let expected_throughput3: usize =
            rt::f64_to_usize(rate4 * (1.0 - exp2(-1.0)) + exp2(-1.0) * expected_throughput2 as f64);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_usize_usize(
                &raw mut gtest_ar,
                c"expected_throughput3".as_ptr(),
                c"expected_throughput2".as_ptr(),
                &raw const expected_throughput3,
                &raw const expected_throughput2,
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_usize_f64(
                &raw mut gtest_ar,
                c"expected_throughput3".as_ptr(),
                c"rate4".as_ptr(),
                &raw const expected_throughput3,
                &raw const rate4,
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        169,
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
                c"expected_throughput3".as_ptr(),
                c"static_cast<size_t>( tracer->NewSpaceAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput3,
                &rt::f64_to_usize(GCTracer::new_space_allocation_throughput_in_bytes_per_millisecond(tracer)),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        172,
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
                c"expected_throughput3".as_ptr(),
                c"static_cast<size_t>( tracer->OldGenerationAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput3,
                &rt::f64_to_usize(GCTracer::old_generation_allocation_throughput_in_bytes_per_millisecond(tracer)),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        176,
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
                c"expected_throughput3".as_ptr(),
                c"static_cast<size_t>( tracer->EmbedderAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput3,
                &rt::f64_to_usize(GCTracer::embedder_allocation_throughput_in_bytes_per_millisecond(tracer)),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        179,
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
                c"expected_throughput3".as_ptr(),
                c"static_cast<size_t>( tracer->ExternalAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput3,
                &rt::f64_to_usize(GCTracer::external_allocation_throughput_in_bytes_per_millisecond(tracer)),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        182,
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
        rt::temp!(t_4, UniquePtrGCTracerTestPerGenerationAllocationThroughputTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PerGenerationAllocationThroughput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    103,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                103,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                103,
            ),
            UniquePtrGCTracerTestPerGenerationAllocationThroughputTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCTracerTestPerGenerationAllocationThroughputTest>>(TestFactoryImplVtable::<GCTracerTestPerGenerationAllocationThroughputTest>::new_gc_tracer_test_per_generation_allocation_throughput_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTestPerGenerationAllocationThroughputTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const GC_TRACER_TEST_PER_GENERATION_ALLOCATION_THROUGHPUT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestPerGenerationAllocationThroughputTestVtable {
    pub destroy: unsafe fn(*mut GCTracerTestPerGenerationAllocationThroughputTest),
    pub delete: unsafe fn(*mut GCTracerTestPerGenerationAllocationThroughputTest),
    pub set_up: unsafe fn(*mut GCTracerTestPerGenerationAllocationThroughputTest),
    pub tear_down: unsafe fn(*mut GCTracerTestPerGenerationAllocationThroughputTest),
    pub test_body: unsafe fn(*mut GCTracerTestPerGenerationAllocationThroughputTest),
    pub setup: unsafe fn(*mut GCTracerTestPerGenerationAllocationThroughputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_TRACER_TEST_PER_GENERATION_ALLOCATION_THROUGHPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<GCTracerTestPerGenerationAllocationThroughputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTestPerGenerationAllocationThroughputTestVtable {
        destroy: GCTracerTestPerGenerationAllocationThroughputTest::destroy,
        delete: |p0| unsafe {
            GCTracerTestPerGenerationAllocationThroughputTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCTracerTestPerGenerationAllocationThroughputTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest {
    pub unsafe fn test_body(this: *mut Self) {
        if (*V8_FLAGS.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let heap = Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let tracer = Heap::tracer(heap);
        GCTracer::reset_for_testing(tracer);
        (*tracer).allocation_time = TimeTicks::new();
        // Two samples 100 ms apart. Young and old generation allocate a little;
        // the embedder (CppHeap) and external memory allocate nothing at all, as
        // in an embedder that never uses cppgc (e.g. Node.js without node:vm).
        GCTracer::sample_allocation(tracer, TimeTicks::from_ms_ticks_for_testing(0), 0, 0, 0, 0);
        GCTracer::sample_allocation(tracer, TimeTicks::from_ms_ticks_for_testing(100), 100, 100, 0, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(
                &raw mut gtest_ar,
                c"0.0".as_ptr(),
                c"tracer->EmbedderAllocationThroughputInBytesPerMillisecond()".as_ptr(),
                0.0,
                GCTracer::embedder_allocation_throughput_in_bytes_per_millisecond(tracer),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        201,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Heap::has_low_allocation_rate(heap)),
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
                            __data: c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        202,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap->HasLowAllocationRate()".as_ptr(),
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

pub static GC_TRACER_TEST_LOW_ALLOCATION_RATE_WITH_ZERO_EMBEDDER_ALLOCATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_low_allocation_rate_with_zero_embedder_allocation_test_test_info() {
    *GC_TRACER_TEST_LOW_ALLOCATION_RATE_WITH_ZERO_EMBEDDER_ALLOCATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LowAllocationRateWithZeroEmbedderAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    185,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                185,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                185,
            ),
            UniquePtrGCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest>,
                >(TestFactoryImplVtable::<
                    GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest,
                >::new_gc_tracer_test_low_allocation_rate_with_zero_embedder_allocation_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const GC_TRACER_TEST_LOW_ALLOCATION_RATE_WITH_ZERO_EMBEDDER_ALLOCATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTestVtable {
    pub destroy: unsafe fn(*mut GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest),
    pub delete: unsafe fn(*mut GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest),
    pub set_up: unsafe fn(*mut GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest),
    pub tear_down: unsafe fn(*mut GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest),
    pub test_body: unsafe fn(*mut GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest),
    pub setup: unsafe fn(
        *mut GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_TRACER_TEST_LOW_ALLOCATION_RATE_WITH_ZERO_EMBEDDER_ALLOCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTestVtable {
        destroy: GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest::destroy,
        delete: |p0| unsafe {
            GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestHighAllocationRateWithEmbedderAllocationTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl GCTracerTestHighAllocationRateWithEmbedderAllocationTest {
    pub unsafe fn test_body(this: *mut Self) {
        if (*V8_FLAGS.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let heap = Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let tracer = Heap::tracer(heap);
        GCTracer::reset_for_testing(tracer);
        (*tracer).allocation_time = TimeTicks::new();
        // Same as above, but the embedder allocates heavily: 1 GB over 100 ms is
        // ~10^7 B/ms, so the embedder term must still report a high allocation
        // rate (mu = 200000 / (10^7 + 200000) < 0.993).
        GCTracer::sample_allocation(tracer, TimeTicks::from_ms_ticks_for_testing(0), 0, 0, 0, 0);
        GCTracer::sample_allocation(tracer, TimeTicks::from_ms_ticks_for_testing(100), 100, 100, 1 << 30, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_f64(
                &raw mut gtest_ar,
                c"tracer->EmbedderAllocationThroughputInBytesPerMillisecond()".as_ptr(),
                c"0.0".as_ptr(),
                &GCTracer::embedder_allocation_throughput_in_bytes_per_millisecond(tracer),
                &0.0,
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Heap::has_low_allocation_rate(heap)),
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
                            __data: c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        221,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap->HasLowAllocationRate()".as_ptr(),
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

pub static GC_TRACER_TEST_HIGH_ALLOCATION_RATE_WITH_EMBEDDER_ALLOCATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_high_allocation_rate_with_embedder_allocation_test_test_info() {
    *GC_TRACER_TEST_HIGH_ALLOCATION_RATE_WITH_EMBEDDER_ALLOCATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCTracerTestHighAllocationRateWithEmbedderAllocationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HighAllocationRateWithEmbedderAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    205,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                205,
            ),
            UniquePtrGCTracerTestHighAllocationRateWithEmbedderAllocationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCTracerTestHighAllocationRateWithEmbedderAllocationTest>>(TestFactoryImplVtable::<GCTracerTestHighAllocationRateWithEmbedderAllocationTest>::new_gc_tracer_test_high_allocation_rate_with_embedder_allocation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTestHighAllocationRateWithEmbedderAllocationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const GC_TRACER_TEST_HIGH_ALLOCATION_RATE_WITH_EMBEDDER_ALLOCATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestHighAllocationRateWithEmbedderAllocationTestVtable {
    pub destroy: unsafe fn(*mut GCTracerTestHighAllocationRateWithEmbedderAllocationTest),
    pub delete: unsafe fn(*mut GCTracerTestHighAllocationRateWithEmbedderAllocationTest),
    pub set_up: unsafe fn(*mut GCTracerTestHighAllocationRateWithEmbedderAllocationTest),
    pub tear_down: unsafe fn(*mut GCTracerTestHighAllocationRateWithEmbedderAllocationTest),
    pub test_body: unsafe fn(*mut GCTracerTestHighAllocationRateWithEmbedderAllocationTest),
    pub setup:
        unsafe fn(*mut GCTracerTestHighAllocationRateWithEmbedderAllocationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_TRACER_TEST_HIGH_ALLOCATION_RATE_WITH_EMBEDDER_ALLOCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<GCTracerTestHighAllocationRateWithEmbedderAllocationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTestHighAllocationRateWithEmbedderAllocationTestVtable {
        destroy: GCTracerTestHighAllocationRateWithEmbedderAllocationTest::destroy,
        delete: |p0| unsafe {
            GCTracerTestHighAllocationRateWithEmbedderAllocationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCTracerTestHighAllocationRateWithEmbedderAllocationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestRegularScopeTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl GCTracerTestRegularScopeTest {
    pub unsafe fn test_body(this: *mut Self) {
        if (*V8_FLAGS.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let tracer = Heap::tracer(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        GCTracer::reset_for_testing(tracer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"base::TimeDelta()".as_ptr(),
                c"tracer->current_.scopes[GCTracer::Scope::MC_MARK]".as_ptr(),
                &TimeDelta::new(),
                &raw const (*tracer).current.scopes[24],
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        230,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Sample not added because the cycle has not started.
        GCTracer::add_scope_sample(tracer, ScopeId::MC_MARK, TimeDelta::from_milliseconds(10));
        start_tracing(tracer, GarbageCollector::MARK_COMPACTOR, StartTracingMode::Atomic, optional::<TimeTicks>::new());
        GCTracer::add_scope_sample(tracer, ScopeId::MC_MARK, TimeDelta::from_milliseconds(100));
        stop_tracing(
            Isolate::heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            GarbageCollector::MARK_COMPACTOR,
            optional::<TimeTicks>::new(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(100)".as_ptr(),
                c"tracer->current_.scopes[GCTracer::Scope::MC_MARK]".as_ptr(),
                &TimeDelta::from_milliseconds(100),
                &raw const (*tracer).current.scopes[24],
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_TRACER_TEST_REGULAR_SCOPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_regular_scope_test_test_info() {
    *GC_TRACER_TEST_REGULAR_SCOPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCTracerTestRegularScopeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RegularScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    224,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                224,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                224,
            ),
            UniquePtrGCTracerTestRegularScopeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCTracerTestRegularScopeTest>>(
                    TestFactoryImplVtable::<GCTracerTestRegularScopeTest>::new_gc_tracer_test_regular_scope_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTestRegularScopeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const GC_TRACER_TEST_REGULAR_SCOPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestRegularScopeTestVtable {
    pub destroy: unsafe fn(*mut GCTracerTestRegularScopeTest),
    pub delete: unsafe fn(*mut GCTracerTestRegularScopeTest),
    pub set_up: unsafe fn(*mut GCTracerTestRegularScopeTest),
    pub tear_down: unsafe fn(*mut GCTracerTestRegularScopeTest),
    pub test_body: unsafe fn(*mut GCTracerTestRegularScopeTest),
    pub setup: unsafe fn(*mut GCTracerTestRegularScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_TRACER_TEST_REGULAR_SCOPE_TEST_VTABLE: rt::Const<(rt::VTable<GCTracerTestRegularScopeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCTracerTestRegularScopeTestVtable {
            destroy: GCTracerTestRegularScopeTest::destroy,
            delete: |p0| unsafe {
                GCTracerTestRegularScopeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GCTracerTestRegularScopeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestIncrementalScopeTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl GCTracerTestIncrementalScopeTest {
    pub unsafe fn test_body(this: *mut Self) {
        if (*V8_FLAGS.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let tracer = Heap::tracer(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        GCTracer::reset_for_testing(tracer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"base::TimeDelta()".as_ptr(),
                c"tracer->current_.scopes[GCTracer::Scope::MC_INCREMENTAL]".as_ptr(),
                &TimeDelta::new(),
                &raw const (*tracer).current.scopes[0],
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        249,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Sample is added because its ScopeId is listed as incremental sample.
        GCTracer::add_scope_sample(tracer, ScopeId::MC_INCREMENTAL, TimeDelta::from_milliseconds(100));
        start_tracing(
            tracer,
            GarbageCollector::MARK_COMPACTOR,
            StartTracingMode::Incremental,
            optional::<TimeTicks>::new(),
        );
        GCTracer::add_scope_sample(tracer, ScopeId::MC_INCREMENTAL, TimeDelta::from_milliseconds(100));
        stop_tracing(
            Isolate::heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            GarbageCollector::MARK_COMPACTOR,
            optional::<TimeTicks>::new(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(200)".as_ptr(),
                c"tracer->current_.scopes[GCTracer::Scope::MC_INCREMENTAL]".as_ptr(),
                &TimeDelta::from_milliseconds(200),
                &raw const (*tracer).current.scopes[0],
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_TRACER_TEST_INCREMENTAL_SCOPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_incremental_scope_test_test_info() {
    *GC_TRACER_TEST_INCREMENTAL_SCOPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCTracerTestIncrementalScopeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IncrementalScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    243,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                243,
            ),
            UniquePtrGCTracerTestIncrementalScopeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCTracerTestIncrementalScopeTest>>(TestFactoryImplVtable::<GCTracerTestIncrementalScopeTest>::new_gc_tracer_test_incremental_scope_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTestIncrementalScopeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const GC_TRACER_TEST_INCREMENTAL_SCOPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestIncrementalScopeTestVtable {
    pub destroy: unsafe fn(*mut GCTracerTestIncrementalScopeTest),
    pub delete: unsafe fn(*mut GCTracerTestIncrementalScopeTest),
    pub set_up: unsafe fn(*mut GCTracerTestIncrementalScopeTest),
    pub tear_down: unsafe fn(*mut GCTracerTestIncrementalScopeTest),
    pub test_body: unsafe fn(*mut GCTracerTestIncrementalScopeTest),
    pub setup: unsafe fn(*mut GCTracerTestIncrementalScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_TRACER_TEST_INCREMENTAL_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<GCTracerTestIncrementalScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTestIncrementalScopeTestVtable {
        destroy: GCTracerTestIncrementalScopeTest::destroy,
        delete: |p0| unsafe {
            GCTracerTestIncrementalScopeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCTracerTestIncrementalScopeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestIncrementalMarkingDetailsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl GCTracerTestIncrementalMarkingDetailsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if (*V8_FLAGS.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let tracer = Heap::tracer(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        GCTracer::reset_for_testing(tracer);
        // Round 1.
        GCTracer::add_scope_sample(tracer, ScopeId::MC_INCREMENTAL, TimeDelta::from_milliseconds(50));
        // Scavenger has no impact on incremental marking details.
        start_tracing(tracer, GarbageCollector::SCAVENGER, StartTracingMode::Atomic, optional::<TimeTicks>::new());
        stop_tracing(
            Isolate::heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            GarbageCollector::SCAVENGER,
            optional::<TimeTicks>::new(),
        );
        start_tracing(
            tracer,
            GarbageCollector::MARK_COMPACTOR,
            StartTracingMode::Incremental,
            optional::<TimeTicks>::new(),
        );
        GCTracer::add_scope_sample(tracer, ScopeId::MC_INCREMENTAL, TimeDelta::from_milliseconds(100));
        stop_tracing(
            Isolate::heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            GarbageCollector::MARK_COMPACTOR,
            optional::<TimeTicks>::new(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(100)".as_ptr(),
                c"tracer->current_.incremental_scopes[GCTracer::Scope::MC_INCREMENTAL] .longest_step".as_ptr(),
                &TimeDelta::from_milliseconds(100),
                &raw const (*tracer).current.incremental_scopes[0].longest_step,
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        280,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"tracer->current_.incremental_scopes[GCTracer::Scope::MC_INCREMENTAL] .steps".as_ptr(),
                &2,
                &raw const (*tracer).current.incremental_scopes[0].steps,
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        283,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(150)".as_ptr(),
                c"tracer->current_.incremental_scopes[GCTracer::Scope::MC_INCREMENTAL] .duration".as_ptr(),
                &TimeDelta::from_milliseconds(150),
                &raw const (*tracer).current.incremental_scopes[0].duration,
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        286,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(150)".as_ptr(),
                c"tracer->current_.scopes[GCTracer::Scope::MC_INCREMENTAL]".as_ptr(),
                &TimeDelta::from_milliseconds(150),
                &raw const (*tracer).current.scopes[0],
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        288,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Round 2. Numbers should be reset.
        GCTracer::add_scope_sample(tracer, ScopeId::MC_INCREMENTAL, TimeDelta::from_milliseconds(13));
        GCTracer::add_scope_sample(tracer, ScopeId::MC_INCREMENTAL, TimeDelta::from_milliseconds(15));
        start_tracing(
            tracer,
            GarbageCollector::MARK_COMPACTOR,
            StartTracingMode::Incremental,
            optional::<TimeTicks>::new(),
        );
        GCTracer::add_scope_sample(tracer, ScopeId::MC_INCREMENTAL, TimeDelta::from_milliseconds(122));
        stop_tracing(
            Isolate::heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            GarbageCollector::MARK_COMPACTOR,
            optional::<TimeTicks>::new(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(122)".as_ptr(),
                c"tracer->current_.incremental_scopes[GCTracer::Scope::MC_INCREMENTAL] .longest_step".as_ptr(),
                &TimeDelta::from_milliseconds(122),
                &raw const (*tracer).current.incremental_scopes[0].longest_step,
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        302,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"tracer->current_.incremental_scopes[GCTracer::Scope::MC_INCREMENTAL] .steps".as_ptr(),
                &3,
                &raw const (*tracer).current.incremental_scopes[0].steps,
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(150)".as_ptr(),
                c"tracer->current_.incremental_scopes[GCTracer::Scope::MC_INCREMENTAL] .duration".as_ptr(),
                &TimeDelta::from_milliseconds(150),
                &raw const (*tracer).current.incremental_scopes[0].duration,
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        308,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(150)".as_ptr(),
                c"tracer->current_.scopes[GCTracer::Scope::MC_INCREMENTAL]".as_ptr(),
                &TimeDelta::from_milliseconds(150),
                &raw const (*tracer).current.scopes[0],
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        310,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_TRACER_TEST_INCREMENTAL_MARKING_DETAILS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_incremental_marking_details_test_test_info() {
    *GC_TRACER_TEST_INCREMENTAL_MARKING_DETAILS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCTracerTestIncrementalMarkingDetailsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IncrementalMarkingDetails".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    262,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                262,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                262,
            ),
            UniquePtrGCTracerTestIncrementalMarkingDetailsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCTracerTestIncrementalMarkingDetailsTest>>(TestFactoryImplVtable::<GCTracerTestIncrementalMarkingDetailsTest>::new_gc_tracer_test_incremental_marking_details_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTestIncrementalMarkingDetailsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const GC_TRACER_TEST_INCREMENTAL_MARKING_DETAILS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestIncrementalMarkingDetailsTestVtable {
    pub destroy: unsafe fn(*mut GCTracerTestIncrementalMarkingDetailsTest),
    pub delete: unsafe fn(*mut GCTracerTestIncrementalMarkingDetailsTest),
    pub set_up: unsafe fn(*mut GCTracerTestIncrementalMarkingDetailsTest),
    pub tear_down: unsafe fn(*mut GCTracerTestIncrementalMarkingDetailsTest),
    pub test_body: unsafe fn(*mut GCTracerTestIncrementalMarkingDetailsTest),
    pub setup: unsafe fn(*mut GCTracerTestIncrementalMarkingDetailsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_TRACER_TEST_INCREMENTAL_MARKING_DETAILS_TEST_VTABLE: rt::Const<(
    rt::VTable<GCTracerTestIncrementalMarkingDetailsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTestIncrementalMarkingDetailsTestVtable {
        destroy: GCTracerTestIncrementalMarkingDetailsTest::destroy,
        delete: |p0| unsafe {
            GCTracerTestIncrementalMarkingDetailsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCTracerTestIncrementalMarkingDetailsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestIncrementalMarkingSpeedTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl GCTracerTestIncrementalMarkingSpeedTest {
    pub unsafe fn test_body(this: *mut Self) {
        if (*V8_FLAGS.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let tracer = Heap::tracer(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        GCTracer::reset_for_testing(tracer);
        (*tracer).previous_mark_compact_end_time = TimeTicks::new();
        // Round 1.
        start_tracing(
            tracer,
            GarbageCollector::MARK_COMPACTOR,
            StartTracingMode::IncrementalStart,
            optional::<TimeTicks>::from_v(TimeTicks::from_ms_ticks_for_testing(0)),
        );
        // 1000000 bytes in 100ms.
        GCTracer::add_incremental_marking_step(tracer, 1e02, 1000000);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, f64>(
                &raw mut gtest_ar,
                c"1000000 / 100".as_ptr(),
                c"tracer->IncrementalMarkingSpeedInBytesPerMillisecond()".as_ptr(),
                &(1000000 / 100),
                &GCTracer::incremental_marking_speed_in_bytes_per_millisecond(tracer),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        326,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 1000000 bytes in 100ms.
        GCTracer::add_incremental_marking_step(tracer, 1e02, 1000000);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, f64>(
                &raw mut gtest_ar,
                c"1000000 / 100".as_ptr(),
                c"tracer->IncrementalMarkingSpeedInBytesPerMillisecond()".as_ptr(),
                &(1000000 / 100),
                &GCTracer::incremental_marking_speed_in_bytes_per_millisecond(tracer),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        330,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 1000000 bytes in 100ms.
        GCTracer::add_incremental_marking_step(tracer, 1e02, 1000000);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(300)".as_ptr(),
                c"tracer->current_.incremental_marking_duration".as_ptr(),
                &TimeDelta::from_milliseconds(300),
                &raw const (*tracer).current.incremental_marking_duration,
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        334,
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
                c"3000000u".as_ptr(),
                c"tracer->current_.incremental_marking_bytes".as_ptr(),
                &3000000,
                &raw const (*tracer).current.incremental_marking_bytes,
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        335,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, f64>(
                &raw mut gtest_ar,
                c"1000000 / 100".as_ptr(),
                c"tracer->IncrementalMarkingSpeedInBytesPerMillisecond()".as_ptr(),
                &(1000000 / 100),
                &GCTracer::incremental_marking_speed_in_bytes_per_millisecond(tracer),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        337,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 1000000 bytes in 100ms.
        GCTracer::add_incremental_marking_step(tracer, 1e02, 1000000);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(400)".as_ptr(),
                c"tracer->current_.incremental_marking_duration".as_ptr(),
                &TimeDelta::from_milliseconds(400),
                &raw const (*tracer).current.incremental_marking_duration,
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        341,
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
                c"4000000u".as_ptr(),
                c"tracer->current_.incremental_marking_bytes".as_ptr(),
                &4000000,
                &raw const (*tracer).current.incremental_marking_bytes,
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        342,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        start_tracing(
            tracer,
            GarbageCollector::MARK_COMPACTOR,
            StartTracingMode::IncrementalEnterPause,
            optional::<TimeTicks>::from_v(TimeTicks::from_ms_ticks_for_testing(500)),
        );
        stop_tracing(
            Isolate::heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            GarbageCollector::MARK_COMPACTOR,
            optional::<TimeTicks>::from_v(TimeTicks::from_ms_ticks_for_testing(600)),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(400)".as_ptr(),
                c"tracer->current_.incremental_marking_duration".as_ptr(),
                &TimeDelta::from_milliseconds(400),
                &raw const (*tracer).current.incremental_marking_duration,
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        349,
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
                c"4000000u".as_ptr(),
                c"tracer->current_.incremental_marking_bytes".as_ptr(),
                &4000000,
                &raw const (*tracer).current.incremental_marking_bytes,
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        350,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, f64>(
                &raw mut gtest_ar,
                c"1000000 / 100".as_ptr(),
                c"tracer->IncrementalMarkingSpeedInBytesPerMillisecond()".as_ptr(),
                &(1000000 / 100),
                &GCTracer::incremental_marking_speed_in_bytes_per_millisecond(tracer),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        352,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Round 2.
        start_tracing(
            tracer,
            GarbageCollector::MARK_COMPACTOR,
            StartTracingMode::IncrementalStart,
            optional::<TimeTicks>::from_v(TimeTicks::from_ms_ticks_for_testing(700)),
        );
        GCTracer::add_incremental_marking_step(tracer, 2e03, 1000);
        start_tracing(
            tracer,
            GarbageCollector::MARK_COMPACTOR,
            StartTracingMode::IncrementalEnterPause,
            optional::<TimeTicks>::from_v(TimeTicks::from_ms_ticks_for_testing(3000)),
        );
        stop_tracing(
            Isolate::heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            GarbageCollector::MARK_COMPACTOR,
            optional::<TimeTicks>::from_v(TimeTicks::from_ms_ticks_for_testing(3100)),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(
                &raw mut gtest_ar,
                c"(4000000.0 / 400 + 1000.0 / 2000) / 2".as_ptr(),
                c"static_cast<double>( tracer->IncrementalMarkingSpeedInBytesPerMillisecond())".as_ptr(),
                (4000000.0 / 4e02 + 1000.0 / 2e03) / 2.0,
                GCTracer::incremental_marking_speed_in_bytes_per_millisecond(tracer),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        366,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_TRACER_TEST_INCREMENTAL_MARKING_SPEED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_incremental_marking_speed_test_test_info() {
    *GC_TRACER_TEST_INCREMENTAL_MARKING_SPEED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCTracerTestIncrementalMarkingSpeedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IncrementalMarkingSpeed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    313,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                313,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                313,
            ),
            UniquePtrGCTracerTestIncrementalMarkingSpeedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCTracerTestIncrementalMarkingSpeedTest>>(TestFactoryImplVtable::<GCTracerTestIncrementalMarkingSpeedTest>::new_gc_tracer_test_incremental_marking_speed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTestIncrementalMarkingSpeedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const GC_TRACER_TEST_INCREMENTAL_MARKING_SPEED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestIncrementalMarkingSpeedTestVtable {
    pub destroy: unsafe fn(*mut GCTracerTestIncrementalMarkingSpeedTest),
    pub delete: unsafe fn(*mut GCTracerTestIncrementalMarkingSpeedTest),
    pub set_up: unsafe fn(*mut GCTracerTestIncrementalMarkingSpeedTest),
    pub tear_down: unsafe fn(*mut GCTracerTestIncrementalMarkingSpeedTest),
    pub test_body: unsafe fn(*mut GCTracerTestIncrementalMarkingSpeedTest),
    pub setup: unsafe fn(*mut GCTracerTestIncrementalMarkingSpeedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_TRACER_TEST_INCREMENTAL_MARKING_SPEED_TEST_VTABLE: rt::Const<(
    rt::VTable<GCTracerTestIncrementalMarkingSpeedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTestIncrementalMarkingSpeedTestVtable {
        destroy: GCTracerTestIncrementalMarkingSpeedTest::destroy,
        delete: |p0| unsafe {
            GCTracerTestIncrementalMarkingSpeedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCTracerTestIncrementalMarkingSpeedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestMutatorUtilizationTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl GCTracerTestMutatorUtilizationTest {
    pub unsafe fn test_body(this: *mut Self) {
        if (*V8_FLAGS.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let tracer = Heap::tracer(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        GCTracer::reset_for_testing(tracer);
        (*tracer).previous_mark_compact_end_time = TimeTicks::new();
        // Mark-compact #1 ended at 200ms and took 100ms.
        GCTracer::record_mutator_utilization(
            tracer,
            TimeTicks::from_ms_ticks_for_testing(200),
            TimeDelta::from_milliseconds(100),
        );
        // Average mark-compact time = 100ms.
        // Average mutator time = 100ms.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(
                &raw mut gtest_ar,
                c"0.5".as_ptr(),
                c"tracer->CurrentMarkCompactMutatorUtilization()".as_ptr(),
                0.5,
                GCTracer::current_mark_compact_mutator_utilization(tracer),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        380,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(
                &raw mut gtest_ar,
                c"0.5".as_ptr(),
                c"tracer->AverageMarkCompactMutatorUtilization()".as_ptr(),
                0.5,
                GCTracer::average_mark_compact_mutator_utilization(tracer),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        381,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Mark-compact #2 ended at 400ms and took 100ms.
        GCTracer::record_mutator_utilization(
            tracer,
            TimeTicks::from_ms_ticks_for_testing(400),
            TimeDelta::from_milliseconds(100),
        );
        // Average mark-compact time = 100ms * 0.5 + 100ms * 0.5.
        // Average mutator time = 100ms * 0.5 + 100ms * 0.5.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(
                &raw mut gtest_ar,
                c"0.5".as_ptr(),
                c"tracer->CurrentMarkCompactMutatorUtilization()".as_ptr(),
                0.5,
                GCTracer::current_mark_compact_mutator_utilization(tracer),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        388,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(
                &raw mut gtest_ar,
                c"0.5".as_ptr(),
                c"tracer->AverageMarkCompactMutatorUtilization()".as_ptr(),
                0.5,
                GCTracer::average_mark_compact_mutator_utilization(tracer),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        389,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Mark-compact #3 ended at 600ms and took 200ms.
        GCTracer::record_mutator_utilization(
            tracer,
            TimeTicks::from_ms_ticks_for_testing(600),
            TimeDelta::from_milliseconds(200),
        );
        // Average mark-compact time = 100ms * 0.5 + 200ms * 0.5.
        // Average mutator time = 100ms * 0.5 + 0ms * 0.5.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(
                &raw mut gtest_ar,
                c"0.0".as_ptr(),
                c"tracer->CurrentMarkCompactMutatorUtilization()".as_ptr(),
                0.0,
                GCTracer::current_mark_compact_mutator_utilization(tracer),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(
                &raw mut gtest_ar,
                c"50.0 / 200.0".as_ptr(),
                c"tracer->AverageMarkCompactMutatorUtilization()".as_ptr(),
                50.0 / 200.0,
                GCTracer::average_mark_compact_mutator_utilization(tracer),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        398,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Mark-compact #4 ended at 800ms and took 0ms.
        GCTracer::record_mutator_utilization(tracer, TimeTicks::from_ms_ticks_for_testing(800), TimeDelta::new());
        // Average mark-compact time = 150ms * 0.5 + 0ms * 0.5.
        // Average mutator time = 50ms * 0.5 + 200ms * 0.5.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(
                &raw mut gtest_ar,
                c"1.0".as_ptr(),
                c"tracer->CurrentMarkCompactMutatorUtilization()".as_ptr(),
                1.0,
                GCTracer::current_mark_compact_mutator_utilization(tracer),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        405,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(
                &raw mut gtest_ar,
                c"125.0 / 200.0".as_ptr(),
                c"tracer->AverageMarkCompactMutatorUtilization()".as_ptr(),
                125.0 / 200.0,
                GCTracer::average_mark_compact_mutator_utilization(tracer),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        407,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_TRACER_TEST_MUTATOR_UTILIZATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_mutator_utilization_test_test_info() {
    *GC_TRACER_TEST_MUTATOR_UTILIZATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCTracerTestMutatorUtilizationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MutatorUtilization".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    369,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                369,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                369,
            ),
            UniquePtrGCTracerTestMutatorUtilizationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCTracerTestMutatorUtilizationTest>>(TestFactoryImplVtable::<GCTracerTestMutatorUtilizationTest>::new_gc_tracer_test_mutator_utilization_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTestMutatorUtilizationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const GC_TRACER_TEST_MUTATOR_UTILIZATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestMutatorUtilizationTestVtable {
    pub destroy: unsafe fn(*mut GCTracerTestMutatorUtilizationTest),
    pub delete: unsafe fn(*mut GCTracerTestMutatorUtilizationTest),
    pub set_up: unsafe fn(*mut GCTracerTestMutatorUtilizationTest),
    pub tear_down: unsafe fn(*mut GCTracerTestMutatorUtilizationTest),
    pub test_body: unsafe fn(*mut GCTracerTestMutatorUtilizationTest),
    pub setup: unsafe fn(*mut GCTracerTestMutatorUtilizationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_TRACER_TEST_MUTATOR_UTILIZATION_TEST_VTABLE: rt::Const<(
    rt::VTable<GCTracerTestMutatorUtilizationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTestMutatorUtilizationTestVtable {
        destroy: GCTracerTestMutatorUtilizationTest::destroy,
        delete: |p0| unsafe {
            GCTracerTestMutatorUtilizationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCTracerTestMutatorUtilizationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestBackgroundScavengerScopeTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl GCTracerTestBackgroundScavengerScopeTest {
    pub unsafe fn test_body(this: *mut Self) {
        if (*V8_FLAGS.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let tracer = Heap::tracer(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        GCTracer::reset_for_testing(tracer);
        start_tracing(tracer, GarbageCollector::SCAVENGER, StartTracingMode::Atomic, optional::<TimeTicks>::new());
        GCTracer::add_scope_sample(
            tracer,
            ScopeId::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL,
            TimeDelta::from_milliseconds(10),
        );
        GCTracer::add_scope_sample(
            tracer,
            ScopeId::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL,
            TimeDelta::from_milliseconds(1),
        );
        stop_tracing(
            Isolate::heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            GarbageCollector::SCAVENGER,
            optional::<TimeTicks>::new(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(11)".as_ptr(),
                c"tracer->current_ .scopes[GCTracer::Scope::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL]".as_ptr(),
                &TimeDelta::from_milliseconds(11),
                &raw const (*tracer).current.scopes[158],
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        425,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_TRACER_TEST_BACKGROUND_SCAVENGER_SCOPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_background_scavenger_scope_test_test_info() {
    *GC_TRACER_TEST_BACKGROUND_SCAVENGER_SCOPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCTracerTestBackgroundScavengerScopeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BackgroundScavengerScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    410,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                410,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                410,
            ),
            UniquePtrGCTracerTestBackgroundScavengerScopeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCTracerTestBackgroundScavengerScopeTest>>(TestFactoryImplVtable::<GCTracerTestBackgroundScavengerScopeTest>::new_gc_tracer_test_background_scavenger_scope_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTestBackgroundScavengerScopeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const GC_TRACER_TEST_BACKGROUND_SCAVENGER_SCOPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestBackgroundScavengerScopeTestVtable {
    pub destroy: unsafe fn(*mut GCTracerTestBackgroundScavengerScopeTest),
    pub delete: unsafe fn(*mut GCTracerTestBackgroundScavengerScopeTest),
    pub set_up: unsafe fn(*mut GCTracerTestBackgroundScavengerScopeTest),
    pub tear_down: unsafe fn(*mut GCTracerTestBackgroundScavengerScopeTest),
    pub test_body: unsafe fn(*mut GCTracerTestBackgroundScavengerScopeTest),
    pub setup: unsafe fn(*mut GCTracerTestBackgroundScavengerScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_TRACER_TEST_BACKGROUND_SCAVENGER_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<GCTracerTestBackgroundScavengerScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTestBackgroundScavengerScopeTestVtable {
        destroy: GCTracerTestBackgroundScavengerScopeTest::destroy,
        delete: |p0| unsafe {
            GCTracerTestBackgroundScavengerScopeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCTracerTestBackgroundScavengerScopeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestBackgroundMinorMSScopeTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl GCTracerTestBackgroundMinorMSScopeTest {
    pub unsafe fn test_body(this: *mut Self) {
        if (*V8_FLAGS.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let tracer = Heap::tracer(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        GCTracer::reset_for_testing(tracer);
        start_tracing(
            tracer,
            GarbageCollector::MINOR_MARK_SWEEPER,
            StartTracingMode::Atomic,
            optional::<TimeTicks>::new(),
        );
        GCTracer::add_scope_sample(tracer, ScopeId::MINOR_MS_BACKGROUND_MARKING, TimeDelta::from_milliseconds(10));
        GCTracer::add_scope_sample(tracer, ScopeId::MINOR_MS_BACKGROUND_MARKING, TimeDelta::from_milliseconds(1));
        stop_tracing(
            Isolate::heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            GarbageCollector::MINOR_MARK_SWEEPER,
            optional::<TimeTicks>::new(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(11)".as_ptr(),
                c"tracer->current_.scopes[GCTracer::Scope::MINOR_MS_BACKGROUND_MARKING]".as_ptr(),
                &TimeDelta::from_milliseconds(11),
                &raw const (*tracer).current.scopes[155],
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        441,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_TRACER_TEST_BACKGROUND_MINOR_MS_SCOPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_background_minor_ms_scope_test_test_info() {
    *GC_TRACER_TEST_BACKGROUND_MINOR_MS_SCOPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCTracerTestBackgroundMinorMSScopeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BackgroundMinorMSScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    428,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                428,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                428,
            ),
            UniquePtrGCTracerTestBackgroundMinorMSScopeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCTracerTestBackgroundMinorMSScopeTest>>(TestFactoryImplVtable::<GCTracerTestBackgroundMinorMSScopeTest>::new_gc_tracer_test_background_minor_ms_scope_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTestBackgroundMinorMSScopeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const GC_TRACER_TEST_BACKGROUND_MINOR_MS_SCOPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestBackgroundMinorMSScopeTestVtable {
    pub destroy: unsafe fn(*mut GCTracerTestBackgroundMinorMSScopeTest),
    pub delete: unsafe fn(*mut GCTracerTestBackgroundMinorMSScopeTest),
    pub set_up: unsafe fn(*mut GCTracerTestBackgroundMinorMSScopeTest),
    pub tear_down: unsafe fn(*mut GCTracerTestBackgroundMinorMSScopeTest),
    pub test_body: unsafe fn(*mut GCTracerTestBackgroundMinorMSScopeTest),
    pub setup: unsafe fn(*mut GCTracerTestBackgroundMinorMSScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_TRACER_TEST_BACKGROUND_MINOR_MS_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<GCTracerTestBackgroundMinorMSScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTestBackgroundMinorMSScopeTestVtable {
        destroy: GCTracerTestBackgroundMinorMSScopeTest::destroy,
        delete: |p0| unsafe {
            GCTracerTestBackgroundMinorMSScopeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCTracerTestBackgroundMinorMSScopeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestBackgroundMajorMCScopeTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl GCTracerTestBackgroundMajorMCScopeTest {
    pub unsafe fn test_body(this: *mut Self) {
        if (*V8_FLAGS.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let tracer = Heap::tracer(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        GCTracer::reset_for_testing(tracer);
        start_tracing(
            tracer,
            GarbageCollector::MARK_COMPACTOR,
            StartTracingMode::IncrementalStart,
            optional::<TimeTicks>::new(),
        );
        GCTracer::add_scope_sample(tracer, ScopeId::MC_BACKGROUND_MARKING, TimeDelta::from_milliseconds(100));
        GCTracer::add_scope_sample(tracer, ScopeId::MC_BACKGROUND_SWEEPING, TimeDelta::from_milliseconds(200));
        GCTracer::add_scope_sample(tracer, ScopeId::MC_BACKGROUND_MARKING, TimeDelta::from_milliseconds(10));
        GCTracer::add_scope_sample(tracer, ScopeId::MC_BACKGROUND_SWEEPING, TimeDelta::from_milliseconds(20));
        GCTracer::add_scope_sample(tracer, ScopeId::MC_BACKGROUND_MARKING, TimeDelta::from_milliseconds(1));
        GCTracer::add_scope_sample(tracer, ScopeId::MC_BACKGROUND_SWEEPING, TimeDelta::from_milliseconds(2));
        start_tracing(
            tracer,
            GarbageCollector::MARK_COMPACTOR,
            StartTracingMode::IncrementalEnterPause,
            optional::<TimeTicks>::new(),
        );
        GCTracer::add_scope_sample(tracer, ScopeId::MC_BACKGROUND_EVACUATE_COPY, TimeDelta::from_milliseconds(30));
        GCTracer::add_scope_sample(tracer, ScopeId::MC_BACKGROUND_EVACUATE_COPY, TimeDelta::from_milliseconds(3));
        GCTracer::add_scope_sample(
            tracer,
            ScopeId::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS,
            TimeDelta::from_milliseconds(40),
        );
        GCTracer::add_scope_sample(
            tracer,
            ScopeId::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS,
            TimeDelta::from_milliseconds(4),
        );
        stop_tracing(
            Isolate::heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            GarbageCollector::MARK_COMPACTOR,
            optional::<TimeTicks>::new(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(111)".as_ptr(),
                c"tracer->current_.scopes[GCTracer::Scope::MC_BACKGROUND_MARKING]".as_ptr(),
                &TimeDelta::from_milliseconds(111),
                &raw const (*tracer).current.scopes[152],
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        476,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(222)".as_ptr(),
                c"tracer->current_.scopes[GCTracer::Scope::MC_BACKGROUND_SWEEPING]".as_ptr(),
                &TimeDelta::from_milliseconds(222),
                &raw const (*tracer).current.scopes[153],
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        478,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(33)".as_ptr(),
                c"tracer->current_.scopes[GCTracer::Scope::MC_BACKGROUND_EVACUATE_COPY]".as_ptr(),
                &TimeDelta::from_milliseconds(33),
                &raw const (*tracer).current.scopes[150],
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        481,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(44)".as_ptr(),
                c"tracer->current_ .scopes[GCTracer::Scope::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS]".as_ptr(),
                &TimeDelta::from_milliseconds(44),
                &raw const (*tracer).current.scopes[151],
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        485,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_TRACER_TEST_BACKGROUND_MAJOR_MC_SCOPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_background_major_mc_scope_test_test_info() {
    *GC_TRACER_TEST_BACKGROUND_MAJOR_MC_SCOPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCTracerTestBackgroundMajorMCScopeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BackgroundMajorMCScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    444,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                444,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                444,
            ),
            UniquePtrGCTracerTestBackgroundMajorMCScopeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCTracerTestBackgroundMajorMCScopeTest>>(TestFactoryImplVtable::<GCTracerTestBackgroundMajorMCScopeTest>::new_gc_tracer_test_background_major_mc_scope_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTestBackgroundMajorMCScopeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const GC_TRACER_TEST_BACKGROUND_MAJOR_MC_SCOPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestBackgroundMajorMCScopeTestVtable {
    pub destroy: unsafe fn(*mut GCTracerTestBackgroundMajorMCScopeTest),
    pub delete: unsafe fn(*mut GCTracerTestBackgroundMajorMCScopeTest),
    pub set_up: unsafe fn(*mut GCTracerTestBackgroundMajorMCScopeTest),
    pub tear_down: unsafe fn(*mut GCTracerTestBackgroundMajorMCScopeTest),
    pub test_body: unsafe fn(*mut GCTracerTestBackgroundMajorMCScopeTest),
    pub setup: unsafe fn(*mut GCTracerTestBackgroundMajorMCScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_TRACER_TEST_BACKGROUND_MAJOR_MC_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<GCTracerTestBackgroundMajorMCScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTestBackgroundMajorMCScopeTestVtable {
        destroy: GCTracerTestBackgroundMajorMCScopeTest::destroy,
        delete: |p0| unsafe {
            GCTracerTestBackgroundMajorMCScopeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCTracerTestBackgroundMajorMCScopeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadWithBackgroundScope {
    pub base: Thread,
    pub tracer: *mut GCTracer,
}

impl ThreadWithBackgroundScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, tracer: *mut GCTracer) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ThreadWithBackgroundScope".as_ptr(), 0));
        (*this).base.vptr = &raw const THREAD_WITH_BACKGROUND_SCOPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).tracer = tracer;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let _scope = rt::scoped(GCTracerScope::with_thread_kind(
            (*this).tracer,
            ScopeId::MC_BACKGROUND_MARKING,
            ThreadKind::Background,
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadWithBackgroundScopeVtable {
    pub destroy: unsafe fn(*mut ThreadWithBackgroundScope),
    pub delete: unsafe fn(*mut ThreadWithBackgroundScope),
    pub run: unsafe fn(*mut ThreadWithBackgroundScope),
    pub notify_started_and_dispatch: unsafe fn(*mut ThreadWithBackgroundScope),
    pub dispatch: unsafe fn(*mut ThreadWithBackgroundScope),
}

impl rt::Destroy for ThreadWithBackgroundScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThreadWithBackgroundScope) { ThreadWithBackgroundScope::destroy(this) }
}

pub static THREAD_WITH_BACKGROUND_SCOPE_VTABLE: rt::Const<(rt::VTable<ThreadWithBackgroundScopeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadWithBackgroundScopeVtable {
            destroy: ThreadWithBackgroundScope::destroy,
            delete: |p0| unsafe {
                ThreadWithBackgroundScope::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: ThreadWithBackgroundScope::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestMultithreadedBackgroundScopeTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl GCTracerTestMultithreadedBackgroundScopeTest {
    pub unsafe fn test_body(this: *mut Self) {
        if (*V8_FLAGS.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let tracer = Heap::tracer(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(thread1 = ThreadWithBackgroundScope::construct(tracer));
        rt::object!(thread2 = ThreadWithBackgroundScope::construct(tracer));
        GCTracer::reset_for_testing(tracer);
        check!(Thread::start(thread1 as *mut Thread), c"thread1.Start()");
        check!(Thread::start(thread2 as *mut Thread), c"thread2.Start()");
        GCTracer::fetch_background_counters(tracer);
        Thread::join(thread1 as *mut Thread);
        Thread::join(thread2 as *mut Thread);
        GCTracer::fetch_background_counters(tracer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_time_delta(
                &raw mut gtest_ar,
                c"base::TimeDelta()".as_ptr(),
                c"tracer->current_.scopes[GCTracer::Scope::MC_BACKGROUND_MARKING]".as_ptr(),
                &TimeDelta::new(),
                &raw const (*tracer).current.scopes[152],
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        516,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GC_TRACER_TEST_MULTITHREADED_BACKGROUND_SCOPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_multithreaded_background_scope_test_test_info() {
    *GC_TRACER_TEST_MULTITHREADED_BACKGROUND_SCOPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCTracerTestMultithreadedBackgroundScopeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MultithreadedBackgroundScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    501,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                501,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                501,
            ),
            UniquePtrGCTracerTestMultithreadedBackgroundScopeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCTracerTestMultithreadedBackgroundScopeTest>>(TestFactoryImplVtable::<GCTracerTestMultithreadedBackgroundScopeTest>::new_gc_tracer_test_multithreaded_background_scope_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTestMultithreadedBackgroundScopeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const GC_TRACER_TEST_MULTITHREADED_BACKGROUND_SCOPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestMultithreadedBackgroundScopeTestVtable {
    pub destroy: unsafe fn(*mut GCTracerTestMultithreadedBackgroundScopeTest),
    pub delete: unsafe fn(*mut GCTracerTestMultithreadedBackgroundScopeTest),
    pub set_up: unsafe fn(*mut GCTracerTestMultithreadedBackgroundScopeTest),
    pub tear_down: unsafe fn(*mut GCTracerTestMultithreadedBackgroundScopeTest),
    pub test_body: unsafe fn(*mut GCTracerTestMultithreadedBackgroundScopeTest),
    pub setup: unsafe fn(*mut GCTracerTestMultithreadedBackgroundScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_TRACER_TEST_MULTITHREADED_BACKGROUND_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<GCTracerTestMultithreadedBackgroundScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTestMultithreadedBackgroundScopeTestVtable {
        destroy: GCTracerTestMultithreadedBackgroundScopeTest::destroy,
        delete: |p0| unsafe {
            GCTracerTestMultithreadedBackgroundScopeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCTracerTestMultithreadedBackgroundScopeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GcHistogram {
    pub samples: VectorI32Allocator,
}

impl GcHistogram {
    #[inline]
    pub unsafe fn new() -> Self { Self { samples: VectorI32Allocator::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorI32Allocator::destroy(&raw mut (*this).samples); }
}

impl Destroy<(), (), (), 0, 0, 0> for GcHistogram {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { GcHistogram::destroy(this) }
}

impl GcHistogram {
    #[inline]
    pub unsafe fn create_histogram(name: *const i8, min: i32, max: i32, buckets: usize) -> *mut rt::c_void {
        {
            rt::temp!(t, UniquePtrGcHistogram);
            rt::temp!(t_2, basic_string<i8>);
            *t.p() =
                UniquePtrGcHistogram::with_p(rt::new_at(rt::operator_new(size_of::<Self>()) as *mut Self, Self::new()));
            let a = t.live();
            <basic_string<i8>>::construct_with_s(t_2.p(), name, rt::zeroed!(allocator<i8>));
            UniquePtrGcHistogram::assign_move_unique_ptr_move(
                MapGcHistogram::index_move_2(GC_HISTOGRAM_HISTOGRAMS.p(), t_2.live()),
                a,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), name, rt::zeroed!(allocator<i8>));
            (*MapGcHistogram::index_move_2(GC_HISTOGRAM_HISTOGRAMS.p(), t.live())).get() as *mut rt::c_void
        }
    }

    #[inline]
    pub unsafe fn add_histogram_sample(histogram: *mut rt::c_void, sample: i32) {
        if MapGcHistogram::empty(GC_HISTOGRAM_HISTOGRAMS.p()) {
            return;
        }
        VectorI32Allocator::push_back(&raw mut (*(histogram as *mut Self)).samples, sample);
    }

    #[inline]
    pub unsafe fn get(name: *const i8) -> *mut Self {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), name, rt::zeroed!(allocator<i8>));
        (*MapGcHistogram::index_move_2(GC_HISTOGRAM_HISTOGRAMS.p(), t.live())).get()
    }

    #[inline]
    pub unsafe fn clean_up() { MapGcHistogram::clear_4(GC_HISTOGRAM_HISTOGRAMS.p()); }

    #[inline]
    pub unsafe fn total(this: *const Self) -> i32 {
        let mut result: i32 = 0;
        for i in rt::values(
            VectorI32Allocator::begin_const(&raw const (*this).samples).__i,
            VectorI32Allocator::end_const(&raw const (*this).samples).__i,
        ) {
            result = result.wrapping_add(i);
        }
        result
    }
}

pub static GC_HISTOGRAM_HISTOGRAMS: rt::Global<MapGcHistogram> = rt::Global::zeroed();

pub unsafe fn start_gc_histogram_histograms() {
    MapGcHistogram::construct(GC_HISTOGRAM_HISTOGRAMS.p());
    rt::at_exit!(GC_HISTOGRAM_HISTOGRAMS.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestRecordMarkCompactHistogramsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl GCTracerTestRecordMarkCompactHistogramsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if (*V8_FLAGS.p()).stress_incremental_marking.to_bool() {
            return;
        }
        v8_isolate::Isolate::set_create_histogram_function(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(GcHistogram::create_histogram),
        );
        v8_isolate::Isolate::set_add_histogram_sample_function(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(GcHistogram::add_histogram_sample),
        );
        let tracer = Heap::tracer(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        GCTracer::reset_for_testing(tracer);
        (*tracer).current.scopes[20] = TimeDelta::from_milliseconds(1);
        (*tracer).current.scopes[21] = TimeDelta::from_milliseconds(2);
        (*tracer).current.scopes[22] = TimeDelta::from_milliseconds(3);
        (*tracer).current.scopes[23] = TimeDelta::from_milliseconds(4);
        (*tracer).current.scopes[24] = TimeDelta::from_milliseconds(5);
        (*tracer).current.scopes[25] = TimeDelta::from_milliseconds(6);
        (*tracer).current.scopes[26] = TimeDelta::from_milliseconds(7);
        GCTracer::record_gc_phases_histograms(tracer, RecordGCPhasesInfoMode::Finalize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"GcHistogram::Get(\"V8.GCFinalizeMC.Clear\")->Total()".as_ptr(),
                &1,
                &GcHistogram::total(GcHistogram::get(c"V8.GCFinalizeMC.Clear".as_ptr())),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        576,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"GcHistogram::Get(\"V8.GCFinalizeMC.Epilogue\")->Total()".as_ptr(),
                &2,
                &GcHistogram::total(GcHistogram::get(c"V8.GCFinalizeMC.Epilogue".as_ptr())),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        577,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"GcHistogram::Get(\"V8.GCFinalizeMC.Evacuate\")->Total()".as_ptr(),
                &3,
                &GcHistogram::total(GcHistogram::get(c"V8.GCFinalizeMC.Evacuate".as_ptr())),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        578,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"GcHistogram::Get(\"V8.GCFinalizeMC.Finish\")->Total()".as_ptr(),
                &4,
                &GcHistogram::total(GcHistogram::get(c"V8.GCFinalizeMC.Finish".as_ptr())),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        579,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"5".as_ptr(),
                c"GcHistogram::Get(\"V8.GCFinalizeMC.Mark\")->Total()".as_ptr(),
                &5,
                &GcHistogram::total(GcHistogram::get(c"V8.GCFinalizeMC.Mark".as_ptr())),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        580,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"6".as_ptr(),
                c"GcHistogram::Get(\"V8.GCFinalizeMC.Prologue\")->Total()".as_ptr(),
                &6,
                &GcHistogram::total(GcHistogram::get(c"V8.GCFinalizeMC.Prologue".as_ptr())),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        581,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"7".as_ptr(),
                c"GcHistogram::Get(\"V8.GCFinalizeMC.Sweep\")->Total()".as_ptr(),
                &7,
                &GcHistogram::total(GcHistogram::get(c"V8.GCFinalizeMC.Sweep".as_ptr())),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        582,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        GcHistogram::clean_up();
    }
}

pub static GC_TRACER_TEST_RECORD_MARK_COMPACT_HISTOGRAMS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_record_mark_compact_histograms_test_test_info() {
    *GC_TRACER_TEST_RECORD_MARK_COMPACT_HISTOGRAMS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCTracerTestRecordMarkCompactHistogramsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RecordMarkCompactHistograms".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    554,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                554,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                554,
            ),
            UniquePtrGCTracerTestRecordMarkCompactHistogramsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCTracerTestRecordMarkCompactHistogramsTest>>(TestFactoryImplVtable::<GCTracerTestRecordMarkCompactHistogramsTest>::new_gc_tracer_test_record_mark_compact_histograms_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTestRecordMarkCompactHistogramsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const GC_TRACER_TEST_RECORD_MARK_COMPACT_HISTOGRAMS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestRecordMarkCompactHistogramsTestVtable {
    pub destroy: unsafe fn(*mut GCTracerTestRecordMarkCompactHistogramsTest),
    pub delete: unsafe fn(*mut GCTracerTestRecordMarkCompactHistogramsTest),
    pub set_up: unsafe fn(*mut GCTracerTestRecordMarkCompactHistogramsTest),
    pub tear_down: unsafe fn(*mut GCTracerTestRecordMarkCompactHistogramsTest),
    pub test_body: unsafe fn(*mut GCTracerTestRecordMarkCompactHistogramsTest),
    pub setup: unsafe fn(*mut GCTracerTestRecordMarkCompactHistogramsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_TRACER_TEST_RECORD_MARK_COMPACT_HISTOGRAMS_TEST_VTABLE: rt::Const<(
    rt::VTable<GCTracerTestRecordMarkCompactHistogramsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTestRecordMarkCompactHistogramsTestVtable {
        destroy: GCTracerTestRecordMarkCompactHistogramsTest::destroy,
        delete: |p0| unsafe {
            GCTracerTestRecordMarkCompactHistogramsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCTracerTestRecordMarkCompactHistogramsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestRecordScavengerHistogramsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl GCTracerTestRecordScavengerHistogramsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if (*V8_FLAGS.p()).stress_incremental_marking.to_bool() {
            return;
        }
        v8_isolate::Isolate::set_create_histogram_function(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(GcHistogram::create_histogram),
        );
        v8_isolate::Isolate::set_add_histogram_sample_function(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(GcHistogram::add_histogram_sample),
        );
        let tracer = Heap::tracer(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        GCTracer::reset_for_testing(tracer);
        (*tracer).current.scopes[131] = TimeDelta::from_milliseconds(1);
        (*tracer).current.scopes[127] = TimeDelta::from_milliseconds(2);
        GCTracer::record_gc_phases_histograms(tracer, RecordGCPhasesInfoMode::Scavenger);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"GcHistogram::Get(\"V8.GCScavenger.ScavengeRoots\")->Total()".as_ptr(),
                &1,
                &GcHistogram::total(GcHistogram::get(c"V8.GCScavenger.ScavengeRoots".as_ptr())),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        598,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"GcHistogram::Get(\"V8.GCScavenger.ScavengeMain\")->Total()".as_ptr(),
                &2,
                &GcHistogram::total(GcHistogram::get(c"V8.GCScavenger.ScavengeMain".as_ptr())),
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        599,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        GcHistogram::clean_up();
    }
}

pub static GC_TRACER_TEST_RECORD_SCAVENGER_HISTOGRAMS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_record_scavenger_histograms_test_test_info() {
    *GC_TRACER_TEST_RECORD_SCAVENGER_HISTOGRAMS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCTracerTestRecordScavengerHistogramsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RecordScavengerHistograms".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    586,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                586,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                586,
            ),
            UniquePtrGCTracerTestRecordScavengerHistogramsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCTracerTestRecordScavengerHistogramsTest>>(TestFactoryImplVtable::<GCTracerTestRecordScavengerHistogramsTest>::new_gc_tracer_test_record_scavenger_histograms_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTestRecordScavengerHistogramsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const GC_TRACER_TEST_RECORD_SCAVENGER_HISTOGRAMS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestRecordScavengerHistogramsTestVtable {
    pub destroy: unsafe fn(*mut GCTracerTestRecordScavengerHistogramsTest),
    pub delete: unsafe fn(*mut GCTracerTestRecordScavengerHistogramsTest),
    pub set_up: unsafe fn(*mut GCTracerTestRecordScavengerHistogramsTest),
    pub tear_down: unsafe fn(*mut GCTracerTestRecordScavengerHistogramsTest),
    pub test_body: unsafe fn(*mut GCTracerTestRecordScavengerHistogramsTest),
    pub setup: unsafe fn(*mut GCTracerTestRecordScavengerHistogramsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_TRACER_TEST_RECORD_SCAVENGER_HISTOGRAMS_TEST_VTABLE: rt::Const<(
    rt::VTable<GCTracerTestRecordScavengerHistogramsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTestRecordScavengerHistogramsTestVtable {
        destroy: GCTracerTestRecordScavengerHistogramsTest::destroy,
        delete: |p0| unsafe {
            GCTracerTestRecordScavengerHistogramsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCTracerTestRecordScavengerHistogramsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestCyclePrioritiesTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl GCTracerTestCyclePrioritiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        if (*V8_FLAGS.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let tracer = Heap::tracer(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let _cmp = cmp_eq_impl_isolate_priority(
            Isolate::priority(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            IsolatePriority::UserBlocking,
        );
        rt::check!(_cmp, v8_fatal, c"i_isolate()->priority() == Priority::kUserBlocking");
        GCTracer::reset_for_testing(tracer);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*tracer).current.priority.base.base.base.base.base.has_value()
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
                            __data: c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        609,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tracer->current_.priority.has_value()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_optional_2::<IsolatePriority>(
                &raw mut gtest_ar,
                c"tracer->current_.priority".as_ptr(),
                c"Priority::kUserBlocking".as_ptr(),
                &raw const (*tracer).current.priority,
                &IsolatePriority::UserBlocking,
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        610,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Setting the same priority again doesn't change the cycle priority.
        Isolate::set_priority(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), IsolatePriority::UserBlocking);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*tracer).current.priority.base.base.base.base.base.has_value()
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
                            __data: c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        613,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tracer->current_.priority.has_value()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_optional_2::<IsolatePriority>(
                &raw mut gtest_ar,
                c"tracer->current_.priority".as_ptr(),
                c"Priority::kUserBlocking".as_ptr(),
                &raw const (*tracer).current.priority,
                &IsolatePriority::UserBlocking,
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        614,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Setting a different priority resets the cycle priority.
        Isolate::set_priority(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), IsolatePriority::UserVisible);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*tracer).current.priority.base.base.base.base.base.has_value()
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
                            __data: c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        617,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tracer->current_.priority.has_value()".as_ptr(),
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
        GCTracer::reset_for_testing(tracer);
        // Initial cycle priority is the same as the isolate priority.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*tracer).current.priority.base.base.base.base.base.has_value()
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
                            __data: c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        620,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tracer->current_.priority.has_value()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_optional_2::<IsolatePriority>(
                &raw mut gtest_ar,
                c"tracer->current_.priority".as_ptr(),
                c"Priority::kUserVisible".as_ptr(),
                &raw const (*tracer).current.priority,
                &IsolatePriority::UserVisible,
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
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        621,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Undoing a priority change doesn't restore a cycle priority.
        Isolate::set_priority(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), IsolatePriority::UserBlocking);
        Isolate::set_priority(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), IsolatePriority::UserVisible);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*tracer).current.priority.base.base.base.base.base.has_value()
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
                            __data: c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        625,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tracer->current_.priority.has_value()".as_ptr(),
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

pub static GC_TRACER_TEST_CYCLE_PRIORITIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_cycle_priorities_test_test_info() {
    *GC_TRACER_TEST_CYCLE_PRIORITIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCTracerTestCyclePrioritiesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CyclePriorities".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    603,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                603,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                603,
            ),
            UniquePtrGCTracerTestCyclePrioritiesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCTracerTestCyclePrioritiesTest>>(
                    TestFactoryImplVtable::<GCTracerTestCyclePrioritiesTest>::new_gc_tracer_test_cycle_priorities_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTestCyclePrioritiesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const GC_TRACER_TEST_CYCLE_PRIORITIES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestCyclePrioritiesTestVtable {
    pub destroy: unsafe fn(*mut GCTracerTestCyclePrioritiesTest),
    pub delete: unsafe fn(*mut GCTracerTestCyclePrioritiesTest),
    pub set_up: unsafe fn(*mut GCTracerTestCyclePrioritiesTest),
    pub tear_down: unsafe fn(*mut GCTracerTestCyclePrioritiesTest),
    pub test_body: unsafe fn(*mut GCTracerTestCyclePrioritiesTest),
    pub setup: unsafe fn(*mut GCTracerTestCyclePrioritiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_TRACER_TEST_CYCLE_PRIORITIES_TEST_VTABLE: rt::Const<
    (rt::VTable<GCTracerTestCyclePrioritiesTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTestCyclePrioritiesTestVtable {
        destroy: GCTracerTestCyclePrioritiesTest::destroy,
        delete: |p0| unsafe {
            GCTracerTestCyclePrioritiesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCTracerTestCyclePrioritiesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
