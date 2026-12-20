// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/gc-tracer-unittest.cc

use crate::imports::exp2;
use crate::include::cppgc::heap::{heap_marking_type, heap_sweeping_type};
use crate::include::v8_isolate::isolate_priority;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_04d9_c04d9, __Cr_unique_ptr_0f74_30f74, __Cr_unique_ptr_8d93_78d93, __Cr_unique_ptr_eb87_9eb87,
    __Cr_unique_ptr_efe7_540dbc7c2f4aefe7, make_unique_T_712, unique_ptr_0782, unique_ptr_0a9b, unique_ptr_14ee,
    unique_ptr_2fef, unique_ptr_31b2, unique_ptr_666d, unique_ptr_77a3, unique_ptr_8513, unique_ptr_GcHistogram,
    unique_ptr_ac36, unique_ptr_aefe,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_i32;
use crate::lib::map::map_string_unique_ptr_GcHistogram;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_100d3};
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::common::globals::{GarbageCollector, garbage_collection_reason, garbage_collector, thread_kind};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{collection_type, marking_config_is_forced_gc};
use crate::src::heap::cppgc_internal::object_allocator::ObjectAllocator;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::gc_tracer::{GCTracer, GCTracer_Scope, gc_tracer_marking_type, gc_tracer_record_gc_phases_info_mode};
use crate::src::heap::heap::Heap;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGE_usize_usize, CmpHelperGT_f64_f64, CmpHelperGT_usize_f64, CmpHelperLE_TimeDelta_TimeDelta,
    CmpHelperLE_usize_usize, CmpHelperLT_usize_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{WithContextMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, CmpHelperFloatingPointEQ_f64, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub unsafe fn SampleAllocation(tracer: *mut GCTracer, time: TimeTicks, per_space_counter_bytes: usize) {
    // Increment counters of all spaces.
    GCTracer::SampleAllocation(
        tracer,
        time,
        per_space_counter_bytes,
        per_space_counter_bytes,
        per_space_counter_bytes,
        per_space_counter_bytes,
    );
}

pub type StartTracingMode = i32;
pub mod start_tracing_mode {
    pub const kAtomic: i32 = 0;
    pub const kIncremental: i32 = 1;
    pub const kIncrementalStart: i32 = 2;
    pub const kIncrementalEnterPause: i32 = 3;
}

pub unsafe fn StartTracing(
    tracer: *mut GCTracer,
    collector: GarbageCollector,
    mode: StartTracingMode,
    time: __Cr_optional_15d95<TimeTicks>,
) {
    // Start the cycle for incremental marking.
    if mode == start_tracing_mode::kIncremental || mode == start_tracing_mode::kIncrementalStart {
        GCTracer::StartCycle(
            tracer,
            collector,
            garbage_collection_reason::kTesting,
            c"collector unittest".as_ptr(),
            gc_tracer_marking_type::kIncremental,
        );
    }
    // If just that was requested, no more to be done.
    if mode == start_tracing_mode::kIncrementalStart {
        return;
    }
    // Else, we enter the observable pause.
    GCTracer::StartObservablePause(
        tracer,
        __Cr_optional_15d95::<TimeTicks>::value_or_const(&raw const time, &mut TimeTicks::Now()),
    );
    // Start an atomic GC cycle.
    if mode == start_tracing_mode::kAtomic {
        GCTracer::StartCycle(
            tracer,
            collector,
            garbage_collection_reason::kTesting,
            c"collector unittest".as_ptr(),
            gc_tracer_marking_type::kAtomic,
        );
    }
    // We enter the atomic pause.
    GCTracer::StartAtomicPause(tracer);
    // Update the current event for an incremental GC cycle.
    if mode != start_tracing_mode::kAtomic {
        GCTracer::UpdateCurrentEvent(tracer, garbage_collection_reason::kTesting, c"collector unittest".as_ptr());
    }
}

pub unsafe fn StopTracing(heap: *mut Heap, collector: GarbageCollector, time: __Cr_optional_15d95<TimeTicks>) {
    let tracer = Heap::tracer(heap);
    GCTracer::StopAtomicPause(tracer);
    GCTracer::StopObservablePause(
        tracer,
        collector,
        __Cr_optional_15d95::<TimeTicks>::value_or_const(&raw const time, &mut TimeTicks::Now()),
    );
    match collector {
        garbage_collector::SCAVENGER | garbage_collector::MINOR_MARK_SWEEPER => {
            GCTracer::NotifyYoungSweepingCompletedAndStopCycleIfFinished(tracer);
        }
        garbage_collector::MARK_COMPACTOR => {
            let cpp_heap = CppHeap::From(Heap::cpp_heap(heap));
            ObjectAllocator::ResetLinearAllocationBuffers(HeapBase::object_allocator(cpp_heap as *mut HeapBase));
            let stats_collector = HeapBase::stats_collector(cpp_heap as *mut HeapBase);
            StatsCollector::NotifyMarkingStarted(
                stats_collector,
                collection_type::kMajor,
                heap_marking_type::kAtomic,
                marking_config_is_forced_gc::kNotForced,
            );
            StatsCollector::NotifyMarkingCompleted(stats_collector, 0);
            StatsCollector::NotifySweepingCompleted(stats_collector, heap_sweeping_type::kAtomic);
            GCTracer::NotifyFullSweepingCompletedAndStopCycleIfFinished(tracer);
        }
        _ => {}
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_PerGenerationAllocationThroughput_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_PerGenerationAllocationThroughput_Test_vtable {
    pub destroy: unsafe fn(*mut GCTracerTest_PerGenerationAllocationThroughput_Test),
    pub delete: unsafe fn(*mut GCTracerTest_PerGenerationAllocationThroughput_Test),
    pub SetUp: unsafe fn(*mut GCTracerTest_PerGenerationAllocationThroughput_Test),
    pub TearDown: unsafe fn(*mut GCTracerTest_PerGenerationAllocationThroughput_Test),
    pub TestBody: unsafe fn(*mut GCTracerTest_PerGenerationAllocationThroughput_Test),
    pub Setup:
        unsafe fn(*mut GCTracerTest_PerGenerationAllocationThroughput_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCTracerTest_PerGenerationAllocationThroughput_Test_VTABLE: rt::Const<(
    rt::VTable<GCTracerTest_PerGenerationAllocationThroughput_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTest_PerGenerationAllocationThroughput_Test_vtable {
        destroy: GCTracerTest_PerGenerationAllocationThroughput_Test::dtor,
        delete: |p0| unsafe {
            GCTracerTest_PerGenerationAllocationThroughput_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCTracerTest_PerGenerationAllocationThroughput_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCTracerTest_PerGenerationAllocationThroughput_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GCTracerTest_PerGenerationAllocationThroughput_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let tracer =
            Heap::tracer(Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        GCTracer::ResetForTesting(tracer);
        (*tracer).allocation_time_ = TimeTicks::new();
        let time1: i32 = 100;
        let counter1: usize = 1000;
        SampleAllocation(tracer, TimeTicks::FromMsTicksForTesting(time1 as isize), counter1);
        let time2: i32 = 200;
        let counter2: usize = 2000;
        SampleAllocation(tracer, TimeTicks::FromMsTicksForTesting(time2 as isize), counter2);
        let expected_throughput1: usize = rt::f64_to_usize((counter2 / time2 as usize) as f64 * (1.0 - exp2(-2.0)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_throughput1".as_ptr(),
                c"static_cast<size_t>( tracer->NewSpaceAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput1,
                &rt::f64_to_usize(GCTracer::NewSpaceAllocationThroughputInBytesPerMillisecond(tracer)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_throughput1".as_ptr(),
                c"static_cast<size_t>( tracer->OldGenerationAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput1,
                &rt::f64_to_usize(GCTracer::OldGenerationAllocationThroughputInBytesPerMillisecond(tracer)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_throughput1".as_ptr(),
                c"static_cast<size_t>( tracer->EmbedderAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput1,
                &rt::f64_to_usize(GCTracer::EmbedderAllocationThroughputInBytesPerMillisecond(tracer)),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_throughput1".as_ptr(),
                c"static_cast<size_t>( tracer->ExternalAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput1,
                &rt::f64_to_usize(GCTracer::ExternalAllocationThroughputInBytesPerMillisecond(tracer)),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        let time3: i32 = 1000;
        let counter3: usize = 30000;
        SampleAllocation(tracer, TimeTicks::FromMsTicksForTesting(time3 as isize), counter3);
        let expected_throughput2: usize = rt::f64_to_usize(
            (counter3.wrapping_sub(counter2) / time3.wrapping_sub(time2) as usize) as f64 * (1.0 - exp2(-8.0))
                + exp2(-8.0) * expected_throughput1 as f64,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_usize_usize(
                &raw mut gtest_ar,
                c"expected_throughput2".as_ptr(),
                c"expected_throughput1".as_ptr(),
                &raw const expected_throughput2,
                &raw const expected_throughput1,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"expected_throughput2".as_ptr(),
                c"(counter3 - counter2) / (time3 - time2)".as_ptr(),
                &raw const expected_throughput2,
                &(counter3.wrapping_sub(counter2) / time3.wrapping_sub(time2) as usize),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_throughput2".as_ptr(),
                c"static_cast<size_t>( tracer->NewSpaceAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput2,
                &rt::f64_to_usize(GCTracer::NewSpaceAllocationThroughputInBytesPerMillisecond(tracer)),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_throughput2".as_ptr(),
                c"static_cast<size_t>( tracer->OldGenerationAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput2,
                &rt::f64_to_usize(GCTracer::OldGenerationAllocationThroughputInBytesPerMillisecond(tracer)),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_throughput2".as_ptr(),
                c"static_cast<size_t>( tracer->EmbedderAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput2,
                &rt::f64_to_usize(GCTracer::EmbedderAllocationThroughputInBytesPerMillisecond(tracer)),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_throughput2".as_ptr(),
                c"static_cast<size_t>( tracer->ExternalAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput2,
                &rt::f64_to_usize(GCTracer::ExternalAllocationThroughputInBytesPerMillisecond(tracer)),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        152,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        let time4: i32 = 2000;
        let counter4: usize = 31000;
        SampleAllocation(tracer, TimeTicks::FromMsTicksForTesting(time4 as isize), counter4);
        // rate4 = 1 byte/ms, which is less than expected_throughput2 (~34),
        // so we use decrease_decay = 1000ms.
        // decay_exponent = -1000/1000 = -1.0
        let rate4 = counter4.wrapping_sub(counter3) as f64 / time4.wrapping_sub(time3) as f64;
        // Decrease allocation throughput now to 1 byte/ms.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(&raw mut gtest_ar, c"rate4".as_ptr(), c"1.0".as_ptr(), &raw const rate4, &1.0);
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        // Decrease decay is 1s, so exponent is -1s/1s = -1.0.
        let expected_throughput3: usize =
            rt::f64_to_usize(rate4 * (1.0 - exp2(-1.0)) + exp2(-1.0) * expected_throughput2 as f64);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_usize_usize(
                &raw mut gtest_ar,
                c"expected_throughput3".as_ptr(),
                c"expected_throughput2".as_ptr(),
                &raw const expected_throughput3,
                &raw const expected_throughput2,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_usize_f64(
                &raw mut gtest_ar,
                c"expected_throughput3".as_ptr(),
                c"rate4".as_ptr(),
                &raw const expected_throughput3,
                &raw const rate4,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_throughput3".as_ptr(),
                c"static_cast<size_t>( tracer->NewSpaceAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput3,
                &rt::f64_to_usize(GCTracer::NewSpaceAllocationThroughputInBytesPerMillisecond(tracer)),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_throughput3".as_ptr(),
                c"static_cast<size_t>( tracer->OldGenerationAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput3,
                &rt::f64_to_usize(GCTracer::OldGenerationAllocationThroughputInBytesPerMillisecond(tracer)),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_throughput3".as_ptr(),
                c"static_cast<size_t>( tracer->EmbedderAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput3,
                &rt::f64_to_usize(GCTracer::EmbedderAllocationThroughputInBytesPerMillisecond(tracer)),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_throughput3".as_ptr(),
                c"static_cast<size_t>( tracer->ExternalAllocationThroughputInBytesPerMillisecond())".as_ptr(),
                &raw const expected_throughput3,
                &rt::f64_to_usize(GCTracer::ExternalAllocationThroughputInBytesPerMillisecond(tracer)),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
    }
}

pub static GCTracerTest_PerGenerationAllocationThroughput_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCTracerTest_PerGenerationAllocationThroughput_Test_test_info_() {
    *GCTracerTest_PerGenerationAllocationThroughput_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_04d9_c04d9);
        string::ctor_0(t_1.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PerGenerationAllocationThroughput".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                103,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                103,
            ),
            __Cr_unique_ptr_04d9_c04d9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCTracerTest_PerGenerationAllocationThroughput_Test>>(
                    TestFactoryImpl::<GCTracerTest_PerGenerationAllocationThroughput_Test>::internal_new_b57e5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTest_PerGenerationAllocationThroughput_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_LowAllocationRateWithZeroEmbedderAllocation_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_LowAllocationRateWithZeroEmbedderAllocation_Test_vtable {
    pub destroy: unsafe fn(*mut GCTracerTest_LowAllocationRateWithZeroEmbedderAllocation_Test),
    pub delete: unsafe fn(*mut GCTracerTest_LowAllocationRateWithZeroEmbedderAllocation_Test),
    pub SetUp: unsafe fn(*mut GCTracerTest_LowAllocationRateWithZeroEmbedderAllocation_Test),
    pub TearDown: unsafe fn(*mut GCTracerTest_LowAllocationRateWithZeroEmbedderAllocation_Test),
    pub TestBody: unsafe fn(*mut GCTracerTest_LowAllocationRateWithZeroEmbedderAllocation_Test),
    pub Setup: unsafe fn(
        *mut GCTracerTest_LowAllocationRateWithZeroEmbedderAllocation_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCTracerTest_LowAllocationRateWithZeroEmbedderAllocation_Test_VTABLE: rt::Const<(
    rt::VTable<GCTracerTest_LowAllocationRateWithZeroEmbedderAllocation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTest_LowAllocationRateWithZeroEmbedderAllocation_Test_vtable {
        destroy: GCTracerTest_LowAllocationRateWithZeroEmbedderAllocation_Test::dtor,
        delete: |p0| unsafe {
            GCTracerTest_LowAllocationRateWithZeroEmbedderAllocation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCTracerTest_LowAllocationRateWithZeroEmbedderAllocation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCTracerTest_LowAllocationRateWithZeroEmbedderAllocation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GCTracerTest_LowAllocationRateWithZeroEmbedderAllocation_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let heap = Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let tracer = Heap::tracer(heap);
        GCTracer::ResetForTesting(tracer);
        (*tracer).allocation_time_ = TimeTicks::new();
        // Two samples 100 ms apart. Young and old generation allocate a little;
        // the embedder (CppHeap) and external memory allocate nothing at all, as
        // in an embedder that never uses cppgc (e.g. Node.js without node:vm).
        GCTracer::SampleAllocation(tracer, TimeTicks::FromMsTicksForTesting(0), 0, 0, 0, 0);
        GCTracer::SampleAllocation(tracer, TimeTicks::FromMsTicksForTesting(100), 100, 100, 0, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(
                &raw mut gtest_ar,
                c"0.0".as_ptr(),
                c"tracer->EmbedderAllocationThroughputInBytesPerMillisecond()".as_ptr(),
                0.0,
                GCTracer::EmbedderAllocationThroughputInBytesPerMillisecond(tracer),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        201,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Heap::HasLowAllocationRate(heap)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        202,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap->HasLowAllocationRate()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static GCTracerTest_LowAllocationRateWithZeroEmbedderAllocation_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCTracerTest_LowAllocationRateWithZeroEmbedderAllocation_Test_test_info_() {
    *GCTracerTest_LowAllocationRateWithZeroEmbedderAllocation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aefe);
        string::ctor_0(t_1.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LowAllocationRateWithZeroEmbedderAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                185,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                185,
            ),
            unique_ptr_aefe::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GCTracerTest_LowAllocationRateWithZeroEmbedderAllocation_Test>,
                >(TestFactoryImpl::<
                    GCTracerTest_LowAllocationRateWithZeroEmbedderAllocation_Test,
                >::internal_new_99683());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTest_LowAllocationRateWithZeroEmbedderAllocation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_HighAllocationRateWithEmbedderAllocation_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_HighAllocationRateWithEmbedderAllocation_Test_vtable {
    pub destroy: unsafe fn(*mut GCTracerTest_HighAllocationRateWithEmbedderAllocation_Test),
    pub delete: unsafe fn(*mut GCTracerTest_HighAllocationRateWithEmbedderAllocation_Test),
    pub SetUp: unsafe fn(*mut GCTracerTest_HighAllocationRateWithEmbedderAllocation_Test),
    pub TearDown: unsafe fn(*mut GCTracerTest_HighAllocationRateWithEmbedderAllocation_Test),
    pub TestBody: unsafe fn(*mut GCTracerTest_HighAllocationRateWithEmbedderAllocation_Test),
    pub Setup: unsafe fn(
        *mut GCTracerTest_HighAllocationRateWithEmbedderAllocation_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCTracerTest_HighAllocationRateWithEmbedderAllocation_Test_VTABLE: rt::Const<(
    rt::VTable<GCTracerTest_HighAllocationRateWithEmbedderAllocation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTest_HighAllocationRateWithEmbedderAllocation_Test_vtable {
        destroy: GCTracerTest_HighAllocationRateWithEmbedderAllocation_Test::dtor,
        delete: |p0| unsafe {
            GCTracerTest_HighAllocationRateWithEmbedderAllocation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCTracerTest_HighAllocationRateWithEmbedderAllocation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCTracerTest_HighAllocationRateWithEmbedderAllocation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GCTracerTest_HighAllocationRateWithEmbedderAllocation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let heap = Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let tracer = Heap::tracer(heap);
        GCTracer::ResetForTesting(tracer);
        (*tracer).allocation_time_ = TimeTicks::new();
        // Same as above, but the embedder allocates heavily: 1 GB over 100 ms is
        // ~10^7 B/ms, so the embedder term must still report a high allocation
        // rate (mu = 200000 / (10^7 + 200000) < 0.993).
        GCTracer::SampleAllocation(tracer, TimeTicks::FromMsTicksForTesting(0), 0, 0, 0, 0);
        GCTracer::SampleAllocation(tracer, TimeTicks::FromMsTicksForTesting(100), 100, 100, 1 << 30, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_f64_f64(
                &raw mut gtest_ar,
                c"tracer->EmbedderAllocationThroughputInBytesPerMillisecond()".as_ptr(),
                c"0.0".as_ptr(),
                &GCTracer::EmbedderAllocationThroughputInBytesPerMillisecond(tracer),
                &0.0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Heap::HasLowAllocationRate(heap)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        221,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap->HasLowAllocationRate()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static GCTracerTest_HighAllocationRateWithEmbedderAllocation_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCTracerTest_HighAllocationRateWithEmbedderAllocation_Test_test_info_() {
    *GCTracerTest_HighAllocationRateWithEmbedderAllocation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0f74_30f74);
        string::ctor_0(t_1.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HighAllocationRateWithEmbedderAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                205,
            ),
            __Cr_unique_ptr_0f74_30f74::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GCTracerTest_HighAllocationRateWithEmbedderAllocation_Test>,
                >(TestFactoryImpl::<
                    GCTracerTest_HighAllocationRateWithEmbedderAllocation_Test,
                >::internal_new_7ab13());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTest_HighAllocationRateWithEmbedderAllocation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_RegularScope_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_RegularScope_Test_vtable {
    pub destroy: unsafe fn(*mut GCTracerTest_RegularScope_Test),
    pub delete: unsafe fn(*mut GCTracerTest_RegularScope_Test),
    pub SetUp: unsafe fn(*mut GCTracerTest_RegularScope_Test),
    pub TearDown: unsafe fn(*mut GCTracerTest_RegularScope_Test),
    pub TestBody: unsafe fn(*mut GCTracerTest_RegularScope_Test),
    pub Setup: unsafe fn(*mut GCTracerTest_RegularScope_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCTracerTest_RegularScope_Test_VTABLE: rt::Const<(rt::VTable<GCTracerTest_RegularScope_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCTracerTest_RegularScope_Test_vtable {
            destroy: GCTracerTest_RegularScope_Test::dtor,
            delete: |p0| unsafe {
                GCTracerTest_RegularScope_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: GCTracerTest_RegularScope_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl GCTracerTest_RegularScope_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GCTracerTest_RegularScope_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let tracer =
            Heap::tracer(Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        GCTracer::ResetForTesting(tracer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"base::TimeDelta()".as_ptr(),
                c"tracer->current_.scopes[GCTracer::Scope::MC_MARK]".as_ptr(),
                &TimeDelta::new(),
                &raw const (*tracer).current_.scopes[24],
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        230,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Sample not added because the cycle has not started.
        GCTracer::AddScopeSample(tracer, GCTracer_Scope::MC_MARK, TimeDelta::FromMilliseconds(10));
        StartTracing(
            tracer,
            garbage_collector::MARK_COMPACTOR,
            start_tracing_mode::kAtomic,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_0c043(),
        );
        GCTracer::AddScopeSample(tracer, GCTracer_Scope::MC_MARK, TimeDelta::FromMilliseconds(100));
        StopTracing(
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            garbage_collector::MARK_COMPACTOR,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_0c043(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(100)".as_ptr(),
                c"tracer->current_.scopes[GCTracer::Scope::MC_MARK]".as_ptr(),
                &TimeDelta::FromMilliseconds(100),
                &raw const (*tracer).current_.scopes[24],
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static GCTracerTest_RegularScope_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCTracerTest_RegularScope_Test_test_info_() {
    *GCTracerTest_RegularScope_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_14ee);
        string::ctor_0(t_1.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RegularScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                224,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                224,
            ),
            unique_ptr_14ee::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCTracerTest_RegularScope_Test>>(TestFactoryImpl::<
                    GCTracerTest_RegularScope_Test,
                >::internal_new_a69c2(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTest_RegularScope_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_IncrementalScope_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_IncrementalScope_Test_vtable {
    pub destroy: unsafe fn(*mut GCTracerTest_IncrementalScope_Test),
    pub delete: unsafe fn(*mut GCTracerTest_IncrementalScope_Test),
    pub SetUp: unsafe fn(*mut GCTracerTest_IncrementalScope_Test),
    pub TearDown: unsafe fn(*mut GCTracerTest_IncrementalScope_Test),
    pub TestBody: unsafe fn(*mut GCTracerTest_IncrementalScope_Test),
    pub Setup: unsafe fn(*mut GCTracerTest_IncrementalScope_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCTracerTest_IncrementalScope_Test_VTABLE: rt::Const<(
    rt::VTable<GCTracerTest_IncrementalScope_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTest_IncrementalScope_Test_vtable {
        destroy: GCTracerTest_IncrementalScope_Test::dtor,
        delete: |p0| unsafe {
            GCTracerTest_IncrementalScope_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCTracerTest_IncrementalScope_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCTracerTest_IncrementalScope_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GCTracerTest_IncrementalScope_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let tracer =
            Heap::tracer(Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        GCTracer::ResetForTesting(tracer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"base::TimeDelta()".as_ptr(),
                c"tracer->current_.scopes[GCTracer::Scope::MC_INCREMENTAL]".as_ptr(),
                &TimeDelta::new(),
                &raw const (*tracer).current_.scopes[0],
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        249,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Sample is added because its ScopeId is listed as incremental sample.
        GCTracer::AddScopeSample(tracer, GCTracer_Scope::MC_INCREMENTAL, TimeDelta::FromMilliseconds(100));
        StartTracing(
            tracer,
            garbage_collector::MARK_COMPACTOR,
            start_tracing_mode::kIncremental,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_0c043(),
        );
        GCTracer::AddScopeSample(tracer, GCTracer_Scope::MC_INCREMENTAL, TimeDelta::FromMilliseconds(100));
        StopTracing(
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            garbage_collector::MARK_COMPACTOR,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_0c043(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(200)".as_ptr(),
                c"tracer->current_.scopes[GCTracer::Scope::MC_INCREMENTAL]".as_ptr(),
                &TimeDelta::FromMilliseconds(200),
                &raw const (*tracer).current_.scopes[0],
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static GCTracerTest_IncrementalScope_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCTracerTest_IncrementalScope_Test_test_info_() {
    *GCTracerTest_IncrementalScope_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0782);
        string::ctor_0(t_1.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IncrementalScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                243,
            ),
            unique_ptr_0782::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCTracerTest_IncrementalScope_Test>>(TestFactoryImpl::<
                    GCTracerTest_IncrementalScope_Test,
                >::internal_new_e1a83(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTest_IncrementalScope_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_IncrementalMarkingDetails_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_IncrementalMarkingDetails_Test_vtable {
    pub destroy: unsafe fn(*mut GCTracerTest_IncrementalMarkingDetails_Test),
    pub delete: unsafe fn(*mut GCTracerTest_IncrementalMarkingDetails_Test),
    pub SetUp: unsafe fn(*mut GCTracerTest_IncrementalMarkingDetails_Test),
    pub TearDown: unsafe fn(*mut GCTracerTest_IncrementalMarkingDetails_Test),
    pub TestBody: unsafe fn(*mut GCTracerTest_IncrementalMarkingDetails_Test),
    pub Setup: unsafe fn(*mut GCTracerTest_IncrementalMarkingDetails_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCTracerTest_IncrementalMarkingDetails_Test_VTABLE: rt::Const<(
    rt::VTable<GCTracerTest_IncrementalMarkingDetails_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTest_IncrementalMarkingDetails_Test_vtable {
        destroy: GCTracerTest_IncrementalMarkingDetails_Test::dtor,
        delete: |p0| unsafe {
            GCTracerTest_IncrementalMarkingDetails_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCTracerTest_IncrementalMarkingDetails_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCTracerTest_IncrementalMarkingDetails_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GCTracerTest_IncrementalMarkingDetails_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let tracer =
            Heap::tracer(Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        GCTracer::ResetForTesting(tracer);
        // Round 1.
        GCTracer::AddScopeSample(tracer, GCTracer_Scope::MC_INCREMENTAL, TimeDelta::FromMilliseconds(50));
        // Scavenger has no impact on incremental marking details.
        StartTracing(
            tracer,
            garbage_collector::SCAVENGER,
            start_tracing_mode::kAtomic,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_0c043(),
        );
        StopTracing(
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            garbage_collector::SCAVENGER,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_0c043(),
        );
        StartTracing(
            tracer,
            garbage_collector::MARK_COMPACTOR,
            start_tracing_mode::kIncremental,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_0c043(),
        );
        GCTracer::AddScopeSample(tracer, GCTracer_Scope::MC_INCREMENTAL, TimeDelta::FromMilliseconds(100));
        StopTracing(
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            garbage_collector::MARK_COMPACTOR,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_0c043(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(100)".as_ptr(),
                c"tracer->current_.incremental_scopes[GCTracer::Scope::MC_INCREMENTAL] .longest_step".as_ptr(),
                &TimeDelta::FromMilliseconds(100),
                &raw const (*tracer).current_.incremental_scopes[0].longest_step,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        280,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"tracer->current_.incremental_scopes[GCTracer::Scope::MC_INCREMENTAL] .steps".as_ptr(),
                &2,
                &raw const (*tracer).current_.incremental_scopes[0].steps,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        283,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(150)".as_ptr(),
                c"tracer->current_.incremental_scopes[GCTracer::Scope::MC_INCREMENTAL] .duration".as_ptr(),
                &TimeDelta::FromMilliseconds(150),
                &raw const (*tracer).current_.incremental_scopes[0].duration,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        286,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(150)".as_ptr(),
                c"tracer->current_.scopes[GCTracer::Scope::MC_INCREMENTAL]".as_ptr(),
                &TimeDelta::FromMilliseconds(150),
                &raw const (*tracer).current_.scopes[0],
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        288,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // Round 2. Numbers should be reset.
        GCTracer::AddScopeSample(tracer, GCTracer_Scope::MC_INCREMENTAL, TimeDelta::FromMilliseconds(13));
        GCTracer::AddScopeSample(tracer, GCTracer_Scope::MC_INCREMENTAL, TimeDelta::FromMilliseconds(15));
        StartTracing(
            tracer,
            garbage_collector::MARK_COMPACTOR,
            start_tracing_mode::kIncremental,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_0c043(),
        );
        GCTracer::AddScopeSample(tracer, GCTracer_Scope::MC_INCREMENTAL, TimeDelta::FromMilliseconds(122));
        StopTracing(
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            garbage_collector::MARK_COMPACTOR,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_0c043(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(122)".as_ptr(),
                c"tracer->current_.incremental_scopes[GCTracer::Scope::MC_INCREMENTAL] .longest_step".as_ptr(),
                &TimeDelta::FromMilliseconds(122),
                &raw const (*tracer).current_.incremental_scopes[0].longest_step,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        302,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"tracer->current_.incremental_scopes[GCTracer::Scope::MC_INCREMENTAL] .steps".as_ptr(),
                &3,
                &raw const (*tracer).current_.incremental_scopes[0].steps,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(150)".as_ptr(),
                c"tracer->current_.incremental_scopes[GCTracer::Scope::MC_INCREMENTAL] .duration".as_ptr(),
                &TimeDelta::FromMilliseconds(150),
                &raw const (*tracer).current_.incremental_scopes[0].duration,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        308,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(150)".as_ptr(),
                c"tracer->current_.scopes[GCTracer::Scope::MC_INCREMENTAL]".as_ptr(),
                &TimeDelta::FromMilliseconds(150),
                &raw const (*tracer).current_.scopes[0],
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        310,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
    }
}

pub static GCTracerTest_IncrementalMarkingDetails_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCTracerTest_IncrementalMarkingDetails_Test_test_info_() {
    *GCTracerTest_IncrementalMarkingDetails_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_31b2);
        string::ctor_0(t_1.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IncrementalMarkingDetails".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                262,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                262,
            ),
            unique_ptr_31b2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCTracerTest_IncrementalMarkingDetails_Test>>(
                    TestFactoryImpl::<GCTracerTest_IncrementalMarkingDetails_Test>::internal_new_dd7ab(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTest_IncrementalMarkingDetails_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_IncrementalMarkingSpeed_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_IncrementalMarkingSpeed_Test_vtable {
    pub destroy: unsafe fn(*mut GCTracerTest_IncrementalMarkingSpeed_Test),
    pub delete: unsafe fn(*mut GCTracerTest_IncrementalMarkingSpeed_Test),
    pub SetUp: unsafe fn(*mut GCTracerTest_IncrementalMarkingSpeed_Test),
    pub TearDown: unsafe fn(*mut GCTracerTest_IncrementalMarkingSpeed_Test),
    pub TestBody: unsafe fn(*mut GCTracerTest_IncrementalMarkingSpeed_Test),
    pub Setup: unsafe fn(*mut GCTracerTest_IncrementalMarkingSpeed_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCTracerTest_IncrementalMarkingSpeed_Test_VTABLE: rt::Const<(
    rt::VTable<GCTracerTest_IncrementalMarkingSpeed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTest_IncrementalMarkingSpeed_Test_vtable {
        destroy: GCTracerTest_IncrementalMarkingSpeed_Test::dtor,
        delete: |p0| unsafe {
            GCTracerTest_IncrementalMarkingSpeed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCTracerTest_IncrementalMarkingSpeed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCTracerTest_IncrementalMarkingSpeed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GCTracerTest_IncrementalMarkingSpeed_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let tracer =
            Heap::tracer(Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        GCTracer::ResetForTesting(tracer);
        (*tracer).previous_mark_compact_end_time_ = TimeTicks::new();
        // Round 1.
        StartTracing(
            tracer,
            garbage_collector::MARK_COMPACTOR,
            start_tracing_mode::kIncrementalStart,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_T_389_124fd(TimeTicks::FromMsTicksForTesting(0)),
        );
        // 1000000 bytes in 100ms.
        GCTracer::AddIncrementalMarkingStep(tracer, 1e02, 1000000);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_f64(
                &raw mut gtest_ar,
                c"1000000 / 100".as_ptr(),
                c"tracer->IncrementalMarkingSpeedInBytesPerMillisecond()".as_ptr(),
                &(1000000 / 100),
                &GCTracer::IncrementalMarkingSpeedInBytesPerMillisecond(tracer),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        326,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // 1000000 bytes in 100ms.
        GCTracer::AddIncrementalMarkingStep(tracer, 1e02, 1000000);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_f64(
                &raw mut gtest_ar,
                c"1000000 / 100".as_ptr(),
                c"tracer->IncrementalMarkingSpeedInBytesPerMillisecond()".as_ptr(),
                &(1000000 / 100),
                &GCTracer::IncrementalMarkingSpeedInBytesPerMillisecond(tracer),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        330,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // 1000000 bytes in 100ms.
        GCTracer::AddIncrementalMarkingStep(tracer, 1e02, 1000000);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(300)".as_ptr(),
                c"tracer->current_.incremental_marking_duration".as_ptr(),
                &TimeDelta::FromMilliseconds(300),
                &raw const (*tracer).current_.incremental_marking_duration,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        334,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"3000000u".as_ptr(),
                c"tracer->current_.incremental_marking_bytes".as_ptr(),
                &3000000,
                &raw const (*tracer).current_.incremental_marking_bytes,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        335,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_f64(
                &raw mut gtest_ar,
                c"1000000 / 100".as_ptr(),
                c"tracer->IncrementalMarkingSpeedInBytesPerMillisecond()".as_ptr(),
                &(1000000 / 100),
                &GCTracer::IncrementalMarkingSpeedInBytesPerMillisecond(tracer),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        337,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        // 1000000 bytes in 100ms.
        GCTracer::AddIncrementalMarkingStep(tracer, 1e02, 1000000);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(400)".as_ptr(),
                c"tracer->current_.incremental_marking_duration".as_ptr(),
                &TimeDelta::FromMilliseconds(400),
                &raw const (*tracer).current_.incremental_marking_duration,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        341,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"4000000u".as_ptr(),
                c"tracer->current_.incremental_marking_bytes".as_ptr(),
                &4000000,
                &raw const (*tracer).current_.incremental_marking_bytes,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        342,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        StartTracing(
            tracer,
            garbage_collector::MARK_COMPACTOR,
            start_tracing_mode::kIncrementalEnterPause,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_T_389_124fd(TimeTicks::FromMsTicksForTesting(500)),
        );
        StopTracing(
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            garbage_collector::MARK_COMPACTOR,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_T_389_124fd(TimeTicks::FromMsTicksForTesting(600)),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(400)".as_ptr(),
                c"tracer->current_.incremental_marking_duration".as_ptr(),
                &TimeDelta::FromMilliseconds(400),
                &raw const (*tracer).current_.incremental_marking_duration,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        349,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"4000000u".as_ptr(),
                c"tracer->current_.incremental_marking_bytes".as_ptr(),
                &4000000,
                &raw const (*tracer).current_.incremental_marking_bytes,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        350,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_f64(
                &raw mut gtest_ar,
                c"1000000 / 100".as_ptr(),
                c"tracer->IncrementalMarkingSpeedInBytesPerMillisecond()".as_ptr(),
                &(1000000 / 100),
                &GCTracer::IncrementalMarkingSpeedInBytesPerMillisecond(tracer),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        352,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        // Round 2.
        StartTracing(
            tracer,
            garbage_collector::MARK_COMPACTOR,
            start_tracing_mode::kIncrementalStart,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_T_389_124fd(TimeTicks::FromMsTicksForTesting(700)),
        );
        GCTracer::AddIncrementalMarkingStep(tracer, 2e03, 1000);
        StartTracing(
            tracer,
            garbage_collector::MARK_COMPACTOR,
            start_tracing_mode::kIncrementalEnterPause,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_T_389_124fd(TimeTicks::FromMsTicksForTesting(3000)),
        );
        StopTracing(
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            garbage_collector::MARK_COMPACTOR,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_T_389_124fd(TimeTicks::FromMsTicksForTesting(3100)),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(
                &raw mut gtest_ar,
                c"(4000000.0 / 400 + 1000.0 / 2000) / 2".as_ptr(),
                c"static_cast<double>( tracer->IncrementalMarkingSpeedInBytesPerMillisecond())".as_ptr(),
                (4000000.0 / 4e02 + 1000.0 / 2e03) / 2.0,
                GCTracer::IncrementalMarkingSpeedInBytesPerMillisecond(tracer),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        366,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
    }
}

pub static GCTracerTest_IncrementalMarkingSpeed_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCTracerTest_IncrementalMarkingSpeed_Test_test_info_() {
    *GCTracerTest_IncrementalMarkingSpeed_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_666d);
            string::ctor_0(t_1.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"IncrementalMarkingSpeed".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                    313,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                    313,
                ),
                unique_ptr_666d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCTracerTest_IncrementalMarkingSpeed_Test>>(
                        TestFactoryImpl::<GCTracerTest_IncrementalMarkingSpeed_Test>::internal_new_7579b(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl GCTracerTest_IncrementalMarkingSpeed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_MutatorUtilization_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_MutatorUtilization_Test_vtable {
    pub destroy: unsafe fn(*mut GCTracerTest_MutatorUtilization_Test),
    pub delete: unsafe fn(*mut GCTracerTest_MutatorUtilization_Test),
    pub SetUp: unsafe fn(*mut GCTracerTest_MutatorUtilization_Test),
    pub TearDown: unsafe fn(*mut GCTracerTest_MutatorUtilization_Test),
    pub TestBody: unsafe fn(*mut GCTracerTest_MutatorUtilization_Test),
    pub Setup: unsafe fn(*mut GCTracerTest_MutatorUtilization_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCTracerTest_MutatorUtilization_Test_VTABLE: rt::Const<(
    rt::VTable<GCTracerTest_MutatorUtilization_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTest_MutatorUtilization_Test_vtable {
        destroy: GCTracerTest_MutatorUtilization_Test::dtor,
        delete: |p0| unsafe {
            GCTracerTest_MutatorUtilization_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCTracerTest_MutatorUtilization_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCTracerTest_MutatorUtilization_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GCTracerTest_MutatorUtilization_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let tracer =
            Heap::tracer(Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        GCTracer::ResetForTesting(tracer);
        (*tracer).previous_mark_compact_end_time_ = TimeTicks::new();
        // Mark-compact #1 ended at 200ms and took 100ms.
        GCTracer::RecordMutatorUtilization(
            tracer,
            TimeTicks::FromMsTicksForTesting(200),
            TimeDelta::FromMilliseconds(100),
        );
        // Average mark-compact time = 100ms.
        // Average mutator time = 100ms.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(
                &raw mut gtest_ar,
                c"0.5".as_ptr(),
                c"tracer->CurrentMarkCompactMutatorUtilization()".as_ptr(),
                0.5,
                GCTracer::CurrentMarkCompactMutatorUtilization(tracer),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        380,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(
                &raw mut gtest_ar,
                c"0.5".as_ptr(),
                c"tracer->AverageMarkCompactMutatorUtilization()".as_ptr(),
                0.5,
                GCTracer::AverageMarkCompactMutatorUtilization(tracer),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        381,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Mark-compact #2 ended at 400ms and took 100ms.
        GCTracer::RecordMutatorUtilization(
            tracer,
            TimeTicks::FromMsTicksForTesting(400),
            TimeDelta::FromMilliseconds(100),
        );
        // Average mark-compact time = 100ms * 0.5 + 100ms * 0.5.
        // Average mutator time = 100ms * 0.5 + 100ms * 0.5.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(
                &raw mut gtest_ar,
                c"0.5".as_ptr(),
                c"tracer->CurrentMarkCompactMutatorUtilization()".as_ptr(),
                0.5,
                GCTracer::CurrentMarkCompactMutatorUtilization(tracer),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        388,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(
                &raw mut gtest_ar,
                c"0.5".as_ptr(),
                c"tracer->AverageMarkCompactMutatorUtilization()".as_ptr(),
                0.5,
                GCTracer::AverageMarkCompactMutatorUtilization(tracer),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        389,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // Mark-compact #3 ended at 600ms and took 200ms.
        GCTracer::RecordMutatorUtilization(
            tracer,
            TimeTicks::FromMsTicksForTesting(600),
            TimeDelta::FromMilliseconds(200),
        );
        // Average mark-compact time = 100ms * 0.5 + 200ms * 0.5.
        // Average mutator time = 100ms * 0.5 + 0ms * 0.5.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(
                &raw mut gtest_ar,
                c"0.0".as_ptr(),
                c"tracer->CurrentMarkCompactMutatorUtilization()".as_ptr(),
                0.0,
                GCTracer::CurrentMarkCompactMutatorUtilization(tracer),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(
                &raw mut gtest_ar,
                c"50.0 / 200.0".as_ptr(),
                c"tracer->AverageMarkCompactMutatorUtilization()".as_ptr(),
                50.0 / 200.0,
                GCTracer::AverageMarkCompactMutatorUtilization(tracer),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        398,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        // Mark-compact #4 ended at 800ms and took 0ms.
        GCTracer::RecordMutatorUtilization(tracer, TimeTicks::FromMsTicksForTesting(800), TimeDelta::new());
        // Average mark-compact time = 150ms * 0.5 + 0ms * 0.5.
        // Average mutator time = 50ms * 0.5 + 200ms * 0.5.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(
                &raw mut gtest_ar,
                c"1.0".as_ptr(),
                c"tracer->CurrentMarkCompactMutatorUtilization()".as_ptr(),
                1.0,
                GCTracer::CurrentMarkCompactMutatorUtilization(tracer),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        405,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(
                &raw mut gtest_ar,
                c"125.0 / 200.0".as_ptr(),
                c"tracer->AverageMarkCompactMutatorUtilization()".as_ptr(),
                125.0 / 200.0,
                GCTracer::AverageMarkCompactMutatorUtilization(tracer),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        407,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
    }
}

pub static GCTracerTest_MutatorUtilization_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCTracerTest_MutatorUtilization_Test_test_info_() {
    *GCTracerTest_MutatorUtilization_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8513);
        string::ctor_0(t_1.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MutatorUtilization".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                369,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                369,
            ),
            unique_ptr_8513::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<GCTracerTest_MutatorUtilization_Test>>(TestFactoryImpl::<
                        GCTracerTest_MutatorUtilization_Test,
                    >::internal_new_768ce(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTest_MutatorUtilization_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_BackgroundScavengerScope_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_BackgroundScavengerScope_Test_vtable {
    pub destroy: unsafe fn(*mut GCTracerTest_BackgroundScavengerScope_Test),
    pub delete: unsafe fn(*mut GCTracerTest_BackgroundScavengerScope_Test),
    pub SetUp: unsafe fn(*mut GCTracerTest_BackgroundScavengerScope_Test),
    pub TearDown: unsafe fn(*mut GCTracerTest_BackgroundScavengerScope_Test),
    pub TestBody: unsafe fn(*mut GCTracerTest_BackgroundScavengerScope_Test),
    pub Setup: unsafe fn(*mut GCTracerTest_BackgroundScavengerScope_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCTracerTest_BackgroundScavengerScope_Test_VTABLE: rt::Const<(
    rt::VTable<GCTracerTest_BackgroundScavengerScope_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTest_BackgroundScavengerScope_Test_vtable {
        destroy: GCTracerTest_BackgroundScavengerScope_Test::dtor,
        delete: |p0| unsafe {
            GCTracerTest_BackgroundScavengerScope_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCTracerTest_BackgroundScavengerScope_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCTracerTest_BackgroundScavengerScope_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GCTracerTest_BackgroundScavengerScope_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let tracer =
            Heap::tracer(Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        GCTracer::ResetForTesting(tracer);
        StartTracing(
            tracer,
            garbage_collector::SCAVENGER,
            start_tracing_mode::kAtomic,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_0c043(),
        );
        GCTracer::AddScopeSample(
            tracer,
            GCTracer_Scope::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL,
            TimeDelta::FromMilliseconds(10),
        );
        GCTracer::AddScopeSample(
            tracer,
            GCTracer_Scope::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL,
            TimeDelta::FromMilliseconds(1),
        );
        StopTracing(
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            garbage_collector::SCAVENGER,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_0c043(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(11)".as_ptr(),
                c"tracer->current_ .scopes[GCTracer::Scope::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL]".as_ptr(),
                &TimeDelta::FromMilliseconds(11),
                &raw const (*tracer).current_.scopes[158],
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        425,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static GCTracerTest_BackgroundScavengerScope_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCTracerTest_BackgroundScavengerScope_Test_test_info_() {
    *GCTracerTest_BackgroundScavengerScope_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_77a3);
        string::ctor_0(t_1.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BackgroundScavengerScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                410,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                410,
            ),
            unique_ptr_77a3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCTracerTest_BackgroundScavengerScope_Test>>(
                    TestFactoryImpl::<GCTracerTest_BackgroundScavengerScope_Test>::internal_new_f7310(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTest_BackgroundScavengerScope_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_BackgroundMinorMSScope_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_BackgroundMinorMSScope_Test_vtable {
    pub destroy: unsafe fn(*mut GCTracerTest_BackgroundMinorMSScope_Test),
    pub delete: unsafe fn(*mut GCTracerTest_BackgroundMinorMSScope_Test),
    pub SetUp: unsafe fn(*mut GCTracerTest_BackgroundMinorMSScope_Test),
    pub TearDown: unsafe fn(*mut GCTracerTest_BackgroundMinorMSScope_Test),
    pub TestBody: unsafe fn(*mut GCTracerTest_BackgroundMinorMSScope_Test),
    pub Setup: unsafe fn(*mut GCTracerTest_BackgroundMinorMSScope_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCTracerTest_BackgroundMinorMSScope_Test_VTABLE: rt::Const<(
    rt::VTable<GCTracerTest_BackgroundMinorMSScope_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTest_BackgroundMinorMSScope_Test_vtable {
        destroy: GCTracerTest_BackgroundMinorMSScope_Test::dtor,
        delete: |p0| unsafe {
            GCTracerTest_BackgroundMinorMSScope_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCTracerTest_BackgroundMinorMSScope_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCTracerTest_BackgroundMinorMSScope_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GCTracerTest_BackgroundMinorMSScope_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let tracer =
            Heap::tracer(Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        GCTracer::ResetForTesting(tracer);
        StartTracing(
            tracer,
            garbage_collector::MINOR_MARK_SWEEPER,
            start_tracing_mode::kAtomic,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_0c043(),
        );
        GCTracer::AddScopeSample(tracer, GCTracer_Scope::MINOR_MS_BACKGROUND_MARKING, TimeDelta::FromMilliseconds(10));
        GCTracer::AddScopeSample(tracer, GCTracer_Scope::MINOR_MS_BACKGROUND_MARKING, TimeDelta::FromMilliseconds(1));
        StopTracing(
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            garbage_collector::MINOR_MARK_SWEEPER,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_0c043(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(11)".as_ptr(),
                c"tracer->current_.scopes[GCTracer::Scope::MINOR_MS_BACKGROUND_MARKING]".as_ptr(),
                &TimeDelta::FromMilliseconds(11),
                &raw const (*tracer).current_.scopes[155],
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        441,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static GCTracerTest_BackgroundMinorMSScope_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCTracerTest_BackgroundMinorMSScope_Test_test_info_() {
    *GCTracerTest_BackgroundMinorMSScope_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_efe7_540dbc7c2f4aefe7);
            string::ctor_0(t_1.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"BackgroundMinorMSScope".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                    428,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                    428,
                ),
                __Cr_unique_ptr_efe7_540dbc7c2f4aefe7::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCTracerTest_BackgroundMinorMSScope_Test>>(
                        TestFactoryImpl::<GCTracerTest_BackgroundMinorMSScope_Test>::internal_new_fdf2b(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl GCTracerTest_BackgroundMinorMSScope_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_BackgroundMajorMCScope_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_BackgroundMajorMCScope_Test_vtable {
    pub destroy: unsafe fn(*mut GCTracerTest_BackgroundMajorMCScope_Test),
    pub delete: unsafe fn(*mut GCTracerTest_BackgroundMajorMCScope_Test),
    pub SetUp: unsafe fn(*mut GCTracerTest_BackgroundMajorMCScope_Test),
    pub TearDown: unsafe fn(*mut GCTracerTest_BackgroundMajorMCScope_Test),
    pub TestBody: unsafe fn(*mut GCTracerTest_BackgroundMajorMCScope_Test),
    pub Setup: unsafe fn(*mut GCTracerTest_BackgroundMajorMCScope_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCTracerTest_BackgroundMajorMCScope_Test_VTABLE: rt::Const<(
    rt::VTable<GCTracerTest_BackgroundMajorMCScope_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTest_BackgroundMajorMCScope_Test_vtable {
        destroy: GCTracerTest_BackgroundMajorMCScope_Test::dtor,
        delete: |p0| unsafe {
            GCTracerTest_BackgroundMajorMCScope_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCTracerTest_BackgroundMajorMCScope_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCTracerTest_BackgroundMajorMCScope_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GCTracerTest_BackgroundMajorMCScope_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let tracer =
            Heap::tracer(Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        GCTracer::ResetForTesting(tracer);
        StartTracing(
            tracer,
            garbage_collector::MARK_COMPACTOR,
            start_tracing_mode::kIncrementalStart,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_0c043(),
        );
        GCTracer::AddScopeSample(tracer, GCTracer_Scope::MC_BACKGROUND_MARKING, TimeDelta::FromMilliseconds(100));
        GCTracer::AddScopeSample(tracer, GCTracer_Scope::MC_BACKGROUND_SWEEPING, TimeDelta::FromMilliseconds(200));
        GCTracer::AddScopeSample(tracer, GCTracer_Scope::MC_BACKGROUND_MARKING, TimeDelta::FromMilliseconds(10));
        GCTracer::AddScopeSample(tracer, GCTracer_Scope::MC_BACKGROUND_SWEEPING, TimeDelta::FromMilliseconds(20));
        GCTracer::AddScopeSample(tracer, GCTracer_Scope::MC_BACKGROUND_MARKING, TimeDelta::FromMilliseconds(1));
        GCTracer::AddScopeSample(tracer, GCTracer_Scope::MC_BACKGROUND_SWEEPING, TimeDelta::FromMilliseconds(2));
        StartTracing(
            tracer,
            garbage_collector::MARK_COMPACTOR,
            start_tracing_mode::kIncrementalEnterPause,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_0c043(),
        );
        GCTracer::AddScopeSample(tracer, GCTracer_Scope::MC_BACKGROUND_EVACUATE_COPY, TimeDelta::FromMilliseconds(30));
        GCTracer::AddScopeSample(tracer, GCTracer_Scope::MC_BACKGROUND_EVACUATE_COPY, TimeDelta::FromMilliseconds(3));
        GCTracer::AddScopeSample(
            tracer,
            GCTracer_Scope::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS,
            TimeDelta::FromMilliseconds(40),
        );
        GCTracer::AddScopeSample(
            tracer,
            GCTracer_Scope::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS,
            TimeDelta::FromMilliseconds(4),
        );
        StopTracing(
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            garbage_collector::MARK_COMPACTOR,
            __Cr_optional_15d95::<TimeTicks>::__Cr_new_0c043(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(111)".as_ptr(),
                c"tracer->current_.scopes[GCTracer::Scope::MC_BACKGROUND_MARKING]".as_ptr(),
                &TimeDelta::FromMilliseconds(111),
                &raw const (*tracer).current_.scopes[152],
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        476,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(222)".as_ptr(),
                c"tracer->current_.scopes[GCTracer::Scope::MC_BACKGROUND_SWEEPING]".as_ptr(),
                &TimeDelta::FromMilliseconds(222),
                &raw const (*tracer).current_.scopes[153],
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        478,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(33)".as_ptr(),
                c"tracer->current_.scopes[GCTracer::Scope::MC_BACKGROUND_EVACUATE_COPY]".as_ptr(),
                &TimeDelta::FromMilliseconds(33),
                &raw const (*tracer).current_.scopes[150],
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        481,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"base::TimeDelta::FromMilliseconds(44)".as_ptr(),
                c"tracer->current_ .scopes[GCTracer::Scope::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS]".as_ptr(),
                &TimeDelta::FromMilliseconds(44),
                &raw const (*tracer).current_.scopes[151],
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        485,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static GCTracerTest_BackgroundMajorMCScope_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCTracerTest_BackgroundMajorMCScope_Test_test_info_() {
    *GCTracerTest_BackgroundMajorMCScope_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_0a9b);
            string::ctor_0(t_1.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"BackgroundMajorMCScope".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                    444,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                    444,
                ),
                unique_ptr_0a9b::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCTracerTest_BackgroundMajorMCScope_Test>>(
                        TestFactoryImpl::<GCTracerTest_BackgroundMajorMCScope_Test>::internal_new_acc6d(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl GCTracerTest_BackgroundMajorMCScope_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadWithBackgroundScope {
    pub base: Thread,
    pub tracer_: *mut GCTracer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadWithBackgroundScope_vtable {
    pub destroy: unsafe fn(*mut ThreadWithBackgroundScope),
    pub delete: unsafe fn(*mut ThreadWithBackgroundScope),
    pub Run: unsafe fn(*mut ThreadWithBackgroundScope),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ThreadWithBackgroundScope),
    pub Dispatch: unsafe fn(*mut ThreadWithBackgroundScope),
}

impl rt::Destroy for ThreadWithBackgroundScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThreadWithBackgroundScope) { ThreadWithBackgroundScope::dtor(this) }
}

pub static ThreadWithBackgroundScope_VTABLE: rt::Const<(rt::VTable<ThreadWithBackgroundScope_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadWithBackgroundScope_vtable {
            destroy: ThreadWithBackgroundScope::dtor,
            delete: |p0| unsafe {
                ThreadWithBackgroundScope::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ThreadWithBackgroundScope::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl ThreadWithBackgroundScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, tracer: *mut GCTracer) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"ThreadWithBackgroundScope".as_ptr(), 0));
        (*this).base.vptr = &raw const ThreadWithBackgroundScope_VTABLE.0.0.slots as *const rt::Table;
        (*this).tracer_ = tracer;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let _scope = rt::scoped(GCTracer_Scope::new(
            (*this).tracer_,
            GCTracer_Scope::MC_BACKGROUND_MARKING,
            thread_kind::kBackground,
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_MultithreadedBackgroundScope_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_MultithreadedBackgroundScope_Test_vtable {
    pub destroy: unsafe fn(*mut GCTracerTest_MultithreadedBackgroundScope_Test),
    pub delete: unsafe fn(*mut GCTracerTest_MultithreadedBackgroundScope_Test),
    pub SetUp: unsafe fn(*mut GCTracerTest_MultithreadedBackgroundScope_Test),
    pub TearDown: unsafe fn(*mut GCTracerTest_MultithreadedBackgroundScope_Test),
    pub TestBody: unsafe fn(*mut GCTracerTest_MultithreadedBackgroundScope_Test),
    pub Setup:
        unsafe fn(*mut GCTracerTest_MultithreadedBackgroundScope_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCTracerTest_MultithreadedBackgroundScope_Test_VTABLE: rt::Const<(
    rt::VTable<GCTracerTest_MultithreadedBackgroundScope_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTest_MultithreadedBackgroundScope_Test_vtable {
        destroy: GCTracerTest_MultithreadedBackgroundScope_Test::dtor,
        delete: |p0| unsafe {
            GCTracerTest_MultithreadedBackgroundScope_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCTracerTest_MultithreadedBackgroundScope_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCTracerTest_MultithreadedBackgroundScope_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GCTracerTest_MultithreadedBackgroundScope_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let tracer =
            Heap::tracer(Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        rt::local!(thread1, ThreadWithBackgroundScope);
        ThreadWithBackgroundScope::ctor(thread1, tracer);
        let _thread1 = rt::guard(thread1);
        rt::local!(thread2, ThreadWithBackgroundScope);
        ThreadWithBackgroundScope::ctor(thread2, tracer);
        let _thread2 = rt::guard(thread2);
        GCTracer::ResetForTesting(tracer);
        rt::check!(Thread::Start(thread1 as *mut Thread), V8_Fatal, c"thread1.Start()");
        rt::check!(Thread::Start(thread2 as *mut Thread), V8_Fatal, c"thread2.Start()");
        GCTracer::FetchBackgroundCounters(tracer);
        Thread::Join(thread1 as *mut Thread);
        Thread::Join(thread2 as *mut Thread);
        GCTracer::FetchBackgroundCounters(tracer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"base::TimeDelta()".as_ptr(),
                c"tracer->current_.scopes[GCTracer::Scope::MC_BACKGROUND_MARKING]".as_ptr(),
                &TimeDelta::new(),
                &raw const (*tracer).current_.scopes[152],
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        516,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static GCTracerTest_MultithreadedBackgroundScope_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCTracerTest_MultithreadedBackgroundScope_Test_test_info_() {
    *GCTracerTest_MultithreadedBackgroundScope_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8d93_78d93);
        string::ctor_0(t_1.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MultithreadedBackgroundScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                501,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                501,
            ),
            __Cr_unique_ptr_8d93_78d93::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCTracerTest_MultithreadedBackgroundScope_Test>>(
                    TestFactoryImpl::<GCTracerTest_MultithreadedBackgroundScope_Test>::internal_new_25aac(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTest_MultithreadedBackgroundScope_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GcHistogram {
    pub samples_: vector_i32,
}

impl GcHistogram {
    #[inline]
    pub unsafe fn new() -> Self { Self { samples_: vector_i32::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_i32::__Cr_dtor_6810b(&raw mut (*this).samples_); }

    #[inline]
    pub unsafe fn CreateHistogram(name: *const i8, min: i32, max: i32, buckets: usize) -> *mut rt::c_void {
        {
            rt::temp!(t_4, unique_ptr_GcHistogram);
            rt::temp!(t_3, string);
            *t_4.p() = unique_ptr_GcHistogram::new_165(rt::new_at(
                rt::operator_new(size_of::<Self>()) as *mut Self,
                Self::new(),
            ));
            let a_2 = t_4.live();
            string::ctor_0(t_3.p(), name, rt::zeroed!(allocator<i8>));
            unique_ptr_GcHistogram::op_assign_unique_ptr_GcHistogram_ref(
                map_string_unique_ptr_GcHistogram::__Cr_op_index_string_ref_ac09b(
                    GcHistogram_histograms_.p(),
                    t_3.live(),
                ),
                a_2,
            );
        }
        {
            rt::temp!(t_5, string);
            string::ctor_0(t_5.p(), name, rt::zeroed!(allocator<i8>));
            (*map_string_unique_ptr_GcHistogram::__Cr_op_index_string_ref_ac09b(
                GcHistogram_histograms_.p(),
                t_5.live(),
            ))
            .get() as *mut rt::c_void
        }
    }

    #[inline]
    pub unsafe fn AddHistogramSample(histogram: *mut rt::c_void, sample: i32) {
        if map_string_unique_ptr_GcHistogram::empty(GcHistogram_histograms_.p()) {
            return;
        }
        vector_i32::__Cr_push_back_T_7444b(&raw mut (*(histogram as *mut Self)).samples_, sample);
    }

    #[inline]
    pub unsafe fn Get(name: *const i8) -> *mut Self {
        rt::temp!(t_1, string);
        string::ctor_0(t_1.p(), name, rt::zeroed!(allocator<i8>));
        (*map_string_unique_ptr_GcHistogram::__Cr_op_index_string_ref_ac09b(GcHistogram_histograms_.p(), t_1.live()))
            .get()
    }

    #[inline]
    pub unsafe fn CleanUp() { map_string_unique_ptr_GcHistogram::__Cr_clear_b7e86(GcHistogram_histograms_.p()); }

    #[inline]
    pub unsafe fn Total(this: *const Self) -> i32 {
        let mut result: i32 = 0;
        for i in rt::values(
            vector_i32::begin_const(&raw const (*this).samples_).__i_,
            vector_i32::end_const(&raw const (*this).samples_).__i_,
        ) {
            result = result.wrapping_add(i);
        }
        result
    }
}

pub static GcHistogram_histograms_: rt::Global<map_string_unique_ptr_GcHistogram> = rt::Global::zeroed();

pub unsafe fn start_GcHistogram_histograms_() {
    map_string_unique_ptr_GcHistogram::ctor(GcHistogram_histograms_.p());
    rt::at_exit!(GcHistogram_histograms_.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_RecordMarkCompactHistograms_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_RecordMarkCompactHistograms_Test_vtable {
    pub destroy: unsafe fn(*mut GCTracerTest_RecordMarkCompactHistograms_Test),
    pub delete: unsafe fn(*mut GCTracerTest_RecordMarkCompactHistograms_Test),
    pub SetUp: unsafe fn(*mut GCTracerTest_RecordMarkCompactHistograms_Test),
    pub TearDown: unsafe fn(*mut GCTracerTest_RecordMarkCompactHistograms_Test),
    pub TestBody: unsafe fn(*mut GCTracerTest_RecordMarkCompactHistograms_Test),
    pub Setup: unsafe fn(*mut GCTracerTest_RecordMarkCompactHistograms_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCTracerTest_RecordMarkCompactHistograms_Test_VTABLE: rt::Const<(
    rt::VTable<GCTracerTest_RecordMarkCompactHistograms_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTest_RecordMarkCompactHistograms_Test_vtable {
        destroy: GCTracerTest_RecordMarkCompactHistograms_Test::dtor,
        delete: |p0| unsafe {
            GCTracerTest_RecordMarkCompactHistograms_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCTracerTest_RecordMarkCompactHistograms_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCTracerTest_RecordMarkCompactHistograms_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GCTracerTest_RecordMarkCompactHistograms_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).stress_incremental_marking.to_bool() {
            return;
        }
        crate::include::v8_isolate::Isolate::SetCreateHistogramFunction(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(GcHistogram::CreateHistogram),
        );
        crate::include::v8_isolate::Isolate::SetAddHistogramSampleFunction(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(GcHistogram::AddHistogramSample),
        );
        let tracer =
            Heap::tracer(Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        GCTracer::ResetForTesting(tracer);
        (*tracer).current_.scopes[20] = TimeDelta::FromMilliseconds(1);
        (*tracer).current_.scopes[21] = TimeDelta::FromMilliseconds(2);
        (*tracer).current_.scopes[22] = TimeDelta::FromMilliseconds(3);
        (*tracer).current_.scopes[23] = TimeDelta::FromMilliseconds(4);
        (*tracer).current_.scopes[24] = TimeDelta::FromMilliseconds(5);
        (*tracer).current_.scopes[25] = TimeDelta::FromMilliseconds(6);
        (*tracer).current_.scopes[26] = TimeDelta::FromMilliseconds(7);
        GCTracer::RecordGCPhasesHistograms(tracer, gc_tracer_record_gc_phases_info_mode::Finalize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"GcHistogram::Get(\"V8.GCFinalizeMC.Clear\")->Total()".as_ptr(),
                &1,
                &GcHistogram::Total(GcHistogram::Get(c"V8.GCFinalizeMC.Clear".as_ptr())),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        576,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"GcHistogram::Get(\"V8.GCFinalizeMC.Epilogue\")->Total()".as_ptr(),
                &2,
                &GcHistogram::Total(GcHistogram::Get(c"V8.GCFinalizeMC.Epilogue".as_ptr())),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        577,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"GcHistogram::Get(\"V8.GCFinalizeMC.Evacuate\")->Total()".as_ptr(),
                &3,
                &GcHistogram::Total(GcHistogram::Get(c"V8.GCFinalizeMC.Evacuate".as_ptr())),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        578,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"GcHistogram::Get(\"V8.GCFinalizeMC.Finish\")->Total()".as_ptr(),
                &4,
                &GcHistogram::Total(GcHistogram::Get(c"V8.GCFinalizeMC.Finish".as_ptr())),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        579,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"5".as_ptr(),
                c"GcHistogram::Get(\"V8.GCFinalizeMC.Mark\")->Total()".as_ptr(),
                &5,
                &GcHistogram::Total(GcHistogram::Get(c"V8.GCFinalizeMC.Mark".as_ptr())),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        580,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"6".as_ptr(),
                c"GcHistogram::Get(\"V8.GCFinalizeMC.Prologue\")->Total()".as_ptr(),
                &6,
                &GcHistogram::Total(GcHistogram::Get(c"V8.GCFinalizeMC.Prologue".as_ptr())),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        581,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"7".as_ptr(),
                c"GcHistogram::Get(\"V8.GCFinalizeMC.Sweep\")->Total()".as_ptr(),
                &7,
                &GcHistogram::Total(GcHistogram::Get(c"V8.GCFinalizeMC.Sweep".as_ptr())),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        582,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        GcHistogram::CleanUp();
    }
}

pub static GCTracerTest_RecordMarkCompactHistograms_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCTracerTest_RecordMarkCompactHistograms_Test_test_info_() {
    *GCTracerTest_RecordMarkCompactHistograms_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_eb87_9eb87);
        string::ctor_0(t_1.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RecordMarkCompactHistograms".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                554,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                554,
            ),
            __Cr_unique_ptr_eb87_9eb87::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCTracerTest_RecordMarkCompactHistograms_Test>>(
                    TestFactoryImpl::<GCTracerTest_RecordMarkCompactHistograms_Test>::internal_new_331d3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTest_RecordMarkCompactHistograms_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_RecordScavengerHistograms_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_RecordScavengerHistograms_Test_vtable {
    pub destroy: unsafe fn(*mut GCTracerTest_RecordScavengerHistograms_Test),
    pub delete: unsafe fn(*mut GCTracerTest_RecordScavengerHistograms_Test),
    pub SetUp: unsafe fn(*mut GCTracerTest_RecordScavengerHistograms_Test),
    pub TearDown: unsafe fn(*mut GCTracerTest_RecordScavengerHistograms_Test),
    pub TestBody: unsafe fn(*mut GCTracerTest_RecordScavengerHistograms_Test),
    pub Setup: unsafe fn(*mut GCTracerTest_RecordScavengerHistograms_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCTracerTest_RecordScavengerHistograms_Test_VTABLE: rt::Const<(
    rt::VTable<GCTracerTest_RecordScavengerHistograms_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTest_RecordScavengerHistograms_Test_vtable {
        destroy: GCTracerTest_RecordScavengerHistograms_Test::dtor,
        delete: |p0| unsafe {
            GCTracerTest_RecordScavengerHistograms_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCTracerTest_RecordScavengerHistograms_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCTracerTest_RecordScavengerHistograms_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GCTracerTest_RecordScavengerHistograms_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).stress_incremental_marking.to_bool() {
            return;
        }
        crate::include::v8_isolate::Isolate::SetCreateHistogramFunction(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(GcHistogram::CreateHistogram),
        );
        crate::include::v8_isolate::Isolate::SetAddHistogramSampleFunction(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(GcHistogram::AddHistogramSample),
        );
        let tracer =
            Heap::tracer(Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        GCTracer::ResetForTesting(tracer);
        (*tracer).current_.scopes[131] = TimeDelta::FromMilliseconds(1);
        (*tracer).current_.scopes[127] = TimeDelta::FromMilliseconds(2);
        GCTracer::RecordGCPhasesHistograms(tracer, gc_tracer_record_gc_phases_info_mode::Scavenger);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"GcHistogram::Get(\"V8.GCScavenger.ScavengeRoots\")->Total()".as_ptr(),
                &1,
                &GcHistogram::Total(GcHistogram::Get(c"V8.GCScavenger.ScavengeRoots".as_ptr())),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        598,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"GcHistogram::Get(\"V8.GCScavenger.ScavengeMain\")->Total()".as_ptr(),
                &2,
                &GcHistogram::Total(GcHistogram::Get(c"V8.GCScavenger.ScavengeMain".as_ptr())),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        599,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        GcHistogram::CleanUp();
    }
}

pub static GCTracerTest_RecordScavengerHistograms_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCTracerTest_RecordScavengerHistograms_Test_test_info_() {
    *GCTracerTest_RecordScavengerHistograms_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2fef);
        string::ctor_0(t_1.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RecordScavengerHistograms".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                586,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                586,
            ),
            unique_ptr_2fef::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCTracerTest_RecordScavengerHistograms_Test>>(
                    TestFactoryImpl::<GCTracerTest_RecordScavengerHistograms_Test>::internal_new_b31f6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTest_RecordScavengerHistograms_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_CyclePriorities_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerTest_CyclePriorities_Test_vtable {
    pub destroy: unsafe fn(*mut GCTracerTest_CyclePriorities_Test),
    pub delete: unsafe fn(*mut GCTracerTest_CyclePriorities_Test),
    pub SetUp: unsafe fn(*mut GCTracerTest_CyclePriorities_Test),
    pub TearDown: unsafe fn(*mut GCTracerTest_CyclePriorities_Test),
    pub TestBody: unsafe fn(*mut GCTracerTest_CyclePriorities_Test),
    pub Setup: unsafe fn(*mut GCTracerTest_CyclePriorities_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCTracerTest_CyclePriorities_Test_VTABLE: rt::Const<
    (rt::VTable<GCTracerTest_CyclePriorities_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCTracerTest_CyclePriorities_Test_vtable {
        destroy: GCTracerTest_CyclePriorities_Test::dtor,
        delete: |p0| unsafe {
            GCTracerTest_CyclePriorities_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCTracerTest_CyclePriorities_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCTracerTest_CyclePriorities_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GCTracerTest_CyclePriorities_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).stress_incremental_marking.to_bool() {
            return;
        }
        let tracer =
            Heap::tracer(Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let _cmp = base_CmpEQImpl_T_T_424_100d3(
            Isolate::priority(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            isolate_priority::kUserBlocking,
        );
        rt::check!(_cmp, V8_Fatal, c"i_isolate()->priority() == Priority::kUserBlocking");
        GCTracer::ResetForTesting(tracer);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*tracer).current_.priority.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        609,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tracer->current_.priority.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_optional_Priority_Priority(
                &raw mut gtest_ar,
                c"tracer->current_.priority".as_ptr(),
                c"Priority::kUserBlocking".as_ptr(),
                &raw const (*tracer).current_.priority,
                &isolate_priority::kUserBlocking,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        610,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        // Setting the same priority again doesn't change the cycle priority.
        Isolate::SetPriority(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            isolate_priority::kUserBlocking,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*tracer).current_.priority.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        613,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tracer->current_.priority.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_optional_Priority_Priority(
                &raw mut gtest_ar,
                c"tracer->current_.priority".as_ptr(),
                c"Priority::kUserBlocking".as_ptr(),
                &raw const (*tracer).current_.priority,
                &isolate_priority::kUserBlocking,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        614,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        // Setting a different priority resets the cycle priority.
        Isolate::SetPriority(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            isolate_priority::kUserVisible,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*tracer).current_.priority.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, string);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        617,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tracer->current_.priority.has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        GCTracer::ResetForTesting(tracer);
        // Initial cycle priority is the same as the isolate priority.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*tracer).current_.priority.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_22, string);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        620,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_22.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tracer->current_.priority.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_22.live()
                        }),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_optional_Priority_Priority(
                &raw mut gtest_ar,
                c"tracer->current_.priority".as_ptr(),
                c"Priority::kUserVisible".as_ptr(),
                &raw const (*tracer).current_.priority,
                &isolate_priority::kUserVisible,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                        621,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        // Undoing a priority change doesn't restore a cycle priority.
        Isolate::SetPriority(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            isolate_priority::kUserBlocking,
        );
        Isolate::SetPriority(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            isolate_priority::kUserVisible,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*tracer).current_.priority.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_29, string);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        625,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_29.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tracer->current_.priority.has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_29.live()
                        }),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
    }
}

pub static GCTracerTest_CyclePriorities_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCTracerTest_CyclePriorities_Test_test_info_() {
    *GCTracerTest_CyclePriorities_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ac36);
        string::ctor_0(t_1.p(), c"GCTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CyclePriorities".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                603,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/gc-tracer-unittest.cc".as_ptr(),
                603,
            ),
            unique_ptr_ac36::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCTracerTest_CyclePriorities_Test>>(TestFactoryImpl::<
                    GCTracerTest_CyclePriorities_Test,
                >::internal_new_a2cf4(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCTracerTest_CyclePriorities_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
