// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/gc-tracer-unittest.cc

use std::ptr;
use crate::imports::exp2;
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
    UniquePtrGCTracerTestRecordScavengerHistogramsTest, UniquePtrGCTracerTestRegularScopeTest, allocator,
    default_delete, make_unique, unique_ptr,
};
use crate::lib::optional::optional_3;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::common::globals::{GarbageCollectionReason, GarbageCollector, ThreadKind};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, IsForcedGC};
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::gc_tracer::{GCTracer, GCTracerMarkingType, GCTracerScope, RecordGCPhasesInfoMode, ScopeId};
use crate::src::heap::heap::Heap;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_gt_f64, cmp_helper_gt_usize_f64, cmp_helper_le_time_delta,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_double_eq, expect_double_eq_2,
    expect_eq, expect_eq_2, expect_false, expect_false_2, expect_ge_3, expect_le, expect_lt, expect_true,
    expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn sample_allocation(tracer: Ptr<GCTracer>, time: TimeTicks, per_space_counter_bytes: usize) {
    // Increment counters of all spaces.
    tracer.sample_allocation(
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
    tracer: Ptr<GCTracer>,
    collector: GarbageCollector,
    mode: StartTracingMode,
    time: optional_3<TimeTicks>,
) {
    rt::dcheck!(!!matches!(mode, StartTracingMode::Atomic) || !Heap::is_young_generation_collector(collector));
    // Start the cycle for incremental marking.
    if matches!(mode, StartTracingMode::Incremental | StartTracingMode::IncrementalStart) {
        tracer.start_cycle(
            collector,
            GarbageCollectionReason::Testing,
            c"collector unittest".p(),
            GCTracerMarkingType::Incremental,
        );
    }
    // If just that was requested, no more to be done.
    if matches!(mode, StartTracingMode::IncrementalStart) {
        return;
    }
    // Else, we enter the observable pause.
    tracer.start_observable_pause(time.value_or(Ptr::to(&mut TimeTicks::now())));
    // Start an atomic GC cycle.
    if matches!(mode, StartTracingMode::Atomic) {
        tracer.start_cycle(
            collector,
            GarbageCollectionReason::Testing,
            c"collector unittest".p(),
            GCTracerMarkingType::Atomic,
        );
    }
    // We enter the atomic pause.
    tracer.start_atomic_pause();
    // Update the current event for an incremental GC cycle.
    if !matches!(mode, StartTracingMode::Atomic) {
        tracer.update_current_event(GarbageCollectionReason::Testing, c"collector unittest".p());
    }
}

pub unsafe fn stop_tracing(heap: Ptr<Heap>, collector: GarbageCollector, time: optional_3<TimeTicks>) {
    let tracer = heap.tracer();
    tracer.stop_atomic_pause();
    tracer.stop_observable_pause(collector, time.value_or(Ptr::to(&mut TimeTicks::now())));
    match collector {
        GarbageCollector::SCAVENGER | GarbageCollector::MINOR_MARK_SWEEPER => {
            tracer.notify_young_sweeping_completed_and_stop_cycle_if_finished();
        }
        GarbageCollector::MARK_COMPACTOR => {
            let cpp_heap = CppHeap::from(heap.cpp_heap());
            cpp_heap.object_allocator().reset_linear_allocation_buffers();
            let stats_collector = cpp_heap.stats_collector();
            stats_collector.notify_marking_started(
                CollectionType::Major,
                HeapMarkingType::Atomic,
                IsForcedGC::NotForced,
            );
            stats_collector.notify_marking_completed(0);
            stats_collector.notify_sweeping_completed(HeapSweepingType::Atomic);
            tracer.notify_full_sweeping_completed_and_stop_cycle_if_finished();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestPerGenerationAllocationThroughputTest {
    pub base: TestWithContext,
}

rt::derives!(GCTracerTestPerGenerationAllocationThroughputTest, base: TestWithContext);

impl GCTracerTestPerGenerationAllocationThroughputTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.stress_incremental_marking.to_value() {
            return;
        }
        let tracer = TestWithIsolate::i_isolate(self).heap_mut().tracer();
        tracer.reset_for_testing();
        tracer.m().allocation_time = TimeTicks::new();
        let time1: i32 = 100;
        let counter1: usize = 1000;
        sample_allocation(tracer, TimeTicks::from_ms_ticks_for_testing(time1 as isize), counter1);
        let time2: i32 = 200;
        let counter2: usize = 2000;
        sample_allocation(tracer, TimeTicks::from_ms_ticks_for_testing(time2 as isize), counter2);
        let expected_throughput1: usize = rt::f64_to_usize((counter2 / time2 as usize) as f64 * (1.0 - exp2(-2.0)));
        expect_eq!(
            expected_throughput1.p(),
            Ptr::to(&mut rt::f64_to_usize(tracer.new_space_allocation_throughput_in_bytes_per_millisecond())),
            usize,
            usize,
            c"expected_throughput1",
            c"static_cast<size_t>( tracer->NewSpaceAllocationThroughputInBytesPerMillisecond())",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            120
        );
        expect_eq!(
            expected_throughput1.p(),
            Ptr::to(&mut rt::f64_to_usize(tracer.old_generation_allocation_throughput_in_bytes_per_millisecond())),
            usize,
            usize,
            c"expected_throughput1",
            c"static_cast<size_t>( tracer->OldGenerationAllocationThroughputInBytesPerMillisecond())",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            124
        );
        expect_eq!(
            expected_throughput1.p(),
            Ptr::to(&mut rt::f64_to_usize(tracer.embedder_allocation_throughput_in_bytes_per_millisecond())),
            usize,
            usize,
            c"expected_throughput1",
            c"static_cast<size_t>( tracer->EmbedderAllocationThroughputInBytesPerMillisecond())",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            127
        );
        expect_eq!(
            expected_throughput1.p(),
            Ptr::to(&mut rt::f64_to_usize(tracer.external_allocation_throughput_in_bytes_per_millisecond())),
            usize,
            usize,
            c"expected_throughput1",
            c"static_cast<size_t>( tracer->ExternalAllocationThroughputInBytesPerMillisecond())",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            130
        );
        let time3: i32 = 1000;
        let counter3: usize = 30000;
        sample_allocation(tracer, TimeTicks::from_ms_ticks_for_testing(time3 as isize), counter3);
        let expected_throughput2: usize = rt::f64_to_usize(
            ((counter3 - counter2) / (time3 - time2) as usize) as f64 * (1.0 - exp2(-8.0))
                + exp2(-8.0) * expected_throughput1 as f64,
        );
        expect_ge_3!(
            expected_throughput2.p(),
            expected_throughput1.p(),
            c"expected_throughput2",
            c"expected_throughput1",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            138
        );
        expect_le!(
            expected_throughput2.p(),
            Ptr::to(&mut ((counter3 - counter2) / (time3 - time2) as usize)),
            c"expected_throughput2",
            c"(counter3 - counter2) / (time3 - time2)",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            139
        );
        expect_eq!(
            expected_throughput2.p(),
            Ptr::to(&mut rt::f64_to_usize(tracer.new_space_allocation_throughput_in_bytes_per_millisecond())),
            usize,
            usize,
            c"expected_throughput2",
            c"static_cast<size_t>( tracer->NewSpaceAllocationThroughputInBytesPerMillisecond())",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            142
        );
        expect_eq!(
            expected_throughput2.p(),
            Ptr::to(&mut rt::f64_to_usize(tracer.old_generation_allocation_throughput_in_bytes_per_millisecond())),
            usize,
            usize,
            c"expected_throughput2",
            c"static_cast<size_t>( tracer->OldGenerationAllocationThroughputInBytesPerMillisecond())",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            146
        );
        expect_eq!(
            expected_throughput2.p(),
            Ptr::to(&mut rt::f64_to_usize(tracer.embedder_allocation_throughput_in_bytes_per_millisecond())),
            usize,
            usize,
            c"expected_throughput2",
            c"static_cast<size_t>( tracer->EmbedderAllocationThroughputInBytesPerMillisecond())",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            149
        );
        expect_eq!(
            expected_throughput2.p(),
            Ptr::to(&mut rt::f64_to_usize(tracer.external_allocation_throughput_in_bytes_per_millisecond())),
            usize,
            usize,
            c"expected_throughput2",
            c"static_cast<size_t>( tracer->ExternalAllocationThroughputInBytesPerMillisecond())",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            152
        );
        let time4: i32 = 2000;
        let counter4: usize = 31000;
        sample_allocation(tracer, TimeTicks::from_ms_ticks_for_testing(time4 as isize), counter4);
        // rate4 = 1 byte/ms, which is less than expected_throughput2 (~34),
        // so we use decrease_decay = 1000ms.
        // decay_exponent = -1000/1000 = -1.0
        let rate4 = (counter4 - counter3) as f64 / (time4 - time3) as f64;
        // Decrease allocation throughput now to 1 byte/ms.
        expect_eq!(
            rate4.p(),
            Ptr::to(&mut 1.0),
            f64,
            f64,
            c"rate4",
            c"1.0",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            164
        );
        // Decrease decay is 1s, so exponent is -1s/1s = -1.0.
        let expected_throughput3: usize =
            rt::f64_to_usize(rate4 * (1.0 - exp2(-1.0)) + exp2(-1.0) * expected_throughput2 as f64);
        expect_lt!(
            expected_throughput3.p(),
            expected_throughput2.p(),
            c"expected_throughput3",
            c"expected_throughput2",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            168
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_gt_usize_f64(c"expected_throughput3".p(), c"rate4".p(), expected_throughput3.p(), rate4.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".p(),
                        169,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            expected_throughput3.p(),
            Ptr::to(&mut rt::f64_to_usize(tracer.new_space_allocation_throughput_in_bytes_per_millisecond())),
            usize,
            usize,
            c"expected_throughput3",
            c"static_cast<size_t>( tracer->NewSpaceAllocationThroughputInBytesPerMillisecond())",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            172
        );
        expect_eq!(
            expected_throughput3.p(),
            Ptr::to(&mut rt::f64_to_usize(tracer.old_generation_allocation_throughput_in_bytes_per_millisecond())),
            usize,
            usize,
            c"expected_throughput3",
            c"static_cast<size_t>( tracer->OldGenerationAllocationThroughputInBytesPerMillisecond())",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            176
        );
        expect_eq!(
            expected_throughput3.p(),
            Ptr::to(&mut rt::f64_to_usize(tracer.embedder_allocation_throughput_in_bytes_per_millisecond())),
            usize,
            usize,
            c"expected_throughput3",
            c"static_cast<size_t>( tracer->EmbedderAllocationThroughputInBytesPerMillisecond())",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            179
        );
        expect_eq_2!(
            expected_throughput3.p(),
            Ptr::to(&mut rt::f64_to_usize(tracer.external_allocation_throughput_in_bytes_per_millisecond())),
            usize,
            usize,
            c"expected_throughput3",
            c"static_cast<size_t>( tracer->ExternalAllocationThroughputInBytesPerMillisecond())",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            182
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCTracerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PerGenerationAllocationThroughput".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 103)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), 103), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), 103), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCTracerTestPerGenerationAllocationThroughputTest>(TestFactoryImpl::<GCTracerTestPerGenerationAllocationThroughputTest>::new_gc_tracer_test_per_generation_allocation_throughput_test())).0).release().cast())
    };
}

impl GCTracerTestPerGenerationAllocationThroughputTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_TRACER_TEST_PER_GENERATION_ALLOCATION_THROUGHPUT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: GCTracerTestPerGenerationAllocationThroughputTestVtable {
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
pub struct GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest {
    pub base: TestWithContext,
}

rt::derives!(GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest, base: TestWithContext);

impl GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.stress_incremental_marking.to_value() {
            return;
        }
        let heap = TestWithIsolate::i_isolate(self).heap_mut();
        let tracer = heap.tracer();
        tracer.reset_for_testing();
        tracer.m().allocation_time = TimeTicks::new();
        // Two samples 100 ms apart. Young and old generation allocate a little;
        // the embedder (CppHeap) and external memory allocate nothing at all, as
        // in an embedder that never uses cppgc (e.g. Node.js without node:vm).
        tracer.sample_allocation(TimeTicks::from_ms_ticks_for_testing(0), 0, 0, 0, 0);
        tracer.sample_allocation(TimeTicks::from_ms_ticks_for_testing(100), 100, 100, 0, 0);
        expect_double_eq!(
            0.0,
            tracer.embedder_allocation_throughput_in_bytes_per_millisecond(),
            c"0.0",
            c"tracer->EmbedderAllocationThroughputInBytesPerMillisecond()",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            201
        );
        expect_true_2!(
            heap.has_low_allocation_rate(),
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            c"heap->HasLowAllocationRate()",
            202
        );
    }
}

pub static GC_TRACER_TEST_LOW_ALLOCATION_RATE_WITH_ZERO_EMBEDDER_ALLOCATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_low_allocation_rate_with_zero_embedder_allocation_test_test_info() {
    *GC_TRACER_TEST_LOW_ALLOCATION_RATE_WITH_ZERO_EMBEDDER_ALLOCATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCTracerTest".p(), rt::zeroed!(allocator<i8>))).0), c"LowAllocationRateWithZeroEmbedderAllocation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 185)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), 185), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), 185), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest>(TestFactoryImpl::<GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest>::new_gc_tracer_test_low_allocation_rate_with_zero_embedder_allocation_test())).0).release().cast())
    };
}

impl GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_TRACER_TEST_LOW_ALLOCATION_RATE_WITH_ZERO_EMBEDDER_ALLOCATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: GCTracerTestLowAllocationRateWithZeroEmbedderAllocationTestVtable {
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
pub struct GCTracerTestHighAllocationRateWithEmbedderAllocationTest {
    pub base: TestWithContext,
}

rt::derives!(GCTracerTestHighAllocationRateWithEmbedderAllocationTest, base: TestWithContext);

impl GCTracerTestHighAllocationRateWithEmbedderAllocationTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.stress_incremental_marking.to_value() {
            return;
        }
        let heap = TestWithIsolate::i_isolate(self).heap_mut();
        let tracer = heap.tracer();
        tracer.reset_for_testing();
        tracer.m().allocation_time = TimeTicks::new();
        // Same as above, but the embedder allocates heavily: 1 GB over 100 ms is
        // ~10^7 B/ms, so the embedder term must still report a high allocation
        // rate (mu = 200000 / (10^7 + 200000) < 0.993).
        tracer.sample_allocation(TimeTicks::from_ms_ticks_for_testing(0), 0, 0, 0, 0);
        tracer.sample_allocation(TimeTicks::from_ms_ticks_for_testing(100), 100, 100, 1 << 30, 0);
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_gt_f64(c"tracer->EmbedderAllocationThroughputInBytesPerMillisecond()".p(), c"0.0".p(), Ptr::to(&mut tracer.embedder_allocation_throughput_in_bytes_per_millisecond()), Ptr::to(&mut 0.0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".p(),
                        220,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_false_2!(
            heap.has_low_allocation_rate(),
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            c"heap->HasLowAllocationRate()",
            221
        );
    }
}

pub static GC_TRACER_TEST_HIGH_ALLOCATION_RATE_WITH_EMBEDDER_ALLOCATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_high_allocation_rate_with_embedder_allocation_test_test_info() {
    *GC_TRACER_TEST_HIGH_ALLOCATION_RATE_WITH_EMBEDDER_ALLOCATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCTracerTest".p(), rt::zeroed!(allocator<i8>))).0), c"HighAllocationRateWithEmbedderAllocation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 205)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), 205), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), 205), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCTracerTestHighAllocationRateWithEmbedderAllocationTest>(TestFactoryImpl::<GCTracerTestHighAllocationRateWithEmbedderAllocationTest>::new_gc_tracer_test_high_allocation_rate_with_embedder_allocation_test())).0).release().cast())
    };
}

impl GCTracerTestHighAllocationRateWithEmbedderAllocationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_TRACER_TEST_HIGH_ALLOCATION_RATE_WITH_EMBEDDER_ALLOCATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: GCTracerTestHighAllocationRateWithEmbedderAllocationTestVtable {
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
pub struct GCTracerTestRegularScopeTest {
    pub base: TestWithContext,
}

rt::derives!(GCTracerTestRegularScopeTest, base: TestWithContext);

impl GCTracerTestRegularScopeTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.stress_incremental_marking.to_value() {
            return;
        }
        let tracer = TestWithIsolate::i_isolate(self).heap_mut().tracer();
        tracer.reset_for_testing();
        expect_eq!(
            Ptr::to(&mut TimeDelta::new()),
            tracer.current.scopes[ScopeId::MC_MARK as usize].p(),
            TimeDelta,
            TimeDelta,
            c"base::TimeDelta()",
            c"tracer->current_.scopes[GCTracer::Scope::MC_MARK]",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            230
        );
        // Sample not added because the cycle has not started.
        tracer.add_scope_sample(ScopeId::MC_MARK, TimeDelta::from_milliseconds(10));
        start_tracing(tracer, GarbageCollector::MARK_COMPACTOR, StartTracingMode::Atomic, optional_3::new());
        tracer.add_scope_sample(ScopeId::MC_MARK, TimeDelta::from_milliseconds(100));
        stop_tracing(TestWithIsolate::i_isolate(self).heap_mut(), GarbageCollector::MARK_COMPACTOR, optional_3::new());
        expect_eq_2!(
            Ptr::to(&mut TimeDelta::from_milliseconds(100)),
            tracer.current.scopes[ScopeId::MC_MARK as usize].p(),
            TimeDelta,
            TimeDelta,
            c"base::TimeDelta::FromMilliseconds(100)",
            c"tracer->current_.scopes[GCTracer::Scope::MC_MARK]",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            240
        );
    }
}

pub static GC_TRACER_TEST_REGULAR_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_regular_scope_test_test_info() {
    *GC_TRACER_TEST_REGULAR_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GCTracerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RegularScope".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/gc-tracer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    224,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".p(),
                224,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".p(),
                224,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGCTracerTestRegularScopeTest>(
                    TestFactoryImpl::<GCTracerTestRegularScopeTest>::new_gc_tracer_test_regular_scope_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GCTracerTestRegularScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GC_TRACER_TEST_REGULAR_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
        type_info: ptr::null(),
        slots: GCTracerTestRegularScopeTestVtable {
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
pub struct GCTracerTestIncrementalScopeTest {
    pub base: TestWithContext,
}

rt::derives!(GCTracerTestIncrementalScopeTest, base: TestWithContext);

impl GCTracerTestIncrementalScopeTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.stress_incremental_marking.to_value() {
            return;
        }
        let tracer = TestWithIsolate::i_isolate(self).heap_mut().tracer();
        tracer.reset_for_testing();
        expect_eq!(
            Ptr::to(&mut TimeDelta::new()),
            tracer.current.scopes[ScopeId::MC_INCREMENTAL as usize].p(),
            TimeDelta,
            TimeDelta,
            c"base::TimeDelta()",
            c"tracer->current_.scopes[GCTracer::Scope::MC_INCREMENTAL]",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            249
        );
        // Sample is added because its ScopeId is listed as incremental sample.
        tracer.add_scope_sample(ScopeId::MC_INCREMENTAL, TimeDelta::from_milliseconds(100));
        start_tracing(tracer, GarbageCollector::MARK_COMPACTOR, StartTracingMode::Incremental, optional_3::new());
        tracer.add_scope_sample(ScopeId::MC_INCREMENTAL, TimeDelta::from_milliseconds(100));
        stop_tracing(TestWithIsolate::i_isolate(self).heap_mut(), GarbageCollector::MARK_COMPACTOR, optional_3::new());
        expect_eq_2!(
            Ptr::to(&mut TimeDelta::from_milliseconds(200)),
            tracer.current.scopes[ScopeId::MC_INCREMENTAL as usize].p(),
            TimeDelta,
            TimeDelta,
            c"base::TimeDelta::FromMilliseconds(200)",
            c"tracer->current_.scopes[GCTracer::Scope::MC_INCREMENTAL]",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            259
        );
    }
}

pub static GC_TRACER_TEST_INCREMENTAL_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_incremental_scope_test_test_info() {
    *GC_TRACER_TEST_INCREMENTAL_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GCTracerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IncrementalScope".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/gc-tracer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    243,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".p(),
                243,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".p(),
                243,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGCTracerTestIncrementalScopeTest>(
                    TestFactoryImpl::<GCTracerTestIncrementalScopeTest>::new_gc_tracer_test_incremental_scope_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GCTracerTestIncrementalScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GC_TRACER_TEST_INCREMENTAL_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: GCTracerTestIncrementalScopeTestVtable {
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
pub struct GCTracerTestIncrementalMarkingDetailsTest {
    pub base: TestWithContext,
}

rt::derives!(GCTracerTestIncrementalMarkingDetailsTest, base: TestWithContext);

impl GCTracerTestIncrementalMarkingDetailsTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.stress_incremental_marking.to_value() {
            return;
        }
        let tracer = TestWithIsolate::i_isolate(self).heap_mut().tracer();
        tracer.reset_for_testing();
        // Round 1.
        tracer.add_scope_sample(ScopeId::MC_INCREMENTAL, TimeDelta::from_milliseconds(50));
        // Scavenger has no impact on incremental marking details.
        start_tracing(tracer, GarbageCollector::SCAVENGER, StartTracingMode::Atomic, optional_3::new());
        stop_tracing(TestWithIsolate::i_isolate(self).heap_mut(), GarbageCollector::SCAVENGER, optional_3::new());
        start_tracing(tracer, GarbageCollector::MARK_COMPACTOR, StartTracingMode::Incremental, optional_3::new());
        tracer.add_scope_sample(ScopeId::MC_INCREMENTAL, TimeDelta::from_milliseconds(100));
        stop_tracing(TestWithIsolate::i_isolate(self).heap_mut(), GarbageCollector::MARK_COMPACTOR, optional_3::new());
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(100)),
            tracer.current.incremental_scopes[ScopeId::MC_INCREMENTAL as usize].longest_step.p(),
            TimeDelta,
            TimeDelta,
            c"base::TimeDelta::FromMilliseconds(100)",
            c"tracer->current_.incremental_scopes[GCTracer::Scope::MC_INCREMENTAL] .longest_step",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            280
        );
        expect_eq!(
            Ptr::to(&mut 2),
            tracer.current.incremental_scopes[ScopeId::MC_INCREMENTAL as usize].steps.p(),
            i32,
            i32,
            c"2",
            c"tracer->current_.incremental_scopes[GCTracer::Scope::MC_INCREMENTAL] .steps",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            283
        );
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(150)),
            tracer.current.incremental_scopes[ScopeId::MC_INCREMENTAL as usize].duration.p(),
            TimeDelta,
            TimeDelta,
            c"base::TimeDelta::FromMilliseconds(150)",
            c"tracer->current_.incremental_scopes[GCTracer::Scope::MC_INCREMENTAL] .duration",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            286
        );
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(150)),
            tracer.current.scopes[ScopeId::MC_INCREMENTAL as usize].p(),
            TimeDelta,
            TimeDelta,
            c"base::TimeDelta::FromMilliseconds(150)",
            c"tracer->current_.scopes[GCTracer::Scope::MC_INCREMENTAL]",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            288
        );
        // Round 2. Numbers should be reset.
        tracer.add_scope_sample(ScopeId::MC_INCREMENTAL, TimeDelta::from_milliseconds(13));
        tracer.add_scope_sample(ScopeId::MC_INCREMENTAL, TimeDelta::from_milliseconds(15));
        start_tracing(tracer, GarbageCollector::MARK_COMPACTOR, StartTracingMode::Incremental, optional_3::new());
        tracer.add_scope_sample(ScopeId::MC_INCREMENTAL, TimeDelta::from_milliseconds(122));
        stop_tracing(TestWithIsolate::i_isolate(self).heap_mut(), GarbageCollector::MARK_COMPACTOR, optional_3::new());
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(122)),
            tracer.current.incremental_scopes[ScopeId::MC_INCREMENTAL as usize].longest_step.p(),
            TimeDelta,
            TimeDelta,
            c"base::TimeDelta::FromMilliseconds(122)",
            c"tracer->current_.incremental_scopes[GCTracer::Scope::MC_INCREMENTAL] .longest_step",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            302
        );
        expect_eq!(
            Ptr::to(&mut 3),
            tracer.current.incremental_scopes[ScopeId::MC_INCREMENTAL as usize].steps.p(),
            i32,
            i32,
            c"3",
            c"tracer->current_.incremental_scopes[GCTracer::Scope::MC_INCREMENTAL] .steps",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            305
        );
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(150)),
            tracer.current.incremental_scopes[ScopeId::MC_INCREMENTAL as usize].duration.p(),
            TimeDelta,
            TimeDelta,
            c"base::TimeDelta::FromMilliseconds(150)",
            c"tracer->current_.incremental_scopes[GCTracer::Scope::MC_INCREMENTAL] .duration",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            308
        );
        expect_eq_2!(
            Ptr::to(&mut TimeDelta::from_milliseconds(150)),
            tracer.current.scopes[ScopeId::MC_INCREMENTAL as usize].p(),
            TimeDelta,
            TimeDelta,
            c"base::TimeDelta::FromMilliseconds(150)",
            c"tracer->current_.scopes[GCTracer::Scope::MC_INCREMENTAL]",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            310
        );
    }
}

pub static GC_TRACER_TEST_INCREMENTAL_MARKING_DETAILS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_incremental_marking_details_test_test_info() {
    *GC_TRACER_TEST_INCREMENTAL_MARKING_DETAILS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCTracerTest".p(), rt::zeroed!(allocator<i8>))).0), c"IncrementalMarkingDetails".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 262)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), 262), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), 262), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCTracerTestIncrementalMarkingDetailsTest>(TestFactoryImpl::<GCTracerTestIncrementalMarkingDetailsTest>::new_gc_tracer_test_incremental_marking_details_test())).0).release().cast())
    };
}

impl GCTracerTestIncrementalMarkingDetailsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_TRACER_TEST_INCREMENTAL_MARKING_DETAILS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: GCTracerTestIncrementalMarkingDetailsTestVtable {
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
pub struct GCTracerTestIncrementalMarkingSpeedTest {
    pub base: TestWithContext,
}

rt::derives!(GCTracerTestIncrementalMarkingSpeedTest, base: TestWithContext);

impl GCTracerTestIncrementalMarkingSpeedTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.stress_incremental_marking.to_value() {
            return;
        }
        let tracer = TestWithIsolate::i_isolate(self).heap_mut().tracer();
        tracer.reset_for_testing();
        tracer.m().previous_mark_compact_end_time = TimeTicks::new();
        // Round 1.
        start_tracing(
            tracer,
            GarbageCollector::MARK_COMPACTOR,
            StartTracingMode::IncrementalStart,
            optional_3::from_value(TimeTicks::from_ms_ticks_for_testing(0)),
        );
        // 1000000 bytes in 100ms.
        tracer.add_incremental_marking_step(1e02, 1000000);
        expect_eq!(
            Ptr::to(&mut (1000000 / 100)),
            Ptr::to(&mut tracer.incremental_marking_speed_in_bytes_per_millisecond()),
            i32,
            f64,
            c"1000000 / 100",
            c"tracer->IncrementalMarkingSpeedInBytesPerMillisecond()",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            326
        );
        // 1000000 bytes in 100ms.
        tracer.add_incremental_marking_step(1e02, 1000000);
        expect_eq!(
            Ptr::to(&mut (1000000 / 100)),
            Ptr::to(&mut tracer.incremental_marking_speed_in_bytes_per_millisecond()),
            i32,
            f64,
            c"1000000 / 100",
            c"tracer->IncrementalMarkingSpeedInBytesPerMillisecond()",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            330
        );
        // 1000000 bytes in 100ms.
        tracer.add_incremental_marking_step(1e02, 1000000);
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(300)),
            tracer.current.incremental_marking_duration.p(),
            TimeDelta,
            TimeDelta,
            c"base::TimeDelta::FromMilliseconds(300)",
            c"tracer->current_.incremental_marking_duration",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            334
        );
        expect_eq!(
            Ptr::to(&mut 3000000),
            tracer.current.incremental_marking_bytes.p(),
            u32,
            usize,
            c"3000000u",
            c"tracer->current_.incremental_marking_bytes",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            335
        );
        expect_eq!(
            Ptr::to(&mut (1000000 / 100)),
            Ptr::to(&mut tracer.incremental_marking_speed_in_bytes_per_millisecond()),
            i32,
            f64,
            c"1000000 / 100",
            c"tracer->IncrementalMarkingSpeedInBytesPerMillisecond()",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            337
        );
        // 1000000 bytes in 100ms.
        tracer.add_incremental_marking_step(1e02, 1000000);
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(400)),
            tracer.current.incremental_marking_duration.p(),
            TimeDelta,
            TimeDelta,
            c"base::TimeDelta::FromMilliseconds(400)",
            c"tracer->current_.incremental_marking_duration",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            341
        );
        expect_eq!(
            Ptr::to(&mut 4000000),
            tracer.current.incremental_marking_bytes.p(),
            u32,
            usize,
            c"4000000u",
            c"tracer->current_.incremental_marking_bytes",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            342
        );
        start_tracing(
            tracer,
            GarbageCollector::MARK_COMPACTOR,
            StartTracingMode::IncrementalEnterPause,
            optional_3::from_value(TimeTicks::from_ms_ticks_for_testing(500)),
        );
        stop_tracing(
            TestWithIsolate::i_isolate(self).heap_mut(),
            GarbageCollector::MARK_COMPACTOR,
            optional_3::from_value(TimeTicks::from_ms_ticks_for_testing(600)),
        );
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(400)),
            tracer.current.incremental_marking_duration.p(),
            TimeDelta,
            TimeDelta,
            c"base::TimeDelta::FromMilliseconds(400)",
            c"tracer->current_.incremental_marking_duration",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            349
        );
        expect_eq!(
            Ptr::to(&mut 4000000),
            tracer.current.incremental_marking_bytes.p(),
            u32,
            usize,
            c"4000000u",
            c"tracer->current_.incremental_marking_bytes",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            350
        );
        expect_eq!(
            Ptr::to(&mut (1000000 / 100)),
            Ptr::to(&mut tracer.incremental_marking_speed_in_bytes_per_millisecond()),
            i32,
            f64,
            c"1000000 / 100",
            c"tracer->IncrementalMarkingSpeedInBytesPerMillisecond()",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            352
        );
        // Round 2.
        start_tracing(
            tracer,
            GarbageCollector::MARK_COMPACTOR,
            StartTracingMode::IncrementalStart,
            optional_3::from_value(TimeTicks::from_ms_ticks_for_testing(700)),
        );
        tracer.add_incremental_marking_step(2e03, 1000);
        start_tracing(
            tracer,
            GarbageCollector::MARK_COMPACTOR,
            StartTracingMode::IncrementalEnterPause,
            optional_3::from_value(TimeTicks::from_ms_ticks_for_testing(3000)),
        );
        stop_tracing(
            TestWithIsolate::i_isolate(self).heap_mut(),
            GarbageCollector::MARK_COMPACTOR,
            optional_3::from_value(TimeTicks::from_ms_ticks_for_testing(3100)),
        );
        expect_double_eq_2!(
            (4000000.0 / 4e02 + 1000.0 / 2e03) / 2.0,
            tracer.incremental_marking_speed_in_bytes_per_millisecond(),
            c"(4000000.0 / 400 + 1000.0 / 2000) / 2",
            c"static_cast<double>( tracer->IncrementalMarkingSpeedInBytesPerMillisecond())",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            366
        );
    }
}

pub static GC_TRACER_TEST_INCREMENTAL_MARKING_SPEED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_incremental_marking_speed_test_test_info() {
    *GC_TRACER_TEST_INCREMENTAL_MARKING_SPEED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCTracerTest".p(), rt::zeroed!(allocator<i8>))).0), c"IncrementalMarkingSpeed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 313)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), 313), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), 313), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCTracerTestIncrementalMarkingSpeedTest>(TestFactoryImpl::<GCTracerTestIncrementalMarkingSpeedTest>::new_gc_tracer_test_incremental_marking_speed_test())).0).release().cast())
    };
}

impl GCTracerTestIncrementalMarkingSpeedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_TRACER_TEST_INCREMENTAL_MARKING_SPEED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: GCTracerTestIncrementalMarkingSpeedTestVtable {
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
pub struct GCTracerTestMutatorUtilizationTest {
    pub base: TestWithContext,
}

rt::derives!(GCTracerTestMutatorUtilizationTest, base: TestWithContext);

impl GCTracerTestMutatorUtilizationTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.stress_incremental_marking.to_value() {
            return;
        }
        let tracer = TestWithIsolate::i_isolate(self).heap_mut().tracer();
        tracer.reset_for_testing();
        tracer.m().previous_mark_compact_end_time = TimeTicks::new();
        // Mark-compact #1 ended at 200ms and took 100ms.
        tracer.record_mutator_utilization(TimeTicks::from_ms_ticks_for_testing(200), TimeDelta::from_milliseconds(100));
        // Average mark-compact time = 100ms.
        // Average mutator time = 100ms.
        expect_double_eq!(
            0.5,
            tracer.current_mark_compact_mutator_utilization(),
            c"0.5",
            c"tracer->CurrentMarkCompactMutatorUtilization()",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            380
        );
        expect_double_eq!(
            0.5,
            tracer.average_mark_compact_mutator_utilization(),
            c"0.5",
            c"tracer->AverageMarkCompactMutatorUtilization()",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            381
        );
        // Mark-compact #2 ended at 400ms and took 100ms.
        tracer.record_mutator_utilization(TimeTicks::from_ms_ticks_for_testing(400), TimeDelta::from_milliseconds(100));
        // Average mark-compact time = 100ms * 0.5 + 100ms * 0.5.
        // Average mutator time = 100ms * 0.5 + 100ms * 0.5.
        expect_double_eq!(
            0.5,
            tracer.current_mark_compact_mutator_utilization(),
            c"0.5",
            c"tracer->CurrentMarkCompactMutatorUtilization()",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            388
        );
        expect_double_eq!(
            0.5,
            tracer.average_mark_compact_mutator_utilization(),
            c"0.5",
            c"tracer->AverageMarkCompactMutatorUtilization()",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            389
        );
        // Mark-compact #3 ended at 600ms and took 200ms.
        tracer.record_mutator_utilization(TimeTicks::from_ms_ticks_for_testing(600), TimeDelta::from_milliseconds(200));
        // Average mark-compact time = 100ms * 0.5 + 200ms * 0.5.
        // Average mutator time = 100ms * 0.5 + 0ms * 0.5.
        expect_double_eq!(
            0.0,
            tracer.current_mark_compact_mutator_utilization(),
            c"0.0",
            c"tracer->CurrentMarkCompactMutatorUtilization()",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            396
        );
        expect_double_eq!(
            50.0 / 200.0,
            tracer.average_mark_compact_mutator_utilization(),
            c"50.0 / 200.0",
            c"tracer->AverageMarkCompactMutatorUtilization()",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            398
        );
        // Mark-compact #4 ended at 800ms and took 0ms.
        tracer.record_mutator_utilization(TimeTicks::from_ms_ticks_for_testing(800), TimeDelta::new());
        // Average mark-compact time = 150ms * 0.5 + 0ms * 0.5.
        // Average mutator time = 50ms * 0.5 + 200ms * 0.5.
        expect_double_eq!(
            1.0,
            tracer.current_mark_compact_mutator_utilization(),
            c"1.0",
            c"tracer->CurrentMarkCompactMutatorUtilization()",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            405
        );
        expect_double_eq_2!(
            125.0 / 200.0,
            tracer.average_mark_compact_mutator_utilization(),
            c"125.0 / 200.0",
            c"tracer->AverageMarkCompactMutatorUtilization()",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            407
        );
    }
}

pub static GC_TRACER_TEST_MUTATOR_UTILIZATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_mutator_utilization_test_test_info() {
    *GC_TRACER_TEST_MUTATOR_UTILIZATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GCTracerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MutatorUtilization".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/gc-tracer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    369,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".p(),
                369,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".p(),
                369,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGCTracerTestMutatorUtilizationTest>(
                    TestFactoryImpl::<GCTracerTestMutatorUtilizationTest>::new_gc_tracer_test_mutator_utilization_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GCTracerTestMutatorUtilizationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GC_TRACER_TEST_MUTATOR_UTILIZATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: GCTracerTestMutatorUtilizationTestVtable {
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
pub struct GCTracerTestBackgroundScavengerScopeTest {
    pub base: TestWithContext,
}

rt::derives!(GCTracerTestBackgroundScavengerScopeTest, base: TestWithContext);

impl GCTracerTestBackgroundScavengerScopeTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.stress_incremental_marking.to_value() {
            return;
        }
        let tracer = TestWithIsolate::i_isolate(self).heap_mut().tracer();
        tracer.reset_for_testing();
        start_tracing(tracer, GarbageCollector::SCAVENGER, StartTracingMode::Atomic, optional_3::new());
        tracer.add_scope_sample(ScopeId::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL, TimeDelta::from_milliseconds(10));
        tracer.add_scope_sample(ScopeId::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL, TimeDelta::from_milliseconds(1));
        stop_tracing(TestWithIsolate::i_isolate(self).heap_mut(), GarbageCollector::SCAVENGER, optional_3::new());
        expect_eq_2!(
            Ptr::to(&mut TimeDelta::from_milliseconds(11)),
            tracer.current.scopes[ScopeId::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL as usize].p(),
            TimeDelta,
            TimeDelta,
            c"base::TimeDelta::FromMilliseconds(11)",
            c"tracer->current_ .scopes[GCTracer::Scope::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL]",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            425
        );
    }
}

pub static GC_TRACER_TEST_BACKGROUND_SCAVENGER_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_background_scavenger_scope_test_test_info() {
    *GC_TRACER_TEST_BACKGROUND_SCAVENGER_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCTracerTest".p(), rt::zeroed!(allocator<i8>))).0), c"BackgroundScavengerScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 410)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), 410), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), 410), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCTracerTestBackgroundScavengerScopeTest>(TestFactoryImpl::<GCTracerTestBackgroundScavengerScopeTest>::new_gc_tracer_test_background_scavenger_scope_test())).0).release().cast())
    };
}

impl GCTracerTestBackgroundScavengerScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_TRACER_TEST_BACKGROUND_SCAVENGER_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: GCTracerTestBackgroundScavengerScopeTestVtable {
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
pub struct GCTracerTestBackgroundMinorMSScopeTest {
    pub base: TestWithContext,
}

rt::derives!(GCTracerTestBackgroundMinorMSScopeTest, base: TestWithContext);

impl GCTracerTestBackgroundMinorMSScopeTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.stress_incremental_marking.to_value() {
            return;
        }
        let tracer = TestWithIsolate::i_isolate(self).heap_mut().tracer();
        tracer.reset_for_testing();
        start_tracing(tracer, GarbageCollector::MINOR_MARK_SWEEPER, StartTracingMode::Atomic, optional_3::new());
        tracer.add_scope_sample(ScopeId::MINOR_MS_BACKGROUND_MARKING, TimeDelta::from_milliseconds(10));
        tracer.add_scope_sample(ScopeId::MINOR_MS_BACKGROUND_MARKING, TimeDelta::from_milliseconds(1));
        stop_tracing(
            TestWithIsolate::i_isolate(self).heap_mut(),
            GarbageCollector::MINOR_MARK_SWEEPER,
            optional_3::new(),
        );
        expect_eq_2!(
            Ptr::to(&mut TimeDelta::from_milliseconds(11)),
            tracer.current.scopes[ScopeId::MINOR_MS_BACKGROUND_MARKING as usize].p(),
            TimeDelta,
            TimeDelta,
            c"base::TimeDelta::FromMilliseconds(11)",
            c"tracer->current_.scopes[GCTracer::Scope::MINOR_MS_BACKGROUND_MARKING]",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            441
        );
    }
}

pub static GC_TRACER_TEST_BACKGROUND_MINOR_MS_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_background_minor_ms_scope_test_test_info() {
    *GC_TRACER_TEST_BACKGROUND_MINOR_MS_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCTracerTest".p(), rt::zeroed!(allocator<i8>))).0), c"BackgroundMinorMSScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 428)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), 428), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), 428), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCTracerTestBackgroundMinorMSScopeTest>(TestFactoryImpl::<GCTracerTestBackgroundMinorMSScopeTest>::new_gc_tracer_test_background_minor_ms_scope_test())).0).release().cast())
    };
}

impl GCTracerTestBackgroundMinorMSScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_TRACER_TEST_BACKGROUND_MINOR_MS_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: GCTracerTestBackgroundMinorMSScopeTestVtable {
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
pub struct GCTracerTestBackgroundMajorMCScopeTest {
    pub base: TestWithContext,
}

rt::derives!(GCTracerTestBackgroundMajorMCScopeTest, base: TestWithContext);

impl GCTracerTestBackgroundMajorMCScopeTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.stress_incremental_marking.to_value() {
            return;
        }
        let tracer = TestWithIsolate::i_isolate(self).heap_mut().tracer();
        tracer.reset_for_testing();
        start_tracing(tracer, GarbageCollector::MARK_COMPACTOR, StartTracingMode::IncrementalStart, optional_3::new());
        tracer.add_scope_sample(ScopeId::MC_BACKGROUND_MARKING, TimeDelta::from_milliseconds(100));
        tracer.add_scope_sample(ScopeId::MC_BACKGROUND_SWEEPING, TimeDelta::from_milliseconds(200));
        tracer.add_scope_sample(ScopeId::MC_BACKGROUND_MARKING, TimeDelta::from_milliseconds(10));
        tracer.add_scope_sample(ScopeId::MC_BACKGROUND_SWEEPING, TimeDelta::from_milliseconds(20));
        tracer.add_scope_sample(ScopeId::MC_BACKGROUND_MARKING, TimeDelta::from_milliseconds(1));
        tracer.add_scope_sample(ScopeId::MC_BACKGROUND_SWEEPING, TimeDelta::from_milliseconds(2));
        start_tracing(
            tracer,
            GarbageCollector::MARK_COMPACTOR,
            StartTracingMode::IncrementalEnterPause,
            optional_3::new(),
        );
        tracer.add_scope_sample(ScopeId::MC_BACKGROUND_EVACUATE_COPY, TimeDelta::from_milliseconds(30));
        tracer.add_scope_sample(ScopeId::MC_BACKGROUND_EVACUATE_COPY, TimeDelta::from_milliseconds(3));
        tracer.add_scope_sample(ScopeId::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS, TimeDelta::from_milliseconds(40));
        tracer.add_scope_sample(ScopeId::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS, TimeDelta::from_milliseconds(4));
        stop_tracing(TestWithIsolate::i_isolate(self).heap_mut(), GarbageCollector::MARK_COMPACTOR, optional_3::new());
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(111)),
            tracer.current.scopes[ScopeId::MC_BACKGROUND_MARKING as usize].p(),
            TimeDelta,
            TimeDelta,
            c"base::TimeDelta::FromMilliseconds(111)",
            c"tracer->current_.scopes[GCTracer::Scope::MC_BACKGROUND_MARKING]",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            476
        );
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(222)),
            tracer.current.scopes[ScopeId::MC_BACKGROUND_SWEEPING as usize].p(),
            TimeDelta,
            TimeDelta,
            c"base::TimeDelta::FromMilliseconds(222)",
            c"tracer->current_.scopes[GCTracer::Scope::MC_BACKGROUND_SWEEPING]",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            478
        );
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(33)),
            tracer.current.scopes[ScopeId::MC_BACKGROUND_EVACUATE_COPY as usize].p(),
            TimeDelta,
            TimeDelta,
            c"base::TimeDelta::FromMilliseconds(33)",
            c"tracer->current_.scopes[GCTracer::Scope::MC_BACKGROUND_EVACUATE_COPY]",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            481
        );
        expect_eq_2!(
            Ptr::to(&mut TimeDelta::from_milliseconds(44)),
            tracer.current.scopes[ScopeId::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS as usize].p(),
            TimeDelta,
            TimeDelta,
            c"base::TimeDelta::FromMilliseconds(44)",
            c"tracer->current_ .scopes[GCTracer::Scope::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS]",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            485
        );
    }
}

pub static GC_TRACER_TEST_BACKGROUND_MAJOR_MC_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_background_major_mc_scope_test_test_info() {
    *GC_TRACER_TEST_BACKGROUND_MAJOR_MC_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCTracerTest".p(), rt::zeroed!(allocator<i8>))).0), c"BackgroundMajorMCScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 444)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), 444), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), 444), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCTracerTestBackgroundMajorMCScopeTest>(TestFactoryImpl::<GCTracerTestBackgroundMajorMCScopeTest>::new_gc_tracer_test_background_major_mc_scope_test())).0).release().cast())
    };
}

impl GCTracerTestBackgroundMajorMCScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_TRACER_TEST_BACKGROUND_MAJOR_MC_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: GCTracerTestBackgroundMajorMCScopeTestVtable {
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
pub struct ThreadWithBackgroundScope {
    pub base: Thread,
    pub tracer: Ptr<GCTracer>,
}

rt::derives!(ThreadWithBackgroundScope, base: Thread);

impl ThreadWithBackgroundScope {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, tracer: Ptr<GCTracer>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ThreadWithBackgroundScope".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(THREAD_WITH_BACKGROUND_SCOPE_VTABLE));
        self.m().tracer = tracer;
    }

    #[inline]
    pub unsafe fn run(&self) {
        let _scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.tracer,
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
    unsafe fn destroy(this: *mut ThreadWithBackgroundScope) { ThreadWithBackgroundScope::destroy(&*this) }
}

pub static THREAD_WITH_BACKGROUND_SCOPE_VTABLE: rt::Const<(rt::VTable<ThreadWithBackgroundScopeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ThreadWithBackgroundScopeVtable {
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
pub struct GCTracerTestMultithreadedBackgroundScopeTest {
    pub base: TestWithContext,
}

rt::derives!(GCTracerTestMultithreadedBackgroundScopeTest, base: TestWithContext);

impl GCTracerTestMultithreadedBackgroundScopeTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.stress_incremental_marking.to_value() {
            return;
        }
        let tracer = TestWithIsolate::i_isolate(self).heap_mut().tracer();
        rt::object!(thread1 = ThreadWithBackgroundScope::construct(tracer));
        rt::object!(thread2 = ThreadWithBackgroundScope::construct(tracer));
        tracer.reset_for_testing();
        check!(thread1.start(), c"thread1.Start()");
        check!(thread2.start(), c"thread2.Start()");
        tracer.fetch_background_counters();
        thread1.join();
        thread2.join();
        tracer.fetch_background_counters();
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_time_delta(c"base::TimeDelta()".p(), c"tracer->current_.scopes[GCTracer::Scope::MC_BACKGROUND_MARKING]".p(), Ptr::to(&mut TimeDelta::new()), tracer.current.scopes[ScopeId::MC_BACKGROUND_MARKING as usize].p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/gc-tracer-unittest.cc".p(),
                    516,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static GC_TRACER_TEST_MULTITHREADED_BACKGROUND_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_multithreaded_background_scope_test_test_info() {
    *GC_TRACER_TEST_MULTITHREADED_BACKGROUND_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCTracerTest".p(), rt::zeroed!(allocator<i8>))).0), c"MultithreadedBackgroundScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 501)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), 501), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), 501), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCTracerTestMultithreadedBackgroundScopeTest>(TestFactoryImpl::<GCTracerTestMultithreadedBackgroundScopeTest>::new_gc_tracer_test_multithreaded_background_scope_test())).0).release().cast())
    };
}

impl GCTracerTestMultithreadedBackgroundScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_TRACER_TEST_MULTITHREADED_BACKGROUND_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: GCTracerTestMultithreadedBackgroundScopeTestVtable {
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
pub struct GcHistogram {
    pub samples: vector<i32, allocator<i32>>,
}

impl GcHistogram {
    #[inline]
    pub unsafe fn new() -> Self { Self { samples: vector::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.samples.destroy(); }

    #[inline]
    pub unsafe fn create_histogram(name: Ptr<i8>, min: i32, max: i32, buckets: usize) -> Ptr<rt::c_void> {
        {
            rt::scoped!(unique_ptr<Self, default_delete<Self>>, t = unique_ptr::<Self, default_delete<Self>>::with_ptr(rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new())));
            rt::scoped!(string, t_2 = string::with_value(name, rt::zeroed!(allocator<i8>)));
            GC_HISTOGRAM_HISTOGRAMS.p().index_2(t_2.p()).assign_move::<(), (), ()>(t.p());
        }
        GC_HISTOGRAM_HISTOGRAMS
            .p()
            .index_2(Ptr::to(&mut rt::scoped(string::with_value(name, rt::zeroed!(allocator<i8>))).0))
            .get()
            .cast()
    }

    pub unsafe fn create_histogram_plain(p0: *const i8, p1: i32, p2: i32, p3: usize) -> *mut rt::c_void {
        Self::create_histogram(Ptr::new(p0), p1, p2, p3).raw()
    }

    #[inline]
    pub unsafe fn add_histogram_sample(histogram: Ptr<rt::c_void>, sample: i32) {
        if GC_HISTOGRAM_HISTOGRAMS.p().empty() {
            return;
        }
        histogram.cast::<Self>().samples.push_back_copy(sample);
    }

    pub unsafe fn add_histogram_sample_plain(p0: *mut rt::c_void, p1: i32) {
        Self::add_histogram_sample(Ptr::new(p0), p1)
    }

    #[inline]
    pub unsafe fn get(name: Ptr<i8>) -> Ptr<Self> {
        GC_HISTOGRAM_HISTOGRAMS
            .p()
            .index_2(Ptr::to(&mut rt::scoped(string::with_value(name, rt::zeroed!(allocator<i8>))).0))
            .get()
    }

    #[inline]
    pub unsafe fn clean_up() { GC_HISTOGRAM_HISTOGRAMS.p().clear(); }

    #[inline]
    pub unsafe fn total(&self) -> i32 {
        let mut result: i32 = 0;
        for i in rt::values(self.samples.begin().__i, self.samples.end().__i) {
            result = result.wrapping_add(i);
        }
        result
    }
}

pub static GC_HISTOGRAM_HISTOGRAMS: rt::Global<MapGcHistogram> = rt::Global::zeroed();

pub unsafe fn start_gc_histogram_histograms() {
    GC_HISTOGRAM_HISTOGRAMS.p().construct();
    rt::at_exit!(GC_HISTOGRAM_HISTOGRAMS.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTestRecordMarkCompactHistogramsTest {
    pub base: TestWithContext,
}

rt::derives!(GCTracerTestRecordMarkCompactHistogramsTest, base: TestWithContext);

impl GCTracerTestRecordMarkCompactHistogramsTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.stress_incremental_marking.to_value() {
            return;
        }
        TestWithIsolate::isolate(self).set_create_histogram_function(Some(GcHistogram::create_histogram_plain));
        TestWithIsolate::isolate(self).set_add_histogram_sample_function(Some(GcHistogram::add_histogram_sample_plain));
        let tracer = TestWithIsolate::i_isolate(self).heap_mut().tracer();
        tracer.reset_for_testing();
        tracer.m().current.scopes[ScopeId::MC_CLEAR as usize] = TimeDelta::from_milliseconds(1);
        tracer.m().current.scopes[ScopeId::MC_EPILOGUE as usize] = TimeDelta::from_milliseconds(2);
        tracer.m().current.scopes[ScopeId::MC_EVACUATE as usize] = TimeDelta::from_milliseconds(3);
        tracer.m().current.scopes[ScopeId::MC_FINISH as usize] = TimeDelta::from_milliseconds(4);
        tracer.m().current.scopes[ScopeId::MC_MARK as usize] = TimeDelta::from_milliseconds(5);
        tracer.m().current.scopes[ScopeId::MC_PROLOGUE as usize] = TimeDelta::from_milliseconds(6);
        tracer.m().current.scopes[ScopeId::MC_SWEEP as usize] = TimeDelta::from_milliseconds(7);
        tracer.record_gc_phases_histograms(RecordGCPhasesInfoMode::Finalize);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut GcHistogram::get(c"V8.GCFinalizeMC.Clear".p()).total()),
            i32,
            i32,
            c"1",
            c"GcHistogram::Get(\"V8.GCFinalizeMC.Clear\")->Total()",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            576
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut GcHistogram::get(c"V8.GCFinalizeMC.Epilogue".p()).total()),
            i32,
            i32,
            c"2",
            c"GcHistogram::Get(\"V8.GCFinalizeMC.Epilogue\")->Total()",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            577
        );
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut GcHistogram::get(c"V8.GCFinalizeMC.Evacuate".p()).total()),
            i32,
            i32,
            c"3",
            c"GcHistogram::Get(\"V8.GCFinalizeMC.Evacuate\")->Total()",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            578
        );
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut GcHistogram::get(c"V8.GCFinalizeMC.Finish".p()).total()),
            i32,
            i32,
            c"4",
            c"GcHistogram::Get(\"V8.GCFinalizeMC.Finish\")->Total()",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            579
        );
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut GcHistogram::get(c"V8.GCFinalizeMC.Mark".p()).total()),
            i32,
            i32,
            c"5",
            c"GcHistogram::Get(\"V8.GCFinalizeMC.Mark\")->Total()",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            580
        );
        expect_eq!(
            Ptr::to(&mut 6),
            Ptr::to(&mut GcHistogram::get(c"V8.GCFinalizeMC.Prologue".p()).total()),
            i32,
            i32,
            c"6",
            c"GcHistogram::Get(\"V8.GCFinalizeMC.Prologue\")->Total()",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            581
        );
        expect_eq!(
            Ptr::to(&mut 7),
            Ptr::to(&mut GcHistogram::get(c"V8.GCFinalizeMC.Sweep".p()).total()),
            i32,
            i32,
            c"7",
            c"GcHistogram::Get(\"V8.GCFinalizeMC.Sweep\")->Total()",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            582
        );
        GcHistogram::clean_up();
    }
}

pub static GC_TRACER_TEST_RECORD_MARK_COMPACT_HISTOGRAMS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_record_mark_compact_histograms_test_test_info() {
    *GC_TRACER_TEST_RECORD_MARK_COMPACT_HISTOGRAMS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCTracerTest".p(), rt::zeroed!(allocator<i8>))).0), c"RecordMarkCompactHistograms".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 554)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), 554), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), 554), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCTracerTestRecordMarkCompactHistogramsTest>(TestFactoryImpl::<GCTracerTestRecordMarkCompactHistogramsTest>::new_gc_tracer_test_record_mark_compact_histograms_test())).0).release().cast())
    };
}

impl GCTracerTestRecordMarkCompactHistogramsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_TRACER_TEST_RECORD_MARK_COMPACT_HISTOGRAMS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: GCTracerTestRecordMarkCompactHistogramsTestVtable {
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
pub struct GCTracerTestRecordScavengerHistogramsTest {
    pub base: TestWithContext,
}

rt::derives!(GCTracerTestRecordScavengerHistogramsTest, base: TestWithContext);

impl GCTracerTestRecordScavengerHistogramsTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.stress_incremental_marking.to_value() {
            return;
        }
        TestWithIsolate::isolate(self).set_create_histogram_function(Some(GcHistogram::create_histogram_plain));
        TestWithIsolate::isolate(self).set_add_histogram_sample_function(Some(GcHistogram::add_histogram_sample_plain));
        let tracer = TestWithIsolate::i_isolate(self).heap_mut().tracer();
        tracer.reset_for_testing();
        tracer.m().current.scopes[ScopeId::SCAVENGER_SCAVENGE_ROOTS as usize] = TimeDelta::from_milliseconds(1);
        tracer.m().current.scopes[ScopeId::SCAVENGER_SCAVENGE_PARALLEL as usize] = TimeDelta::from_milliseconds(2);
        tracer.record_gc_phases_histograms(RecordGCPhasesInfoMode::Scavenger);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut GcHistogram::get(c"V8.GCScavenger.ScavengeRoots".p()).total()),
            i32,
            i32,
            c"1",
            c"GcHistogram::Get(\"V8.GCScavenger.ScavengeRoots\")->Total()",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            598
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut GcHistogram::get(c"V8.GCScavenger.ScavengeMain".p()).total()),
            i32,
            i32,
            c"2",
            c"GcHistogram::Get(\"V8.GCScavenger.ScavengeMain\")->Total()",
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            599
        );
        GcHistogram::clean_up();
    }
}

pub static GC_TRACER_TEST_RECORD_SCAVENGER_HISTOGRAMS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_record_scavenger_histograms_test_test_info() {
    *GC_TRACER_TEST_RECORD_SCAVENGER_HISTOGRAMS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCTracerTest".p(), rt::zeroed!(allocator<i8>))).0), c"RecordScavengerHistograms".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 586)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), 586), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/gc-tracer-unittest.cc".p(), 586), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCTracerTestRecordScavengerHistogramsTest>(TestFactoryImpl::<GCTracerTestRecordScavengerHistogramsTest>::new_gc_tracer_test_record_scavenger_histograms_test())).0).release().cast())
    };
}

impl GCTracerTestRecordScavengerHistogramsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GC_TRACER_TEST_RECORD_SCAVENGER_HISTOGRAMS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: GCTracerTestRecordScavengerHistogramsTestVtable {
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
pub struct GCTracerTestCyclePrioritiesTest {
    pub base: TestWithContext,
}

rt::derives!(GCTracerTestCyclePrioritiesTest, base: TestWithContext);

impl GCTracerTestCyclePrioritiesTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.stress_incremental_marking.to_value() {
            return;
        }
        let tracer = TestWithIsolate::i_isolate(self).heap_mut().tracer();
        let _cmp = matches!(TestWithIsolate::i_isolate(self).priority(), IsolatePriority::UserBlocking);
        rt::check!(_cmp, v8_fatal, c"i_isolate()->priority() == Priority::kUserBlocking");
        tracer.reset_for_testing();
        expect_true!(
            tracer.current.priority.has_value(),
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            c"tracer->current_.priority.has_value()",
            609
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional_2::<IsolatePriority>(c"tracer->current_.priority".p(), c"Priority::kUserBlocking".p(), tracer.current.priority.p(), Ptr::to(&mut IsolatePriority::UserBlocking)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".p(),
                        610,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Setting the same priority again doesn't change the cycle priority.
        TestWithIsolate::i_isolate(self).set_priority(IsolatePriority::UserBlocking);
        expect_true!(
            tracer.current.priority.has_value(),
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            c"tracer->current_.priority.has_value()",
            613
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional_2::<IsolatePriority>(c"tracer->current_.priority".p(), c"Priority::kUserBlocking".p(), tracer.current.priority.p(), Ptr::to(&mut IsolatePriority::UserBlocking)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".p(),
                        614,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Setting a different priority resets the cycle priority.
        TestWithIsolate::i_isolate(self).set_priority(IsolatePriority::UserVisible);
        expect_false!(
            tracer.current.priority.has_value(),
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            c"tracer->current_.priority.has_value()",
            617
        );
        tracer.reset_for_testing();
        // Initial cycle priority is the same as the isolate priority.
        expect_true!(
            tracer.current.priority.has_value(),
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            c"tracer->current_.priority.has_value()",
            620
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_optional_2::<IsolatePriority>(c"tracer->current_.priority".p(), c"Priority::kUserVisible".p(), tracer.current.priority.p(), Ptr::to(&mut IsolatePriority::UserVisible)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".p(),
                        621,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Undoing a priority change doesn't restore a cycle priority.
        TestWithIsolate::i_isolate(self).set_priority(IsolatePriority::UserBlocking);
        TestWithIsolate::i_isolate(self).set_priority(IsolatePriority::UserVisible);
        expect_false_2!(
            tracer.current.priority.has_value(),
            c"../../test/unittests/heap/gc-tracer-unittest.cc",
            c"tracer->current_.priority.has_value()",
            625
        );
    }
}

pub static GC_TRACER_TEST_CYCLE_PRIORITIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_tracer_test_cycle_priorities_test_test_info() {
    *GC_TRACER_TEST_CYCLE_PRIORITIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GCTracerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CyclePriorities".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/gc-tracer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    603,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".p(),
                603,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".p(),
                603,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGCTracerTestCyclePrioritiesTest>(
                    TestFactoryImpl::<GCTracerTestCyclePrioritiesTest>::new_gc_tracer_test_cycle_priorities_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GCTracerTestCyclePrioritiesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GC_TRACER_TEST_CYCLE_PRIORITIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: GCTracerTestCyclePrioritiesTestVtable {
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
