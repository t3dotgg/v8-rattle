// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/gc-tracer-inl.h, src/heap/gc-tracer.cc, src/heap/gc-tracer.h

use crate::builtin::__va_list_tag;
use crate::include::v8_internal::{GB, MB};
use crate::include::v8_isolate::Isolate_Priority;
use crate::include::v8_metrics::{
    GarbageCollectionBatchedEvents, GarbageCollectionFullCycle, GarbageCollectionFullMainThreadIncrementalMark,
    GarbageCollectionFullMainThreadIncrementalSweep, GarbageCollectionPhases, GarbageCollectionSizes,
    GarbageCollectionYoungCycle, Recorder_ContextId,
};
use crate::include::v8_platform::{JobDelegate, JobDelegate_vtable};
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, atomic_u32};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4};
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_NamedTracks};
use crate::lib::__optional::comparison::__Cr_op_eq_T_T_206_3472d;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr___optional_destruct_base_48189, __Cr_optional_15d95};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::{vector_06e0, vector_2f5f};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use crate::src::base::atomicops::Relaxed_AtomicIncrement_isize;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::{TimeConstants, TimeDelta, TimeTicks};
use crate::src::base::ring_buffer::RingBuffer;
use crate::src::base::strings::VSNPrintF;
use crate::src::base::vector::base_Vector_02473;
use crate::src::common::globals::{
    GarbageCollectionReason, GarbageCollector, HeapGrowingMode, ThreadKind, ToString_GarbageCollectionReason,
    garbage_collection_reason, garbage_collector, thread_kind,
};
use crate::src::copies::base::logging::CmpGEImpl_TimeDelta_ref_TimeDelta_ref;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::base::bytes::{AverageSpeed, BytesAndDuration, SmoothedBytesAndDuration};
use crate::src::heap::base::unsafe_json_emitter::UnsafeJsonEmitter;
use crate::src::heap::base_space::{BaseSpace, BaseSpace_vtable};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::metric_recorder::{
    MetricRecorder_GCCycle, MetricRecorder_GCCycle_IncrementalPhases, MetricRecorder_GCCycle_Phases,
    MetricRecorder_GCCycle_Sizes, MetricRecorder_MainThreadIncrementalMark,
};
use crate::src::heap::cppgc_js::cpp_heap::{CppHeap, CppHeap_MetricRecorderAdapter};
use crate::src::heap::heap::{Heap, PagedSpaceIterator};
use crate::src::heap::heap_controller::HeapLimits;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::large_spaces::LargeObjectSpace;
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::heap::memory_balancer::MemoryBalancer;
use crate::src::heap::new_spaces::{NewSpace, NewSpace_vtable, SemiSpaceNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::logging::counters::{Counters, Histogram, TimedHistogram};
use crate::src::logging::metrics::Recorder;
use crate::src::logging::tracing_flags::TracingFlags_gc;
use crate::src::objects::contexts::NativeContext;
use crate::src::tracing::trace_event_no_perfetto::{NamedTrack, Track};
use crate::src::tracing::tracing_category_observer::TracingCategoryObserver;
use crate::src::utils::utils::PrintIsolate;

impl GCTracer_IncrementalInfos {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn op_add_assign(this: *mut Self, delta: TimeDelta) -> *mut Self {
        (*this).steps = (*this).steps.wrapping_add(1);
        TimeDelta::op_add_assign(&raw mut (*this).duration, delta);
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(
            delta.op_cmp((*this).longest_step),
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            (*this).longest_step = delta;
        }
        this
    }
}

impl GCTracer_Scope {
    #[inline(always)]
    pub unsafe fn new_JobDelegate_ptr(
        tracer: *mut GCTracer,
        scope: GCTracer_Scope_ScopeId,
        delegate: *mut JobDelegate,
    ) -> Self {
        Self::new(
            tracer,
            scope,
            if ((**(delegate as *const *const JobDelegate_vtable)).IsJoiningThread)(delegate) {
                thread_kind::kMain
            } else {
                thread_kind::kBackground
            },
        )
    }

    #[inline(always)]
    pub unsafe fn new(tracer: *mut GCTracer, scope: GCTracer_Scope_ScopeId, thread_kind: ThreadKind) -> Self {
        Self { tracer_: tracer, scope_: scope, start_time_: TimeTicks::Now() }
    }

    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) {
        let duration = TimeTicks::Now().base.op_sub_TimeTicks((*this).start_time_);
        GCTracer::AddScopeSample((*this).tracer_, (*this).scope_, duration);
        if (*this).scope_ == Self::MC_INCREMENTAL || (*this).scope_ == Self::MC_INCREMENTAL_START {
            let long_task_stats = Isolate::GetCurrentLongTaskStats((*(*(*this).tracer_).heap_).isolate_);
            let v_1 = TimeDelta::InMicroseconds(&raw const duration);
            (*long_task_stats).gc_full_incremental_wall_clock_duration_us =
                (*long_task_stats).gc_full_incremental_wall_clock_duration_us.wrapping_add(v_1);
        }
    }

    #[inline]
    pub unsafe fn NeedsYoungEpoch(id: GCTracer_Scope_ScopeId) -> bool {
        match id {
            Self::YOUNG_ARRAY_BUFFER_SWEEP => true,
            Self::BACKGROUND_YOUNG_ARRAY_BUFFER_SWEEP => true,
            Self::MINOR_MS_INCREMENTAL_START => true,
            Self::MINOR_MARK_SWEEPER => true,
            Self::MINOR_MS => true,
            Self::MINOR_MS_CLEAR => true,
            Self::MINOR_MS_FINISH => true,
            Self::MINOR_MS_MARK => true,
            Self::MINOR_MS_SWEEP => true,
            Self::MINOR_MS_CLEAR_STRING_TABLE => true,
            Self::MINOR_MS_CLEAR_WEAK_GLOBAL_HANDLES => true,
            Self::MINOR_MS_COMPLETE_SWEEP_ARRAY_BUFFERS => true,
            Self::MINOR_MS_COMPLETE_SWEEPING => true,
            Self::MINOR_MS_MARK_FINISH_INCREMENTAL => true,
            Self::MINOR_MS_MARK_PARALLEL => true,
            Self::MINOR_MS_MARK_INCREMENTAL_SEED => true,
            Self::MINOR_MS_MARK_SEED => true,
            Self::MINOR_MS_MARK_TRACED_HANDLES => true,
            Self::MINOR_MS_MARK_CONSERVATIVE_STACK => true,
            Self::MINOR_MS_MARK_CLOSURE_PARALLEL => true,
            Self::MINOR_MS_MARK_CLOSURE => true,
            Self::MINOR_MS_MARK_EMBEDDER_PROLOGUE => true,
            Self::MINOR_MS_MARK_EMBEDDER_TRACING => true,
            Self::MINOR_MS_MARK_VERIFY => true,
            Self::MINOR_MS_INCREMENTAL_STEP => true,
            Self::MINOR_MS_SWEEP_NEW => true,
            Self::MINOR_MS_SWEEP_NEW_LO => true,
            Self::MINOR_MS_SWEEP_UPDATE_STRING_TABLE => true,
            Self::MINOR_MS_SWEEP_START_JOBS => true,
            Self::MINOR_MS_FINISH_SWEEP_ARRAY_BUFFERS => true,
            Self::MINOR_MS_FINISH_ENSURE_CAPACITY => true,
            Self::MINOR_MS_BACKGROUND_MARKING => true,
            Self::MINOR_MS_BACKGROUND_SWEEPING => true,
            Self::MINOR_MS_BACKGROUND_MARKING_CLOSURE => true,
            Self::SCAVENGER => true,
            Self::SCAVENGER_COMPLETE_SWEEP_ARRAY_BUFFERS => true,
            Self::SCAVENGER_FREE_REMEMBERED_SET => true,
            Self::SCAVENGER_RESIZE_NEW_SPACE => true,
            Self::SCAVENGER_SCAVENGE => true,
            Self::SCAVENGER_SCAVENGE_COLLECT_OLD_TO_NEW_PAGES => true,
            Self::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_IDENTIFY => true,
            Self::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_PROCESS => true,
            Self::SCAVENGER_SCAVENGE_PARALLEL => true,
            Self::SCAVENGER_SCAVENGE_PARALLEL_PHASE => true,
            Self::SCAVENGER_SCAVENGE_PIN_OBJECTS_CONSERVATIVE => true,
            Self::SCAVENGER_SCAVENGE_PIN_OBJECTS_PRECISE => true,
            Self::SCAVENGER_SCAVENGE_ROOTS => true,
            Self::SCAVENGER_SCAVENGE_STACK_ROOTS => true,
            Self::SCAVENGER_SCAVENGE_WEAK => true,
            Self::SCAVENGER_SCAVENGE_FINALIZE => true,
            Self::SCAVENGER_SCAVENGE_RESTORE_AND_QUARANTINE_PINNED => true,
            Self::SCAVENGER_SWEEP_ARRAY_BUFFERS => true,
            Self::SCAVENGER_TRACED_HANDLES_COMPUTE_WEAKNESS_PARALLEL => true,
            Self::SCAVENGER_TRACED_HANDLES_RESET_PARALLEL => true,
            Self::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL => true,
            Self::SCAVENGER_BACKGROUND_QUARANTINED_PAGE_SWEEPING => true,
            Self::SCAVENGER_BACKGROUND_TRACED_HANDLES_RESET_PARALLEL => true,
            Self::SCAVENGER_BACKGROUND_TRACED_HANDLES_COMPUTE_WEAKNESS_PARALLEL => true,
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn IncrementalOffset(id: GCTracer_Scope_ScopeId) -> i32 {
        (id as i32).wrapping_sub(Self::FIRST_INCREMENTAL_SCOPE as i32)
    }
}

impl GCTracer_Event {
    /// Returns true if the event corresponds to a young generation GC.
    #[inline(always)]
    pub unsafe fn IsYoungGenerationEvent(type_: GCTracer_Event_Type) -> bool {
        type_ == gc_tracer_event_type::SCAVENGER
            || type_ == gc_tracer_event_type::MINOR_MARK_SWEEPER
            || type_ == gc_tracer_event_type::INCREMENTAL_MINOR_MARK_SWEEPER
    }
}

impl GCTracer {
    #[inline(always)]
    pub unsafe fn CurrentEpoch(this: *const Self) -> u32 { (*this).epoch_ }

    /// Statistics for background scopes are kept out of the current event and only
    /// copied there via FetchBackgroundCounters(). This method here is thread-safe
    /// but may return out-of-date numbers as it only considers data from the
    /// current Event.
    #[inline(always)]
    pub unsafe fn current_scope(this: *const Self, id: GCTracer_Scope_ScopeId) -> f64 {
        TimeDelta::InMillisecondsF((&raw const (*this).current_.scopes as *const TimeDelta).offset(id as isize))
    }

    #[inline(always)]
    pub unsafe fn incremental_scope(this: *const Self, id: GCTracer_Scope_ScopeId) -> *const GCTracer_IncrementalInfos {
        (&raw const (*this).incremental_scopes_ as *const GCTracer_IncrementalInfos)
            .offset(GCTracer_Scope::IncrementalOffset(id) as isize)
    }

    #[inline(always)]
    pub unsafe fn AddScopeSample(this: *mut Self, id: GCTracer_Scope_ScopeId, duration: TimeDelta) {
        if GCTracer_Scope::FIRST_INCREMENTAL_SCOPE as i32 <= id as i32
            && id as i32 <= GCTracer_Scope::LAST_INCREMENTAL_SCOPE as i32
        {
            GCTracer_IncrementalInfos::op_add_assign(
                (&raw mut (*this).incremental_scopes_ as *mut GCTracer_IncrementalInfos)
                    .offset(GCTracer_Scope::IncrementalOffset(id) as isize),
                duration,
            );
        } else if GCTracer_Scope::FIRST_BACKGROUND_SCOPE as i32 <= id as i32
            && id as i32 <= GCTracer_Scope::LAST_BACKGROUND_SCOPE as i32
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).background_scopes_mutex_));
            TimeDelta::op_add_assign(
                (&raw mut (*this).background_scopes_ as *mut TimeDelta).offset(id as isize),
                duration,
            );
        } else {
            TimeDelta::op_add_assign(
                (&raw mut (*this).current_.scopes as *mut TimeDelta).offset(id as isize),
                duration,
            );
        }
    }
}

pub unsafe fn CountTotalHolesSize(heap: *mut Heap) -> usize {
    let mut holes_size: usize = 0;
    let mut spaces = PagedSpaceIterator::new(heap);
    let mut space = PagedSpaceIterator::Next(&raw mut spaces);
    while !space.is_null() {
        holes_size = holes_size.wrapping_add(
            PagedSpaceBase::Waste(space as *const PagedSpaceBase)
                .wrapping_add(PagedSpaceBase::Available(space as *const PagedSpaceBase)),
        );
        space = PagedSpaceIterator::Next(&raw mut spaces);
    }
    holes_size
}

pub static global_epoch: rt::Global<atomic_u32> = rt::Global::zeroed();

pub unsafe fn next_epoch() -> u32 {
    __Cr___atomic_base_b8bb1::<u32>::fetch_add_u32(
        global_epoch.p() as *mut __Cr___atomic_base_b8bb1<u32>,
        1,
        memory_order_relaxed,
    )
    .wrapping_add(1)
}

pub unsafe fn BoundedAverageSpeed(buffer: *const RingBuffer<BytesAndDuration>) -> __Cr_optional_15d95<f64> {
    let kMinNonEmptySpeedInBytesPerMs: usize = 1;
    let kMaxSpeedInBytesPerMs = GB as usize;
    AverageSpeed(
        buffer,
        BytesAndDuration::new(),
        __Cr_optional_15d95::<TimeDelta>::__Cr_new_nullopt_t_7c9c5(nullopt),
        kMinNonEmptySpeedInBytesPerMs,
        kMaxSpeedInBytesPerMs,
    )
}

pub unsafe fn BoundedThroughput(buffer: *const SmoothedBytesAndDuration) -> f64 {
    let kMaxSpeedInBytesPerMs: f64 = 1073741824.0;
    rt::min(SmoothedBytesAndDuration::GetThroughput(buffer), kMaxSpeedInBytesPerMs)
}

impl GCTracer_Event {
    pub unsafe fn ctor(
        this: *mut Self,
        type_: GCTracer_Event_Type,
        state: GCTracer_Event_State,
        gc_reason: GarbageCollectionReason,
        collector_reason: *const i8,
        priority: Isolate_Priority,
    ) {
        (*this).type_ = type_;
        (*this).state = state;
        (*this).gc_reason = gc_reason;
        (*this).incremental_marking_reason = garbage_collection_reason::kUnknown;
        (*this).collector_reason = collector_reason;
        (*this).priority = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(priority);
        (*this).start_time = TimeTicks::new();
        (*this).end_time = TimeTicks::new();
        (*this).reduce_memory = false;
        (*this).gc_with_stack = false;
        (*this).is_loading = false;
        (*this).is_input_handling = false;
        (*this).start_object_size = 0;
        (*this).end_object_size = 0;
        (*this).start_memory_size = 0;
        (*this).end_memory_size = 0;
        (*this).old_generation_consumed_baseline = 0;
        (*this).old_generation_consumed_limit = 0;
        (*this).old_generation_consumed_current = 0;
        (*this).max_old_generation_memory = 0;
        (*this).global_consumed_baseline = 0;
        (*this).global_consumed_limit = 0;
        (*this).global_consumed_current = 0;
        (*this).max_global_memory = 0;
        (*this).external_memory_bytes = 0;
        (*this).start_holes_size = 0;
        (*this).end_holes_size = 0;
        (*this).start_old_generation_consumed_size = 0;
        (*this).end_old_generation_consumed_size = 0;
        (*this).start_global_consumed_size = 0;
        (*this).end_global_consumed_size = 0;
        (*this).young_object_size = 0;
        (*this).survived_young_object_size = 0;
        (*this).incremental_marking_bytes = 0;
        (*this).found_js_global_proxies = 0;
        (*this).concurrency_estimate = 1;
        (*this).incremental_marking_duration = TimeDelta::new();
        (*this).incremental_marking_start_time = TimeTicks::new();
        (*this).start_atomic_pause_time = TimeTicks::new();
        (*this).end_atomic_pause_time = TimeTicks::new();
        rt::construct_array(&raw mut (*this).scopes as *mut TimeDelta, rt::len(&raw const (*this).scopes), |e_1| {
            *e_1 = TimeDelta::new()
        });
        rt::construct_array(
            &raw mut (*this).incremental_scopes as *mut GCTracer_IncrementalInfos,
            rt::len(&raw const (*this).incremental_scopes),
            |e_2| *e_2 = GCTracer_IncrementalInfos::new(),
        );
    }
}

pub unsafe fn ToString(type_: GCTracer_Event_Type, short_name: bool) -> *const i8 {
    match type_ {
        gc_tracer_event_type::SCAVENGER => return if short_name { c"s".as_ptr() } else { c"Scavenge".as_ptr() },
        gc_tracer_event_type::MARK_COMPACTOR => {
            return if short_name { c"mc".as_ptr() } else { c"Mark-Compact".as_ptr() };
        }
        gc_tracer_event_type::INCREMENTAL_MARK_COMPACTOR => {
            return if short_name { c"mc".as_ptr() } else { c"Incremental Mark-Compact".as_ptr() };
        }
        gc_tracer_event_type::MINOR_MARK_SWEEPER => {
            return if short_name { c"mms".as_ptr() } else { c"Minor Mark-Sweep".as_ptr() };
        }
        gc_tracer_event_type::INCREMENTAL_MINOR_MARK_SWEEPER => {
            return if short_name { c"mms".as_ptr() } else { c"Incremental Minor Mark-Sweep".as_ptr() };
        }
        gc_tracer_event_type::START => return if short_name { c"st".as_ptr() } else { c"Start".as_ptr() },
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl GCTracer_RecordGCPhasesInfo {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, collector: GarbageCollector, reason: GarbageCollectionReason) {
        if Heap::IsYoungGenerationCollector(collector) {
            (*this).type_timer_ = std::ptr::null_mut::<TimedHistogram>();
            (*this).type_priority_timer_ = std::ptr::null_mut::<TimedHistogram>();
            if !(*v8_flags.p()).minor_ms.to_bool() {
                (*this).mode_ = gc_tracer_record_gc_phases_info_mode::Scavenger;
                (*this).trace_event_name_ = c"V8.GCScavenger".as_ptr();
            } else {
                (*this).mode_ = gc_tracer_record_gc_phases_info_mode::None_;
                (*this).trace_event_name_ = c"V8.GCMinorMS".as_ptr();
            }
        } else {
            let counters = Isolate::counters(Heap::isolate(heap));
            let in_background = Isolate::is_backgrounded(Heap::isolate(heap));
            let is_incremental = !IncrementalMarking::IsStopped(Heap::incremental_marking(heap));
            (*this).mode_ = gc_tracer_record_gc_phases_info_mode::None_;
            // The following block selects histogram counters to emit. The trace event
            // name should be changed when metrics are updated.
            //
            // Memory reducing GCs take priority over memory measurement GCs. They can
            // happen at the same time when measuring memory is folded into a memory
            // reducing GC.
            if is_incremental {
                if Heap::ShouldReduceMemory(heap) {
                    (*this).type_timer_ = Counters::gc_finalize_incremental_memory_reducing(counters);
                    (*this).type_priority_timer_ = if in_background {
                        Counters::gc_finalize_incremental_memory_reducing_background(counters)
                    } else {
                        Counters::gc_finalize_incremental_memory_reducing_foreground(counters)
                    };
                    (*this).trace_event_name_ = c"V8.GCFinalizeMCReduceMemory".as_ptr();
                } else if reason == garbage_collection_reason::kMeasureMemory {
                    (*this).type_timer_ = Counters::gc_finalize_incremental_memory_measure(counters);
                    (*this).type_priority_timer_ = if in_background {
                        Counters::gc_finalize_incremental_memory_measure_background(counters)
                    } else {
                        Counters::gc_finalize_incremental_memory_measure_foreground(counters)
                    };
                    (*this).trace_event_name_ = c"V8.GCFinalizeMCMeasureMemory".as_ptr();
                } else {
                    (*this).type_timer_ = Counters::gc_finalize_incremental_regular(counters);
                    (*this).type_priority_timer_ = if in_background {
                        Counters::gc_finalize_incremental_regular_background(counters)
                    } else {
                        Counters::gc_finalize_incremental_regular_foreground(counters)
                    };
                    (*this).trace_event_name_ = c"V8.GCFinalizeMC".as_ptr();
                    (*this).mode_ = gc_tracer_record_gc_phases_info_mode::Finalize;
                }
            } else {
                (*this).trace_event_name_ = c"V8.GCCompactor".as_ptr();
                if Heap::ShouldReduceMemory(heap) {
                    (*this).type_timer_ = Counters::gc_finalize_non_incremental_memory_reducing(counters);
                    (*this).type_priority_timer_ = if in_background {
                        Counters::gc_finalize_non_incremental_memory_reducing_background(counters)
                    } else {
                        Counters::gc_finalize_non_incremental_memory_reducing_foreground(counters)
                    };
                } else if reason == garbage_collection_reason::kMeasureMemory {
                    (*this).type_timer_ = Counters::gc_finalize_non_incremental_memory_measure(counters);
                    (*this).type_priority_timer_ = if in_background {
                        Counters::gc_finalize_non_incremental_memory_measure_background(counters)
                    } else {
                        Counters::gc_finalize_non_incremental_memory_measure_foreground(counters)
                    };
                } else {
                    (*this).type_timer_ = Counters::gc_finalize_non_incremental_regular(counters);
                    (*this).type_priority_timer_ = if in_background {
                        Counters::gc_finalize_non_incremental_regular_background(counters)
                    } else {
                        Counters::gc_finalize_non_incremental_regular_foreground(counters)
                    };
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracer_NamedTracks {
    pub parent_track: NamedTrack,
    pub phase_track: NamedTrack,
    pub state_track: NamedTrack,
    pub priority_track: NamedTrack,
}

impl GCTracer_NamedTracks {
    #[inline]
    pub unsafe fn new(parent: NamedTrack) -> Self {
        let this = Self {
            parent_track: parent,
            phase_track: rt::room!(NamedTrack),
            state_track: rt::room!(NamedTrack),
            priority_track: rt::room!(NamedTrack),
        };
        _ = NamedTrack::new::<*const i8>(c"GCPhase".as_ptr(), 0, Track { _empty: 0 });
        _ = NamedTrack::new::<*const i8>(c"GCState".as_ptr(), 0, Track { _empty: 0 });
        _ = NamedTrack::new::<*const i8>(c"Priority".as_ptr(), 0, Track { _empty: 0 });
        this
    }
}

impl GCTracer {
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        startup_time: TimeTicks,
        initial_gc_reason: GarbageCollectionReason,
    ) {
        (*this).heap_ = heap;
        GCTracer_Event::ctor(
            &raw mut (*this).current_,
            gc_tracer_event_type::START,
            gc_tracer_event_state::NOT_RUNNING,
            initial_gc_reason,
            std::ptr::null::<i8>(),
            Isolate::priority(Heap::isolate((*this).heap_)),
        );
        (*this).previous_ = (*this).current_;
        (*this).start_of_observable_pause_ = __Cr_optional_15d95::<TimeTicks>::__Cr_new_0c043();
        (*this).epoch_ = 0;
        (*this).recorded_major_incremental_marking_speed_ = 0.0;
        (*this).average_time_to_incremental_marking_task_ = __Cr_optional_15d95::<TimeDelta>::__Cr_new_0c043();
        (*this).last_marking_start_time_for_code_flushing_ = __Cr_optional_15d95::<TimeTicks>::__Cr_new_0c043();
        (*this).code_flushing_increase_s_ = 0;
        rt::construct_array(
            &raw mut (*this).incremental_scopes_ as *mut GCTracer_IncrementalInfos,
            rt::len(&raw const (*this).incremental_scopes_),
            |e_1| *e_1 = GCTracer_IncrementalInfos::new(),
        );
        (*this).allocation_time_ = startup_time;
        (*this).new_space_allocation_counter_bytes_ = 0;
        (*this).old_generation_allocation_counter_bytes_ = 0;
        (*this).embedder_allocation_counter_bytes_ = 0;
        (*this).external_allocation_counter_bytes_ = 0;
        (*this).combined_mark_compact_speed_cache_ = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
        (*this).average_mutator_duration_ = 0.0;
        (*this).average_mark_compact_duration_ = 0.0;
        (*this).current_mark_compact_mutator_utilization_ = 1.0;
        (*this).previous_mark_compact_end_time_ = startup_time;
        (*this).total_duration_since_last_mark_compact_ = TimeDelta::new();
        RingBuffer::<BytesAndDuration>::ctor(&raw mut (*this).recorded_compactions_);
        RingBuffer::<BytesAndDuration>::ctor(&raw mut (*this).recorded_incremental_mark_compacts_);
        RingBuffer::<BytesAndDuration>::ctor(&raw mut (*this).recorded_mark_compacts_);
        RingBuffer::<BytesAndDuration>::ctor(&raw mut (*this).recorded_major_totals_);
        RingBuffer::<BytesAndDuration>::ctor(&raw mut (*this).recorded_embedder_marking_);
        (*this).new_generation_allocations_ = SmoothedBytesAndDuration::new(
            Self::kSmoothedAllocationSpeedIncreaseDecayRate,
            Self::kSmoothedAllocationSpeedDeclineDecayRate,
        );
        (*this).old_generation_allocations_ = SmoothedBytesAndDuration::new(
            Self::kSmoothedAllocationSpeedIncreaseDecayRate,
            Self::kSmoothedAllocationSpeedDeclineDecayRate,
        );
        (*this).embedder_generation_allocations_ = SmoothedBytesAndDuration::new(
            Self::kSmoothedAllocationSpeedIncreaseDecayRate,
            Self::kSmoothedAllocationSpeedDeclineDecayRate,
        );
        (*this).external_allocations_ = SmoothedBytesAndDuration::new(
            Self::kSmoothedAllocationSpeedIncreaseDecayRate,
            Self::kSmoothedAllocationSpeedDeclineDecayRate,
        );
        RingBuffer::<BytesAndDuration>::ctor(&raw mut (*this).recorded_minor_gc_per_thread_);
        RingBuffer::<BytesAndDuration>::ctor(&raw mut (*this).recorded_minor_gc_atomic_pause_);
        (*this).recorded_survival_ratios_ = RingBuffer::<f64>::new();
        (*this).notified_full_sweeping_completed_ = false;
        (*this).notified_full_cppgc_completed_ = false;
        (*this).full_cppgc_completed_during_minor_gc_ = false;
        (*this).notified_young_sweeping_completed_ = false;
        (*this).notified_young_cppgc_completed_ = false;
        (*this).notified_young_cppgc_running_ = false;
        (*this).young_gc_during_full_gc_sweeping_ = false;
        (*this).incremental_mark_batched_events_ =
            GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalMark>::new();
        (*this).incremental_sweep_batched_events_ =
            GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalSweep>::new();
        Mutex::ctor(&raw mut (*this).background_scopes_mutex_);
        rt::construct_array(
            &raw mut (*this).background_scopes_ as *mut TimeDelta,
            rt::len(&raw const (*this).background_scopes_),
            |e_2| *e_2 = TimeDelta::new(),
        );
        (*this).named_tracks_ =
            make_unique_T_712::<GCTracer_NamedTracks>(GCTracer_NamedTracks::new(*Heap::tracing_track(heap)));
        // All accesses to incremental_marking_scope assume that incremental marking
        // scopes come first.
        const { assert!(0 == GCTracer_Scope::FIRST_INCREMENTAL_SCOPE as i32) };
        // We assume that MC_INCREMENTAL is the first scope so that we can properly
        // map it to RuntimeCallStats.
        const { assert!(0 == GCTracer_Scope::MC_INCREMENTAL as i32) };
        // Starting a new cycle will make the current event the previous event.
        // Setting the current end time here allows us to refer back to a previous
        // event's end time to compute time spent in mutator.
        (*this).current_.end_time = (*this).previous_mark_compact_end_time_;
    }

    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_NamedTracks::__Cr_dtor_e449d(&raw mut (*this).named_tracks_);
        Mutex::dtor(&raw mut (*this).background_scopes_mutex_);
        GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalSweep>::dtor(
            &raw mut (*this).incremental_sweep_batched_events_,
        );
        GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalMark>::dtor(
            &raw mut (*this).incremental_mark_batched_events_,
        );
    }

    pub unsafe fn ResetForTesting(this: *mut Self) {
        let heap = (*this).heap_;
        Self::dtor(this);
        Self::ctor(this, heap, TimeTicks::Now(), garbage_collection_reason::kTesting);
    }

    /// Start and stop an observable pause.
    pub unsafe fn StartObservablePause(this: *mut Self, mut time: TimeTicks) {
        __Cr_optional_15d95::<TimeTicks>::__Cr_emplace_T_467_7cb11(
            &raw mut (*this).start_of_observable_pause_,
            &raw mut time,
        );
    }

    /// Update the current event if it precedes the start of the observable pause.
    pub unsafe fn UpdateCurrentEvent(this: *mut Self, gc_reason: GarbageCollectionReason, collector_reason: *const i8) {
        // For incremental marking, the event has already been created and we just
        // need to update a few fields.
        (*this).current_.gc_reason = gc_reason;
        (*this).current_.collector_reason = collector_reason;
        // TODO(chromium:1154636): The start_time of the current event contains
        // currently the start time of the observable pause. This should be
        // reconsidered.
        (*this).current_.start_time =
            *__Cr_optional_15d95::<TimeTicks>::__Cr_value_f7c19(&raw mut (*this).start_of_observable_pause_);
        (*this).current_.reduce_memory = Heap::ShouldReduceMemory((*this).heap_);
    }

    /// Start and stop a GC cycle (collecting data and reporting results).
    pub unsafe fn StartCycle(
        this: *mut Self,
        collector: GarbageCollector,
        gc_reason: GarbageCollectionReason,
        collector_reason: *const i8,
        marking: GCTracer_MarkingType,
    ) {
        // We cannot start a new cycle while there's another one in its atomic pause.
        // We cannot start a new cycle while a young generation GC cycle has
        // already interrupted a full GC cycle.
        (*this).young_gc_during_full_gc_sweeping_ = (*this).current_.state != gc_tracer_event_state::NOT_RUNNING;
        rt::check!(
            !(*this).young_gc_during_full_gc_sweeping_ || (*this).current_.state == gc_tracer_event_state::SWEEPING,
            V8_Fatal,
            c"young_gc_during_full_gc_sweeping_ implies current_.state == Event::State::SWEEPING"
        );
        if (*this).young_gc_during_full_gc_sweeping_ {
            // The cases for interruption are: Scavenger, MinorMS interrupting sweeping.
            // In both cases we are fine with fetching background counters now and
            // fixing them up later in StopAtomicPause().
            Self::FetchBackgroundCounters(this);
        }
        let mut type_: GCTracer_Event_Type = 0;
        match collector {
            garbage_collector::SCAVENGER => {
                type_ = gc_tracer_event_type::SCAVENGER;
            }
            garbage_collector::MINOR_MARK_SWEEPER => {
                type_ = if marking == gc_tracer_marking_type::kIncremental {
                    gc_tracer_event_type::INCREMENTAL_MINOR_MARK_SWEEPER
                } else {
                    gc_tracer_event_type::MINOR_MARK_SWEEPER
                };
            }
            garbage_collector::MARK_COMPACTOR => {
                type_ = if marking == gc_tracer_marking_type::kIncremental {
                    gc_tracer_event_type::INCREMENTAL_MARK_COMPACTOR
                } else {
                    gc_tracer_event_type::MARK_COMPACTOR
                };
            }
            _ => {}
        }
        (*this).previous_ = (*this).current_;
        {
            rt::local!(t_1, GCTracer_Event);
            GCTracer_Event::ctor(
                t_1,
                type_,
                gc_tracer_event_state::MARKING,
                gc_reason,
                collector_reason,
                Isolate::priority(Heap::isolate((*this).heap_)),
            );
            (*this).current_ = *t_1;
        }
        match marking {
            gc_tracer_marking_type::kAtomic => {
                // TODO(chromium:1154636): The start_time of the current event contains
                // currently the start time of the observable pause. This should be
                // reconsidered.
                (*this).current_.start_time =
                    *__Cr_optional_15d95::<TimeTicks>::__Cr_value_f7c19(&raw mut (*this).start_of_observable_pause_);
                (*this).current_.reduce_memory = Heap::ShouldReduceMemory((*this).heap_);
            }
            gc_tracer_marking_type::kIncremental => {
                // The current event will be updated later.
                (*this).current_.incremental_marking_reason = gc_reason;
            }
            _ => {}
        }
        (*this).current_.is_loading = Heap::IsLoading((*this).heap_);
        (*this).current_.is_input_handling = Heap::IsInputHandling((*this).heap_);
        (*this).current_.growing_mode = Heap::CurrentHeapGrowingMode((*this).heap_);
        if collector == garbage_collector::MARK_COMPACTOR {
            (*this).current_.old_generation_consumed_baseline =
                HeapLimits::OldGenerationConsumedBytesAtLastGC(Heap::limits((*this).heap_));
            (*this).current_.old_generation_consumed_current = Heap::OldGenerationConsumedBytes((*this).heap_);
            (*this).current_.old_generation_consumed_limit =
                HeapLimits::old_generation_allocation_limit(Heap::limits((*this).heap_));
            (*this).current_.max_old_generation_memory =
                HeapLimits::max_old_generation_size(Heap::limits((*this).heap_));
            (*this).current_.global_consumed_baseline =
                HeapLimits::GlobalConsumedBytesAtLastGC(Heap::limits((*this).heap_));
            (*this).current_.global_consumed_current = Heap::GlobalConsumedBytes((*this).heap_);
            (*this).current_.global_consumed_limit = HeapLimits::global_allocation_limit(Heap::limits((*this).heap_));
            (*this).current_.max_global_memory = HeapLimits::max_global_memory_size(Heap::limits((*this).heap_));
            (*this).current_.external_memory_bytes = Heap::external_memory((*this).heap_);
        }
        (*this).epoch_ = next_epoch();
    }

    /// Start and stop a cycle's atomic pause.
    pub unsafe fn StartAtomicPause(this: *mut Self) { (*this).current_.state = gc_tracer_event_state::ATOMIC; }

    pub unsafe fn StartInSafepoint(this: *mut Self, time: TimeTicks) {
        Self::SampleAllocation(
            this,
            (*this).current_.start_time,
            Heap::NewSpaceAllocationCounter((*this).heap_),
            Heap::OldGenerationAllocationCounter((*this).heap_),
            Heap::EmbedderAllocationCounter((*this).heap_),
            Heap::ExternalAllocationCounter((*this).heap_),
        );
        (*this).current_.start_object_size = Heap::SizeOfObjects((*this).heap_);
        (*this).current_.start_memory_size = MemoryAllocator::Size(Heap::memory_allocator((*this).heap_));
        (*this).current_.start_holes_size = CountTotalHolesSize((*this).heap_);
        (*this).current_.start_old_generation_consumed_size = Heap::OldGenerationConsumedBytes((*this).heap_);
        (*this).current_.start_global_consumed_size = Heap::GlobalConsumedBytes((*this).heap_);
        let new_space_size: usize = if !Heap::new_space((*this).heap_).is_null() {
            let this_1 = Heap::new_space((*this).heap_) as *const BaseSpace;
            ((**(this_1 as *const *const BaseSpace_vtable)).Size)(this_1)
        } else {
            0
        };
        let new_lo_space_size: usize = if !Heap::new_lo_space((*this).heap_).is_null() {
            let this_2 = Heap::new_lo_space((*this).heap_) as *const LargeObjectSpace;
            LargeObjectSpace::SizeOfObjects(this_2)
        } else {
            0
        };
        (*this).current_.young_object_size = new_space_size.wrapping_add(new_lo_space_size);
        (*this).current_.gc_with_stack = Heap::IsGCWithStack((*this).heap_);
        (*this).current_.start_atomic_pause_time = time;
    }

    pub unsafe fn StopInSafepoint(this: *mut Self, time: TimeTicks) {
        (*this).current_.end_object_size = Heap::SizeOfObjects((*this).heap_);
        (*this).current_.end_memory_size = MemoryAllocator::Size(Heap::memory_allocator((*this).heap_));
        (*this).current_.end_holes_size = CountTotalHolesSize((*this).heap_);
        (*this).current_.end_old_generation_consumed_size = Heap::OldGenerationConsumedBytes((*this).heap_);
        (*this).current_.end_global_consumed_size = Heap::GlobalConsumedBytes((*this).heap_);
        (*this).current_.survived_young_object_size = Heap::SurvivedYoungObjectSize((*this).heap_);
        (*this).current_.end_atomic_pause_time = time;
        // Do not include the GC pause for calculating the allocation rate. GC pause
        // with heap verification can decrease the allocation rate significantly.
        (*this).allocation_time_ = time;
        if (*v8_flags.p()).memory_balancer.to_bool() {
            Self::UpdateMemoryBalancerGCSpeed(this);
        }
    }

    pub unsafe fn StopObservablePause(this: *mut Self, collector: GarbageCollector, time: TimeTicks) {
        __Cr___optional_destruct_base_48189::<TimeTicks>::reset(
            &raw mut (*this).start_of_observable_pause_.base.base.base.base.base.base,
        );
        // TODO(chromium:1154636): The end_time of the current event contains
        // currently the end time of the observable pause. This should be
        // reconsidered.
        (*this).current_.end_time = time;
        Self::FetchBackgroundCounters(this);
        let duration = (*this).current_.end_time.base.op_sub_TimeTicks((*this).current_.start_time);
        let long_task_stats = Isolate::GetCurrentLongTaskStats(Heap::isolate((*this).heap_));
        let is_young = Heap::IsYoungGenerationCollector(collector);
        if is_young {
            RingBuffer::<BytesAndDuration>::Push_BytesAndDuration_ref(
                &raw mut (*this).recorded_minor_gc_atomic_pause_,
                &BytesAndDuration::new_usize((*this).current_.survived_young_object_size, duration),
            );
            let v_1 = TimeDelta::InMicroseconds(&raw const duration);
            (*long_task_stats).gc_young_wall_clock_duration_us =
                (*long_task_stats).gc_young_wall_clock_duration_us.wrapping_add(v_1);
        } else {
            if (*this).current_.type_ == gc_tracer_event_type::INCREMENTAL_MARK_COMPACTOR {
                Self::RecordIncrementalMarkingSpeed(
                    this,
                    (*this).current_.incremental_marking_bytes,
                    (*this).current_.incremental_marking_duration,
                );
                RingBuffer::<BytesAndDuration>::Push_BytesAndDuration_ref(
                    &raw mut (*this).recorded_incremental_mark_compacts_,
                    &BytesAndDuration::new_usize((*this).current_.end_object_size, duration),
                );
                for i in 0..GCTracer_Scope::NUMBER_OF_INCREMENTAL_SCOPES as i32 {
                    *(&raw mut (*this).current_.incremental_scopes as *mut GCTracer_IncrementalInfos)
                        .offset(i as isize) =
                        *(&raw mut (*this).incremental_scopes_ as *mut GCTracer_IncrementalInfos).offset(i as isize);
                    *(&raw mut (*this).current_.scopes as *mut TimeDelta).offset(i as isize) =
                        (*(&raw mut (*this).incremental_scopes_ as *mut GCTracer_IncrementalInfos).offset(i as isize))
                            .duration;
                }
            } else {
                RingBuffer::<BytesAndDuration>::Push_BytesAndDuration_ref(
                    &raw mut (*this).recorded_mark_compacts_,
                    &BytesAndDuration::new_usize((*this).current_.end_object_size, duration),
                );
            }
            Self::RecordGCSumCounters(this);
            __Cr_optional_15d95::<f64>::op_assign_nullopt_t(
                &raw mut (*this).combined_mark_compact_speed_cache_,
                nullopt,
            );
            let v_2 = TimeDelta::InMicroseconds(&raw const duration);
            (*long_task_stats).gc_full_atomic_wall_clock_duration_us =
                (*long_task_stats).gc_full_atomic_wall_clock_duration_us.wrapping_add(v_2);
            Self::RecordMutatorUtilization(
                this,
                (*this).current_.end_time,
                duration.op_add((*this).current_.incremental_marking_duration),
            );
        }
        Heap::UpdateTotalGCTime((*this).heap_, duration);
        if Heap::is_gc_tracing_category_enabled((*this).heap_) {
            Self::PrintNVP(this);
        } else {
            if (*v8_flags.p()).trace_gc_ignore_scavenger.to_bool() && is_young {
                return;
            }
            if (*v8_flags.p()).trace_gc_nvp.to_bool() {
                Self::PrintNVP(this);
            } else {
                Self::Print(this);
            }
        }
        // Reset here because Print() still uses these scopes.
        if (*this).current_.type_ == gc_tracer_event_type::INCREMENTAL_MARK_COMPACTOR {
            for i in 0..GCTracer_Scope::NUMBER_OF_INCREMENTAL_SCOPES as i32 {
                rt::new_at(
                    (&raw mut (*this).incremental_scopes_ as *mut GCTracer_IncrementalInfos).offset(i as isize),
                    GCTracer_IncrementalInfos::new(),
                );
            }
        }
        if (*v8_flags.p()).trace_gc.to_bool() {
            Heap::PrintShortHeapStatistics((*this).heap_);
        }
        if (<__Cr___atomic_base_65f19<u32>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*TracingFlags_gc.p()).base.base,
            memory_order_relaxed,
        ) & TracingCategoryObserver::ENABLED_BY_TRACING)
            != 0
        {
            rt::local!(heap_stats, stringstream);
            stringstream::ctor(heap_stats);
            let _heap_stats = rt::guard(heap_stats);
            Heap::DumpJSONHeapStatistics((*this).heap_, heap_stats);
        }
    }

    pub unsafe fn UpdateMemoryBalancerGCSpeed(this: *mut Self) {
        let major_gc_bytes = (*this).current_.start_object_size;
        let atomic_pause_duration =
            (*this).current_.end_atomic_pause_time.base.op_sub_TimeTicks((*this).current_.start_atomic_pause_time);
        let blocked_time_taken = atomic_pause_duration.op_add((*this).current_.incremental_marking_duration);
        let concurrent_gc_time: TimeDelta = {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).background_scopes_mutex_));
            (*this).background_scopes_[150]
                .op_add((*this).background_scopes_[151])
                .op_add((*this).background_scopes_[152])
                .op_add((*this).background_scopes_[153])
        };
        let major_gc_duration = blocked_time_taken.op_add(concurrent_gc_time);
        let major_allocation_duration = (*this)
            .current_
            .end_atomic_pause_time
            .base
            .op_sub_TimeTicks((*this).previous_mark_compact_end_time_)
            .op_sub(blocked_time_taken);
        let _cmp = CmpGEImpl_TimeDelta_ref_TimeDelta_ref(major_allocation_duration, TimeDelta::new());
        rt::check!(_cmp, V8_Fatal, c"major_allocation_duration >= base::TimeDelta()");
        MemoryBalancer::UpdateGCSpeed((*(*this).heap_).mb_.op_arrow(), major_gc_bytes, major_gc_duration);
    }

    pub unsafe fn StopAtomicPause(this: *mut Self) { (*this).current_.state = gc_tracer_event_state::SWEEPING; }
}

/// Estimate of young generation wall time across all threads up to and including
/// the atomic pause.
#[inline]
pub unsafe fn YoungGenerationWallTime(event: *const GCTracer_Event) -> TimeDelta {
    // Scavenger events.
    // Minor MS events.
    (*event).scopes[119].op_add((*event).scopes[158]).op_add((*event).scopes[91]).op_add((*event).scopes[155])
}

impl GCTracer {
    pub unsafe fn StopCycle(this: *mut Self, collector: GarbageCollector) {
        (*this).current_.state = gc_tracer_event_state::NOT_RUNNING;
        Self::FetchBackgroundCounters(this);
        if Heap::IsYoungGenerationCollector(collector) {
            Self::ReportYoungCycleToRecorder(this);
            let per_thread_wall_time = YoungGenerationWallTime(&raw const (*this).current_)
                .op_div((*this).current_.concurrency_estimate as isize);
            RingBuffer::<BytesAndDuration>::Push_BytesAndDuration_ref(
                &raw mut (*this).recorded_minor_gc_per_thread_,
                &BytesAndDuration::new_usize((*this).current_.survived_young_object_size, per_thread_wall_time),
            );
            // If a young generation GC interrupted an unfinished full GC cycle, restore
            // the event corresponding to the full GC cycle.
            if (*this).young_gc_during_full_gc_sweeping_ {
                // Sweeping for full GC could have occurred during the young GC. Copy over
                // any sweeping scope values to the previous_ event. The full GC sweeping
                // scopes are never reported by young cycles.
                TimeDelta::op_add_assign(&raw mut (*this).previous_.scopes[26], (*this).current_.scopes[26]);
                TimeDelta::op_add_assign(&raw mut (*this).previous_.scopes[153], (*this).current_.scopes[153]);
                __Cr_swap_T_T_41_4e003::<GCTracer_Event>(&raw mut (*this).current_, &raw mut (*this).previous_);
                (*this).young_gc_during_full_gc_sweeping_ = false;
            }
        } else {
            Self::ReportFullCycleToRecorder(this);
            Histogram::AddSample(
                Counters::mark_compact_reason(Isolate::counters(Heap::isolate((*this).heap_))),
                (*this).current_.gc_reason,
            );
            if (*v8_flags.p()).trace_gc_freelists.to_bool() {
                PrintIsolate(
                    Heap::isolate((*this).heap_) as *mut rt::c_void,
                    c"FreeLists statistics before collection:\n".as_ptr(),
                    rt::va!(),
                );
                Heap::PrintFreeListsStats((*this).heap_);
            }
        }
    }

    pub unsafe fn StopFullCycleIfFinished(this: *mut Self) {
        if (*this).current_.state != gc_tracer_event_state::SWEEPING {
            return;
        }
        if !(*this).notified_full_sweeping_completed_ {
            return;
        }
        if !(*this).notified_full_cppgc_completed_ {
            return;
        }
        Self::StopCycle(this, garbage_collector::MARK_COMPACTOR);
        (*this).notified_full_sweeping_completed_ = false;
        (*this).notified_full_cppgc_completed_ = false;
        (*this).full_cppgc_completed_during_minor_gc_ = false;
    }

    pub unsafe fn StopYoungCycleIfFinished(this: *mut Self) {
        if (*this).current_.state != gc_tracer_event_state::SWEEPING {
            return;
        }
        if !(*this).notified_young_sweeping_completed_ {
            return;
        }
        // Check if young cppgc was scheduled but hasn't completed yet.
        if (*this).notified_young_cppgc_running_ && !(*this).notified_young_cppgc_completed_ {
            return;
        }
        let was_young_gc_during_full_gc_sweeping_ = (*this).young_gc_during_full_gc_sweeping_;
        Self::StopCycle(
            this,
            if (*this).current_.type_ == gc_tracer_event_type::SCAVENGER {
                garbage_collector::SCAVENGER
            } else {
                garbage_collector::MINOR_MARK_SWEEPER
            },
        );
        (*this).notified_young_sweeping_completed_ = false;
        (*this).notified_young_cppgc_running_ = false;
        (*this).notified_young_cppgc_completed_ = false;
        if was_young_gc_during_full_gc_sweeping_ {
            // Check if the full gc cycle is ready to be stopped.
            Self::StopFullCycleIfFinished(this);
        }
    }

    /// Notify the GC tracer that full/young sweeping is completed. A cycle cannot
    /// be stopped until sweeping is completed and `StopCycle` would bail out if
    /// `Notify*SweepingCompleted` is not called before. These methods also call
    /// `StopCycle` if all other conditions are also met (e.g. Oilpan sweeping is
    /// also completed).
    pub unsafe fn NotifyFullSweepingCompletedAndStopCycleIfFinished(this: *mut Self) {
        // Notifying twice that V8 sweeping is finished for the same cycle is possible
        // only if Oilpan sweeping is still in progress.
        if GCTracer_Event::IsYoungGenerationEvent((*this).current_.type_) {
            let was_young_gc_during_full_gc_sweeping = (*this).young_gc_during_full_gc_sweeping_;
            let was_full_sweeping_notified = (*this).notified_full_sweeping_completed_;
            Self::NotifyYoungSweepingCompletedAndStopCycleIfFinished(this);
            // NotifyYoungSweepingCompletedAndStopCycleIfFinished checks if the full
            // cycle needs to be stopped as well. If full sweeping was already notified,
            // nothing more needs to be done here.
            if !was_young_gc_during_full_gc_sweeping || was_full_sweeping_notified {
                return;
            }
        }
        // Sweeping finalization can also be triggered from inside a full GC cycle's
        // atomic pause.
        // Stop a full GC cycle only when both v8 and cppgc GCs have finished
        // sweeping. This method is invoked by v8.
        if (*v8_flags.p()).trace_gc_freelists.to_bool() {
            PrintIsolate(
                Heap::isolate((*this).heap_) as *mut rt::c_void,
                c"FreeLists statistics after sweeping completed:\n".as_ptr(),
                rt::va!(),
            );
            Heap::PrintFreeListsStats((*this).heap_);
        }
        (*this).notified_full_sweeping_completed_ = true;
        Self::StopFullCycleIfFinished(this);
    }

    /// Marks young sweeping as complete but doesn't try to call `StopCycle` even
    /// if possible.
    pub unsafe fn NotifyYoungSweepingCompleted(this: *mut Self) {
        if FlagValues::verify_heap.to_bool() || FlagValues::code_stats.to_bool() {
            // If heap verification or code stats are enabled, sweeping finalization can
            // also be triggered from inside a full GC cycle's atomic pause.
        }
        (*this).notified_young_sweeping_completed_ = true;
    }

    pub unsafe fn NotifyYoungSweepingCompletedAndStopCycleIfFinished(this: *mut Self) {
        if !GCTracer_Event::IsYoungGenerationEvent((*this).current_.type_) {
            return;
        }
        Self::NotifyYoungSweepingCompleted(this);
        Self::StopYoungCycleIfFinished(this);
    }

    pub unsafe fn NotifyFullCppGCCompleted(this: *mut Self) {
        // Stop a full GC cycle only when both v8 and cppgc GCs have finished
        // sweeping. This method is invoked by cppgc.
        CppHeap::GetMetricRecorder(CppHeap::From(Heap::cpp_heap((*this).heap_)));
        (*this).notified_full_cppgc_completed_ = true;
        // Cppgc sweeping may finalize during MinorMS sweeping. In that case, delay
        // stopping the cycle until the nested MinorMS cycle is stopped.
        if GCTracer_Event::IsYoungGenerationEvent((*this).current_.type_) {
            (*this).full_cppgc_completed_during_minor_gc_ = true;
            return;
        }
        Self::StopFullCycleIfFinished(this);
    }

    pub unsafe fn NotifyYoungCppGCCompleted(this: *mut Self) {
        // Stop a young GC cycle only when both v8 and cppgc GCs have finished
        // sweeping. This method is invoked by cppgc.
        CppHeap::GetMetricRecorder(CppHeap::From(Heap::cpp_heap((*this).heap_)));
        (*this).notified_young_cppgc_completed_ = true;
        Self::StopYoungCycleIfFinished(this);
    }

    pub unsafe fn NotifyYoungCppGCRunning(this: *mut Self) { (*this).notified_young_cppgc_running_ = true; }

    /// Sample and accumulate bytes allocated since the last GC.
    pub unsafe fn SampleAllocation(
        this: *mut Self,
        current: TimeTicks,
        new_space_counter_bytes: usize,
        old_generation_counter_bytes: usize,
        embedder_counter_bytes: usize,
        external_counter_bytes: usize,
    ) {
        // Ideally counters are monotonically increasing, but in practise this
        // isn't always true and we observe small decrease between GC cycles, leading
        // to negative delta.
        let new_space_allocated_bytes = new_space_counter_bytes
            .max((*this).new_space_allocation_counter_bytes_)
            .wrapping_sub((*this).new_space_allocation_counter_bytes_);
        let old_generation_allocated_bytes = old_generation_counter_bytes
            .max((*this).old_generation_allocation_counter_bytes_)
            .wrapping_sub((*this).old_generation_allocation_counter_bytes_);
        let embedder_allocated_bytes = embedder_counter_bytes
            .max((*this).embedder_allocation_counter_bytes_)
            .wrapping_sub((*this).embedder_allocation_counter_bytes_);
        let external_allocated_bytes = external_counter_bytes
            .max((*this).external_allocation_counter_bytes_)
            .wrapping_sub((*this).external_allocation_counter_bytes_);
        let allocation_duration = current.base.op_sub_TimeTicks((*this).allocation_time_);
        (*this).allocation_time_ = current;
        (*this).new_space_allocation_counter_bytes_ = new_space_counter_bytes;
        (*this).old_generation_allocation_counter_bytes_ = old_generation_counter_bytes;
        (*this).embedder_allocation_counter_bytes_ = embedder_counter_bytes;
        (*this).external_allocation_counter_bytes_ = external_counter_bytes;
        SmoothedBytesAndDuration::Update(
            &raw mut (*this).new_generation_allocations_,
            BytesAndDuration::new_usize(new_space_allocated_bytes, allocation_duration),
        );
        SmoothedBytesAndDuration::Update(
            &raw mut (*this).old_generation_allocations_,
            BytesAndDuration::new_usize(old_generation_allocated_bytes, allocation_duration),
        );
        SmoothedBytesAndDuration::Update(
            &raw mut (*this).embedder_generation_allocations_,
            BytesAndDuration::new_usize(embedder_allocated_bytes, allocation_duration),
        );
        SmoothedBytesAndDuration::Update(
            &raw mut (*this).external_allocations_,
            BytesAndDuration::new_usize(external_allocated_bytes, allocation_duration),
        );
        if (*v8_flags.p()).memory_balancer.to_bool() {
            MemoryBalancer::UpdateAllocationRate(
                (*(*this).heap_).mb_.op_arrow(),
                old_generation_allocated_bytes,
                allocation_duration,
            );
        }
    }

    pub unsafe fn SampleConcurrencyEsimate(this: *mut Self, concurrency: usize) {
        // For now, we only expect a single sample.
        (*this).current_.concurrency_estimate = concurrency;
    }

    /// Invoked when starting marking - either incremental or as part of the atomic
    /// pause. Used for computing/updating code flushing increase.
    pub unsafe fn NotifyMarkingStart(this: *mut Self) {
        let marking_start = TimeTicks::Now();
        // Handle code flushing time deltas. Times are incremented conservatively:
        // 1. The first delta is 0s.
        // 2. Any delta is rounded downwards to a full second.
        // 3. 0s-deltas are carried over to the next GC with their precise diff. This
        //    allows for frequent GCs (within a single second) to be attributed
        //    correctly later on.
        // 4. The first non-zero increment after a reset always just increments by 1s.
        let mut code_flushing_increase_s: u16 = 0;
        if (*this).last_marking_start_time_for_code_flushing_.base.base.base.base.base.__Cr_has_value_const_bef97() {
            let diff = marking_start.base.op_sub_TimeTicks(*__Cr_optional_15d95::<TimeTicks>::__Cr_value_f7c19(
                &raw mut (*this).last_marking_start_time_for_code_flushing_,
            ));
            if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(
                diff.op_cmp(GCTracer_NotifyMarkingStart_kMaxDeltaForSFIAge),
                _CmpUnspecifiedParam { _empty: 0 },
            ) {
                code_flushing_increase_s = u16::MAX;
            } else {
                code_flushing_increase_s = TimeDelta::InSeconds(&raw const diff) as u16;
            }
        }
        (*this).code_flushing_increase_s_ = code_flushing_increase_s;
        if !(*this).last_marking_start_time_for_code_flushing_.base.base.base.base.base.__Cr_has_value_const_bef97()
            || code_flushing_increase_s > 0
        {
            __Cr_optional_15d95::<TimeTicks>::__Cr_op_assign_T_444_1bbeb(
                &raw mut (*this).last_marking_start_time_for_code_flushing_,
                marking_start,
            );
        }
        if (*v8_flags.p()).trace_flush_code.to_bool() {
            PrintIsolate(
                Heap::isolate((*this).heap_) as *mut rt::c_void,
                c"code flushing: increasing time: %u s\n".as_ptr(),
                rt::va!((*this).code_flushing_increase_s_ as i32),
            );
        }
    }
}

pub const GCTracer_NotifyMarkingStart_kMaxDeltaForSFIAge: TimeDelta = TimeDelta { delta_: 65535000000 };

impl GCTracer {
    /// Returns the current cycle's code flushing increase in seconds.
    pub unsafe fn CodeFlushingIncrease(this: *const Self) -> u16 { (*this).code_flushing_increase_s_ }

    pub unsafe fn AddCompactionEvent(this: *mut Self, duration: f64, live_bytes_compacted: usize) {
        RingBuffer::<BytesAndDuration>::Push_BytesAndDuration_ref(
            &raw mut (*this).recorded_compactions_,
            &BytesAndDuration::new_usize(live_bytes_compacted, TimeDelta::FromMillisecondsD(duration)),
        );
    }

    pub unsafe fn AddSurvivalRatio(this: *mut Self, promotion_ratio: f64) {
        RingBuffer::<f64>::Push(&raw mut (*this).recorded_survival_ratios_, promotion_ratio);
    }

    /// Log an incremental marking step.
    pub unsafe fn AddIncrementalMarkingStep(this: *mut Self, duration: f64, bytes: usize) {
        if bytes > 0 {
            (*this).current_.incremental_marking_bytes = (*this).current_.incremental_marking_bytes.wrapping_add(bytes);
            TimeDelta::op_add_assign(
                &raw mut (*this).current_.incremental_marking_duration,
                TimeDelta::FromMillisecondsD(duration),
            );
        }
        Self::ReportIncrementalMarkingStepToRecorder(this, duration);
    }

    /// Log an incremental marking step.
    pub unsafe fn AddIncrementalSweepingStep(this: *mut Self, duration: f64) {
        Self::ReportIncrementalSweepingStepToRecorder(this, duration);
    }

    pub unsafe fn IncrementJSGlobalProxyCount(this: *mut Self) {
        Relaxed_AtomicIncrement_isize(&raw mut (*this).current_.found_js_global_proxies as *mut isize, 1);
    }

    /// Prints a line and also adds it to the heap's ring buffer so that
    /// it can be included in later crash dumps.
    pub unsafe fn Output(this: *const Self, format: *const i8, va_: rt::Varargs) {
        if (*v8_flags.p()).trace_gc.to_bool() {
            let mut arguments = rt::room!([__va_list_tag; 1]);
            rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
            OS::VPrint(format, &raw mut arguments as *mut __va_list_tag);
        }
        let kBufferSize: i32 = 256;
        rt::local!(raw_buffer, [i8; 256]);
        let buffer = base_Vector_02473::<i8>::new_T_usize(raw_buffer as *mut i8, kBufferSize as usize);
        let mut arguments2 = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut arguments2 as *mut rt::VaList, va_);
        VSNPrintF(
            <__Cr_span_af3c9<i8>>::__Cr_new_T_465_20c53(buffer),
            format,
            &raw mut arguments2 as *mut __va_list_tag,
        );
        Heap::AddToRingBuffer((*this).heap_, buffer.begin());
    }

    /// Print one trace line.
    /// TODO(ernstm): Move to Heap.
    pub unsafe fn Print(this: *const Self) {
        let duration = (*this).current_.end_time.base.op_sub_TimeTicks((*this).current_.start_time);
        let kIncrementalStatsSize: usize = 128;
        let mut incremental_buffer: [i8; 128] = {
            let mut v_1: [i8; 128] = [0; 128];
            v_1[0] = 0;
            v_1
        };
        if (*this).current_.type_ == gc_tracer_event_type::INCREMENTAL_MARK_COMPACTOR {
            OS::SNPrintF(&raw mut incremental_buffer as *mut i8, kIncrementalStatsSize, c" (+ %.1f ms in %d steps since start of marking, biggest step %.1f ms, walltime since start of marking %.f ms)".as_ptr(), rt::va!(Self::current_scope(this, GCTracer_Scope::MC_INCREMENTAL), (*Self::incremental_scope(this, GCTracer_Scope::MC_INCREMENTAL)).steps, TimeDelta::InMillisecondsF(&raw const (*Self::incremental_scope(this, GCTracer_Scope::MC_INCREMENTAL)).longest_step), TimeDelta::InMillisecondsF(&(*this).current_.end_time.base.op_sub_TimeTicks((*this).current_.incremental_marking_start_time))));
        }
        let total_external_time = Self::current_scope(this, GCTracer_Scope::HEAP_EXTERNAL_WEAK_GLOBAL_HANDLES)
            + Self::current_scope(this, GCTracer_Scope::HEAP_EXTERNAL_EPILOGUE)
            + Self::current_scope(this, GCTracer_Scope::HEAP_EXTERNAL_PROLOGUE)
            + Self::current_scope(this, GCTracer_Scope::MC_INCREMENTAL_EXTERNAL_EPILOGUE)
            + Self::current_scope(this, GCTracer_Scope::MC_INCREMENTAL_EXTERNAL_PROLOGUE);
        // Avoid PrintF as Output also appends the string to the tracing ring buffer
        // that gets printed on OOM failures.
        Self::Output(this, c"[%d:%p] %8.0f ms: %s%s%s %.1f (%.1f) -> %.1f (%.1f) MB, pooled: %.1f MB, %.2f / %.2f ms%s (average mu = %.3f, current mu = %.3f) %s; %s\n".as_ptr(), rt::va!(OS::GetCurrentProcessId(), Heap::isolate((*this).heap_) as *mut rt::c_void, Isolate::time_millis_since_init(Heap::isolate((*this).heap_)), ToString((*this).current_.type_, false), if (*this).current_.reduce_memory { c" (reduce)".as_ptr() } else { rt::EMPTY.as_ptr() }, if (*this).young_gc_during_full_gc_sweeping_ { c" (during sweeping)".as_ptr() } else { rt::EMPTY.as_ptr() }, (*this).current_.start_object_size as f64 / MB as f64, (*this).current_.start_memory_size as f64 / MB as f64, (*this).current_.end_object_size as f64 / MB as f64, (*this).current_.end_memory_size as f64 / MB as f64, MemoryAllocator::GetPooledChunksCount(Heap::memory_allocator((*this).heap_)).wrapping_mul(NormalPage::kPageSize as usize) as f64 / MB as f64, TimeDelta::InMillisecondsF(&raw const duration), total_external_time, &raw mut incremental_buffer as *mut i8, Self::AverageMarkCompactMutatorUtilization(this), Self::CurrentMarkCompactMutatorUtilization(this), ToString_GarbageCollectionReason((*this).current_.gc_reason), if !(*this).current_.collector_reason.is_null() { (*this).current_.collector_reason } else { rt::EMPTY.as_ptr() }));
    }

    /// Print one detailed trace line in name=value format.
    /// TODO(ernstm): Move to Heap.
    pub unsafe fn PrintNVP(this: *const Self) {
        let duration = (*this).current_.end_time.base.op_sub_TimeTicks((*this).current_.start_time);
        let spent_in_mutator = (*this).current_.start_time.base.op_sub_TimeTicks((*this).previous_.end_time);
        let allocated_since_last_gc =
            (*this).current_.start_object_size.wrapping_sub((*this).previous_.end_object_size);
        let mut incremental_walltime_duration = TimeDelta::new();
        if (*this).current_.type_ == gc_tracer_event_type::INCREMENTAL_MARK_COMPACTOR {
            incremental_walltime_duration =
                (*this).current_.end_time.base.op_sub_TimeTicks((*this).current_.incremental_marking_start_time);
        }
        // Avoid data races when printing the background scopes.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).background_scopes_mutex_));
        rt::local!(json, UnsafeJsonEmitter);
        UnsafeJsonEmitter::ctor(json);
        let _json = rt::guard(json);
        UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_i32(UnsafeJsonEmitter::p_i32(UnsafeJsonEmitter::p_i32(UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_const_i8_ptr(UnsafeJsonEmitter::p_const_i8_ptr(UnsafeJsonEmitter::p_bool(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_bool(UnsafeJsonEmitter::p_const_i8_ptr(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::object_start(json), c"pause".as_ptr(), TimeDelta::InMillisecondsF(&raw const duration)), c"mutator".as_ptr(), TimeDelta::InMillisecondsF(&raw const spent_in_mutator)), c"gc".as_ptr(), ToString((*this).current_.type_, true)), c"reduce_memory".as_ptr(), (*this).current_.reduce_memory), c"time_to_safepoint".as_ptr(), TimeDelta::InMillisecondsF(&raw const (*this).current_.scopes[140])), c"stack".as_ptr(), (*this).current_.gc_with_stack), c"reason".as_ptr(), ToString_GarbageCollectionReason((*this).current_.gc_reason)), c"collector_reason".as_ptr(), if !(*this).current_.collector_reason.is_null() { (*this).current_.collector_reason } else { rt::EMPTY.as_ptr() }), c"start_object_size".as_ptr(), (*this).current_.start_object_size), c"end_object_size".as_ptr(), (*this).current_.end_object_size), c"start_memory_size".as_ptr(), (*this).current_.start_memory_size), c"end_memory_size".as_ptr(), (*this).current_.end_memory_size), c"start_holes_size".as_ptr(), (*this).current_.start_holes_size), c"end_holes_size".as_ptr(), (*this).current_.end_holes_size), c"start_old_gen_consumed_size".as_ptr(), (*this).current_.start_old_generation_consumed_size), c"end_old_gen_consumed_size".as_ptr(), (*this).current_.end_old_generation_consumed_size), c"start_global_consumed_size".as_ptr(), (*this).current_.start_global_consumed_size), c"end_global_consumed_size".as_ptr(), (*this).current_.end_global_consumed_size), c"pool_local_chunks".as_ptr(), MemoryAllocator::GetPooledChunksCount(Heap::memory_allocator((*this).heap_))), c"pool_shared_chunks".as_ptr(), MemoryAllocator::GetSharedPooledChunksCount(Heap::memory_allocator((*this).heap_))), c"pool_total_chunks".as_ptr(), MemoryAllocator::GetTotalPooledChunksCount(Heap::memory_allocator((*this).heap_))), c"new_space_capacity".as_ptr(), if !Heap::new_space((*this).heap_).is_null() {
            let this_1 = Heap::new_space((*this).heap_) as *const NewSpace;
            ((**(this_1 as *const *const NewSpace_vtable)).TotalCapacity)(this_1)
        } else { 0 }), c"new_space_size".as_ptr(), if !Heap::new_space((*this).heap_).is_null() {
            let this_2 = Heap::new_space((*this).heap_) as *const BaseSpace;
            ((**(this_2 as *const *const BaseSpace_vtable)).Size)(this_2)
        } else { 0 }), c"old_gen_allocation_limit".as_ptr(), HeapLimits::old_generation_allocation_limit(Heap::limits((*this).heap_))), c"global_allocation_limit".as_ptr(), HeapLimits::global_allocation_limit(Heap::limits((*this).heap_))), c"allocation_throughput".as_ptr(), Self::AllocationThroughputInBytesPerMillisecond(this)), c"new_space_allocation_throughput".as_ptr(), Self::NewSpaceAllocationThroughputInBytesPerMillisecond(this)), c"new_space_survive_rate".as_ptr(), (*(*this).heap_).new_space_surviving_rate_), c"allocated".as_ptr(), allocated_since_last_gc), c"promoted".as_ptr(), Heap::promoted_objects_size((*this).heap_)), c"new_space_survived".as_ptr(), Heap::new_space_surviving_object_size((*this).heap_)), c"nodes_died_in_new".as_ptr(), (*(*this).heap_).nodes_died_in_new_space_), c"nodes_copied_in_new".as_ptr(), (*(*this).heap_).nodes_copied_in_new_space_), c"nodes_promoted".as_ptr(), (*(*this).heap_).nodes_promoted_), c"promotion_ratio".as_ptr(), (*(*this).heap_).promotion_ratio_), c"average_survival_ratio".as_ptr(), Self::AverageSurvivalRatio(this)), c"promotion_rate".as_ptr(), (*(*this).heap_).promotion_rate_);
        match (*this).current_.type_ {
            gc_tracer_event_type::SCAVENGER => {
                UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_i32(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_bool(json, c"during_sweeping".as_ptr(), (*this).young_gc_during_full_gc_sweeping_), c"heap.prologue".as_ptr(), Self::current_scope(this, GCTracer_Scope::HEAP_PROLOGUE)), c"heap.epilogue".as_ptr(), Self::current_scope(this, GCTracer_Scope::HEAP_EPILOGUE)), c"heap.external.prologue".as_ptr(), Self::current_scope(this, GCTracer_Scope::HEAP_EXTERNAL_PROLOGUE)), c"heap.external.epilogue".as_ptr(), Self::current_scope(this, GCTracer_Scope::HEAP_EXTERNAL_EPILOGUE)), c"heap.external_weak_global_handles".as_ptr(), Self::current_scope(this, GCTracer_Scope::HEAP_EXTERNAL_WEAK_GLOBAL_HANDLES)), c"complete.sweep_array_buffers".as_ptr(), Self::current_scope(this, GCTracer_Scope::SCAVENGER_COMPLETE_SWEEP_ARRAY_BUFFERS)), c"scavenge".as_ptr(), Self::current_scope(this, GCTracer_Scope::SCAVENGER_SCAVENGE)), c"scavenge.free_remembered_set".as_ptr(), Self::current_scope(this, GCTracer_Scope::SCAVENGER_FREE_REMEMBERED_SET)), c"scavenge.roots".as_ptr(), Self::current_scope(this, GCTracer_Scope::SCAVENGER_SCAVENGE_ROOTS)), c"scavenge.weak".as_ptr(), Self::current_scope(this, GCTracer_Scope::SCAVENGER_SCAVENGE_WEAK)), c"scavenge.weak_global_handles.identify".as_ptr(), Self::current_scope(this, GCTracer_Scope::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_IDENTIFY)), c"scavenge.weak_global_handles.process".as_ptr(), Self::current_scope(this, GCTracer_Scope::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_PROCESS)), c"scavenge.parallel".as_ptr(), Self::current_scope(this, GCTracer_Scope::SCAVENGER_SCAVENGE_PARALLEL)), c"scavenge.pin_objects_conservative".as_ptr(), Self::current_scope(this, GCTracer_Scope::SCAVENGER_SCAVENGE_PIN_OBJECTS_CONSERVATIVE)), c"scavenge.pin_objects_precise".as_ptr(), Self::current_scope(this, GCTracer_Scope::SCAVENGER_SCAVENGE_PIN_OBJECTS_PRECISE)), c"scavenge.restore_pinned".as_ptr(), Self::current_scope(this, GCTracer_Scope::SCAVENGER_SCAVENGE_RESTORE_AND_QUARANTINE_PINNED)), c"scavenge.sweep_array_buffers".as_ptr(), Self::current_scope(this, GCTracer_Scope::SCAVENGER_SWEEP_ARRAY_BUFFERS)), c"scavenge.resize_new_space".as_ptr(), Self::current_scope(this, GCTracer_Scope::SCAVENGER_RESIZE_NEW_SPACE)), c"background.scavenge.parallel".as_ptr(), Self::current_scope(this, GCTracer_Scope::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL)), c"incremental.steps_count".as_ptr(), (*Self::incremental_scope(this, GCTracer_Scope::MC_INCREMENTAL)).steps), c"incremental.steps_took".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_INCREMENTAL)), c"scavenge_throughput".as_ptr(), __Cr_optional_15d95::<f64>::value_or(&mut Self::YoungGenerationSpeedInBytesPerMillisecond(this, kOnlyAtomicPause), &mut 0.0)), c"quarantined_size".as_ptr(), SemiSpaceNewSpace::QuarantinedSize(Heap::semi_space_new_space((*this).heap_))), c"quarantined_pages".as_ptr(), SemiSpaceNewSpace::QuarantinedPageCount(Heap::semi_space_new_space((*this).heap_)));
            }
            gc_tracer_event_type::MINOR_MARK_SWEEPER | gc_tracer_event_type::INCREMENTAL_MINOR_MARK_SWEEPER => {
                UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(json, c"minor_ms".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS)), c"mark".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_MARK)), c"mark.incremental_seed".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_MARK_INCREMENTAL_SEED)), c"mark.finish_incremental".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_MARK_FINISH_INCREMENTAL)), c"mark.seed".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_MARK_SEED)), c"mark.traced_handles".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_MARK_TRACED_HANDLES)), c"mark.closure_parallel".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_MARK_CLOSURE_PARALLEL)), c"mark.closure".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_MARK_CLOSURE)), c"mark.conservative_stack".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_MARK_CONSERVATIVE_STACK)), c"clear".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_CLEAR)), c"clear.string_table".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_CLEAR_STRING_TABLE)), c"clear.global_handles".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_CLEAR_WEAK_GLOBAL_HANDLES)), c"complete.sweep_array_buffers".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_COMPLETE_SWEEP_ARRAY_BUFFERS)), c"complete.sweeping".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_COMPLETE_SWEEPING)), c"sweep".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_SWEEP)), c"sweep.new".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_SWEEP_NEW)), c"sweep.new_lo".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_SWEEP_NEW_LO)), c"sweep.update_string_table".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_SWEEP_UPDATE_STRING_TABLE)), c"sweep.start_jobs".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_SWEEP_START_JOBS)), c"sweep.array_buffers".as_ptr(), Self::current_scope(this, GCTracer_Scope::YOUNG_ARRAY_BUFFER_SWEEP)), c"finish".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_FINISH)), c"finish.ensure_capacity".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_FINISH_ENSURE_CAPACITY)), c"finish.sweep_array_buffers".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_FINISH_SWEEP_ARRAY_BUFFERS)), c"background.mark".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_BACKGROUND_MARKING)), c"background.sweep".as_ptr(), Self::current_scope(this, GCTracer_Scope::MINOR_MS_BACKGROUND_SWEEPING)), c"background.sweep.array_buffers".as_ptr(), Self::current_scope(this, GCTracer_Scope::BACKGROUND_YOUNG_ARRAY_BUFFER_SWEEP)), c"conservative_stack_scanning".as_ptr(), Self::current_scope(this, GCTracer_Scope::CONSERVATIVE_STACK_SCANNING));
            }
            gc_tracer_event_type::MARK_COMPACTOR | gc_tracer_event_type::INCREMENTAL_MARK_COMPACTOR => {
                UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_i32(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_bool(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_usize(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(UnsafeJsonEmitter::p_f64(json, c"heap.prologue".as_ptr(), Self::current_scope(this, GCTracer_Scope::HEAP_PROLOGUE)), c"heap.embedder_tracing_epilogue".as_ptr(), Self::current_scope(this, GCTracer_Scope::HEAP_EMBEDDER_TRACING_EPILOGUE)), c"heap.epilogue".as_ptr(), Self::current_scope(this, GCTracer_Scope::HEAP_EPILOGUE)), c"heap.external.prologue".as_ptr(), Self::current_scope(this, GCTracer_Scope::HEAP_EXTERNAL_PROLOGUE)), c"heap.external.epilogue".as_ptr(), Self::current_scope(this, GCTracer_Scope::HEAP_EXTERNAL_EPILOGUE)), c"heap.external.weak_global_handles".as_ptr(), Self::current_scope(this, GCTracer_Scope::HEAP_EXTERNAL_WEAK_GLOBAL_HANDLES)), c"clear".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_CLEAR)), c"clear.external_string_table".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_CLEAR_EXTERNAL_STRING_TABLE)), c"clear.weak_global_handles".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_CLEAR_WEAK_GLOBAL_HANDLES)), c"clear.dependent_code".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_CLEAR_DEPENDENT_CODE)), c"clear.maps".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_CLEAR_MAPS)), c"clear.slots_buffer".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_CLEAR_SLOTS_BUFFER)), c"clear.weak_collections".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_CLEAR_WEAK_COLLECTIONS)), c"clear.weak_lists".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_CLEAR_WEAK_LISTS)), c"clear.weak_references_trivial".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_CLEAR_WEAK_REFERENCES_TRIVIAL)), c"clear.weak_references_non_trivial".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_CLEAR_WEAK_REFERENCES_NON_TRIVIAL)), c"clear.js_weak_references".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_CLEAR_JS_WEAK_REFERENCES)), c"clear.join_filter_job".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_CLEAR_WEAK_REFERENCES_JOIN_FILTER_JOB)), c"clear.join_job".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_CLEAR_JOIN_JOB)), c"weakness_handling".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_WEAKNESS_HANDLING)), c"complete.sweep_array_buffers".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_COMPLETE_SWEEP_ARRAY_BUFFERS)), c"complete.sweeping".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_COMPLETE_SWEEPING)), c"epilogue".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_EPILOGUE)), c"evacuate".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_EVACUATE)), c"evacuate.pin_pages".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_EVACUATE_PIN_PAGES)), c"evacuate.candidates".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_EVACUATE_CANDIDATES)), c"evacuate.copy".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_EVACUATE_COPY)), c"evacuate.prologue".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_EVACUATE_PROLOGUE)), c"evacuate.epilogue".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_EVACUATE_EPILOGUE)), c"evacuate.rebalance".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_EVACUATE_REBALANCE)), c"evacuate.update_pointers".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_EVACUATE_UPDATE_POINTERS)), c"evacuate.update_pointers.to_new_roots".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_EVACUATE_UPDATE_POINTERS_TO_NEW_ROOTS)), c"evacuate.update_pointers.slots.main".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_EVACUATE_UPDATE_POINTERS_SLOTS_MAIN)), c"evacuate.update_pointers.weak".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_EVACUATE_UPDATE_POINTERS_WEAK)), c"finish".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_FINISH)), c"finish.sweep_array_buffers".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_FINISH_SWEEP_ARRAY_BUFFERS)), c"mark".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_MARK)), c"mark.finish_incremental".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_MARK_FINISH_INCREMENTAL)), c"mark.roots".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_MARK_ROOTS)), c"mark.full_closure_parallel".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_MARK_FULL_CLOSURE_PARALLEL)), c"mark.full_closure".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_MARK_FULL_CLOSURE)), c"mark.ephemeron.marking".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_MARK_WEAK_CLOSURE_EPHEMERON_MARKING)), c"mark.ephemeron.linear".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_MARK_WEAK_CLOSURE_EPHEMERON_LINEAR)), c"mark.embedder_prologue".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_MARK_EMBEDDER_PROLOGUE)), c"mark.embedder_tracing".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_MARK_EMBEDDER_TRACING)), c"mark.js_global_proxies".as_ptr(), (*this).current_.found_js_global_proxies), c"prologue".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_PROLOGUE)), c"sweep".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_SWEEP)), c"sweep.code".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_SWEEP_CODE)), c"sweep.map".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_SWEEP_MAP)), c"sweep.new".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_SWEEP_NEW)), c"sweep.new_lo".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_SWEEP_NEW_LO)), c"sweep.old".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_SWEEP_OLD)), c"sweep.start_jobs".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_SWEEP_START_JOBS)), c"is_incremental".as_ptr(), (*this).current_.type_ == gc_tracer_event_type::INCREMENTAL_MARK_COMPACTOR), c"incremental".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_INCREMENTAL)), c"incremental.finalize.external.prologue".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_INCREMENTAL_EXTERNAL_PROLOGUE)), c"incremental.finalize.external.epilogue".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_INCREMENTAL_EXTERNAL_EPILOGUE)), c"incremental.layout_change".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_INCREMENTAL_LAYOUT_CHANGE)), c"incremental.sweep_array_buffers".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_INCREMENTAL_START)), c"incremental.sweeping".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_INCREMENTAL_SWEEPING)), c"incremental.embedder_tracing".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_INCREMENTAL_EMBEDDER_TRACING)), c"incremental_wrapper_tracing_longest_step".as_ptr(), TimeDelta::InMillisecondsF(&raw const (*Self::incremental_scope(this, GCTracer_Scope::MC_INCREMENTAL_EMBEDDER_TRACING)).longest_step)), c"incremental_longest_step".as_ptr(), TimeDelta::InMillisecondsF(&raw const (*Self::incremental_scope(this, GCTracer_Scope::MC_INCREMENTAL)).longest_step)), c"incremental_steps_count".as_ptr(), (*Self::incremental_scope(this, GCTracer_Scope::MC_INCREMENTAL)).steps), c"incremental_marking_throughput".as_ptr(), Self::IncrementalMarkingSpeedInBytesPerMillisecond(this)), c"incremental_walltime_duration".as_ptr(), TimeDelta::InMillisecondsF(&raw const incremental_walltime_duration)), c"background.mark".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_BACKGROUND_MARKING)), c"background.sweep".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_BACKGROUND_SWEEPING)), c"background.evacuate.copy".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_BACKGROUND_EVACUATE_COPY)), c"background.evacuate.update_pointers".as_ptr(), Self::current_scope(this, GCTracer_Scope::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS)), c"conservative_stack_scanning".as_ptr(), Self::current_scope(this, GCTracer_Scope::CONSERVATIVE_STACK_SCANNING)), c"compaction_speed".as_ptr(), __Cr_optional_15d95::<f64>::value_or(&mut Self::CompactionSpeedInBytesPerMillisecond(this), &mut 0.0));
            }
            gc_tracer_event_type::START => {}
            _ => {}
        }
        rt::local!(json_str, basic_string<i8>);
        UnsafeJsonEmitter::ToString(json_str, UnsafeJsonEmitter::object_end(json));
        let _json_str = rt::guard(json_str);
        if (*v8_flags.p()).trace_gc_nvp.to_bool() {
            Isolate::PrintWithTimestamp(
                Heap::isolate((*this).heap_),
                c"GC: %s\n".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(json_str)),
            );
        }
        Heap::is_gc_tracing_category_enabled((*this).heap_);
    }

    pub unsafe fn RecordIncrementalMarkingSpeed(this: *mut Self, bytes: usize, duration: TimeDelta) {
        if duration.IsZero() || bytes == 0 {
            return;
        }
        let current_speed = bytes as f64 / TimeDelta::InMillisecondsF(&raw const duration);
        if (*this).recorded_major_incremental_marking_speed_ == 0.0 {
            (*this).recorded_major_incremental_marking_speed_ = current_speed;
        } else {
            (*this).recorded_major_incremental_marking_speed_ =
                ((*this).recorded_major_incremental_marking_speed_ + current_speed) / 2.0;
        }
    }

    pub unsafe fn RecordTimeToIncrementalMarkingTask(this: *mut Self, mut time_to_task: TimeDelta) {
        if !(*this).average_time_to_incremental_marking_task_.base.base.base.base.base.__Cr_has_value_const_bef97() {
            __Cr_optional_15d95::<TimeDelta>::__Cr_emplace_T_467_7cb11(
                &raw mut (*this).average_time_to_incremental_marking_task_,
                &raw mut time_to_task,
            );
        } else {
            __Cr_optional_15d95::<TimeDelta>::__Cr_op_assign_T_444_1bbeb(
                &raw mut (*this).average_time_to_incremental_marking_task_,
                (*__Cr_optional_15d95::<TimeDelta>::__Cr_value_f7c19(
                    &raw mut (*this).average_time_to_incremental_marking_task_,
                ))
                .op_add(time_to_task)
                .op_div(2),
            );
        }
    }

    /// Returns the average time between scheduling and invocation of an
    /// incremental marking task.
    pub unsafe fn AverageTimeToIncrementalMarkingTask(this: *const Self) -> __Cr_optional_15d95<TimeDelta> {
        (*this).average_time_to_incremental_marking_task_
    }

    pub unsafe fn RecordEmbedderMarkingSpeed(this: *mut Self, bytes: usize, duration: TimeDelta) {
        RingBuffer::<BytesAndDuration>::Push_BytesAndDuration_ref(
            &raw mut (*this).recorded_embedder_marking_,
            &BytesAndDuration::new_usize(bytes, duration),
        );
    }

    pub unsafe fn RecordMutatorUtilization(
        this: *mut Self,
        mark_compact_end_time: TimeTicks,
        mark_compact_duration: TimeDelta,
    ) {
        (*this).total_duration_since_last_mark_compact_ =
            mark_compact_end_time.base.op_sub_TimeTicks((*this).previous_mark_compact_end_time_);
        let mutator_duration = (*this).total_duration_since_last_mark_compact_.op_sub(mark_compact_duration);
        if (*this).average_mark_compact_duration_ == 0.0 && (*this).average_mutator_duration_ == 0.0 {
            // This is the first event with mutator and mark-compact durations.
            (*this).average_mark_compact_duration_ = TimeDelta::InMillisecondsF(&raw const mark_compact_duration);
            (*this).average_mutator_duration_ = TimeDelta::InMillisecondsF(&raw const mutator_duration);
        } else {
            (*this).average_mark_compact_duration_ = ((*this).average_mark_compact_duration_
                + TimeDelta::InMillisecondsF(&raw const mark_compact_duration))
                / 2.0;
            (*this).average_mutator_duration_ =
                ((*this).average_mutator_duration_ + TimeDelta::InMillisecondsF(&raw const mutator_duration)) / 2.0;
        }
        (*this).current_mark_compact_mutator_utilization_ = if !(*this).total_duration_since_last_mark_compact_.IsZero()
        {
            TimeDelta::InMillisecondsF(&raw const mutator_duration)
                / TimeDelta::InMillisecondsF(&raw const (*this).total_duration_since_last_mark_compact_)
        } else {
            0.0
        };
        (*this).previous_mark_compact_end_time_ = mark_compact_end_time;
    }

    /// Returns average mutator utilization with respect to mark-compact
    /// garbage collections. This ignores scavenger.
    pub unsafe fn AverageMarkCompactMutatorUtilization(this: *const Self) -> f64 {
        let average_total_duration = (*this).average_mark_compact_duration_ + (*this).average_mutator_duration_;
        if average_total_duration == 0.0 {
            return 1.0;
        }
        (*this).average_mutator_duration_ / average_total_duration
    }

    pub unsafe fn CurrentMarkCompactMutatorUtilization(this: *const Self) -> f64 {
        (*this).current_mark_compact_mutator_utilization_
    }

    /// Compute the average incremental marking speed in bytes/millisecond.
    /// Returns a conservative value if no events have been recorded.
    pub unsafe fn IncrementalMarkingSpeedInBytesPerMillisecond(this: *const Self) -> f64 {
        if (*this).recorded_major_incremental_marking_speed_ != 0.0 {
            return (*this).recorded_major_incremental_marking_speed_;
        }
        if !(*this).current_.incremental_marking_duration.IsZero() {
            return (*this).current_.incremental_marking_bytes as f64
                / TimeDelta::InMillisecondsF(&raw const (*this).current_.incremental_marking_duration);
        }
        Self::kConservativeSpeedInBytesPerMillisecond
    }

    /// Compute the average embedder speed in bytes/millisecond.
    /// Returns nullopt if no events have been recorded.
    pub unsafe fn EmbedderSpeedInBytesPerMillisecond(this: *const Self) -> __Cr_optional_15d95<f64> {
        BoundedAverageSpeed(&raw const (*this).recorded_embedder_marking_)
    }

    /// Average estimaged young generation speed in bytes/millisecond. This factors
    /// in concurrency and assumes that the level of concurrency provided by the
    /// embedder is stable. E.g., receiving lower concurrency than previously
    /// recorded events will yield in lower current speed.
    ///
    /// Returns nullopt if no events have been recorded.
    pub unsafe fn YoungGenerationSpeedInBytesPerMillisecond(
        this: *const Self,
        mode: YoungGenerationSpeedMode,
    ) -> __Cr_optional_15d95<f64> {
        match mode {
            kUpToAndIncludingAtomicPause => {
                return BoundedAverageSpeed(&raw const (*this).recorded_minor_gc_per_thread_);
            }
            kOnlyAtomicPause => return BoundedAverageSpeed(&raw const (*this).recorded_minor_gc_atomic_pause_),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Compute the average compaction speed in bytes/millisecond.
    /// Returns nullopt if not enough events have been recorded.
    pub unsafe fn CompactionSpeedInBytesPerMillisecond(this: *const Self) -> __Cr_optional_15d95<f64> {
        BoundedAverageSpeed(&raw const (*this).recorded_compactions_)
    }

    /// Compute the average mark-sweep speed in bytes/millisecond.
    /// Returns nullopt if no events have been recorded.
    pub unsafe fn MarkCompactSpeedInBytesPerMillisecond(this: *const Self) -> __Cr_optional_15d95<f64> {
        BoundedAverageSpeed(&raw const (*this).recorded_mark_compacts_)
    }

    /// Compute the average incremental mark-sweep finalize speed in
    /// bytes/millisecond.
    /// Returns nullopt if no events have been recorded.
    pub unsafe fn FinalIncrementalMarkCompactSpeedInBytesPerMillisecond(this: *const Self) -> __Cr_optional_15d95<f64> {
        BoundedAverageSpeed(&raw const (*this).recorded_incremental_mark_compacts_)
    }

    /// Compute the overall old generation mark compact speed including incremental
    /// steps and the final mark-compact step.
    pub unsafe fn OldGenerationSpeedInBytesPerMillisecond(this: *mut Self) -> __Cr_optional_15d95<f64> {
        if (*v8_flags.p()).gc_speed_uses_counters.to_bool() {
            return BoundedAverageSpeed(&raw const (*this).recorded_major_totals_);
        }
        let kMinimumMarkingSpeed: f64 = 0.5;
        if (*this).combined_mark_compact_speed_cache_.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return (*this).combined_mark_compact_speed_cache_;
        }
        // MarkCompact speed is more stable than incremental marking speed, because
        // there might not be many incremental marking steps because of concurrent
        // marking.
        (*this).combined_mark_compact_speed_cache_ = Self::MarkCompactSpeedInBytesPerMillisecond(this);
        if (*this).combined_mark_compact_speed_cache_.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return (*this).combined_mark_compact_speed_cache_;
        }
        let speed1 = Self::IncrementalMarkingSpeedInBytesPerMillisecond(this);
        let speed2 = __Cr_optional_15d95::<f64>::value_or(
            &mut Self::FinalIncrementalMarkCompactSpeedInBytesPerMillisecond(this),
            &mut 0.0,
        );
        if speed1 < kMinimumMarkingSpeed || speed2 < kMinimumMarkingSpeed {
            // No data for the incremental marking speed.
            // Return the non-incremental mark-compact speed.
            (*this).combined_mark_compact_speed_cache_ = Self::MarkCompactSpeedInBytesPerMillisecond(this);
        } else {
            // Combine the speed of incremental step and the speed of the final step.
            // 1 / (1 / speed1 + 1 / speed2) = speed1 * speed2 / (speed1 + speed2).
            (*this).combined_mark_compact_speed_cache_ =
                __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(speed1 * speed2 / (speed1 + speed2));
        }
        (*this).combined_mark_compact_speed_cache_
    }

    /// Allocation throughput in the new space in bytes/millisecond.
    /// Returns 0 if no allocation events have been recorded.
    pub unsafe fn NewSpaceAllocationThroughputInBytesPerMillisecond(this: *const Self) -> f64 {
        BoundedThroughput(&raw const (*this).new_generation_allocations_)
    }

    /// Allocation throughput in the old generation in bytes/millisecond.
    /// Returns 0 if no allocation events have been recorded.
    pub unsafe fn OldGenerationAllocationThroughputInBytesPerMillisecond(this: *const Self) -> f64 {
        BoundedThroughput(&raw const (*this).old_generation_allocations_)
    }

    /// Allocation throughput in the embedder in bytes/millisecond.
    /// Returns 0 if no allocation events have been recorded.
    pub unsafe fn EmbedderAllocationThroughputInBytesPerMillisecond(this: *const Self) -> f64 {
        BoundedThroughput(&raw const (*this).embedder_generation_allocations_)
    }

    /// Allocation throughput in external memory in bytes/millisecond.
    /// Returns 0 if no allocation events have been recorded.
    pub unsafe fn ExternalAllocationThroughputInBytesPerMillisecond(this: *const Self) -> f64 {
        BoundedThroughput(&raw const (*this).external_allocations_)
    }

    /// Allocation throughput in heap in bytes/millisecond in the last time_ms
    /// milliseconds.
    /// Returns 0 if no allocation events have been recorded.
    pub unsafe fn AllocationThroughputInBytesPerMillisecond(this: *const Self) -> f64 {
        Self::NewSpaceAllocationThroughputInBytesPerMillisecond(this)
            + Self::OldGenerationAllocationThroughputInBytesPerMillisecond(this)
    }

    /// Computes the average survival ratio based on the last recorded survival
    /// events.
    /// Returns 0 if no events have been recorded.
    pub unsafe fn AverageSurvivalRatio(this: *const Self) -> f64 {
        if RingBuffer::<f64>::Empty(&raw const (*this).recorded_survival_ratios_) {
            return 0.0;
        }
        let sum = RingBuffer::<f64>::Reduce_Lambda(
            &raw const (*this).recorded_survival_ratios_,
            GCTracer_AverageSurvivalRatio_Lambda { _empty: 0 },
            0.0,
        );
        sum / RingBuffer::<f64>::Size(&raw const (*this).recorded_survival_ratios_) as i32 as f64
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracer_AverageSurvivalRatio_Lambda {
    pub _empty: u8,
}

impl GCTracer_AverageSurvivalRatio_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 { a + b }
}

impl GCTracer {
    /// Returns true if at least one survival event was recorded.
    pub unsafe fn SurvivalEventsRecorded(this: *const Self) -> bool {
        !RingBuffer::<f64>::Empty(&raw const (*this).recorded_survival_ratios_)
    }

    /// Discard all recorded survival events.
    pub unsafe fn ResetSurvivalEvents(this: *mut Self) {
        RingBuffer::<f64>::Clear(&raw mut (*this).recorded_survival_ratios_);
    }

    pub unsafe fn NotifyIncrementalMarkingStart(this: *mut Self) {
        (*this).current_.incremental_marking_start_time = TimeTicks::Now();
        if !(*this).start_of_observable_pause_.__Cr_to_bool_const_b2e93() {}
    }

    pub unsafe fn FetchBackgroundCounters(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).background_scopes_mutex_));
        let mut i = GCTracer_Scope::FIRST_BACKGROUND_SCOPE as i32;
        while i <= GCTracer_Scope::LAST_BACKGROUND_SCOPE as i32 {
            TimeDelta::op_add_assign(
                (&raw mut (*this).current_.scopes as *mut TimeDelta).offset(i as isize),
                *(&raw mut (*this).background_scopes_ as *mut TimeDelta).offset(i as isize),
            );
            *(&raw mut (*this).background_scopes_ as *mut TimeDelta).offset(i as isize) = TimeDelta::new();
            i = i.wrapping_add(1);
        }
    }
}

#[inline(always)]
pub unsafe fn TruncateToMs(delta: TimeDelta) -> i32 { TimeDelta::InMilliseconds(&raw const delta) as i32 }

impl GCTracer {
    pub unsafe fn RecordGCPhasesHistograms(this: *mut Self, mode: GCTracer_RecordGCPhasesInfo_Mode) {
        let counters = Isolate::counters(Heap::isolate((*this).heap_));
        if mode == gc_tracer_record_gc_phases_info_mode::Finalize {
            Histogram::AddSample(Counters::gc_finalize_clear(counters), TruncateToMs((*this).current_.scopes[20]));
            Histogram::AddSample(Counters::gc_finalize_epilogue(counters), TruncateToMs((*this).current_.scopes[21]));
            Histogram::AddSample(Counters::gc_finalize_evacuate(counters), TruncateToMs((*this).current_.scopes[22]));
            Histogram::AddSample(Counters::gc_finalize_finish(counters), TruncateToMs((*this).current_.scopes[23]));
            Histogram::AddSample(Counters::gc_finalize_mark(counters), TruncateToMs((*this).current_.scopes[24]));
            Histogram::AddSample(Counters::gc_finalize_prologue(counters), TruncateToMs((*this).current_.scopes[25]));
            Histogram::AddSample(Counters::gc_finalize_sweep(counters), TruncateToMs((*this).current_.scopes[26]));
            if !(*this).current_.incremental_marking_duration.IsZero() {
                Histogram::AddSample(
                    Counters::incremental_marking_sum(Isolate::counters(Heap::isolate((*this).heap_))),
                    TruncateToMs((*this).current_.incremental_marking_duration),
                );
            }
        } else if mode == gc_tracer_record_gc_phases_info_mode::Scavenger {
            Histogram::AddSample(
                Counters::gc_scavenger_scavenge_main(counters),
                TruncateToMs((*this).current_.scopes[127]),
            );
            Histogram::AddSample(
                Counters::gc_scavenger_scavenge_roots(counters),
                TruncateToMs((*this).current_.scopes[131]),
            );
        }
    }

    /// Update counters for an entire full GC cycle. Exact accounting of events
    /// within a GC is not necessary which is why the recording takes place at the
    /// end of the atomic pause.
    pub unsafe fn RecordGCSumCounters(this: *mut Self) {
        let atomic_pause_duration = (*this).current_.scopes[19];
        let incremental_marking = (*this).incremental_scopes_[4]
            .duration
            .op_add((*this).incremental_scopes_[5].duration)
            .op_add((*this).current_.incremental_marking_duration);
        let incremental_sweeping = (*this).incremental_scopes_[6].duration;
        let overall_duration = atomic_pause_duration.op_add(incremental_marking).op_add(incremental_sweeping);
        let background_duration: TimeDelta;
        let marking_background_duration: TimeDelta;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).background_scopes_mutex_));
            background_duration = (*this).background_scopes_[150]
                .op_add((*this).background_scopes_[151])
                .op_add((*this).background_scopes_[152])
                .op_add((*this).background_scopes_[153]);
            marking_background_duration = (*this).background_scopes_[152];
        }
        RingBuffer::<BytesAndDuration>::Push_BytesAndDuration_ref(
            &raw mut (*this).recorded_major_totals_,
            &BytesAndDuration::new_usize((*this).current_.end_object_size, overall_duration),
        );
        // Emit trace event counters.
    }

    pub unsafe fn RecordGCSizeCounters(this: *const Self) {}
}

pub unsafe fn CopyTimeMetrics_IncrementalPhases_ref(
    metrics: *mut GarbageCollectionPhases,
    cppgc_metrics: *const MetricRecorder_GCCycle_IncrementalPhases,
) {
    // Allow for uninitialized values (-1), in case incremental marking/sweeping
    // were not used.
    (*metrics).mark_wall_clock_duration_in_us = (*cppgc_metrics).mark_duration_us;
    (*metrics).sweep_wall_clock_duration_in_us = (*cppgc_metrics).sweep_duration_us;
    // The total duration is initialized, even if both incremental
    // marking and sweeping were not used.
    (*metrics).total_wall_clock_duration_in_us = (*metrics)
        .mark_wall_clock_duration_in_us
        .max(0)
        .wrapping_add((*metrics).sweep_wall_clock_duration_in_us.max(0));
}

pub unsafe fn CopyTimeMetrics(
    metrics: *mut GarbageCollectionPhases,
    cppgc_metrics: *const MetricRecorder_GCCycle_Phases,
) {
    (*metrics).compact_wall_clock_duration_in_us = (*cppgc_metrics).compact_duration_us;
    (*metrics).mark_wall_clock_duration_in_us = (*cppgc_metrics).base.mark_duration_us;
    (*metrics).sweep_wall_clock_duration_in_us = (*cppgc_metrics).base.sweep_duration_us;
    (*metrics).weak_wall_clock_duration_in_us = (*cppgc_metrics).weak_duration_us;
    (*metrics).total_wall_clock_duration_in_us = (*metrics)
        .compact_wall_clock_duration_in_us
        .wrapping_add((*metrics).mark_wall_clock_duration_in_us)
        .wrapping_add((*metrics).sweep_wall_clock_duration_in_us)
        .wrapping_add((*metrics).weak_wall_clock_duration_in_us);
}

pub unsafe fn CopySizeMetrics(
    metrics: *mut GarbageCollectionSizes,
    cppgc_metrics: *const MetricRecorder_GCCycle_Sizes,
) {
    (*metrics).bytes_after = (*cppgc_metrics).after_bytes;
    (*metrics).bytes_before = (*cppgc_metrics).before_bytes;
    (*metrics).bytes_freed = (*cppgc_metrics).freed_bytes;
}

pub unsafe fn GetContextId(isolate: *mut Isolate) -> Recorder_ContextId {
    if Isolate::context(isolate).base.is_null() {
        return Recorder_ContextId::Empty();
    }
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::GetOrRegisterRecorderContextId(
        isolate,
        DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
    )
}

pub unsafe fn FlushBatchedEvents_5805(
    batched_events: *mut GarbageCollectionBatchedEvents<GarbageCollectionFullMainThreadIncrementalMark>,
    isolate: *mut Isolate,
) {
    Recorder::AddMainThreadEvent_4cdc(
        (*Isolate::metrics_recorder(isolate)).op_arrow(),
        batched_events,
        GetContextId(isolate),
    );
    GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalMark>::op_assign(
        batched_events,
        &mut rt::scoped(GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalMark> {
            events: vector_06e0::new(),
        })
        .0,
    );
}

pub unsafe fn FlushBatchedEvents_9def(
    batched_events: *mut GarbageCollectionBatchedEvents<GarbageCollectionFullMainThreadIncrementalSweep>,
    isolate: *mut Isolate,
) {
    Recorder::AddMainThreadEvent_fa42(
        (*Isolate::metrics_recorder(isolate)).op_arrow(),
        batched_events,
        GetContextId(isolate),
    );
    GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalSweep>::op_assign(
        batched_events,
        &mut rt::scoped(GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalSweep> {
            events: vector_2f5f::new(),
        })
        .0,
    );
}

impl GCTracer {
    pub unsafe fn ReportFullCycleToRecorder(this: *mut Self) {
        let cpp_heap = CppHeap::From(Heap::cpp_heap((*this).heap_));
        let recorder = Isolate::metrics_recorder(Heap::isolate((*this).heap_));
        if !Recorder::HasEmbedderRecorder((*recorder).op_arrow()) {
            GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalMark>::op_assign(
                &raw mut (*this).incremental_mark_batched_events_,
                &mut rt::scoped(GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalMark> {
                    events: vector_06e0::new(),
                })
                .0,
            );
            GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalSweep>::op_assign(
                &raw mut (*this).incremental_sweep_batched_events_,
                &mut rt::scoped(GarbageCollectionBatchedEvents::<GarbageCollectionFullMainThreadIncrementalSweep> {
                    events: vector_2f5f::new(),
                })
                .0,
            );
            CppHeap_MetricRecorderAdapter::ClearCachedEvents(CppHeap::GetMetricRecorder(cpp_heap));
            return;
        }
        if !vector_06e0::empty(&raw const (*this).incremental_mark_batched_events_.events) {
            FlushBatchedEvents_5805(&raw mut (*this).incremental_mark_batched_events_, Heap::isolate((*this).heap_));
        }
        if !vector_2f5f::empty(&raw const (*this).incremental_sweep_batched_events_.events) {
            FlushBatchedEvents_9def(&raw mut (*this).incremental_sweep_batched_events_, Heap::isolate((*this).heap_));
        }
        rt::local!(event, GarbageCollectionFullCycle);
        GarbageCollectionFullCycle::ctor(event);
        (*event).reason = (*this).current_.gc_reason;
        (*event).incremental_marking_reason = (*this).current_.incremental_marking_reason;
        (*event).growing_mode = (*this).current_.growing_mode;
        (*event).priority = (*this).current_.priority;
        (*event).reduce_memory = (*this).current_.reduce_memory;
        (*event).is_loading = (*this).current_.is_loading;
        (*event).is_input_handling = (*this).current_.is_input_handling;
        // Managed C++ heap statistics:
        CppHeap_MetricRecorderAdapter::FlushBatchedIncrementalEvents(CppHeap::GetMetricRecorder(cpp_heap));
        let optional_cppgc_event =
            CppHeap_MetricRecorderAdapter::ExtractLastFullGcEvent(CppHeap::GetMetricRecorder(cpp_heap));
        let cppgc_event =
            __Cr_optional_15d95::<MetricRecorder_GCCycle>::__Cr_value_const_bc41a(&raw const optional_cppgc_event);
        CopyTimeMetrics(&raw mut (*event).total_cpp, &raw const (*cppgc_event).total);
        CopyTimeMetrics(&raw mut (*event).main_thread_cpp, &raw const (*cppgc_event).main_thread);
        CopyTimeMetrics(&raw mut (*event).main_thread_atomic_cpp, &raw const (*cppgc_event).main_thread_atomic);
        CopyTimeMetrics_IncrementalPhases_ref(
            &raw mut (*event).main_thread_incremental_cpp,
            &raw const (*cppgc_event).main_thread_incremental,
        );
        CopySizeMetrics(&raw mut (*event).objects_cpp, &raw const (*cppgc_event).objects);
        CopySizeMetrics(&raw mut (*event).memory_cpp, &raw const (*cppgc_event).memory);
        (*event).collection_rate_cpp_in_percent = (*cppgc_event).collection_rate_in_percent;
        (*event).efficiency_cpp_in_bytes_per_us = (*cppgc_event).efficiency_in_bytes_per_us;
        (*event).main_thread_efficiency_cpp_in_bytes_per_us = (*cppgc_event).main_thread_efficiency_in_bytes_per_us;
        if (*this).total_duration_since_last_mark_compact_.IsZero() {
            (*event).collection_weight_cpp_in_percent = 0.0;
            (*event).main_thread_collection_weight_cpp_in_percent = 0.0;
        } else {
            (*event).collection_weight_cpp_in_percent = (*event).total_cpp.total_wall_clock_duration_in_us as f64
                / TimeDelta::InMicroseconds(&raw const (*this).total_duration_since_last_mark_compact_) as f64;
            (*event).main_thread_collection_weight_cpp_in_percent =
                (*event).main_thread_cpp.total_wall_clock_duration_in_us as f64
                    / TimeDelta::InMicroseconds(&raw const (*this).total_duration_since_last_mark_compact_) as f64;
        }
        // Unified heap statistics:
        let atomic_pause_duration = (*this).current_.scopes[19];
        let incremental_marking = (*this).current_.incremental_scopes[4]
            .duration
            .op_add((*this).current_.incremental_scopes[5].duration)
            .op_add((*this).current_.incremental_marking_duration);
        let incremental_sweeping = (*this).current_.incremental_scopes[6].duration;
        let overall_duration = atomic_pause_duration.op_add(incremental_marking).op_add(incremental_sweeping);
        let marking_background_duration = (*this).current_.scopes[152];
        let sweeping_background_duration = (*this).current_.scopes[153];
        let compact_background_duration = (*this).current_.scopes[150].op_add((*this).current_.scopes[151]);
        let background_duration =
            marking_background_duration.op_add(sweeping_background_duration).op_add(compact_background_duration);
        let atomic_marking_duration = (*this).current_.scopes[25].op_add((*this).current_.scopes[24]);
        let marking_duration = atomic_marking_duration.op_add(incremental_marking);
        let weak_duration = (*this).current_.scopes[20];
        let compact_duration =
            (*this).current_.scopes[22].op_add((*this).current_.scopes[23]).op_add((*this).current_.scopes[21]);
        let atomic_sweeping_duration = (*this).current_.scopes[26];
        let sweeping_duration = atomic_sweeping_duration.op_add(incremental_sweeping);
        (*event).main_thread_atomic.total_wall_clock_duration_in_us =
            TimeDelta::InMicroseconds(&raw const atomic_pause_duration);
        (*event).main_thread.total_wall_clock_duration_in_us = TimeDelta::InMicroseconds(&raw const overall_duration);
        (*event).total.total_wall_clock_duration_in_us =
            TimeDelta::InMicroseconds(&overall_duration.op_add(background_duration));
        (*event).main_thread_atomic.mark_wall_clock_duration_in_us =
            TimeDelta::InMicroseconds(&raw const atomic_marking_duration);
        (*event).main_thread.mark_wall_clock_duration_in_us = TimeDelta::InMicroseconds(&raw const marking_duration);
        (*event).total.mark_wall_clock_duration_in_us =
            TimeDelta::InMicroseconds(&marking_duration.op_add(marking_background_duration));
        (*event).total.weak_wall_clock_duration_in_us = TimeDelta::InMicroseconds(&raw const weak_duration);
        (*event).main_thread.weak_wall_clock_duration_in_us = (*event).total.weak_wall_clock_duration_in_us;
        (*event).main_thread_atomic.weak_wall_clock_duration_in_us =
            (*event).main_thread.weak_wall_clock_duration_in_us;
        (*event).main_thread.compact_wall_clock_duration_in_us = TimeDelta::InMicroseconds(&raw const compact_duration);
        (*event).main_thread_atomic.compact_wall_clock_duration_in_us =
            (*event).main_thread.compact_wall_clock_duration_in_us;
        (*event).total.compact_wall_clock_duration_in_us =
            TimeDelta::InMicroseconds(&compact_duration.op_add(compact_background_duration));
        (*event).main_thread_atomic.sweep_wall_clock_duration_in_us =
            TimeDelta::InMicroseconds(&raw const atomic_sweeping_duration);
        (*event).main_thread.sweep_wall_clock_duration_in_us = TimeDelta::InMicroseconds(&raw const sweeping_duration);
        (*event).total.sweep_wall_clock_duration_in_us =
            TimeDelta::InMicroseconds(&sweeping_duration.op_add(sweeping_background_duration));
        if (*this).current_.type_ == gc_tracer_event_type::INCREMENTAL_MARK_COMPACTOR {
            (*event).main_thread_incremental.mark_wall_clock_duration_in_us =
                TimeDelta::InMicroseconds(&raw const incremental_marking);
            (*event).incremental_marking_start_stop_wall_clock_duration_in_us = TimeDelta::InMicroseconds(
                &(*this).current_.start_time.base.op_sub_TimeTicks((*this).current_.incremental_marking_start_time),
            );
        } else {
            (*event).main_thread_incremental.mark_wall_clock_duration_in_us = -1;
        }
        // TODO(chromium:1154636): We always report the value of incremental sweeping,
        // even if it is zero.
        (*event).main_thread_incremental.sweep_wall_clock_duration_in_us =
            TimeDelta::InMicroseconds(&raw const incremental_sweeping);
        // Objects:
        (*event).objects.bytes_before = (*this).current_.start_object_size as isize;
        (*event).objects.bytes_after = (*this).current_.end_object_size as isize;
        (*event).objects.bytes_freed =
            (*this).current_.start_object_size.wrapping_sub((*this).current_.end_object_size) as isize;
        // Memory:
        (*event).memory.bytes_before = (*this).current_.start_memory_size as isize;
        (*event).memory.bytes_after = (*this).current_.end_memory_size as isize;
        (*event).memory.bytes_freed = if (*this).current_.start_memory_size > (*this).current_.end_memory_size {
            (*this).current_.start_memory_size.wrapping_sub((*this).current_.end_memory_size)
        } else {
            0usize
        } as isize;
        // Old generation Consumed Bytes:
        (*event).old_generation_consumed.bytes_baseline = (*this).current_.old_generation_consumed_baseline as isize;
        (*event).old_generation_consumed.bytes_limit = (*this).current_.old_generation_consumed_limit as isize;
        (*event).old_generation_consumed.bytes_current = (*this).current_.old_generation_consumed_current as isize;
        (*event).old_generation_consumed.bytes_max = (*this).current_.max_old_generation_memory as isize;
        // Global Consumed Bytes:
        (*event).global_consumed.bytes_baseline = (*this).current_.global_consumed_baseline as isize;
        (*event).global_consumed.bytes_limit = (*this).current_.global_consumed_limit as isize;
        (*event).global_consumed.bytes_current = (*this).current_.global_consumed_current as isize;
        (*event).global_consumed.bytes_max = (*this).current_.max_global_memory as isize;
        // External memory Bytes
        (*event).external_memory_bytes = (*this).current_.external_memory_bytes as isize;
        (*event).found_js_global_proxies = (*this).current_.found_js_global_proxies as isize;
        // Collection Rate:
        if (*event).objects.bytes_before == 0 {
            (*event).collection_rate_in_percent = 0.0;
        } else {
            (*event).collection_rate_in_percent =
                (*event).objects.bytes_freed as f64 / (*event).objects.bytes_before as f64;
        }
        // Efficiency:
        if (*event).objects.bytes_freed == 0 {
            (*event).efficiency_in_bytes_per_us = 0.0;
            (*event).main_thread_efficiency_in_bytes_per_us = 0.0;
        } else {
            // Here, event.main_thread or even event.total can be
            // zero if the clock resolution is not small enough and the entire GC was
            // very short, so the timed value was zero. This appears to happen on
            // Windows, see crbug.com/1338256 and crbug.com/1339180. In this case, we
            // are only here if the number of freed bytes is nonzero and the division
            // below produces an infinite value.
            (*event).efficiency_in_bytes_per_us =
                (*event).objects.bytes_freed as f64 / (*event).total.total_wall_clock_duration_in_us as f64;
            (*event).main_thread_efficiency_in_bytes_per_us =
                (*event).objects.bytes_freed as f64 / (*event).main_thread.total_wall_clock_duration_in_us as f64;
        }
        if (*this).total_duration_since_last_mark_compact_.IsZero() {
            (*event).collection_weight_in_percent = 0.0;
            (*event).main_thread_collection_weight_in_percent = 0.0;
        } else {
            (*event).total_duration_since_last_mark_compact =
                TimeDelta::InMicroseconds(&raw const (*this).total_duration_since_last_mark_compact_);
            (*event).collection_weight_in_percent = (*event).total.total_wall_clock_duration_in_us as f64
                / TimeDelta::InMicroseconds(&raw const (*this).total_duration_since_last_mark_compact_) as f64;
            (*event).main_thread_collection_weight_in_percent = (*event).main_thread.total_wall_clock_duration_in_us
                as f64
                / TimeDelta::InMicroseconds(&raw const (*this).total_duration_since_last_mark_compact_) as f64;
        }
        Recorder::AddMainThreadEvent_GarbageCollectionFullCycle(
            (*recorder).op_arrow(),
            event,
            GetContextId(Heap::isolate((*this).heap_)),
        );
    }

    pub unsafe fn ReportIncrementalMarkingStepToRecorder(this: *mut Self, v8_duration: f64) {
        let recorder = Isolate::metrics_recorder(Heap::isolate((*this).heap_));
        if !Recorder::HasEmbedderRecorder((*recorder).op_arrow()) {
            return;
        }
        vector_06e0::__Cr_emplace_back_1091_88b51(&raw mut (*this).incremental_mark_batched_events_.events);
        let cppgc_event = CppHeap_MetricRecorderAdapter::ExtractLastIncrementalMarkEvent(CppHeap::GetMetricRecorder(
            CppHeap::From(Heap::cpp_heap((*this).heap_)),
        ));
        if cppgc_event.base.base.base.base.base.__Cr_has_value_const_bef97() {
            (*vector_06e0::back(&raw mut (*this).incremental_mark_batched_events_.events))
                .cpp_wall_clock_duration_in_us =
                (*__Cr_optional_15d95::<MetricRecorder_MainThreadIncrementalMark>::__Cr_value_const_f94f7(
                    &raw const cppgc_event,
                ))
                .duration_us;
        }
        (*vector_06e0::back(&raw mut (*this).incremental_mark_batched_events_.events)).wall_clock_duration_in_us =
            rt::f64_to_isize(v8_duration * TimeConstants::kMicrosecondsPerMillisecond as f64);
        if vector_06e0::size(&raw const (*this).incremental_mark_batched_events_.events)
            == GCTracer_ReportIncrementalMarkingStepToRecorder_kMaxBatchedEvents as usize
        {
            FlushBatchedEvents_5805(&raw mut (*this).incremental_mark_batched_events_, Heap::isolate((*this).heap_));
        }
    }
}

pub const GCTracer_ReportIncrementalMarkingStepToRecorder_kMaxBatchedEvents: i32 =
    CppHeap_MetricRecorderAdapter::kMaxBatchedEvents;

impl GCTracer {
    pub unsafe fn ReportIncrementalSweepingStepToRecorder(this: *mut Self, v8_duration: f64) {
        let recorder = Isolate::metrics_recorder(Heap::isolate((*this).heap_));
        if !Recorder::HasEmbedderRecorder((*recorder).op_arrow()) {
            return;
        }
        vector_2f5f::__Cr_emplace_back_1091_7d6bd(&raw mut (*this).incremental_sweep_batched_events_.events);
        (*vector_2f5f::back(&raw mut (*this).incremental_sweep_batched_events_.events)).wall_clock_duration_in_us =
            rt::f64_to_isize(v8_duration * TimeConstants::kMicrosecondsPerMillisecond as f64);
        if vector_2f5f::size(&raw const (*this).incremental_sweep_batched_events_.events)
            == GCTracer_ReportIncrementalSweepingStepToRecorder_kMaxBatchedEvents as usize
        {
            FlushBatchedEvents_9def(&raw mut (*this).incremental_sweep_batched_events_, Heap::isolate((*this).heap_));
        }
    }
}

pub const GCTracer_ReportIncrementalSweepingStepToRecorder_kMaxBatchedEvents: i32 =
    CppHeap_MetricRecorderAdapter::kMaxBatchedEvents;

impl GCTracer {
    pub unsafe fn ReportYoungCycleToRecorder(this: *mut Self) {
        let recorder = Isolate::metrics_recorder(Heap::isolate((*this).heap_));
        let cpp_heap = CppHeap::From(Heap::cpp_heap((*this).heap_));
        if !Recorder::HasEmbedderRecorder((*recorder).op_arrow()) {
            CppHeap_MetricRecorderAdapter::ClearCachedYoungEvents(CppHeap::GetMetricRecorder(cpp_heap));
            return;
        }
        rt::local!(event, GarbageCollectionYoungCycle);
        GarbageCollectionYoungCycle::ctor(event);
        // Reason:
        (*event).reason = (*this).current_.gc_reason;
        (*event).priority = (*this).current_.priority;
        // Managed C++ heap statistics:
        if HeapBase::generational_gc_supported(cpp_heap as *const HeapBase) {
            let metric_recorder = CppHeap::GetMetricRecorder(cpp_heap);
            let optional_cppgc_event = CppHeap_MetricRecorderAdapter::ExtractLastYoungGcEvent(metric_recorder);
            // We bail out from Oilpan's young GC if the full GC is already in progress.
            // Check here if the young generation event was reported.
            if __Cr_optional_15d95::<MetricRecorder_GCCycle>::__Cr_to_bool_const_58295(&raw const optional_cppgc_event)
            {
                let cppgc_event = __Cr_optional_15d95::<MetricRecorder_GCCycle>::__Cr_value_const_bc41a(
                    &raw const optional_cppgc_event,
                );
                CopyTimeMetrics(&raw mut (*event).total_cpp, &raw const (*cppgc_event).total);
                CopySizeMetrics(&raw mut (*event).objects_cpp, &raw const (*cppgc_event).objects);
                CopySizeMetrics(&raw mut (*event).memory_cpp, &raw const (*cppgc_event).memory);
                (*event).collection_rate_cpp_in_percent = (*cppgc_event).collection_rate_in_percent;
                (*event).efficiency_cpp_in_bytes_per_us = (*cppgc_event).efficiency_in_bytes_per_us;
                (*event).main_thread_efficiency_cpp_in_bytes_per_us =
                    (*cppgc_event).main_thread_efficiency_in_bytes_per_us;
            }
        }
        // Total:
        let total_wall_clock_duration = YoungGenerationWallTime(&raw const (*this).current_);
        // TODO(chromium:1154636): Consider adding BACKGROUND_YOUNG_ARRAY_BUFFER_SWEEP
        // (both for the case of the scavenger and the minor mark-sweeper).
        (*event).total_wall_clock_duration_in_us = TimeDelta::InMicroseconds(&raw const total_wall_clock_duration);
        // MainThread:
        let main_thread_wall_clock_duration = (*this).current_.scopes[119].op_add((*this).current_.scopes[90]);
        (*event).main_thread_wall_clock_duration_in_us =
            TimeDelta::InMicroseconds(&raw const main_thread_wall_clock_duration);
        // Collection Rate:
        if (*this).current_.young_object_size == 0 {
            (*event).collection_rate_in_percent = 0.0;
        } else {
            (*event).collection_rate_in_percent =
                (*this).current_.survived_young_object_size as f64 / (*this).current_.young_object_size as f64;
        }
        // Efficiency:
        //
        // It's possible that time durations are rounded/clamped to zero, in which
        // case we report infinity efficiency.
        let freed_bytes =
            (*this).current_.young_object_size.wrapping_sub((*this).current_.survived_young_object_size) as f64;
        (*event).efficiency_in_bytes_per_us = if total_wall_clock_duration.IsZero() {
            f64::INFINITY
        } else {
            freed_bytes / TimeDelta::InMicroseconds(&raw const total_wall_clock_duration) as f64
        };
        (*event).main_thread_efficiency_in_bytes_per_us = if main_thread_wall_clock_duration.IsZero() {
            f64::INFINITY
        } else {
            freed_bytes / TimeDelta::InMicroseconds(&raw const main_thread_wall_clock_duration) as f64
        };
        Recorder::AddMainThreadEvent_GarbageCollectionYoungCycle(
            (*recorder).op_arrow(),
            event,
            GetContextId(Heap::isolate((*this).heap_)),
        );
    }

    pub unsafe fn GetCurrentCollector(this: *const Self) -> GarbageCollector {
        match (*this).current_.type_ {
            gc_tracer_event_type::SCAVENGER => return garbage_collector::SCAVENGER,
            gc_tracer_event_type::MARK_COMPACTOR | gc_tracer_event_type::INCREMENTAL_MARK_COMPACTOR => {
                return garbage_collector::MARK_COMPACTOR;
            }
            gc_tracer_event_type::MINOR_MARK_SWEEPER | gc_tracer_event_type::INCREMENTAL_MINOR_MARK_SWEEPER => {
                return garbage_collector::MINOR_MARK_SWEEPER;
            }
            gc_tracer_event_type::START => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn UpdateCurrentEventPriority(this: *mut Self, priority: Isolate_Priority) {
        // If the priority is changed, reset the priority field to denote a mixed
        // priority cycle.
        if !(*this).current_.priority.base.base.base.base.base.__Cr_has_value_const_bef97()
            || __Cr_op_eq_T_T_206_3472d(&raw const (*this).current_.priority, &raw const priority)
        {
            return;
        }
        __Cr_optional_15d95::<i32>::op_assign_nullopt_t(&raw mut (*this).current_.priority, nullopt);
    }
}

pub type YoungGenerationSpeedMode = u32;
pub const kUpToAndIncludingAtomicPause: YoungGenerationSpeedMode = 0;
pub const kOnlyAtomicPause: YoungGenerationSpeedMode = 1;

/// GCTracer collects and prints ONE line after each garbage collector
/// invocation IFF --trace_gc is used.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracer {
    /// Pointer to the heap that owns this tracer.
    pub heap_: *mut Heap,
    /// Current tracer event. Populated during Start/Stop cycle. Valid after Stop()
    /// has returned.
    pub current_: GCTracer_Event,
    /// Previous tracer event.
    pub previous_: GCTracer_Event,
    /// The starting time of the observable pause if set.
    pub start_of_observable_pause_: __Cr_optional_15d95<TimeTicks>,
    pub epoch_: u32,
    /// Incremental marking speed for major GCs. Marking for minor GCs is ignored.
    pub recorded_major_incremental_marking_speed_: f64,
    pub average_time_to_incremental_marking_task_: __Cr_optional_15d95<TimeDelta>,
    /// This is not the general last marking start time as it's only updated when
    /// we reach the minimum threshold for code flushing which is 1 sec.
    pub last_marking_start_time_for_code_flushing_: __Cr_optional_15d95<TimeTicks>,
    pub code_flushing_increase_s_: u16,
    /// Incremental scopes carry more information than just the duration. The infos
    /// here are merged back upon starting/stopping the GC tracer.
    pub incremental_scopes_: [GCTracer_IncrementalInfos; GCTracer_Scope::NUMBER_OF_INCREMENTAL_SCOPES as usize],
    /// Timestamp and allocation counter at the last sampled allocation event.
    pub allocation_time_: TimeTicks,
    pub new_space_allocation_counter_bytes_: usize,
    pub old_generation_allocation_counter_bytes_: usize,
    pub embedder_allocation_counter_bytes_: usize,
    pub external_allocation_counter_bytes_: usize,
    pub combined_mark_compact_speed_cache_: __Cr_optional_15d95<f64>,
    /// Used for computing average mutator utilization.
    pub average_mutator_duration_: f64,
    pub average_mark_compact_duration_: f64,
    pub current_mark_compact_mutator_utilization_: f64,
    /// The end of the last mark-compact GC. Is set to isolate/heap setup time
    /// before the first one.
    pub previous_mark_compact_end_time_: TimeTicks,
    pub total_duration_since_last_mark_compact_: TimeDelta,
    pub recorded_compactions_: RingBuffer<BytesAndDuration>,
    pub recorded_incremental_mark_compacts_: RingBuffer<BytesAndDuration>,
    pub recorded_mark_compacts_: RingBuffer<BytesAndDuration>,
    pub recorded_major_totals_: RingBuffer<BytesAndDuration>,
    pub recorded_embedder_marking_: RingBuffer<BytesAndDuration>,
    pub new_generation_allocations_: SmoothedBytesAndDuration,
    pub old_generation_allocations_: SmoothedBytesAndDuration,
    pub embedder_generation_allocations_: SmoothedBytesAndDuration,
    pub external_allocations_: SmoothedBytesAndDuration,
    /// Estimate for young generation speed. Based on walltime and concurrency
    /// estimates.
    pub recorded_minor_gc_per_thread_: RingBuffer<BytesAndDuration>,
    pub recorded_minor_gc_atomic_pause_: RingBuffer<BytesAndDuration>,
    pub recorded_survival_ratios_: RingBuffer<f64>,
    /// A full GC cycle stops only when both v8 and cppgc (if available) GCs have
    /// finished sweeping.
    pub notified_full_sweeping_completed_: bool,
    pub notified_full_cppgc_completed_: bool,
    pub full_cppgc_completed_during_minor_gc_: bool,
    pub notified_young_sweeping_completed_: bool,
    /// Similar to full GCs, a young GC cycle stops only when both v8 and cppgc GCs
    /// have finished sweeping.
    pub notified_young_cppgc_completed_: bool,
    /// Keep track whether the young cppgc GC was scheduled (as opposed to full
    /// cycles, for young cycles cppgc is not always scheduled).
    pub notified_young_cppgc_running_: bool,
    /// When a full GC cycle is interrupted by a young generation GC cycle, the
    /// |previous_| event is used as temporary storage for the |current_| event
    /// that corresponded to the full GC cycle, and this field is set to true.
    pub young_gc_during_full_gc_sweeping_: bool,
    pub incremental_mark_batched_events_:
        GarbageCollectionBatchedEvents<GarbageCollectionFullMainThreadIncrementalMark>,
    pub incremental_sweep_batched_events_:
        GarbageCollectionBatchedEvents<GarbageCollectionFullMainThreadIncrementalSweep>,
    pub background_scopes_mutex_: Mutex,
    pub background_scopes_: [TimeDelta; GCTracer_Scope::NUMBER_OF_SCOPES as usize],
    pub named_tracks_: unique_ptr_NamedTracks,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracer_IncrementalInfos {
    pub duration: TimeDelta,
    pub longest_step: TimeDelta,
    pub steps: i32,
}

impl GCTracer_IncrementalInfos {
    #[inline]
    pub unsafe fn new() -> Self { Self { duration: TimeDelta::new(), longest_step: TimeDelta::new(), steps: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracer_Scope {
    pub tracer_: *mut GCTracer,
    pub scope_: GCTracer_Scope_ScopeId,
    pub start_time_: TimeTicks,
}

impl rt::Destroy for GCTracer_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut GCTracer_Scope) { GCTracer_Scope::dtor(this) }
}

pub type GCTracer_Scope_ScopeId = u32;
impl GCTracer_Scope {
    pub const MC_INCREMENTAL: GCTracer_Scope_ScopeId = 0;
    pub const MC_INCREMENTAL_EMBEDDER_TRACING: GCTracer_Scope_ScopeId = 1;
    pub const MC_INCREMENTAL_EXTERNAL_EPILOGUE: GCTracer_Scope_ScopeId = 2;
    pub const MC_INCREMENTAL_EXTERNAL_PROLOGUE: GCTracer_Scope_ScopeId = 3;
    pub const MC_INCREMENTAL_LAYOUT_CHANGE: GCTracer_Scope_ScopeId = 4;
    pub const MC_INCREMENTAL_START: GCTracer_Scope_ScopeId = 5;
    pub const MC_INCREMENTAL_SWEEPING: GCTracer_Scope_ScopeId = 6;
    pub const MINOR_MS_INCREMENTAL_START: GCTracer_Scope_ScopeId = 7;
    pub const HEAP_EMBEDDER_TRACING_EPILOGUE: GCTracer_Scope_ScopeId = 8;
    pub const HEAP_ENSURE_SWEEPING_COMPLETED: GCTracer_Scope_ScopeId = 9;
    pub const HEAP_EPILOGUE: GCTracer_Scope_ScopeId = 10;
    pub const HEAP_EPILOGUE_SAFEPOINT: GCTracer_Scope_ScopeId = 11;
    pub const HEAP_EXTERNAL_EPILOGUE: GCTracer_Scope_ScopeId = 12;
    pub const HEAP_EXTERNAL_NEAR_HEAP_LIMIT: GCTracer_Scope_ScopeId = 13;
    pub const HEAP_EXTERNAL_PROLOGUE: GCTracer_Scope_ScopeId = 14;
    pub const HEAP_EXTERNAL_SECOND_PASS_CALLBACKS: GCTracer_Scope_ScopeId = 15;
    pub const HEAP_EXTERNAL_WEAK_GLOBAL_HANDLES: GCTracer_Scope_ScopeId = 16;
    pub const HEAP_PROLOGUE: GCTracer_Scope_ScopeId = 17;
    pub const HEAP_PROLOGUE_SAFEPOINT: GCTracer_Scope_ScopeId = 18;
    pub const MARK_COMPACTOR: GCTracer_Scope_ScopeId = 19;
    pub const MC_CLEAR: GCTracer_Scope_ScopeId = 20;
    pub const MC_EPILOGUE: GCTracer_Scope_ScopeId = 21;
    pub const MC_EVACUATE: GCTracer_Scope_ScopeId = 22;
    pub const MC_FINISH: GCTracer_Scope_ScopeId = 23;
    pub const MC_MARK: GCTracer_Scope_ScopeId = 24;
    pub const MC_PROLOGUE: GCTracer_Scope_ScopeId = 25;
    pub const MC_SWEEP: GCTracer_Scope_ScopeId = 26;
    pub const MC_CLEAR_DEPENDENT_CODE: GCTracer_Scope_ScopeId = 27;
    pub const MC_CLEAR_EXTERNAL_STRING_TABLE: GCTracer_Scope_ScopeId = 28;
    pub const MC_CLEAR_FLUSHABLE_BYTECODE: GCTracer_Scope_ScopeId = 29;
    pub const MC_CLEAR_FLUSHED_JS_FUNCTIONS: GCTracer_Scope_ScopeId = 30;
    pub const MC_CLEAR_JOIN_JOB: GCTracer_Scope_ScopeId = 31;
    pub const MC_CLEAR_JS_WEAK_REFERENCES: GCTracer_Scope_ScopeId = 32;
    pub const MC_CLEAR_MAPS: GCTracer_Scope_ScopeId = 33;
    pub const MC_CLEAR_SLOTS_BUFFER: GCTracer_Scope_ScopeId = 34;
    pub const MC_CLEAR_SWEEP_CODE_POINTER_TABLE: GCTracer_Scope_ScopeId = 35;
    pub const MC_CLEAR_SWEEP_EXTERNAL_POINTER_TABLE: GCTracer_Scope_ScopeId = 36;
    pub const MC_CLEAR_SWEEP_JS_DISPATCH_TABLE: GCTracer_Scope_ScopeId = 37;
    pub const MC_CLEAR_SWEEP_TRUSTED_POINTER_TABLE: GCTracer_Scope_ScopeId = 38;
    pub const MC_CLEAR_SWEEP_WASM_CODE_POINTER_TABLE: GCTracer_Scope_ScopeId = 39;
    pub const MC_CLEAR_WEAK_COLLECTIONS: GCTracer_Scope_ScopeId = 40;
    pub const MC_CLEAR_WEAK_GLOBAL_HANDLES: GCTracer_Scope_ScopeId = 41;
    pub const MC_CLEAR_WEAK_LISTS: GCTracer_Scope_ScopeId = 42;
    pub const MC_CLEAR_WEAK_REFERENCES_JOIN_FILTER_JOB: GCTracer_Scope_ScopeId = 43;
    pub const MC_CLEAR_WEAK_REFERENCES_NON_TRIVIAL: GCTracer_Scope_ScopeId = 44;
    pub const MC_CLEAR_WEAK_REFERENCES_TRIVIAL: GCTracer_Scope_ScopeId = 45;
    pub const MC_CLEAR_WEAK_REFERENCES_TRUSTED: GCTracer_Scope_ScopeId = 46;
    pub const MC_COMPLETE_SWEEP_ARRAY_BUFFERS: GCTracer_Scope_ScopeId = 47;
    pub const MC_COMPLETE_SWEEPING: GCTracer_Scope_ScopeId = 48;
    pub const MC_EVACUATE_CANDIDATES: GCTracer_Scope_ScopeId = 49;
    pub const MC_EVACUATE_COPY: GCTracer_Scope_ScopeId = 50;
    pub const MC_EVACUATE_COPY_PARALLEL: GCTracer_Scope_ScopeId = 51;
    pub const MC_EVACUATE_EPILOGUE: GCTracer_Scope_ScopeId = 52;
    pub const MC_EVACUATE_PIN_PAGES: GCTracer_Scope_ScopeId = 53;
    pub const MC_EVACUATE_PROLOGUE: GCTracer_Scope_ScopeId = 54;
    pub const MC_EVACUATE_REBALANCE: GCTracer_Scope_ScopeId = 55;
    pub const MC_EVACUATE_UPDATE_POINTERS: GCTracer_Scope_ScopeId = 56;
    pub const MC_EVACUATE_UPDATE_POINTERS_CLIENT_HEAPS: GCTracer_Scope_ScopeId = 57;
    pub const MC_EVACUATE_UPDATE_POINTERS_PARALLEL: GCTracer_Scope_ScopeId = 58;
    pub const MC_EVACUATE_UPDATE_POINTERS_SLOTS_MAIN: GCTracer_Scope_ScopeId = 59;
    pub const MC_EVACUATE_UPDATE_POINTERS_TO_NEW_ROOTS: GCTracer_Scope_ScopeId = 60;
    pub const MC_EVACUATE_UPDATE_POINTERS_WEAK: GCTracer_Scope_ScopeId = 61;
    pub const MC_EVACUATE_UPDATE_POINTERS_POINTER_TABLES: GCTracer_Scope_ScopeId = 62;
    pub const MC_FINISH_SWEEP_ARRAY_BUFFERS: GCTracer_Scope_ScopeId = 63;
    pub const MC_MARK_CLIENT_HEAPS: GCTracer_Scope_ScopeId = 64;
    pub const MC_MARK_EMBEDDER_PROLOGUE: GCTracer_Scope_ScopeId = 65;
    pub const MC_MARK_EMBEDDER_TRACING: GCTracer_Scope_ScopeId = 66;
    pub const MC_MARK_FINISH_INCREMENTAL: GCTracer_Scope_ScopeId = 67;
    pub const MC_MARK_FULL_CLOSURE_PARALLEL: GCTracer_Scope_ScopeId = 68;
    pub const MC_MARK_FULL_CLOSURE_PARALLEL_JOIN: GCTracer_Scope_ScopeId = 69;
    pub const MC_MARK_FULL_CLOSURE_SERIAL: GCTracer_Scope_ScopeId = 70;
    pub const MC_MARK_RETAIN_MAPS: GCTracer_Scope_ScopeId = 71;
    pub const MC_MARK_ROOTS: GCTracer_Scope_ScopeId = 72;
    pub const MC_MARK_FULL_CLOSURE: GCTracer_Scope_ScopeId = 73;
    pub const MC_MARK_WEAK_CLOSURE_EPHEMERON_MARKING: GCTracer_Scope_ScopeId = 74;
    pub const MC_MARK_WEAK_CLOSURE_EPHEMERON_LINEAR: GCTracer_Scope_ScopeId = 75;
    pub const MC_MARK_VERIFY: GCTracer_Scope_ScopeId = 76;
    pub const MC_SWEEP_CODE: GCTracer_Scope_ScopeId = 77;
    pub const MC_SWEEP_CODE_LO: GCTracer_Scope_ScopeId = 78;
    pub const MC_SWEEP_LO: GCTracer_Scope_ScopeId = 79;
    pub const MC_SWEEP_MAP: GCTracer_Scope_ScopeId = 80;
    pub const MC_SWEEP_NEW: GCTracer_Scope_ScopeId = 81;
    pub const MC_SWEEP_NEW_LO: GCTracer_Scope_ScopeId = 82;
    pub const MC_SWEEP_OLD: GCTracer_Scope_ScopeId = 83;
    pub const MC_SWEEP_SHARED: GCTracer_Scope_ScopeId = 84;
    pub const MC_SWEEP_SHARED_LO: GCTracer_Scope_ScopeId = 85;
    pub const MC_SWEEP_TRUSTED: GCTracer_Scope_ScopeId = 86;
    pub const MC_SWEEP_TRUSTED_LO: GCTracer_Scope_ScopeId = 87;
    pub const MC_SWEEP_START_JOBS: GCTracer_Scope_ScopeId = 88;
    pub const MC_WEAKNESS_HANDLING: GCTracer_Scope_ScopeId = 89;
    pub const MINOR_MARK_SWEEPER: GCTracer_Scope_ScopeId = 90;
    pub const MINOR_MS: GCTracer_Scope_ScopeId = 91;
    pub const MINOR_MS_CLEAR: GCTracer_Scope_ScopeId = 92;
    pub const MINOR_MS_FINISH: GCTracer_Scope_ScopeId = 93;
    pub const MINOR_MS_MARK: GCTracer_Scope_ScopeId = 94;
    pub const MINOR_MS_SWEEP: GCTracer_Scope_ScopeId = 95;
    pub const MINOR_MS_CLEAR_STRING_TABLE: GCTracer_Scope_ScopeId = 96;
    pub const MINOR_MS_CLEAR_WEAK_GLOBAL_HANDLES: GCTracer_Scope_ScopeId = 97;
    pub const MINOR_MS_COMPLETE_SWEEP_ARRAY_BUFFERS: GCTracer_Scope_ScopeId = 98;
    pub const MINOR_MS_COMPLETE_SWEEPING: GCTracer_Scope_ScopeId = 99;
    pub const MINOR_MS_MARK_FINISH_INCREMENTAL: GCTracer_Scope_ScopeId = 100;
    pub const MINOR_MS_MARK_PARALLEL: GCTracer_Scope_ScopeId = 101;
    pub const MINOR_MS_MARK_INCREMENTAL_SEED: GCTracer_Scope_ScopeId = 102;
    pub const MINOR_MS_MARK_SEED: GCTracer_Scope_ScopeId = 103;
    pub const MINOR_MS_MARK_TRACED_HANDLES: GCTracer_Scope_ScopeId = 104;
    pub const MINOR_MS_MARK_CONSERVATIVE_STACK: GCTracer_Scope_ScopeId = 105;
    pub const MINOR_MS_MARK_CLOSURE_PARALLEL: GCTracer_Scope_ScopeId = 106;
    pub const MINOR_MS_MARK_CLOSURE: GCTracer_Scope_ScopeId = 107;
    pub const MINOR_MS_MARK_EMBEDDER_PROLOGUE: GCTracer_Scope_ScopeId = 108;
    pub const MINOR_MS_MARK_EMBEDDER_TRACING: GCTracer_Scope_ScopeId = 109;
    pub const MINOR_MS_MARK_VERIFY: GCTracer_Scope_ScopeId = 110;
    pub const MINOR_MS_INCREMENTAL_STEP: GCTracer_Scope_ScopeId = 111;
    pub const MINOR_MS_SWEEP_NEW: GCTracer_Scope_ScopeId = 112;
    pub const MINOR_MS_SWEEP_NEW_LO: GCTracer_Scope_ScopeId = 113;
    pub const MINOR_MS_SWEEP_UPDATE_STRING_TABLE: GCTracer_Scope_ScopeId = 114;
    pub const MINOR_MS_SWEEP_START_JOBS: GCTracer_Scope_ScopeId = 115;
    pub const MINOR_MS_FINISH_SWEEP_ARRAY_BUFFERS: GCTracer_Scope_ScopeId = 116;
    pub const MINOR_MS_FINISH_ENSURE_CAPACITY: GCTracer_Scope_ScopeId = 117;
    pub const SAFEPOINT: GCTracer_Scope_ScopeId = 118;
    pub const SCAVENGER: GCTracer_Scope_ScopeId = 119;
    pub const SCAVENGER_COMPLETE_SWEEP_ARRAY_BUFFERS: GCTracer_Scope_ScopeId = 120;
    pub const SCAVENGER_FREE_REMEMBERED_SET: GCTracer_Scope_ScopeId = 121;
    pub const SCAVENGER_RESIZE_NEW_SPACE: GCTracer_Scope_ScopeId = 122;
    pub const SCAVENGER_SCAVENGE: GCTracer_Scope_ScopeId = 123;
    pub const SCAVENGER_SCAVENGE_COLLECT_OLD_TO_NEW_PAGES: GCTracer_Scope_ScopeId = 124;
    pub const SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_IDENTIFY: GCTracer_Scope_ScopeId = 125;
    pub const SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_PROCESS: GCTracer_Scope_ScopeId = 126;
    pub const SCAVENGER_SCAVENGE_PARALLEL: GCTracer_Scope_ScopeId = 127;
    pub const SCAVENGER_SCAVENGE_PARALLEL_PHASE: GCTracer_Scope_ScopeId = 128;
    pub const SCAVENGER_SCAVENGE_PIN_OBJECTS_CONSERVATIVE: GCTracer_Scope_ScopeId = 129;
    pub const SCAVENGER_SCAVENGE_PIN_OBJECTS_PRECISE: GCTracer_Scope_ScopeId = 130;
    pub const SCAVENGER_SCAVENGE_ROOTS: GCTracer_Scope_ScopeId = 131;
    pub const SCAVENGER_SCAVENGE_STACK_ROOTS: GCTracer_Scope_ScopeId = 132;
    pub const SCAVENGER_SCAVENGE_WEAK: GCTracer_Scope_ScopeId = 133;
    pub const SCAVENGER_SCAVENGE_FINALIZE: GCTracer_Scope_ScopeId = 134;
    pub const SCAVENGER_SCAVENGE_RESTORE_AND_QUARANTINE_PINNED: GCTracer_Scope_ScopeId = 135;
    pub const SCAVENGER_SWEEP_ARRAY_BUFFERS: GCTracer_Scope_ScopeId = 136;
    pub const SCAVENGER_TRACED_HANDLES_COMPUTE_WEAKNESS_PARALLEL: GCTracer_Scope_ScopeId = 137;
    pub const SCAVENGER_TRACED_HANDLES_RESET_PARALLEL: GCTracer_Scope_ScopeId = 138;
    pub const TIME_TO_GLOBAL_SAFEPOINT: GCTracer_Scope_ScopeId = 139;
    pub const TIME_TO_SAFEPOINT: GCTracer_Scope_ScopeId = 140;
    pub const UNPARK: GCTracer_Scope_ScopeId = 141;
    pub const YOUNG_ARRAY_BUFFER_SWEEP: GCTracer_Scope_ScopeId = 142;
    pub const FULL_ARRAY_BUFFER_SWEEP: GCTracer_Scope_ScopeId = 143;
    pub const CONSERVATIVE_STACK_SCANNING: GCTracer_Scope_ScopeId = 144;
    pub const BACKGROUND_YOUNG_ARRAY_BUFFER_SWEEP: GCTracer_Scope_ScopeId = 145;
    pub const BACKGROUND_FULL_ARRAY_BUFFER_SWEEP: GCTracer_Scope_ScopeId = 146;
    pub const BACKGROUND_COLLECTION: GCTracer_Scope_ScopeId = 147;
    pub const BACKGROUND_UNPARK: GCTracer_Scope_ScopeId = 148;
    pub const BACKGROUND_SAFEPOINT: GCTracer_Scope_ScopeId = 149;
    pub const MC_BACKGROUND_EVACUATE_COPY: GCTracer_Scope_ScopeId = 150;
    pub const MC_BACKGROUND_EVACUATE_UPDATE_POINTERS: GCTracer_Scope_ScopeId = 151;
    pub const MC_BACKGROUND_MARKING: GCTracer_Scope_ScopeId = 152;
    pub const MC_BACKGROUND_SWEEPING: GCTracer_Scope_ScopeId = 153;
    pub const MC_CLEAR_STRING_TABLE: GCTracer_Scope_ScopeId = 154;
    pub const MINOR_MS_BACKGROUND_MARKING: GCTracer_Scope_ScopeId = 155;
    pub const MINOR_MS_BACKGROUND_SWEEPING: GCTracer_Scope_ScopeId = 156;
    pub const MINOR_MS_BACKGROUND_MARKING_CLOSURE: GCTracer_Scope_ScopeId = 157;
    pub const SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL: GCTracer_Scope_ScopeId = 158;
    pub const SCAVENGER_BACKGROUND_QUARANTINED_PAGE_SWEEPING: GCTracer_Scope_ScopeId = 159;
    pub const SCAVENGER_BACKGROUND_TRACED_HANDLES_RESET_PARALLEL: GCTracer_Scope_ScopeId = 160;
    pub const SCAVENGER_BACKGROUND_TRACED_HANDLES_COMPUTE_WEAKNESS_PARALLEL: GCTracer_Scope_ScopeId = 161;
    pub const NUMBER_OF_SCOPES: GCTracer_Scope_ScopeId = 162;
    pub const FIRST_INCREMENTAL_SCOPE: GCTracer_Scope_ScopeId = Self::MC_INCREMENTAL;
    pub const LAST_INCREMENTAL_SCOPE: GCTracer_Scope_ScopeId = Self::MC_INCREMENTAL_SWEEPING;
    pub const FIRST_SCOPE: GCTracer_Scope_ScopeId = Self::MC_INCREMENTAL;
    pub const NUMBER_OF_INCREMENTAL_SCOPES: GCTracer_Scope_ScopeId =
        (Self::LAST_INCREMENTAL_SCOPE as i32 - Self::FIRST_INCREMENTAL_SCOPE as i32 + 1) as u32;
    pub const FIRST_TOP_MC_SCOPE: GCTracer_Scope_ScopeId = Self::MC_CLEAR;
    pub const LAST_TOP_MC_SCOPE: GCTracer_Scope_ScopeId = Self::MC_SWEEP;
    pub const FIRST_BACKGROUND_SCOPE: GCTracer_Scope_ScopeId = Self::BACKGROUND_YOUNG_ARRAY_BUFFER_SWEEP;
    pub const LAST_BACKGROUND_SCOPE: GCTracer_Scope_ScopeId =
        Self::SCAVENGER_BACKGROUND_TRACED_HANDLES_COMPUTE_WEAKNESS_PARALLEL;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracer_Event {
    /// Type of the event.
    pub type_: GCTracer_Event_Type,
    /// State of the cycle corresponding to the event.
    pub state: GCTracer_Event_State,
    pub gc_reason: GarbageCollectionReason,
    pub incremental_marking_reason: GarbageCollectionReason,
    pub growing_mode: HeapGrowingMode,
    pub collector_reason: *const i8,
    /// The Isolate's priority during the current GC cycle. The priority is set
    /// when the cycle starts. If the priority changes before the cycle is
    /// finished, the priority will be reset to denote a mixed priority.
    pub priority: __Cr_optional_15d95<i32>,
    /// Timestamp set in the constructor.
    pub start_time: TimeTicks,
    /// Timestamp set in the destructor.
    pub end_time: TimeTicks,
    /// Memory reduction flag set.
    pub reduce_memory: bool,
    /// Whether the GC had to consider stacks (main thread or background).
    pub gc_with_stack: bool,
    /// Currently in loading state.
    pub is_loading: bool,
    /// Currently in input state.
    pub is_input_handling: bool,
    /// Size of objects in heap set in constructor.
    pub start_object_size: usize,
    /// Size of objects in heap set in destructor.
    pub end_object_size: usize,
    /// Size of memory allocated from OS set in constructor.
    pub start_memory_size: usize,
    /// Size of memory allocated from OS set in destructor.
    pub end_memory_size: usize,
    /// Consumed bytes used to evaluate old generation allocation limits.
    pub old_generation_consumed_baseline: usize,
    pub old_generation_consumed_limit: usize,
    pub old_generation_consumed_current: usize,
    pub max_old_generation_memory: usize,
    /// Consumed bytes used to evaluate global allocation limits.
    pub global_consumed_baseline: usize,
    pub global_consumed_limit: usize,
    pub global_consumed_current: usize,
    pub max_global_memory: usize,
    /// External memory at the start of GC.
    pub external_memory_bytes: usize,
    /// Total amount of space either wasted or contained in one of free lists
    /// before the current GC.
    pub start_holes_size: usize,
    /// Total amount of space either wasted or contained in one of free lists
    /// after the current GC.
    pub end_holes_size: usize,
    /// Consumed bytes in old generation before the current GC.
    pub start_old_generation_consumed_size: usize,
    /// Consumed bytes in old generation after the current GC.
    pub end_old_generation_consumed_size: usize,
    /// Consumed bytes globally before the current GC.
    pub start_global_consumed_size: usize,
    /// Consumed bytes globally after the current GC.
    pub end_global_consumed_size: usize,
    /// Size of young objects in constructor.
    pub young_object_size: usize,
    /// Size of survived young objects in destructor.
    pub survived_young_object_size: usize,
    /// Bytes marked incrementally for INCREMENTAL_MARK_COMPACTOR
    pub incremental_marking_bytes: usize,
    /// Number of JSGlobalProxy objects found during full GC.
    pub found_js_global_proxies: usize,
    /// Approximate number of threads that contributed in garbage collection.
    pub concurrency_estimate: usize,
    /// Duration (in ms) of incremental marking steps for
    /// INCREMENTAL_MARK_COMPACTOR.
    pub incremental_marking_duration: TimeDelta,
    pub incremental_marking_start_time: TimeTicks,
    /// Start/end of atomic/safepoint pause.
    pub start_atomic_pause_time: TimeTicks,
    pub end_atomic_pause_time: TimeTicks,
    /// Amounts of time spent in different scopes during GC.
    pub scopes: [TimeDelta; GCTracer_Scope::NUMBER_OF_SCOPES as usize],
    /// Holds details for incremental marking scopes.
    pub incremental_scopes: [GCTracer_IncrementalInfos; GCTracer_Scope::NUMBER_OF_INCREMENTAL_SCOPES as usize],
}

pub type GCTracer_Event_Type = i32;
pub mod gc_tracer_event_type {
    pub const SCAVENGER: i32 = 0;
    pub const MARK_COMPACTOR: i32 = 1;
    pub const INCREMENTAL_MARK_COMPACTOR: i32 = 2;
    pub const MINOR_MARK_SWEEPER: i32 = 3;
    pub const INCREMENTAL_MINOR_MARK_SWEEPER: i32 = 4;
    pub const START: i32 = 5;
}

/// The state diagram for a GC cycle:
///   (NOT_RUNNING) -----(StartCycle)----->
///   MARKING       --(StartAtomicPause)-->
///   ATOMIC        ---(StopAtomicPause)-->
///   SWEEPING      ------(StopCycle)-----> NOT_RUNNING
pub type GCTracer_Event_State = i32;
pub mod gc_tracer_event_state {
    pub const NOT_RUNNING: i32 = 0;
    pub const MARKING: i32 = 1;
    pub const ATOMIC: i32 = 2;
    pub const SWEEPING: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracer_RecordGCPhasesInfo {
    pub mode_: GCTracer_RecordGCPhasesInfo_Mode,
    pub trace_event_name_: *const i8,
    pub type_timer_: *mut TimedHistogram,
    pub type_priority_timer_: *mut TimedHistogram,
}

pub type GCTracer_RecordGCPhasesInfo_Mode = i32;
pub mod gc_tracer_record_gc_phases_info_mode {
    pub const None_: i32 = 0;
    pub const Scavenger: i32 = 1;
    pub const Finalize: i32 = 2;
}

impl GCTracer_RecordGCPhasesInfo {
    #[inline]
    pub unsafe fn mode(this: *const Self) -> GCTracer_RecordGCPhasesInfo_Mode { (*this).mode_ }

    /// The timers are based on Gc types and the kinds of GC being invoked.
    #[inline]
    pub unsafe fn type_timer(this: *const Self) -> *mut TimedHistogram { (*this).type_timer_ }

    #[inline]
    pub unsafe fn type_priority_timer(this: *const Self) -> *mut TimedHistogram { (*this).type_priority_timer_ }
}

impl GCTracer {
    pub const kConservativeSpeedInBytesPerMillisecond: f64 = 131072.0;
}

pub type GCTracer_MarkingType = i32;
pub mod gc_tracer_marking_type {
    pub const kAtomic: i32 = 0;
    pub const kIncremental: i32 = 1;
}

impl GCTracer {
    /// Use different decay rates here based on whether the allocation throughput
    /// is increasing or decreasing. We use 100ms as decay rate for increasing
    /// allocation rate and 1s as decay rate for decreasing allocation rate. So for
    /// example to get from an allocation rate  of 1GB/s down to 1MB/s it takes ~10
    /// seconds. But going from the 1MB/s back up to 1GB/s can be achieved in ~1
    /// second instead. This allows us to quickly react to spikes and at the same
    /// time we do not throttle down too much for short periods of idleness.
    /// Shrinking too quickly can result in e.g. prematurely reducing new space
    /// size.
    pub const kSmoothedAllocationSpeedIncreaseDecayRate: TimeDelta = TimeDelta { delta_: 100000 };

    pub const kSmoothedAllocationSpeedDeclineDecayRate: TimeDelta = TimeDelta { delta_: 1000000 };
}
