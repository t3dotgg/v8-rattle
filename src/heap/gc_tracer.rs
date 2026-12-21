// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/gc-tracer-inl.h, src/heap/gc-tracer.cc, src/heap/gc-tracer.h

use crate::builtin::__va_list_tag;
use crate::include::v8_internal::{GB, MB};
use crate::include::v8_isolate::IsolatePriority;
use crate::include::v8_metrics::{
    GarbageCollectionBatchedEvents, GarbageCollectionFullCycle, GarbageCollectionFullMainThreadBatchedIncrementalMark,
    GarbageCollectionFullMainThreadBatchedIncrementalSweep, GarbageCollectionPhases, GarbageCollectionSizes,
    GarbageCollectionYoungCycle, RecorderContextId,
};
use crate::include::v8_platform::JobDelegate;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::compare::{CmpUnspecifiedParam, gt_strong_ordering_2};
use crate::lib::memory::{allocator, default_delete, make_unique, unique_ptr};
use crate::lib::optional::{NULLOPT, optional_2, optional_3};
use crate::lib::span::span;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::utility::swap_mut;
use crate::lib::vector::vector;
use crate::src::base::atomicops::relaxed_atomic_increment_isize;
use crate::src::base::logging::{check_implies, unreachable, v8_fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::{TimeConstants, TimeDelta, TimeTicks};
use crate::src::base::ring_buffer::{BytesAndDurationBuffer, RingBuffer};
use crate::src::base::strings::vsnprintf;
use crate::src::base::vector::Vector;
use crate::src::common::globals::{
    GarbageCollectionReason, GarbageCollector, HeapGrowingMode, ThreadKind, to_string_garbage_collection_reason,
};
use crate::src::copies::base::logging::cmp_ge_impl;
use crate::src::copies::lib::optional::eq_value_isolate_priority;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::base::bytes::{BytesAndDuration, SmoothedBytesAndDuration, average_speed};
use crate::src::heap::base::unsafe_json_emitter::UnsafeJsonEmitter;
use crate::src::heap::cppgc_internal::metric_recorder::{GCCyclePhases, GCCycleSizes, IncrementalPhases};
use crate::src::heap::cppgc_js::cpp_heap::{CppHeap, MetricRecorderAdapter};
use crate::src::heap::heap::{Heap, PagedSpaceIterator};
use crate::src::heap::normal_page::NormalPage;
use crate::src::logging::counters::TimedHistogram;
use crate::src::logging::tracing_flags::TRACING_FLAGS_GC;
use crate::src::tracing::trace_event_no_perfetto::NamedTrack;
use crate::src::tracing::tracing_category_observer::TracingCategoryObserver;
use crate::src::utils::utils::print_isolate;
use rt::{Place as _, Ptr, Text as _};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_metrics::Recorder;
#[cfg(not(feature = "libv8.so"))]
use crate::src::logging::metrics::DynAddMainThreadEvent;
#[cfg(feature = "dchecks")]
use crate::{src::heap::cppgc_internal::metric_recorder::GCCycleType, src::heap::paged_spaces::PagedSpaceBase};

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum YoungGenerationSpeedMode {
    UpToAndIncludingAtomicPause,
    OnlyAtomicPause,
}

/// GCTracer collects and prints ONE line after each garbage collector
/// invocation IFF --trace_gc is used.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracer {
    /// Pointer to the heap that owns this tracer.
    pub heap: Ptr<Heap>,
    /// Current tracer event. Populated during Start/Stop cycle. Valid after stop()
    /// has returned.
    pub current: GCTracerEvent,
    /// Previous tracer event.
    pub previous: GCTracerEvent,
    /// The starting time of the observable pause if set.
    pub start_of_observable_pause: optional_3<TimeTicks>,
    pub epoch: u32,
    /// Incremental marking speed for major GCs. Marking for minor GCs is ignored.
    pub recorded_major_incremental_marking_speed: f64,
    pub average_time_to_incremental_marking_task: optional_3<TimeDelta>,
    /// This is not the general last marking start time as it's only updated when
    /// we reach the minimum threshold for code flushing which is 1 sec.
    pub last_marking_start_time_for_code_flushing: optional_3<TimeTicks>,
    pub code_flushing_increase_s: u16,
    /// Incremental scopes carry more information than just the duration. The infos
    /// here are merged back upon starting/stopping the GC tracer.
    pub incremental_scopes: [IncrementalInfos; ScopeId::NUMBER_OF_INCREMENTAL_SCOPES as usize],
    /// Timestamp and allocation counter at the last sampled allocation event.
    pub allocation_time: TimeTicks,
    pub new_space_allocation_counter_bytes: usize,
    pub old_generation_allocation_counter_bytes: usize,
    pub embedder_allocation_counter_bytes: usize,
    pub external_allocation_counter_bytes: usize,
    pub combined_mark_compact_speed_cache: optional_2<f64>,
    /// Used for computing average mutator utilization.
    pub average_mutator_duration: f64,
    pub average_mark_compact_duration: f64,
    pub current_mark_compact_mutator_utilization: f64,
    /// The end of the last mark-compact GC. Is set to isolate/heap setup time
    /// before the first one.
    pub previous_mark_compact_end_time: TimeTicks,
    pub total_duration_since_last_mark_compact: TimeDelta,
    pub recorded_compactions: BytesAndDurationBuffer,
    pub recorded_incremental_mark_compacts: BytesAndDurationBuffer,
    pub recorded_mark_compacts: BytesAndDurationBuffer,
    pub recorded_major_totals: BytesAndDurationBuffer,
    pub recorded_embedder_marking: BytesAndDurationBuffer,
    pub new_generation_allocations: SmoothedBytesAndDuration,
    pub old_generation_allocations: SmoothedBytesAndDuration,
    pub embedder_generation_allocations: SmoothedBytesAndDuration,
    pub external_allocations: SmoothedBytesAndDuration,
    /// Estimate for young generation speed. Based on walltime and concurrency
    /// estimates.
    pub recorded_minor_gc_per_thread: BytesAndDurationBuffer,
    pub recorded_minor_gc_atomic_pause: BytesAndDurationBuffer,
    pub recorded_survival_ratios: RingBuffer<f64>,
    /// A full GC cycle stops only when both v8 and cppgc (if available) GCs have
    /// finished sweeping.
    pub notified_full_sweeping_completed: bool,
    pub notified_full_cppgc_completed: bool,
    pub full_cppgc_completed_during_minor_gc: bool,
    pub notified_young_sweeping_completed: bool,
    /// Similar to full GCs, a young GC cycle stops only when both v8 and cppgc GCs
    /// have finished sweeping.
    pub notified_young_cppgc_completed: bool,
    /// Keep track whether the young cppgc GC was scheduled (as opposed to full
    /// cycles, for young cycles cppgc is not always scheduled).
    pub notified_young_cppgc_running: bool,
    /// When a full GC cycle is interrupted by a young generation GC cycle, the
    /// |previous| event is used as temporary storage for the |current| event
    /// that corresponded to the full GC cycle, and this field is set to true.
    pub young_gc_during_full_gc_sweeping: bool,
    pub incremental_mark_batched_events: GarbageCollectionFullMainThreadBatchedIncrementalMark,
    pub incremental_sweep_batched_events: GarbageCollectionFullMainThreadBatchedIncrementalSweep,
    pub background_scopes_mutex: Mutex,
    pub background_scopes: [TimeDelta; ScopeId::NUMBER_OF_SCOPES as usize],
    pub named_tracks: unique_ptr<NamedTracks, default_delete<NamedTracks>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalInfos {
    pub duration: TimeDelta,
    pub longest_step: TimeDelta,
    pub steps: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerScope {
    pub tracer: Ptr<GCTracer>,
    pub scope: ScopeId,
    pub start_time: TimeTicks,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScopeId {
    MC_INCREMENTAL,
    MC_INCREMENTAL_EMBEDDER_TRACING,
    MC_INCREMENTAL_EXTERNAL_EPILOGUE,
    MC_INCREMENTAL_EXTERNAL_PROLOGUE,
    MC_INCREMENTAL_LAYOUT_CHANGE,
    MC_INCREMENTAL_START,
    MC_INCREMENTAL_SWEEPING,
    MINOR_MS_INCREMENTAL_START,
    HEAP_EMBEDDER_TRACING_EPILOGUE,
    HEAP_ENSURE_SWEEPING_COMPLETED,
    HEAP_EPILOGUE,
    HEAP_EPILOGUE_SAFEPOINT,
    HEAP_EXTERNAL_EPILOGUE,
    HEAP_EXTERNAL_NEAR_HEAP_LIMIT,
    HEAP_EXTERNAL_PROLOGUE,
    HEAP_EXTERNAL_SECOND_PASS_CALLBACKS,
    HEAP_EXTERNAL_WEAK_GLOBAL_HANDLES,
    HEAP_PROLOGUE,
    HEAP_PROLOGUE_SAFEPOINT,
    MARK_COMPACTOR,
    MC_CLEAR,
    MC_EPILOGUE,
    MC_EVACUATE,
    MC_FINISH,
    MC_MARK,
    MC_PROLOGUE,
    MC_SWEEP,
    MC_CLEAR_DEPENDENT_CODE,
    MC_CLEAR_EXTERNAL_STRING_TABLE,
    MC_CLEAR_FLUSHABLE_BYTECODE,
    MC_CLEAR_FLUSHED_JS_FUNCTIONS,
    MC_CLEAR_JOIN_JOB,
    MC_CLEAR_JS_WEAK_REFERENCES,
    MC_CLEAR_MAPS,
    MC_CLEAR_SLOTS_BUFFER,
    MC_CLEAR_SWEEP_CODE_POINTER_TABLE,
    MC_CLEAR_SWEEP_EXTERNAL_POINTER_TABLE,
    MC_CLEAR_SWEEP_JS_DISPATCH_TABLE,
    MC_CLEAR_SWEEP_TRUSTED_POINTER_TABLE,
    MC_CLEAR_SWEEP_WASM_CODE_POINTER_TABLE,
    MC_CLEAR_WEAK_COLLECTIONS,
    MC_CLEAR_WEAK_GLOBAL_HANDLES,
    MC_CLEAR_WEAK_LISTS,
    MC_CLEAR_WEAK_REFERENCES_JOIN_FILTER_JOB,
    MC_CLEAR_WEAK_REFERENCES_NON_TRIVIAL,
    MC_CLEAR_WEAK_REFERENCES_TRIVIAL,
    MC_CLEAR_WEAK_REFERENCES_TRUSTED,
    MC_COMPLETE_SWEEP_ARRAY_BUFFERS,
    MC_COMPLETE_SWEEPING,
    MC_EVACUATE_CANDIDATES,
    MC_EVACUATE_COPY,
    MC_EVACUATE_COPY_PARALLEL,
    MC_EVACUATE_EPILOGUE,
    MC_EVACUATE_PIN_PAGES,
    MC_EVACUATE_PROLOGUE,
    MC_EVACUATE_REBALANCE,
    MC_EVACUATE_UPDATE_POINTERS,
    MC_EVACUATE_UPDATE_POINTERS_CLIENT_HEAPS,
    MC_EVACUATE_UPDATE_POINTERS_PARALLEL,
    MC_EVACUATE_UPDATE_POINTERS_SLOTS_MAIN,
    MC_EVACUATE_UPDATE_POINTERS_TO_NEW_ROOTS,
    MC_EVACUATE_UPDATE_POINTERS_WEAK,
    MC_EVACUATE_UPDATE_POINTERS_POINTER_TABLES,
    MC_FINISH_SWEEP_ARRAY_BUFFERS,
    MC_MARK_CLIENT_HEAPS,
    MC_MARK_EMBEDDER_PROLOGUE,
    MC_MARK_EMBEDDER_TRACING,
    MC_MARK_FINISH_INCREMENTAL,
    MC_MARK_FULL_CLOSURE_PARALLEL,
    MC_MARK_FULL_CLOSURE_PARALLEL_JOIN,
    MC_MARK_FULL_CLOSURE_SERIAL,
    MC_MARK_RETAIN_MAPS,
    MC_MARK_ROOTS,
    MC_MARK_FULL_CLOSURE,
    MC_MARK_WEAK_CLOSURE_EPHEMERON_MARKING,
    MC_MARK_WEAK_CLOSURE_EPHEMERON_LINEAR,
    MC_MARK_VERIFY,
    MC_SWEEP_CODE,
    MC_SWEEP_CODE_LO,
    MC_SWEEP_LO,
    MC_SWEEP_MAP,
    MC_SWEEP_NEW,
    MC_SWEEP_NEW_LO,
    MC_SWEEP_OLD,
    MC_SWEEP_SHARED,
    MC_SWEEP_SHARED_LO,
    MC_SWEEP_TRUSTED,
    MC_SWEEP_TRUSTED_LO,
    MC_SWEEP_START_JOBS,
    MC_WEAKNESS_HANDLING,
    MINOR_MARK_SWEEPER,
    MINOR_MS,
    MINOR_MS_CLEAR,
    MINOR_MS_FINISH,
    MINOR_MS_MARK,
    MINOR_MS_SWEEP,
    MINOR_MS_CLEAR_STRING_TABLE,
    MINOR_MS_CLEAR_WEAK_GLOBAL_HANDLES,
    MINOR_MS_COMPLETE_SWEEP_ARRAY_BUFFERS,
    MINOR_MS_COMPLETE_SWEEPING,
    MINOR_MS_MARK_FINISH_INCREMENTAL,
    MINOR_MS_MARK_PARALLEL,
    MINOR_MS_MARK_INCREMENTAL_SEED,
    MINOR_MS_MARK_SEED,
    MINOR_MS_MARK_TRACED_HANDLES,
    MINOR_MS_MARK_CONSERVATIVE_STACK,
    MINOR_MS_MARK_CLOSURE_PARALLEL,
    MINOR_MS_MARK_CLOSURE,
    MINOR_MS_MARK_EMBEDDER_PROLOGUE,
    MINOR_MS_MARK_EMBEDDER_TRACING,
    MINOR_MS_MARK_VERIFY,
    MINOR_MS_INCREMENTAL_STEP,
    MINOR_MS_SWEEP_NEW,
    MINOR_MS_SWEEP_NEW_LO,
    MINOR_MS_SWEEP_UPDATE_STRING_TABLE,
    MINOR_MS_SWEEP_START_JOBS,
    MINOR_MS_FINISH_SWEEP_ARRAY_BUFFERS,
    MINOR_MS_FINISH_ENSURE_CAPACITY,
    SAFEPOINT,
    SCAVENGER,
    SCAVENGER_COMPLETE_SWEEP_ARRAY_BUFFERS,
    SCAVENGER_FREE_REMEMBERED_SET,
    SCAVENGER_RESIZE_NEW_SPACE,
    SCAVENGER_SCAVENGE,
    SCAVENGER_SCAVENGE_COLLECT_OLD_TO_NEW_PAGES,
    SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_IDENTIFY,
    SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_PROCESS,
    SCAVENGER_SCAVENGE_PARALLEL,
    SCAVENGER_SCAVENGE_PARALLEL_PHASE,
    SCAVENGER_SCAVENGE_PIN_OBJECTS_CONSERVATIVE,
    SCAVENGER_SCAVENGE_PIN_OBJECTS_PRECISE,
    SCAVENGER_SCAVENGE_ROOTS,
    SCAVENGER_SCAVENGE_STACK_ROOTS,
    SCAVENGER_SCAVENGE_WEAK,
    SCAVENGER_SCAVENGE_FINALIZE,
    SCAVENGER_SCAVENGE_RESTORE_AND_QUARANTINE_PINNED,
    SCAVENGER_SWEEP_ARRAY_BUFFERS,
    SCAVENGER_TRACED_HANDLES_COMPUTE_WEAKNESS_PARALLEL,
    SCAVENGER_TRACED_HANDLES_RESET_PARALLEL,
    TIME_TO_GLOBAL_SAFEPOINT,
    TIME_TO_SAFEPOINT,
    UNPARK,
    YOUNG_ARRAY_BUFFER_SWEEP,
    FULL_ARRAY_BUFFER_SWEEP,
    CONSERVATIVE_STACK_SCANNING,
    BACKGROUND_YOUNG_ARRAY_BUFFER_SWEEP,
    BACKGROUND_FULL_ARRAY_BUFFER_SWEEP,
    BACKGROUND_COLLECTION,
    BACKGROUND_UNPARK,
    BACKGROUND_SAFEPOINT,
    MC_BACKGROUND_EVACUATE_COPY,
    MC_BACKGROUND_EVACUATE_UPDATE_POINTERS,
    MC_BACKGROUND_MARKING,
    MC_BACKGROUND_SWEEPING,
    MC_CLEAR_STRING_TABLE,
    MINOR_MS_BACKGROUND_MARKING,
    MINOR_MS_BACKGROUND_SWEEPING,
    MINOR_MS_BACKGROUND_MARKING_CLOSURE,
    SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL,
    SCAVENGER_BACKGROUND_QUARANTINED_PAGE_SWEEPING,
    SCAVENGER_BACKGROUND_TRACED_HANDLES_RESET_PARALLEL,
    SCAVENGER_BACKGROUND_TRACED_HANDLES_COMPUTE_WEAKNESS_PARALLEL,
    NUMBER_OF_SCOPES,
}

impl ScopeId {
    pub const FIRST_INCREMENTAL_SCOPE: Self = Self::MC_INCREMENTAL;

    pub const LAST_INCREMENTAL_SCOPE: Self = Self::MC_INCREMENTAL_SWEEPING;

    pub const FIRST_SCOPE: Self = Self::MC_INCREMENTAL;

    pub const NUMBER_OF_INCREMENTAL_SCOPES: Self = Self::MINOR_MS_INCREMENTAL_START;

    pub const FIRST_TOP_MC_SCOPE: Self = Self::MC_CLEAR;

    pub const LAST_TOP_MC_SCOPE: Self = Self::MC_SWEEP;

    pub const FIRST_BACKGROUND_SCOPE: Self = Self::BACKGROUND_YOUNG_ARRAY_BUFFER_SWEEP;

    pub const LAST_BACKGROUND_SCOPE: Self = Self::SCAVENGER_BACKGROUND_TRACED_HANDLES_COMPUTE_WEAKNESS_PARALLEL;
}

#[cfg(not(feature = "libv8.so"))]
impl ScopeId {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::NUMBER_OF_SCOPES as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl rt::Destroy for GCTracerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut GCTracerScope) { GCTracerScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCTracerEvent {
    /// Type of the event.
    pub type_: GCTracerEventType,
    /// State of the cycle corresponding to the event.
    pub state: EventState,
    pub gc_reason: GarbageCollectionReason,
    pub incremental_marking_reason: GarbageCollectionReason,
    pub growing_mode: HeapGrowingMode,
    pub collector_reason: Ptr<i8>,
    /// The Isolate's priority during the current GC cycle. The priority is set
    /// when the cycle starts. If the priority changes before the cycle is
    /// finished, the priority will be reset to denote a mixed priority.
    pub priority: optional_2<IsolatePriority>,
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
    pub scopes: [TimeDelta; ScopeId::NUMBER_OF_SCOPES as usize],
    /// Holds details for incremental marking scopes.
    pub incremental_scopes: [IncrementalInfos; ScopeId::NUMBER_OF_INCREMENTAL_SCOPES as usize],
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GCTracerEventType {
    SCAVENGER = 0,
    MARK_COMPACTOR = 1,
    INCREMENTAL_MARK_COMPACTOR = 2,
    MINOR_MARK_SWEEPER = 3,
    INCREMENTAL_MINOR_MARK_SWEEPER = 4,
    START = 5,
}

/// The state diagram for a GC cycle:
///   (NOT_RUNNING) -----(start_cycle)----->
///   MARKING       --(start_atomic_pause)-->
///   ATOMIC        ---(stop_atomic_pause)-->
///   SWEEPING      ------(stop_cycle)-----> NOT_RUNNING
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EventState {
    NOT_RUNNING,
    MARKING,
    ATOMIC,
    SWEEPING,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordGCPhasesInfo {
    pub mode: RecordGCPhasesInfoMode,
    pub trace_event_name: Ptr<i8>,
    pub type_timer: Ptr<TimedHistogram>,
    pub type_priority_timer: Ptr<TimedHistogram>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RecordGCPhasesInfoMode {
    None_,
    Scavenger,
    Finalize,
}

impl RecordGCPhasesInfo {
    #[inline]
    pub unsafe fn mode(&self) -> RecordGCPhasesInfoMode { self.mode }

    /// The timers are based on Gc types and the kinds of GC being invoked.
    #[inline]
    pub unsafe fn type_timer(&self) -> Ptr<TimedHistogram> { self.type_timer }

    #[inline]
    pub unsafe fn type_priority_timer(&self) -> Ptr<TimedHistogram> { self.type_priority_timer }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GCTracerMarkingType {
    Atomic,
    Incremental,
}

impl IncrementalInfos {
    #[inline]
    pub unsafe fn new() -> Self { Self { duration: TimeDelta::new(), longest_step: TimeDelta::new(), steps: 0 } }
}

impl GCTracer {
    pub const CONSERVATIVE_SPEED_IN_BYTES_PER_MILLISECOND: f64 = 131072.0;

    /// Use different decay rates here based on whether the allocation throughput
    /// is increasing or decreasing. We use 100ms as decay rate for increasing
    /// allocation rate and 1s as decay rate for decreasing allocation rate. So for
    /// example to get from an allocation rate  of 1GB/s down to 1MB/s it takes ~10
    /// seconds. But going from the 1MB/s back up to 1GB/s can be achieved in ~1
    /// second instead. This allows us to quickly react to spikes and at the same
    /// time we do not throttle down too much for short periods of idleness.
    /// Shrinking too quickly can result in e.g. prematurely reducing new space
    /// size.
    pub const SMOOTHED_ALLOCATION_SPEED_INCREASE_DECAY_RATE: TimeDelta = TimeDelta { delta: 100000 };

    pub const SMOOTHED_ALLOCATION_SPEED_DECLINE_DECAY_RATE: TimeDelta = TimeDelta { delta: 1000000 };
}

impl IncrementalInfos {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn add_assign(&self, delta: TimeDelta) -> Ptr<Self> {
        self.m().steps = self.steps.wrapping_add(1);
        self.duration.add_assign(delta);
        if gt_strong_ordering_2(delta.cmp(self.longest_step), CmpUnspecifiedParam { _empty: 0 }) {
            self.m().longest_step = delta;
        }
        self.p()
    }
}

impl GCTracerScope {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn new(tracer: Ptr<GCTracer>, scope: ScopeId, delegate: Ptr<JobDelegate>) -> Self {
        Self::with_thread_kind(
            tracer,
            scope,
            if delegate.is_joining_thread() { ThreadKind::Main } else { ThreadKind::Background },
        )
    }

    #[inline(always)]
    // DCHECK_IMPLIES(thread_kind == ThreadKind::Main, LocalHeap::Current()->is_main_thread());
    pub unsafe fn with_thread_kind(tracer: Ptr<GCTracer>, scope: ScopeId, thread_kind: ThreadKind) -> Self {
        Self { tracer, scope, start_time: TimeTicks::now() }
    }

    #[inline(always)]
    pub unsafe fn destroy(&self) {
        let duration = TimeTicks::now().sub(self.start_time);
        self.tracer.add_scope_sample(self.scope, duration);
        if matches!(self.scope, ScopeId::MC_INCREMENTAL | ScopeId::MC_INCREMENTAL_START) {
            // DCHECK_EQ(thread_kind, ThreadKind::Main);
            let long_task_stats = self.tracer.heap.isolate.get_current_long_task_stats();
            let v = duration.in_microseconds();
            long_task_stats.m().gc_full_incremental_wall_clock_duration_us =
                long_task_stats.gc_full_incremental_wall_clock_duration_us.wrapping_add(v);
        }
    }

    #[inline]
    pub unsafe fn needs_young_epoch(id: ScopeId) -> bool {
        match id {
            ScopeId::YOUNG_ARRAY_BUFFER_SWEEP => true,
            ScopeId::BACKGROUND_YOUNG_ARRAY_BUFFER_SWEEP => true,
            ScopeId::MINOR_MS_INCREMENTAL_START => true,
            ScopeId::MINOR_MARK_SWEEPER => true,
            ScopeId::MINOR_MS => true,
            ScopeId::MINOR_MS_CLEAR => true,
            ScopeId::MINOR_MS_FINISH => true,
            ScopeId::MINOR_MS_MARK => true,
            ScopeId::MINOR_MS_SWEEP => true,
            ScopeId::MINOR_MS_CLEAR_STRING_TABLE => true,
            ScopeId::MINOR_MS_CLEAR_WEAK_GLOBAL_HANDLES => true,
            ScopeId::MINOR_MS_COMPLETE_SWEEP_ARRAY_BUFFERS => true,
            ScopeId::MINOR_MS_COMPLETE_SWEEPING => true,
            ScopeId::MINOR_MS_MARK_FINISH_INCREMENTAL => true,
            ScopeId::MINOR_MS_MARK_PARALLEL => true,
            ScopeId::MINOR_MS_MARK_INCREMENTAL_SEED => true,
            ScopeId::MINOR_MS_MARK_SEED => true,
            ScopeId::MINOR_MS_MARK_TRACED_HANDLES => true,
            ScopeId::MINOR_MS_MARK_CONSERVATIVE_STACK => true,
            ScopeId::MINOR_MS_MARK_CLOSURE_PARALLEL => true,
            ScopeId::MINOR_MS_MARK_CLOSURE => true,
            ScopeId::MINOR_MS_MARK_EMBEDDER_PROLOGUE => true,
            ScopeId::MINOR_MS_MARK_EMBEDDER_TRACING => true,
            ScopeId::MINOR_MS_MARK_VERIFY => true,
            ScopeId::MINOR_MS_INCREMENTAL_STEP => true,
            ScopeId::MINOR_MS_SWEEP_NEW => true,
            ScopeId::MINOR_MS_SWEEP_NEW_LO => true,
            ScopeId::MINOR_MS_SWEEP_UPDATE_STRING_TABLE => true,
            ScopeId::MINOR_MS_SWEEP_START_JOBS => true,
            ScopeId::MINOR_MS_FINISH_SWEEP_ARRAY_BUFFERS => true,
            ScopeId::MINOR_MS_FINISH_ENSURE_CAPACITY => true,
            ScopeId::MINOR_MS_BACKGROUND_MARKING => true,
            ScopeId::MINOR_MS_BACKGROUND_SWEEPING => true,
            ScopeId::MINOR_MS_BACKGROUND_MARKING_CLOSURE => true,
            ScopeId::SCAVENGER => true,
            ScopeId::SCAVENGER_COMPLETE_SWEEP_ARRAY_BUFFERS => true,
            ScopeId::SCAVENGER_FREE_REMEMBERED_SET => true,
            ScopeId::SCAVENGER_RESIZE_NEW_SPACE => true,
            ScopeId::SCAVENGER_SCAVENGE => true,
            ScopeId::SCAVENGER_SCAVENGE_COLLECT_OLD_TO_NEW_PAGES => true,
            ScopeId::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_IDENTIFY => true,
            ScopeId::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_PROCESS => true,
            ScopeId::SCAVENGER_SCAVENGE_PARALLEL => true,
            ScopeId::SCAVENGER_SCAVENGE_PARALLEL_PHASE => true,
            ScopeId::SCAVENGER_SCAVENGE_PIN_OBJECTS_CONSERVATIVE => true,
            ScopeId::SCAVENGER_SCAVENGE_PIN_OBJECTS_PRECISE => true,
            ScopeId::SCAVENGER_SCAVENGE_ROOTS => true,
            ScopeId::SCAVENGER_SCAVENGE_STACK_ROOTS => true,
            ScopeId::SCAVENGER_SCAVENGE_WEAK => true,
            ScopeId::SCAVENGER_SCAVENGE_FINALIZE => true,
            ScopeId::SCAVENGER_SCAVENGE_RESTORE_AND_QUARANTINE_PINNED => true,
            ScopeId::SCAVENGER_SWEEP_ARRAY_BUFFERS => true,
            ScopeId::SCAVENGER_TRACED_HANDLES_COMPUTE_WEAKNESS_PARALLEL => true,
            ScopeId::SCAVENGER_TRACED_HANDLES_RESET_PARALLEL => true,
            ScopeId::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL => true,
            ScopeId::SCAVENGER_BACKGROUND_QUARANTINED_PAGE_SWEEPING => true,
            ScopeId::SCAVENGER_BACKGROUND_TRACED_HANDLES_RESET_PARALLEL => true,
            ScopeId::SCAVENGER_BACKGROUND_TRACED_HANDLES_COMPUTE_WEAKNESS_PARALLEL => true,
            _ => false,
        }
    }

    #[inline]
    // DCHECK_LE(FIRST_INCREMENTAL_SCOPE, id);
    // DCHECK_GE(LAST_INCREMENTAL_SCOPE, id);
    pub unsafe fn incremental_offset(id: ScopeId) -> i32 { id as i32 - ScopeId::FIRST_INCREMENTAL_SCOPE as i32 }
}

impl GCTracerEvent {
    /// Returns true if the event corresponds to a young generation GC.
    #[inline(always)]
    // DCHECK_NE(Type::START, type);
    pub unsafe fn is_young_generation_event(type_: GCTracerEventType) -> bool {
        matches!(
            type_,
            GCTracerEventType::SCAVENGER
                | GCTracerEventType::MINOR_MARK_SWEEPER
                | GCTracerEventType::INCREMENTAL_MINOR_MARK_SWEEPER
        )
    }
}

impl GCTracer {
    #[inline(always)]
    pub unsafe fn current_epoch(&self) -> u32 { self.epoch }

    /// Statistics for background scopes are kept out of the current event and only
    /// copied there via fetch_background_counters(). This method here is thread-safe
    /// but may return out-of-date numbers as it only considers data from the
    /// current Event.
    #[inline(always)]
    // DCHECK_GT(Scope::NUMBER_OF_SCOPES, id);
    pub unsafe fn current_scope(&self, id: ScopeId) -> f64 {
        self.current.scopes.p().cast::<TimeDelta>().offset(id as isize).in_milliseconds_f()
    }

    #[inline(always)]
    pub unsafe fn incremental_scope(&self, id: ScopeId) -> Ptr<IncrementalInfos> {
        self.incremental_scopes.p().cast::<IncrementalInfos>().offset(GCTracerScope::incremental_offset(id) as isize)
    }

    #[inline(always)]
    pub unsafe fn add_scope_sample(&self, id: ScopeId, duration: TimeDelta) {
        if ScopeId::FIRST_INCREMENTAL_SCOPE as i32 <= id as i32 && id as i32 <= ScopeId::LAST_INCREMENTAL_SCOPE as i32 {
            self.incremental_scopes
                .p()
                .cast::<IncrementalInfos>()
                .offset(GCTracerScope::incremental_offset(id) as isize)
                .add_assign(duration);
        } else if ScopeId::FIRST_BACKGROUND_SCOPE as i32 <= id as i32
            && id as i32 <= ScopeId::LAST_BACKGROUND_SCOPE as i32
        {
            let _guard = rt::scoped(MutexGuard::new(self.background_scopes_mutex.p()));
            self.background_scopes.p().cast::<TimeDelta>().offset(id as isize).add_assign(duration);
        } else {
            rt::dcheck!(ScopeId::NUMBER_OF_SCOPES as i32 > id as i32);
            self.current.scopes.p().cast::<TimeDelta>().offset(id as isize).add_assign(duration);
        }
    }
}

pub unsafe fn count_total_holes_size(heap: Ptr<Heap>) -> usize {
    let mut holes_size: usize = 0;
    let spaces = PagedSpaceIterator::new(heap);
    let mut space = spaces.next();
    while !space.is_null() {
        rt::dcheck!(
            holes_size.wrapping_add(PagedSpaceBase::waste(&*space)).wrapping_add(space.available()) >= holes_size
        );
        holes_size = holes_size.wrapping_add(space.waste().wrapping_add(space.available()));
        space = spaces.next();
    }
    holes_size
}

pub static GLOBAL_EPOCH: rt::Global<atomic<u32, __atomic_base<u32>>> = rt::Global::zeroed();

pub unsafe fn next_epoch() -> u32 { GLOBAL_EPOCH.p().fetch_add(1, MEMORY_ORDER_RELAXED).wrapping_add(1) }

pub unsafe fn bounded_average_speed(buffer: Ptr<BytesAndDurationBuffer>) -> optional_2<f64> {
    let min_non_empty_speed_in_bytes_per_ms: usize = 1;
    let max_speed_in_bytes_per_ms = GB as usize;
    average_speed(
        buffer,
        BytesAndDuration::new(),
        optional_3::from_nullopt_t(NULLOPT),
        min_non_empty_speed_in_bytes_per_ms,
        max_speed_in_bytes_per_ms,
    )
}

pub unsafe fn bounded_throughput(buffer: Ptr<SmoothedBytesAndDuration>) -> f64 {
    let max_speed_in_bytes_per_ms: f64 = 1073741824.0;
    rt::min(buffer.get_throughput(), max_speed_in_bytes_per_ms)
}

impl GCTracerEvent {
    pub unsafe fn construct(
        &self,
        type_: GCTracerEventType,
        state: EventState,
        gc_reason: GarbageCollectionReason,
        collector_reason: Ptr<i8>,
        priority: IsolatePriority,
    ) {
        self.m().type_ = type_;
        self.m().state = state;
        self.m().gc_reason = gc_reason;
        self.m().incremental_marking_reason = GarbageCollectionReason::Unknown;
        self.m().collector_reason = collector_reason;
        self.m().priority = optional_2::from_value_2(priority);
        self.m().start_time = TimeTicks::new();
        self.m().end_time = TimeTicks::new();
        self.m().reduce_memory = false;
        self.m().gc_with_stack = false;
        self.m().is_loading = false;
        self.m().is_input_handling = false;
        self.m().start_object_size = 0;
        self.m().end_object_size = 0;
        self.m().start_memory_size = 0;
        self.m().end_memory_size = 0;
        self.m().old_generation_consumed_baseline = 0;
        self.m().old_generation_consumed_limit = 0;
        self.m().old_generation_consumed_current = 0;
        self.m().max_old_generation_memory = 0;
        self.m().global_consumed_baseline = 0;
        self.m().global_consumed_limit = 0;
        self.m().global_consumed_current = 0;
        self.m().max_global_memory = 0;
        self.m().external_memory_bytes = 0;
        self.m().start_holes_size = 0;
        self.m().end_holes_size = 0;
        self.m().start_old_generation_consumed_size = 0;
        self.m().end_old_generation_consumed_size = 0;
        self.m().start_global_consumed_size = 0;
        self.m().end_global_consumed_size = 0;
        self.m().young_object_size = 0;
        self.m().survived_young_object_size = 0;
        self.m().incremental_marking_bytes = 0;
        self.m().found_js_global_proxies = 0;
        self.m().concurrency_estimate = 1;
        self.m().incremental_marking_duration = TimeDelta::new();
        self.m().incremental_marking_start_time = TimeTicks::new();
        self.m().start_atomic_pause_time = TimeTicks::new();
        self.m().end_atomic_pause_time = TimeTicks::new();
        rt::construct_array(self.scopes.p().cast::<TimeDelta>(), rt::len(self.scopes.p()), |e_1| {
            *e_1.m() = TimeDelta::new()
        });
        rt::construct_array(
            self.incremental_scopes.p().cast::<IncrementalInfos>(),
            rt::len(self.incremental_scopes.p()),
            |e_2| *e_2.m() = IncrementalInfos::new(),
        );
    }
}

pub unsafe fn to_string(type_: GCTracerEventType, short_name: bool) -> Ptr<i8> {
    match type_ {
        GCTracerEventType::SCAVENGER => {
            if short_name {
                c"s".p()
            } else {
                c"Scavenge".p()
            }
        }
        GCTracerEventType::MARK_COMPACTOR => {
            if short_name {
                c"mc".p()
            } else {
                c"Mark-Compact".p()
            }
        }
        GCTracerEventType::INCREMENTAL_MARK_COMPACTOR => {
            if short_name {
                c"mc".p()
            } else {
                c"Incremental Mark-Compact".p()
            }
        }
        GCTracerEventType::MINOR_MARK_SWEEPER => {
            if short_name {
                c"mms".p()
            } else {
                c"Minor Mark-Sweep".p()
            }
        }
        GCTracerEventType::INCREMENTAL_MINOR_MARK_SWEEPER => {
            if short_name {
                c"mms".p()
            } else {
                c"Incremental Minor Mark-Sweep".p()
            }
        }
        GCTracerEventType::START => {
            if short_name {
                c"st".p()
            } else {
                c"Start".p()
            }
        }
    }
}

impl RecordGCPhasesInfo {
    pub unsafe fn construct(&self, heap: Ptr<Heap>, collector: GarbageCollector, reason: GarbageCollectionReason) {
        if Heap::is_young_generation_collector(collector) {
            self.m().type_timer = Ptr::null();
            self.m().type_priority_timer = Ptr::null();
            if !V8_FLAGS.minor_ms.to_value() {
                self.m().mode = RecordGCPhasesInfoMode::Scavenger;
                self.m().trace_event_name = c"V8.GCScavenger".p();
            } else {
                self.m().mode = RecordGCPhasesInfoMode::None_;
                self.m().trace_event_name = c"V8.GCMinorMS".p();
            }
        } else {
            rt::dcheck!(matches!(collector, GarbageCollector::MARK_COMPACTOR));
            let counters = heap.isolate().counters();
            let in_background = heap.isolate().is_backgrounded();
            let is_incremental = !heap.incremental_marking().is_stopped();
            self.m().mode = RecordGCPhasesInfoMode::None_;
            // The following block selects histogram counters to emit. The trace event
            // name should be changed when metrics are updated.
            //
            // Memory reducing GCs take priority over memory measurement GCs. They can
            // happen at the same time when measuring memory is folded into a memory
            // reducing GC.
            if is_incremental {
                if heap.should_reduce_memory() {
                    self.m().type_timer = counters.gc_finalize_incremental_memory_reducing();
                    self.m().type_priority_timer = if in_background {
                        counters.gc_finalize_incremental_memory_reducing_background()
                    } else {
                        counters.gc_finalize_incremental_memory_reducing_foreground()
                    };
                    self.m().trace_event_name = c"V8.GCFinalizeMCReduceMemory".p();
                } else if matches!(reason, GarbageCollectionReason::MeasureMemory) {
                    self.m().type_timer = counters.gc_finalize_incremental_memory_measure();
                    self.m().type_priority_timer = if in_background {
                        counters.gc_finalize_incremental_memory_measure_background()
                    } else {
                        counters.gc_finalize_incremental_memory_measure_foreground()
                    };
                    self.m().trace_event_name = c"V8.GCFinalizeMCMeasureMemory".p();
                } else {
                    self.m().type_timer = counters.gc_finalize_incremental_regular();
                    self.m().type_priority_timer = if in_background {
                        counters.gc_finalize_incremental_regular_background()
                    } else {
                        counters.gc_finalize_incremental_regular_foreground()
                    };
                    self.m().trace_event_name = c"V8.GCFinalizeMC".p();
                    self.m().mode = RecordGCPhasesInfoMode::Finalize;
                }
            } else {
                self.m().trace_event_name = c"V8.GCCompactor".p();
                if heap.should_reduce_memory() {
                    self.m().type_timer = counters.gc_finalize_non_incremental_memory_reducing();
                    self.m().type_priority_timer = if in_background {
                        counters.gc_finalize_non_incremental_memory_reducing_background()
                    } else {
                        counters.gc_finalize_non_incremental_memory_reducing_foreground()
                    };
                } else if matches!(reason, GarbageCollectionReason::MeasureMemory) {
                    self.m().type_timer = counters.gc_finalize_non_incremental_memory_measure();
                    self.m().type_priority_timer = if in_background {
                        counters.gc_finalize_non_incremental_memory_measure_background()
                    } else {
                        counters.gc_finalize_non_incremental_memory_measure_foreground()
                    };
                } else {
                    self.m().type_timer = counters.gc_finalize_non_incremental_regular();
                    self.m().type_priority_timer = if in_background {
                        counters.gc_finalize_non_incremental_regular_background()
                    } else {
                        counters.gc_finalize_non_incremental_regular_foreground()
                    };
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedTracks {
    pub parent_track: NamedTrack,
    pub phase_track: NamedTrack,
    pub state_track: NamedTrack,
    pub priority_track: NamedTrack,
}

impl NamedTracks {
    #[inline]
    pub unsafe fn new(parent: NamedTrack) -> Self {
        let this = Self {
            parent_track: parent,
            phase_track: rt::room!(NamedTrack),
            state_track: rt::room!(NamedTrack),
            priority_track: rt::room!(NamedTrack),
        };
        _ = NamedTrack::new::<Ptr<i8>>(c"GCPhase".p());
        _ = NamedTrack::new::<Ptr<i8>>(c"GCState".p());
        _ = NamedTrack::new::<Ptr<i8>>(c"Priority".p());
        this
    }
}

impl GCTracer {
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        startup_time: TimeTicks,
        initial_gc_reason: GarbageCollectionReason,
    ) {
        self.m().heap = heap;
        self.current.construct(
            GCTracerEventType::START,
            EventState::NOT_RUNNING,
            initial_gc_reason,
            Ptr::null(),
            self.heap.isolate().priority(),
        );
        self.m().previous = self.current;
        self.m().start_of_observable_pause = optional_3::<TimeTicks>::new();
        self.m().epoch = 0;
        self.m().recorded_major_incremental_marking_speed = 0.0;
        self.m().average_time_to_incremental_marking_task = optional_3::<TimeDelta>::new();
        self.m().last_marking_start_time_for_code_flushing = optional_3::<TimeTicks>::new();
        self.m().code_flushing_increase_s = 0;
        rt::construct_array(
            self.incremental_scopes.p().cast::<IncrementalInfos>(),
            rt::len(self.incremental_scopes.p()),
            |e_1| *e_1.m() = IncrementalInfos::new(),
        );
        self.m().allocation_time = startup_time;
        self.m().new_space_allocation_counter_bytes = 0;
        self.m().old_generation_allocation_counter_bytes = 0;
        self.m().embedder_allocation_counter_bytes = 0;
        self.m().external_allocation_counter_bytes = 0;
        self.m().combined_mark_compact_speed_cache = optional_2::<f64>::new();
        self.m().average_mutator_duration = 0.0;
        self.m().average_mark_compact_duration = 0.0;
        self.m().current_mark_compact_mutator_utilization = 1.0;
        self.m().previous_mark_compact_end_time = startup_time;
        self.m().total_duration_since_last_mark_compact = TimeDelta::new();
        self.recorded_compactions.construct();
        self.recorded_incremental_mark_compacts.construct();
        self.recorded_mark_compacts.construct();
        self.recorded_major_totals.construct();
        self.recorded_embedder_marking.construct();
        self.m().new_generation_allocations = SmoothedBytesAndDuration::new(
            Self::SMOOTHED_ALLOCATION_SPEED_INCREASE_DECAY_RATE,
            Self::SMOOTHED_ALLOCATION_SPEED_DECLINE_DECAY_RATE,
        );
        self.m().old_generation_allocations = SmoothedBytesAndDuration::new(
            Self::SMOOTHED_ALLOCATION_SPEED_INCREASE_DECAY_RATE,
            Self::SMOOTHED_ALLOCATION_SPEED_DECLINE_DECAY_RATE,
        );
        self.m().embedder_generation_allocations = SmoothedBytesAndDuration::new(
            Self::SMOOTHED_ALLOCATION_SPEED_INCREASE_DECAY_RATE,
            Self::SMOOTHED_ALLOCATION_SPEED_DECLINE_DECAY_RATE,
        );
        self.m().external_allocations = SmoothedBytesAndDuration::new(
            Self::SMOOTHED_ALLOCATION_SPEED_INCREASE_DECAY_RATE,
            Self::SMOOTHED_ALLOCATION_SPEED_DECLINE_DECAY_RATE,
        );
        self.recorded_minor_gc_per_thread.construct();
        self.recorded_minor_gc_atomic_pause.construct();
        self.m().recorded_survival_ratios = RingBuffer::<f64>::new();
        self.m().notified_full_sweeping_completed = false;
        self.m().notified_full_cppgc_completed = false;
        self.m().full_cppgc_completed_during_minor_gc = false;
        self.m().notified_young_sweeping_completed = false;
        self.m().notified_young_cppgc_completed = false;
        self.m().notified_young_cppgc_running = false;
        self.m().young_gc_during_full_gc_sweeping = false;
        self.m().incremental_mark_batched_events = GarbageCollectionFullMainThreadBatchedIncrementalMark::new();
        self.m().incremental_sweep_batched_events = GarbageCollectionFullMainThreadBatchedIncrementalSweep::new();
        self.background_scopes_mutex.construct();
        rt::construct_array(
            self.background_scopes.p().cast::<TimeDelta>(),
            rt::len(self.background_scopes.p()),
            |e_2| *e_2.m() = TimeDelta::new(),
        );
        self.m().named_tracks = make_unique::<_, unique_ptr<NamedTracks, default_delete<NamedTracks>>>(
            NamedTracks::new(*heap.tracing_track()),
        );
        // All accesses to incremental_marking_scope assume that incremental marking
        // scopes come first.
        const { assert!(0 == ScopeId::FIRST_INCREMENTAL_SCOPE as i32) };
        // We assume that MC_INCREMENTAL is the first scope so that we can properly
        // map it to RuntimeCallStats.
        const { assert!(0 == ScopeId::MC_INCREMENTAL as i32) };
        // Starting a new cycle will make the current event the previous event.
        // Setting the current end time here allows us to refer back to a previous
        // event's end time to compute time spent in mutator.
        self.m().current.end_time = self.previous_mark_compact_end_time;
    }

    pub unsafe fn destroy(&self) {
        self.named_tracks.destroy_2();
        self.background_scopes_mutex.destroy();
        self.incremental_sweep_batched_events.destroy();
        self.incremental_mark_batched_events.destroy();
    }

    pub unsafe fn reset_for_testing(&self) {
        let heap = self.heap;
        self.destroy();
        self.construct(heap, TimeTicks::now(), GarbageCollectionReason::Testing);
    }

    /// Start and stop an observable pause.
    pub unsafe fn start_observable_pause(&self, mut time: TimeTicks) {
        // DCHECK(!IsInObservablePause());
        self.start_of_observable_pause.emplace::<Ptr<TimeTicks>, _>(time.p());
    }

    /// Update the current event if it precedes the start of the observable pause.
    pub unsafe fn update_current_event(&self, gc_reason: GarbageCollectionReason, collector_reason: Ptr<i8>) {
        // For incremental marking, the event has already been created and we just
        // need to update a few fields.
        rt::dcheck!(matches!(
            self.current.type_,
            GCTracerEventType::INCREMENTAL_MARK_COMPACTOR | GCTracerEventType::INCREMENTAL_MINOR_MARK_SWEEPER
        ));
        rt::dcheck!(matches!(self.current.state, EventState::ATOMIC));
        // DCHECK(IsInObservablePause());
        rt::dcheck!(!matches!(self.current.incremental_marking_reason, GarbageCollectionReason::Unknown));
        self.m().current.gc_reason = gc_reason;
        self.m().current.collector_reason = collector_reason;
        // TODO(chromium:1154636): The start_time of the current event contains
        // currently the start time of the observable pause. This should be
        // reconsidered.
        self.m().current.start_time = *self.start_of_observable_pause.value_mut();
        self.m().current.reduce_memory = self.heap.should_reduce_memory();
    }

    /// Start and stop a GC cycle (collecting data and reporting results).
    pub unsafe fn start_cycle(
        &self,
        collector: GarbageCollector,
        gc_reason: GarbageCollectionReason,
        collector_reason: Ptr<i8>,
        marking: GCTracerMarkingType,
    ) {
        // We cannot start a new cycle while there's another one in its atomic pause.
        rt::dcheck!(!matches!(self.current.state, EventState::ATOMIC));
        // We cannot start a new cycle while a young generation GC cycle has
        // already interrupted a full GC cycle.
        rt::dcheck!(!self.young_gc_during_full_gc_sweeping);
        self.m().young_gc_during_full_gc_sweeping = !matches!(self.current.state, EventState::NOT_RUNNING);
        check_implies!(
            self.young_gc_during_full_gc_sweeping,
            matches!(self.current.state, EventState::SWEEPING),
            c"young_gc_during_full_gc_sweeping_ implies current_.state == Event::State::SWEEPING"
        );
        if self.young_gc_during_full_gc_sweeping {
            // The cases for interruption are: Scavenger, MinorMS interrupting sweeping.
            // In both cases we are fine with fetching background counters now and
            // fixing them up later in stop_atomic_pause().
            self.fetch_background_counters();
        }
        rt::dcheck!(!self.young_gc_during_full_gc_sweeping || Heap::is_young_generation_collector(collector));
        rt::dcheck!(
            !self.young_gc_during_full_gc_sweeping || !GCTracerEvent::is_young_generation_event(self.current.type_)
        );
        let mut type_ = GCTracerEventType::SCAVENGER;
        match collector {
            GarbageCollector::SCAVENGER => {
                type_ = GCTracerEventType::SCAVENGER;
            }
            GarbageCollector::MINOR_MARK_SWEEPER => {
                type_ = if matches!(marking, GCTracerMarkingType::Incremental) {
                    GCTracerEventType::INCREMENTAL_MINOR_MARK_SWEEPER
                } else {
                    GCTracerEventType::MINOR_MARK_SWEEPER
                };
            }
            GarbageCollector::MARK_COMPACTOR => {
                type_ = if matches!(marking, GCTracerMarkingType::Incremental) {
                    GCTracerEventType::INCREMENTAL_MARK_COMPACTOR
                } else {
                    GCTracerEventType::MARK_COMPACTOR
                };
            }
        }
        rt::dcheck!(!!self.young_gc_during_full_gc_sweeping || matches!(self.current.state, EventState::NOT_RUNNING));
        rt::dcheck!(matches!(self.previous.state, EventState::NOT_RUNNING));
        self.m().previous = self.current;
        {
            rt::local!(
                t = GCTracerEvent::construct(
                    type_,
                    EventState::MARKING,
                    gc_reason,
                    collector_reason,
                    self.heap.isolate().priority()
                )
            );
            self.m().current = *t;
        }
        match marking {
            GCTracerMarkingType::Atomic => {
                // DCHECK(IsInObservablePause());
                // TODO(chromium:1154636): The start_time of the current event contains
                // currently the start time of the observable pause. This should be
                // reconsidered.
                self.m().current.start_time = *self.start_of_observable_pause.value_mut();
                self.m().current.reduce_memory = self.heap.should_reduce_memory();
            }
            GCTracerMarkingType::Incremental => {
                // The current event will be updated later.
                // DCHECK_IMPLIES(Heap::is_young_generation_collector(collector), (v8_flags.minor_ms && collector ==
                //     GarbageCollector::MINOR_MARK_SWEEPER));
                // DCHECK(!IsInObservablePause());
                rt::dcheck!(!matches!(gc_reason, GarbageCollectionReason::Unknown));
                self.m().current.incremental_marking_reason = gc_reason;
            }
        }
        self.m().current.is_loading = self.heap.is_loading();
        self.m().current.is_input_handling = self.heap.is_input_handling();
        self.m().current.growing_mode = self.heap.current_heap_growing_mode();
        if matches!(collector, GarbageCollector::MARK_COMPACTOR) {
            self.m().current.old_generation_consumed_baseline =
                self.heap.limits().old_generation_consumed_bytes_at_last_gc();
            self.m().current.old_generation_consumed_current = self.heap.old_generation_consumed_bytes();
            self.m().current.old_generation_consumed_limit = self.heap.limits().old_generation_allocation_limit();
            self.m().current.max_old_generation_memory = self.heap.limits().max_old_generation_size();
            self.m().current.global_consumed_baseline = self.heap.limits().global_consumed_bytes_at_last_gc();
            self.m().current.global_consumed_current = self.heap.global_consumed_bytes();
            self.m().current.global_consumed_limit = self.heap.limits().global_allocation_limit();
            self.m().current.max_global_memory = self.heap.limits().max_global_memory_size();
            self.m().current.external_memory_bytes = self.heap.external_memory();
        }
        self.m().epoch = next_epoch();
    }

    /// Start and stop a cycle's atomic pause.
    pub unsafe fn start_atomic_pause(&self) {
        rt::dcheck!(matches!(self.current.state, EventState::MARKING));
        self.m().current.state = EventState::ATOMIC;
    }

    pub unsafe fn start_in_safepoint(&self, time: TimeTicks) {
        self.sample_allocation(
            self.current.start_time,
            self.heap.new_space_allocation_counter(),
            self.heap.old_generation_allocation_counter(),
            self.heap.embedder_allocation_counter(),
            self.heap.external_allocation_counter(),
        );
        self.m().current.start_object_size = self.heap.size_of_objects();
        self.m().current.start_memory_size = self.heap.memory_allocator_mut().size();
        self.m().current.start_holes_size = count_total_holes_size(self.heap);
        self.m().current.start_old_generation_consumed_size = self.heap.old_generation_consumed_bytes();
        self.m().current.start_global_consumed_size = self.heap.global_consumed_bytes();
        let new_space_size: usize = if !self.heap.new_space().is_null() { self.heap.new_space().size() } else { 0 };
        let new_lo_space_size: usize =
            if !self.heap.new_lo_space().is_null() { self.heap.new_lo_space().size_of_objects() } else { 0 };
        self.m().current.young_object_size = new_space_size.wrapping_add(new_lo_space_size);
        self.m().current.gc_with_stack = self.heap.is_gc_with_stack();
        self.m().current.start_atomic_pause_time = time;
    }

    pub unsafe fn stop_in_safepoint(&self, time: TimeTicks) {
        self.m().current.end_object_size = self.heap.size_of_objects();
        self.m().current.end_memory_size = self.heap.memory_allocator_mut().size();
        self.m().current.end_holes_size = count_total_holes_size(self.heap);
        self.m().current.end_old_generation_consumed_size = self.heap.old_generation_consumed_bytes();
        self.m().current.end_global_consumed_size = self.heap.global_consumed_bytes();
        self.m().current.survived_young_object_size = self.heap.survived_young_object_size();
        self.m().current.end_atomic_pause_time = time;
        // Do not include the GC pause for calculating the allocation rate. GC pause
        // with heap verification can decrease the allocation rate significantly.
        self.m().allocation_time = time;
        if V8_FLAGS.memory_balancer.to_value() {
            self.update_memory_balancer_gc_speed();
        }
    }

    pub unsafe fn stop_observable_pause(&self, collector: GarbageCollector, time: TimeTicks) {
        // DCHECK(IsConsistentWithCollector(collector));
        // DCHECK(IsInObservablePause());
        self.start_of_observable_pause.base.reset();
        // TODO(chromium:1154636): The end_time of the current event contains
        // currently the end time of the observable pause. This should be
        // reconsidered.
        self.m().current.end_time = time;
        self.fetch_background_counters();
        let duration = self.current.end_time.sub(self.current.start_time);
        let long_task_stats = self.heap.isolate().get_current_long_task_stats();
        let is_young = Heap::is_young_generation_collector(collector);
        if is_young {
            self.recorded_minor_gc_atomic_pause
                .push(Ptr::to(&mut BytesAndDuration::with_bytes(self.current.survived_young_object_size, duration)));
            let v = duration.in_microseconds();
            long_task_stats.m().gc_young_wall_clock_duration_us =
                long_task_stats.gc_young_wall_clock_duration_us.wrapping_add(v);
        } else {
            if matches!(self.current.type_, GCTracerEventType::INCREMENTAL_MARK_COMPACTOR) {
                self.record_incremental_marking_speed(
                    self.current.incremental_marking_bytes,
                    self.current.incremental_marking_duration,
                );
                self.recorded_incremental_mark_compacts
                    .push(Ptr::to(&mut BytesAndDuration::with_bytes(self.current.end_object_size, duration)));
                for i in 0..ScopeId::NUMBER_OF_INCREMENTAL_SCOPES as i32 {
                    *self.current.incremental_scopes.p().cast::<IncrementalInfos>().offset(i as isize).m() =
                        *self.incremental_scopes.p().cast::<IncrementalInfos>().offset(i as isize);
                    *self.current.scopes.p().cast::<TimeDelta>().offset(i as isize).m() =
                        self.incremental_scopes.p().cast::<IncrementalInfos>().offset(i as isize).duration;
                }
            } else {
                self.recorded_mark_compacts
                    .push(Ptr::to(&mut BytesAndDuration::with_bytes(self.current.end_object_size, duration)));
                rt::dcheck!(0 == self.current.incremental_marking_bytes);
                rt::dcheck!(self.current.incremental_marking_duration.is_zero());
            }
            self.record_gc_sum_counters();
            self.combined_mark_compact_speed_cache.assign(NULLOPT);
            let v = duration.in_microseconds();
            long_task_stats.m().gc_full_atomic_wall_clock_duration_us =
                long_task_stats.gc_full_atomic_wall_clock_duration_us.wrapping_add(v);
            self.record_mutator_utilization(
                self.current.end_time,
                duration.add(self.current.incremental_marking_duration),
            );
        }
        self.heap.update_total_gc_time(duration);
        if self.heap.is_gc_tracing_category_enabled() {
            self.print_nvp();
        } else {
            if V8_FLAGS.trace_gc_ignore_scavenger.to_value() && is_young {
                return;
            }
            if V8_FLAGS.trace_gc_nvp.to_value() {
                self.print_nvp();
            } else {
                self.print();
            }
        }
        // Reset here because print() still uses these scopes.
        if matches!(self.current.type_, GCTracerEventType::INCREMENTAL_MARK_COMPACTOR) {
            for i in 0..ScopeId::NUMBER_OF_INCREMENTAL_SCOPES as i32 {
                rt::new_at(
                    self.incremental_scopes.p().cast::<IncrementalInfos>().offset(i as isize),
                    IncrementalInfos::new(),
                );
            }
        }
        if V8_FLAGS.trace_gc.to_value() {
            self.heap.print_short_heap_statistics();
        }
        if (TRACING_FLAGS_GC.p().load(MEMORY_ORDER_RELAXED) & TracingCategoryObserver::ENABLED_BY_TRACING) != 0 {
            rt::object!(heap_stats = stringstream::construct());
            self.heap.dump_json_heap_statistics(heap_stats);
        }
    }

    pub unsafe fn update_memory_balancer_gc_speed(&self) {
        // DCHECK(v8_flags.memory_balancer);
        let major_gc_bytes = self.current.start_object_size;
        let atomic_pause_duration = self.current.end_atomic_pause_time.sub(self.current.start_atomic_pause_time);
        let blocked_time_taken = atomic_pause_duration.add(self.current.incremental_marking_duration);
        let concurrent_gc_time: TimeDelta = {
            let _guard = rt::scoped(MutexGuard::new(self.background_scopes_mutex.p()));
            self.background_scopes[ScopeId::MC_BACKGROUND_EVACUATE_COPY as usize]
                .add(self.background_scopes[ScopeId::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS as usize])
                .add(self.background_scopes[ScopeId::MC_BACKGROUND_MARKING as usize])
                .add(self.background_scopes[ScopeId::MC_BACKGROUND_SWEEPING as usize])
        };
        let major_gc_duration = blocked_time_taken.add(concurrent_gc_time);
        let major_allocation_duration =
            self.current.end_atomic_pause_time.sub(self.previous_mark_compact_end_time).sub(blocked_time_taken);
        let _cmp = cmp_ge_impl(major_allocation_duration, TimeDelta::new());
        rt::check!(_cmp, v8_fatal, c"major_allocation_duration >= base::TimeDelta()");
        self.heap.mb.update_gc_speed(major_gc_bytes, major_gc_duration);
    }

    pub unsafe fn stop_atomic_pause(&self) {
        rt::dcheck!(matches!(self.current.state, EventState::ATOMIC));
        self.m().current.state = EventState::SWEEPING;
    }
}

/// Estimate of young generation wall time across all threads up to and including
/// the atomic pause.
#[inline]
pub unsafe fn young_generation_wall_time(event: Ptr<GCTracerEvent>) -> TimeDelta {
    // Scavenger events.
    // Minor MS events.
    event.scopes[ScopeId::SCAVENGER as usize]
        .add(event.scopes[ScopeId::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL as usize])
        .add(event.scopes[ScopeId::MINOR_MS as usize])
        .add(event.scopes[ScopeId::MINOR_MS_BACKGROUND_MARKING as usize])
}

impl GCTracer {
    pub unsafe fn stop_cycle(&self, collector: GarbageCollector) {
        rt::dcheck!(matches!(self.current.state, EventState::SWEEPING));
        self.m().current.state = EventState::NOT_RUNNING;
        // DCHECK(IsConsistentWithCollector(collector));
        self.fetch_background_counters();
        if Heap::is_young_generation_collector(collector) {
            self.report_young_cycle_to_recorder();
            let per_thread_wall_time =
                young_generation_wall_time(self.current.p()).div(self.current.concurrency_estimate as isize);
            self.recorded_minor_gc_per_thread.push(Ptr::to(&mut BytesAndDuration::with_bytes(
                self.current.survived_young_object_size,
                per_thread_wall_time,
            )));
            // If a young generation GC interrupted an unfinished full GC cycle, restore
            // the event corresponding to the full GC cycle.
            if self.young_gc_during_full_gc_sweeping {
                // Sweeping for full GC could have occurred during the young GC. Copy over
                // any sweeping scope values to the previous event. The full GC sweeping
                // scopes are never reported by young cycles.
                self.previous.scopes[ScopeId::MC_SWEEP as usize]
                    .add_assign(self.current.scopes[ScopeId::MC_SWEEP as usize]);
                self.previous.scopes[ScopeId::MC_BACKGROUND_SWEEPING as usize]
                    .add_assign(self.current.scopes[ScopeId::MC_BACKGROUND_SWEEPING as usize]);
                swap_mut(self.current.p(), self.previous.p());
                self.m().young_gc_during_full_gc_sweeping = false;
            }
        } else {
            self.report_full_cycle_to_recorder();
            self.heap.isolate().counters().mark_compact_reason().add_sample(self.current.gc_reason as i32);
            if V8_FLAGS.trace_gc_freelists.to_value() {
                print_isolate(self.heap.isolate().cast(), c"FreeLists statistics before collection:\n".p(), rt::va!());
                self.heap.print_free_lists_stats();
            }
        }
    }

    pub unsafe fn stop_full_cycle_if_finished(&self) {
        if !matches!(self.current.state, EventState::SWEEPING) {
            return;
        }
        if !self.notified_full_sweeping_completed {
            return;
        }
        if !self.notified_full_cppgc_completed {
            return;
        }
        self.stop_cycle(GarbageCollector::MARK_COMPACTOR);
        self.m().notified_full_sweeping_completed = false;
        self.m().notified_full_cppgc_completed = false;
        self.m().full_cppgc_completed_during_minor_gc = false;
    }

    pub unsafe fn stop_young_cycle_if_finished(&self) {
        rt::dcheck!(GCTracerEvent::is_young_generation_event(self.current.type_));
        if !matches!(self.current.state, EventState::SWEEPING) {
            return;
        }
        if !self.notified_young_sweeping_completed {
            return;
        }
        // Check if young cppgc was scheduled but hasn't completed yet.
        if self.notified_young_cppgc_running && !self.notified_young_cppgc_completed {
            return;
        }
        let was_young_gc_during_full_gc_sweeping_ = self.young_gc_during_full_gc_sweeping;
        self.stop_cycle(if matches!(self.current.type_, GCTracerEventType::SCAVENGER) {
            GarbageCollector::SCAVENGER
        } else {
            GarbageCollector::MINOR_MARK_SWEEPER
        });
        self.m().notified_young_sweeping_completed = false;
        self.m().notified_young_cppgc_running = false;
        self.m().notified_young_cppgc_completed = false;
        if was_young_gc_during_full_gc_sweeping_ {
            // Check if the full gc cycle is ready to be stopped.
            self.stop_full_cycle_if_finished();
        }
    }

    /// Notify the GC tracer that full/young sweeping is completed. A cycle cannot
    /// be stopped until sweeping is completed and `stop_cycle` would bail out if
    /// `notify*SweepingCompleted` is not called before. These methods also call
    /// `stop_cycle` if all other conditions are also met (e.g. Oilpan sweeping is
    /// also completed).
    pub unsafe fn notify_full_sweeping_completed_and_stop_cycle_if_finished(&self) {
        // Notifying twice that V8 sweeping is finished for the same cycle is possible
        // only if Oilpan sweeping is still in progress.
        rt::dcheck!(
            !self.notified_full_sweeping_completed
                || (!self.notified_full_cppgc_completed || self.full_cppgc_completed_during_minor_gc)
        );
        if GCTracerEvent::is_young_generation_event(self.current.type_) {
            let was_young_gc_during_full_gc_sweeping = self.young_gc_during_full_gc_sweeping;
            let was_full_sweeping_notified = self.notified_full_sweeping_completed;
            self.notify_young_sweeping_completed_and_stop_cycle_if_finished();
            // notify_young_sweeping_completed_and_stop_cycle_if_finished checks if the full
            // cycle needs to be stopped as well. If full sweeping was already notified,
            // nothing more needs to be done here.
            if !was_young_gc_during_full_gc_sweeping || was_full_sweeping_notified {
                return;
            }
        }
        rt::dcheck!(!GCTracerEvent::is_young_generation_event(self.current.type_));
        // Sweeping finalization can also be triggered from inside a full GC cycle's
        // atomic pause.
        rt::dcheck!(matches!(self.current.state, EventState::SWEEPING | EventState::ATOMIC));
        // Stop a full GC cycle only when both v8 and cppgc GCs have finished
        // sweeping. This method is invoked by v8.
        if V8_FLAGS.trace_gc_freelists.to_value() {
            print_isolate(
                self.heap.isolate().cast(),
                c"FreeLists statistics after sweeping completed:\n".p(),
                rt::va!(),
            );
            self.heap.print_free_lists_stats();
        }
        self.m().notified_full_sweeping_completed = true;
        self.stop_full_cycle_if_finished();
    }

    /// Marks young sweeping as complete but doesn't try to call `stop_cycle` even
    /// if possible.
    pub unsafe fn notify_young_sweeping_completed(&self) {
        rt::dcheck!(GCTracerEvent::is_young_generation_event(self.current.type_));
        if FlagValues::VERIFY_HEAP.to_value() || FlagValues::CODE_STATS.to_value() {
            // If heap verification or code stats are enabled, sweeping finalization can
            // also be triggered from inside a full GC cycle's atomic pause.
            rt::dcheck!(matches!(
                self.current.type_,
                GCTracerEventType::MINOR_MARK_SWEEPER
                    | GCTracerEventType::INCREMENTAL_MINOR_MARK_SWEEPER
                    | GCTracerEventType::SCAVENGER
            ));
            rt::dcheck!(matches!(self.current.state, EventState::SWEEPING | EventState::ATOMIC));
            // DCHECK(is_sweeping_in_progress() || (current.type == Event::Type::SCAVENGER));
        }
        rt::dcheck!(!self.notified_young_sweeping_completed);
        self.m().notified_young_sweeping_completed = true;
    }

    pub unsafe fn notify_young_sweeping_completed_and_stop_cycle_if_finished(&self) {
        if !GCTracerEvent::is_young_generation_event(self.current.type_) {
            return;
        }
        self.notify_young_sweeping_completed();
        self.stop_young_cycle_if_finished();
    }

    pub unsafe fn notify_full_cpp_gc_completed(&self) {
        // Stop a full GC cycle only when both v8 and cppgc GCs have finished
        // sweeping. This method is invoked by cppgc.
        CppHeap::from(self.heap.cpp_heap()).get_metric_recorder();
        // DCHECK(metric_recorder->full_gc_metrics_report_pending());
        rt::dcheck!(!self.notified_full_cppgc_completed);
        self.m().notified_full_cppgc_completed = true;
        // Cppgc sweeping may finalize during MinorMS sweeping. In that case, delay
        // stopping the cycle until the nested MinorMS cycle is stopped.
        if GCTracerEvent::is_young_generation_event(self.current.type_) {
            rt::dcheck!(self.young_gc_during_full_gc_sweeping);
            self.m().full_cppgc_completed_during_minor_gc = true;
            return;
        }
        self.stop_full_cycle_if_finished();
    }

    pub unsafe fn notify_young_cpp_gc_completed(&self) {
        // Stop a young GC cycle only when both v8 and cppgc GCs have finished
        // sweeping. This method is invoked by cppgc.
        rt::dcheck!(self.notified_young_cppgc_running);
        CppHeap::from(self.heap.cpp_heap()).get_metric_recorder();
        // DCHECK(metric_recorder->young_gc_metrics_report_pending());
        rt::dcheck!(!self.notified_young_cppgc_completed);
        self.m().notified_young_cppgc_completed = true;
        self.stop_young_cycle_if_finished();
    }

    pub unsafe fn notify_young_cpp_gc_running(&self) {
        rt::dcheck!(!self.notified_young_cppgc_running);
        self.m().notified_young_cppgc_running = true;
    }

    /// Sample and accumulate bytes allocated since the last GC.
    pub unsafe fn sample_allocation(
        &self,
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
            .max(self.new_space_allocation_counter_bytes)
            .wrapping_sub(self.new_space_allocation_counter_bytes);
        let old_generation_allocated_bytes = old_generation_counter_bytes
            .max(self.old_generation_allocation_counter_bytes)
            .wrapping_sub(self.old_generation_allocation_counter_bytes);
        let embedder_allocated_bytes = embedder_counter_bytes
            .max(self.embedder_allocation_counter_bytes)
            .wrapping_sub(self.embedder_allocation_counter_bytes);
        let external_allocated_bytes = external_counter_bytes
            .max(self.external_allocation_counter_bytes)
            .wrapping_sub(self.external_allocation_counter_bytes);
        let allocation_duration = current.sub(self.allocation_time);
        self.m().allocation_time = current;
        self.m().new_space_allocation_counter_bytes = new_space_counter_bytes;
        self.m().old_generation_allocation_counter_bytes = old_generation_counter_bytes;
        self.m().embedder_allocation_counter_bytes = embedder_counter_bytes;
        self.m().external_allocation_counter_bytes = external_counter_bytes;
        self.new_generation_allocations
            .update(BytesAndDuration::with_bytes(new_space_allocated_bytes, allocation_duration));
        self.old_generation_allocations
            .update(BytesAndDuration::with_bytes(old_generation_allocated_bytes, allocation_duration));
        self.embedder_generation_allocations
            .update(BytesAndDuration::with_bytes(embedder_allocated_bytes, allocation_duration));
        self.external_allocations.update(BytesAndDuration::with_bytes(external_allocated_bytes, allocation_duration));
        if V8_FLAGS.memory_balancer.to_value() {
            self.heap.mb.update_allocation_rate(old_generation_allocated_bytes, allocation_duration);
        }
    }

    pub unsafe fn sample_concurrency_esimate(&self, concurrency: usize) {
        // For now, we only expect a single sample.
        rt::dcheck!(self.current.concurrency_estimate == 1);
        rt::dcheck!(concurrency > 0);
        self.m().current.concurrency_estimate = concurrency;
    }

    /// Invoked when starting marking - either incremental or as part of the atomic
    /// pause. Used for computing/updating code flushing increase.
    pub unsafe fn notify_marking_start(&self) {
        let marking_start = TimeTicks::now();
        // Handle code flushing time deltas. Times are incremented conservatively:
        // 1. The first delta is 0s.
        // 2. Any delta is rounded downwards to a full second.
        // 3. 0s-deltas are carried over to the next GC with their precise diff. This
        //    allows for frequent GCs (within a single second) to be attributed
        //    correctly later on.
        // 4. The first non-zero increment after a reset always just increments by 1s.
        let mut code_flushing_increase_s: u16 = 0;
        if self.last_marking_start_time_for_code_flushing.base.has_value() {
            let diff = marking_start.sub(*self.last_marking_start_time_for_code_flushing.value_mut());
            if gt_strong_ordering_2(diff.cmp(MAX_DELTA_FOR_SFI_AGE), CmpUnspecifiedParam { _empty: 0 }) {
                code_flushing_increase_s = u16::MAX;
            } else {
                code_flushing_increase_s = diff.in_seconds() as u16;
            }
        }
        rt::dcheck!(code_flushing_increase_s <= u16::MAX);
        self.m().code_flushing_increase_s = code_flushing_increase_s;
        if !self.last_marking_start_time_for_code_flushing.base.has_value() || code_flushing_increase_s > 0 {
            self.last_marking_start_time_for_code_flushing.assign_value_3(marking_start);
        }
        if V8_FLAGS.trace_flush_code.to_value() {
            print_isolate(
                self.heap.isolate().cast(),
                c"code flushing: increasing time: %u s\n".p(),
                rt::va!(self.code_flushing_increase_s as i32),
            );
        }
    }
}

pub const MAX_DELTA_FOR_SFI_AGE: TimeDelta = TimeDelta { delta: 65535000000 };

impl GCTracer {
    /// Returns the current cycle's code flushing increase in seconds.
    pub unsafe fn code_flushing_increase(&self) -> u16 { self.code_flushing_increase_s }

    pub unsafe fn add_compaction_event(&self, duration: f64, live_bytes_compacted: usize) {
        self.recorded_compactions.push(Ptr::to(&mut BytesAndDuration::with_bytes(
            live_bytes_compacted,
            TimeDelta::from_milliseconds_d(duration),
        )));
    }

    pub unsafe fn add_survival_ratio(&self, promotion_ratio: f64) {
        self.recorded_survival_ratios.push(promotion_ratio);
    }

    /// Log an incremental marking step.
    pub unsafe fn add_incremental_marking_step(&self, duration: f64, bytes: usize) {
        if bytes > 0 {
            self.m().current.incremental_marking_bytes = self.current.incremental_marking_bytes.wrapping_add(bytes);
            self.current.incremental_marking_duration.add_assign(TimeDelta::from_milliseconds_d(duration));
        }
        self.report_incremental_marking_step_to_recorder(duration);
    }

    /// Log an incremental marking step.
    pub unsafe fn add_incremental_sweeping_step(&self, duration: f64) {
        self.report_incremental_sweeping_step_to_recorder(duration);
    }

    pub unsafe fn increment_js_global_proxy_count(&self) {
        relaxed_atomic_increment_isize(self.current.found_js_global_proxies.p().cast(), 1);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Prints a line and also adds it to the heap's ring buffer so that
    /// it can be included in later crash dumps.
    pub unsafe fn output(&self, format: Ptr<i8>, va_: rt::Varargs) {
        if V8_FLAGS.trace_gc.to_value() {
            let mut arguments = rt::room!([__va_list_tag; 1]);
            rt::va_start(arguments.p().cast::<rt::VaList>(), va_);
            OS::v_print(format, arguments.p().cast());
        }
        let buffer_size: i32 = 256;
        rt::local!(raw_buffer, [i8; 256]);
        let buffer = Vector::<i8>::with_data(raw_buffer.cast(), buffer_size as usize);
        let mut arguments2 = rt::room!([__va_list_tag; 1]);
        rt::va_start(arguments2.p().cast::<rt::VaList>(), va_);
        vsnprintf(span::from_value(buffer), format, arguments2.p().cast());
        self.heap.add_to_ring_buffer(buffer.begin());
    }

    /// Print one trace line.
    /// TODO(ernstm): Move to Heap.
    pub unsafe fn print(&self) {
        let duration = self.current.end_time.sub(self.current.start_time);
        let incremental_stats_size: usize = 128;
        let mut incremental_buffer: [i8; 128] = [0; 128];
        if matches!(self.current.type_, GCTracerEventType::INCREMENTAL_MARK_COMPACTOR) {
            OS::snprintf(incremental_buffer.p().cast(), incremental_stats_size, c" (+ %.1f ms in %d steps since start of marking, biggest step %.1f ms, walltime since start of marking %.f ms)".p(), rt::va!(self.current_scope(ScopeId::MC_INCREMENTAL), self.incremental_scope(ScopeId::MC_INCREMENTAL).steps, self.incremental_scope(ScopeId::MC_INCREMENTAL).longest_step.in_milliseconds_f(), self.current.end_time.sub(self.current.incremental_marking_start_time).in_milliseconds_f()));
        }
        let total_external_time = self.current_scope(ScopeId::HEAP_EXTERNAL_WEAK_GLOBAL_HANDLES)
            + self.current_scope(ScopeId::HEAP_EXTERNAL_EPILOGUE)
            + self.current_scope(ScopeId::HEAP_EXTERNAL_PROLOGUE)
            + self.current_scope(ScopeId::MC_INCREMENTAL_EXTERNAL_EPILOGUE)
            + self.current_scope(ScopeId::MC_INCREMENTAL_EXTERNAL_PROLOGUE);
        // Avoid PrintF as Output also appends the string to the tracing ring buffer
        // that gets printed on OOM failures.
        rt::dcheck!(
            !self.young_gc_during_full_gc_sweeping || GCTracerEvent::is_young_generation_event(self.current.type_)
        );
        self.output(c"[%d:%p] %8.0f ms: %s%s%s %.1f (%.1f) -> %.1f (%.1f) MB, pooled: %.1f MB, %.2f / %.2f ms%s (average mu = %.3f, current mu = %.3f) %s; %s\n".p(), rt::va!(OS::get_current_process_id(), self.heap.isolate().cast::<rt::c_void>(), self.heap.isolate().time_millis_since_init(), to_string(self.current.type_, false), if self.current.reduce_memory { c" (reduce)".p() } else { Ptr::new(rt::EMPTY.as_ptr()) }, if self.young_gc_during_full_gc_sweeping { c" (during sweeping)".p() } else { Ptr::new(rt::EMPTY.as_ptr()) }, self.current.start_object_size as f64 / MB as f64, self.current.start_memory_size as f64 / MB as f64, self.current.end_object_size as f64 / MB as f64, self.current.end_memory_size as f64 / MB as f64, self.heap.memory_allocator_mut().get_pooled_chunks_count().wrapping_mul(NormalPage::PAGE_SIZE as usize) as f64 / MB as f64, duration.in_milliseconds_f(), total_external_time, incremental_buffer.p().cast::<i8>(), self.average_mark_compact_mutator_utilization(), self.current_mark_compact_mutator_utilization(), to_string_garbage_collection_reason(self.current.gc_reason), if !self.current.collector_reason.is_null() { self.current.collector_reason } else { Ptr::new(rt::EMPTY.as_ptr()) }));
    }

    /// Print one detailed trace line in name=value format.
    /// TODO(ernstm): Move to Heap.
    pub unsafe fn print_nvp(&self) {
        let duration = self.current.end_time.sub(self.current.start_time);
        let spent_in_mutator = self.current.start_time.sub(self.previous.end_time);
        let allocated_since_last_gc = self.current.start_object_size.wrapping_sub(self.previous.end_object_size);
        let mut incremental_walltime_duration = TimeDelta::new();
        if matches!(self.current.type_, GCTracerEventType::INCREMENTAL_MARK_COMPACTOR) {
            incremental_walltime_duration = self.current.end_time.sub(self.current.incremental_marking_start_time);
        }
        // Avoid data races when printing the background scopes.
        let _guard = rt::scoped(MutexGuard::new(self.background_scopes_mutex.p()));
        rt::object!(json = UnsafeJsonEmitter::construct());
        (*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*json.object_start()).p_(c"pause".p(), duration.in_milliseconds_f())).p_(c"mutator".p(), spent_in_mutator.in_milliseconds_f())).p__2(c"gc".p(), to_string(self.current.type_, true))).p__2(c"reduce_memory".p(), self.current.reduce_memory)).p_(c"time_to_safepoint".p(), self.current.scopes[ScopeId::TIME_TO_SAFEPOINT as usize].in_milliseconds_f())).p__2(c"stack".p(), self.current.gc_with_stack)).p__2(c"reason".p(), to_string_garbage_collection_reason(self.current.gc_reason))).p__2::<Ptr<i8>>(c"collector_reason".p(), if !self.current.collector_reason.is_null() { self.current.collector_reason } else { Ptr::new(rt::EMPTY.as_ptr()) })).p_(c"start_object_size".p(), self.current.start_object_size)).p_(c"end_object_size".p(), self.current.end_object_size)).p_(c"start_memory_size".p(), self.current.start_memory_size)).p_(c"end_memory_size".p(), self.current.end_memory_size)).p_(c"start_holes_size".p(), self.current.start_holes_size)).p_(c"end_holes_size".p(), self.current.end_holes_size)).p_(c"start_old_gen_consumed_size".p(), self.current.start_old_generation_consumed_size)).p_(c"end_old_gen_consumed_size".p(), self.current.end_old_generation_consumed_size)).p_(c"start_global_consumed_size".p(), self.current.start_global_consumed_size)).p_(c"end_global_consumed_size".p(), self.current.end_global_consumed_size)).p_(c"pool_local_chunks".p(), self.heap.memory_allocator_mut().get_pooled_chunks_count())).p_(c"pool_shared_chunks".p(), self.heap.memory_allocator_mut().get_shared_pooled_chunks_count())).p_(c"pool_total_chunks".p(), self.heap.memory_allocator_mut().get_total_pooled_chunks_count())).p_::<usize>(c"new_space_capacity".p(), if !self.heap.new_space().is_null() { self.heap.new_space().total_capacity() } else { 0 })).p_::<usize>(c"new_space_size".p(), if !self.heap.new_space().is_null() { self.heap.new_space().size() } else { 0 })).p_(c"old_gen_allocation_limit".p(), self.heap.limits().old_generation_allocation_limit())).p_(c"global_allocation_limit".p(), self.heap.limits().global_allocation_limit())).p_(c"allocation_throughput".p(), self.allocation_throughput_in_bytes_per_millisecond())).p_(c"new_space_allocation_throughput".p(), self.new_space_allocation_throughput_in_bytes_per_millisecond())).p_(c"new_space_survive_rate".p(), self.heap.new_space_surviving_rate)).p_(c"allocated".p(), allocated_since_last_gc)).p_(c"promoted".p(), self.heap.promoted_objects_size())).p_(c"new_space_survived".p(), self.heap.new_space_surviving_object_size())).p_(c"nodes_died_in_new".p(), self.heap.nodes_died_in_new_space)).p_(c"nodes_copied_in_new".p(), self.heap.nodes_copied_in_new_space)).p_(c"nodes_promoted".p(), self.heap.nodes_promoted)).p_(c"promotion_ratio".p(), self.heap.promotion_ratio)).p_(c"average_survival_ratio".p(), self.average_survival_ratio())).p_(c"promotion_rate".p(), self.heap.promotion_rate);
        match self.current.type_ {
            GCTracerEventType::SCAVENGER => {
                (*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*json)
                    .p__2(c"during_sweeping".p(), self.young_gc_during_full_gc_sweeping))
                .p_(c"heap.prologue".p(), self.current_scope(ScopeId::HEAP_PROLOGUE)))
                .p_(c"heap.epilogue".p(), self.current_scope(ScopeId::HEAP_EPILOGUE)))
                .p_(
                    c"heap.external.prologue".p(),
                    self.current_scope(ScopeId::HEAP_EXTERNAL_PROLOGUE),
                ))
                .p_(
                    c"heap.external.epilogue".p(),
                    self.current_scope(ScopeId::HEAP_EXTERNAL_EPILOGUE),
                ))
                .p_(
                    c"heap.external_weak_global_handles".p(),
                    self.current_scope(ScopeId::HEAP_EXTERNAL_WEAK_GLOBAL_HANDLES),
                ))
                .p_(
                    c"complete.sweep_array_buffers".p(),
                    self.current_scope(ScopeId::SCAVENGER_COMPLETE_SWEEP_ARRAY_BUFFERS),
                ))
                .p_(c"scavenge".p(), self.current_scope(ScopeId::SCAVENGER_SCAVENGE)))
                .p_(
                    c"scavenge.free_remembered_set".p(),
                    self.current_scope(ScopeId::SCAVENGER_FREE_REMEMBERED_SET),
                ))
                .p_(c"scavenge.roots".p(), self.current_scope(ScopeId::SCAVENGER_SCAVENGE_ROOTS)))
                .p_(c"scavenge.weak".p(), self.current_scope(ScopeId::SCAVENGER_SCAVENGE_WEAK)))
                .p_(
                    c"scavenge.weak_global_handles.identify".p(),
                    self.current_scope(ScopeId::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_IDENTIFY),
                ))
                .p_(
                    c"scavenge.weak_global_handles.process".p(),
                    self.current_scope(ScopeId::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_PROCESS),
                ))
                .p_(c"scavenge.parallel".p(), self.current_scope(ScopeId::SCAVENGER_SCAVENGE_PARALLEL)))
                .p_(
                    c"scavenge.pin_objects_conservative".p(),
                    self.current_scope(ScopeId::SCAVENGER_SCAVENGE_PIN_OBJECTS_CONSERVATIVE),
                ))
                .p_(
                    c"scavenge.pin_objects_precise".p(),
                    self.current_scope(ScopeId::SCAVENGER_SCAVENGE_PIN_OBJECTS_PRECISE),
                ))
                .p_(
                    c"scavenge.restore_pinned".p(),
                    self.current_scope(ScopeId::SCAVENGER_SCAVENGE_RESTORE_AND_QUARANTINE_PINNED),
                ))
                .p_(
                    c"scavenge.sweep_array_buffers".p(),
                    self.current_scope(ScopeId::SCAVENGER_SWEEP_ARRAY_BUFFERS),
                ))
                .p_(c"scavenge.resize_new_space".p(), self.current_scope(ScopeId::SCAVENGER_RESIZE_NEW_SPACE)))
                .p_(
                    c"background.scavenge.parallel".p(),
                    self.current_scope(ScopeId::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL),
                ))
                .p_(c"incremental.steps_count".p(), self.incremental_scope(ScopeId::MC_INCREMENTAL).steps))
                .p_(c"incremental.steps_took".p(), self.current_scope(ScopeId::MC_INCREMENTAL)))
                .p_(
                    c"scavenge_throughput".p(),
                    Ptr::to(
                        &mut self
                            .young_generation_speed_in_bytes_per_millisecond(YoungGenerationSpeedMode::OnlyAtomicPause),
                    )
                    .value_or_move(Ptr::to(&mut 0.0)),
                ))
                .p_(c"quarantined_size".p(), self.heap.semi_space_new_space().quarantined_size()))
                .p_(c"quarantined_pages".p(), self.heap.semi_space_new_space().quarantined_page_count());
            }
            GCTracerEventType::MINOR_MARK_SWEEPER | GCTracerEventType::INCREMENTAL_MINOR_MARK_SWEEPER => {
                (*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*json)
                    .p_(c"minor_ms".p(), self.current_scope(ScopeId::MINOR_MS)))
                .p_(c"mark".p(), self.current_scope(ScopeId::MINOR_MS_MARK)))
                .p_(
                    c"mark.incremental_seed".p(),
                    self.current_scope(ScopeId::MINOR_MS_MARK_INCREMENTAL_SEED),
                ))
                .p_(
                    c"mark.finish_incremental".p(),
                    self.current_scope(ScopeId::MINOR_MS_MARK_FINISH_INCREMENTAL),
                ))
                .p_(c"mark.seed".p(), self.current_scope(ScopeId::MINOR_MS_MARK_SEED)))
                .p_(
                    c"mark.traced_handles".p(),
                    self.current_scope(ScopeId::MINOR_MS_MARK_TRACED_HANDLES),
                ))
                .p_(
                    c"mark.closure_parallel".p(),
                    self.current_scope(ScopeId::MINOR_MS_MARK_CLOSURE_PARALLEL),
                ))
                .p_(c"mark.closure".p(), self.current_scope(ScopeId::MINOR_MS_MARK_CLOSURE)))
                .p_(
                    c"mark.conservative_stack".p(),
                    self.current_scope(ScopeId::MINOR_MS_MARK_CONSERVATIVE_STACK),
                ))
                .p_(c"clear".p(), self.current_scope(ScopeId::MINOR_MS_CLEAR)))
                .p_(
                    c"clear.string_table".p(),
                    self.current_scope(ScopeId::MINOR_MS_CLEAR_STRING_TABLE),
                ))
                .p_(
                    c"clear.global_handles".p(),
                    self.current_scope(ScopeId::MINOR_MS_CLEAR_WEAK_GLOBAL_HANDLES),
                ))
                .p_(
                    c"complete.sweep_array_buffers".p(),
                    self.current_scope(ScopeId::MINOR_MS_COMPLETE_SWEEP_ARRAY_BUFFERS),
                ))
                .p_(c"complete.sweeping".p(), self.current_scope(ScopeId::MINOR_MS_COMPLETE_SWEEPING)))
                .p_(c"sweep".p(), self.current_scope(ScopeId::MINOR_MS_SWEEP)))
                .p_(c"sweep.new".p(), self.current_scope(ScopeId::MINOR_MS_SWEEP_NEW)))
                .p_(c"sweep.new_lo".p(), self.current_scope(ScopeId::MINOR_MS_SWEEP_NEW_LO)))
                .p_(
                    c"sweep.update_string_table".p(),
                    self.current_scope(ScopeId::MINOR_MS_SWEEP_UPDATE_STRING_TABLE),
                ))
                .p_(c"sweep.start_jobs".p(), self.current_scope(ScopeId::MINOR_MS_SWEEP_START_JOBS)))
                .p_(c"sweep.array_buffers".p(), self.current_scope(ScopeId::YOUNG_ARRAY_BUFFER_SWEEP)))
                .p_(c"finish".p(), self.current_scope(ScopeId::MINOR_MS_FINISH)))
                .p_(c"finish.ensure_capacity".p(), self.current_scope(ScopeId::MINOR_MS_FINISH_ENSURE_CAPACITY)))
                .p_(
                    c"finish.sweep_array_buffers".p(),
                    self.current_scope(ScopeId::MINOR_MS_FINISH_SWEEP_ARRAY_BUFFERS),
                ))
                .p_(c"background.mark".p(), self.current_scope(ScopeId::MINOR_MS_BACKGROUND_MARKING)))
                .p_(c"background.sweep".p(), self.current_scope(ScopeId::MINOR_MS_BACKGROUND_SWEEPING)))
                .p_(
                    c"background.sweep.array_buffers".p(),
                    self.current_scope(ScopeId::BACKGROUND_YOUNG_ARRAY_BUFFER_SWEEP),
                ))
                .p_(c"conservative_stack_scanning".p(), self.current_scope(ScopeId::CONSERVATIVE_STACK_SCANNING));
            }
            GCTracerEventType::MARK_COMPACTOR | GCTracerEventType::INCREMENTAL_MARK_COMPACTOR => {
                (*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*(*json).p_(c"heap.prologue".p(), self.current_scope(ScopeId::HEAP_PROLOGUE))).p_(c"heap.embedder_tracing_epilogue".p(), self.current_scope(ScopeId::HEAP_EMBEDDER_TRACING_EPILOGUE))).p_(c"heap.epilogue".p(), self.current_scope(ScopeId::HEAP_EPILOGUE))).p_(c"heap.external.prologue".p(), self.current_scope(ScopeId::HEAP_EXTERNAL_PROLOGUE))).p_(c"heap.external.epilogue".p(), self.current_scope(ScopeId::HEAP_EXTERNAL_EPILOGUE))).p_(c"heap.external.weak_global_handles".p(), self.current_scope(ScopeId::HEAP_EXTERNAL_WEAK_GLOBAL_HANDLES))).p_(c"clear".p(), self.current_scope(ScopeId::MC_CLEAR))).p_(c"clear.external_string_table".p(), self.current_scope(ScopeId::MC_CLEAR_EXTERNAL_STRING_TABLE))).p_(c"clear.weak_global_handles".p(), self.current_scope(ScopeId::MC_CLEAR_WEAK_GLOBAL_HANDLES))).p_(c"clear.dependent_code".p(), self.current_scope(ScopeId::MC_CLEAR_DEPENDENT_CODE))).p_(c"clear.maps".p(), self.current_scope(ScopeId::MC_CLEAR_MAPS))).p_(c"clear.slots_buffer".p(), self.current_scope(ScopeId::MC_CLEAR_SLOTS_BUFFER))).p_(c"clear.weak_collections".p(), self.current_scope(ScopeId::MC_CLEAR_WEAK_COLLECTIONS))).p_(c"clear.weak_lists".p(), self.current_scope(ScopeId::MC_CLEAR_WEAK_LISTS))).p_(c"clear.weak_references_trivial".p(), self.current_scope(ScopeId::MC_CLEAR_WEAK_REFERENCES_TRIVIAL))).p_(c"clear.weak_references_non_trivial".p(), self.current_scope(ScopeId::MC_CLEAR_WEAK_REFERENCES_NON_TRIVIAL))).p_(c"clear.js_weak_references".p(), self.current_scope(ScopeId::MC_CLEAR_JS_WEAK_REFERENCES))).p_(c"clear.join_filter_job".p(), self.current_scope(ScopeId::MC_CLEAR_WEAK_REFERENCES_JOIN_FILTER_JOB))).p_(c"clear.join_job".p(), self.current_scope(ScopeId::MC_CLEAR_JOIN_JOB))).p_(c"weakness_handling".p(), self.current_scope(ScopeId::MC_WEAKNESS_HANDLING))).p_(c"complete.sweep_array_buffers".p(), self.current_scope(ScopeId::MC_COMPLETE_SWEEP_ARRAY_BUFFERS))).p_(c"complete.sweeping".p(), self.current_scope(ScopeId::MC_COMPLETE_SWEEPING))).p_(c"epilogue".p(), self.current_scope(ScopeId::MC_EPILOGUE))).p_(c"evacuate".p(), self.current_scope(ScopeId::MC_EVACUATE))).p_(c"evacuate.pin_pages".p(), self.current_scope(ScopeId::MC_EVACUATE_PIN_PAGES))).p_(c"evacuate.candidates".p(), self.current_scope(ScopeId::MC_EVACUATE_CANDIDATES))).p_(c"evacuate.copy".p(), self.current_scope(ScopeId::MC_EVACUATE_COPY))).p_(c"evacuate.prologue".p(), self.current_scope(ScopeId::MC_EVACUATE_PROLOGUE))).p_(c"evacuate.epilogue".p(), self.current_scope(ScopeId::MC_EVACUATE_EPILOGUE))).p_(c"evacuate.rebalance".p(), self.current_scope(ScopeId::MC_EVACUATE_REBALANCE))).p_(c"evacuate.update_pointers".p(), self.current_scope(ScopeId::MC_EVACUATE_UPDATE_POINTERS))).p_(c"evacuate.update_pointers.to_new_roots".p(), self.current_scope(ScopeId::MC_EVACUATE_UPDATE_POINTERS_TO_NEW_ROOTS))).p_(c"evacuate.update_pointers.slots.main".p(), self.current_scope(ScopeId::MC_EVACUATE_UPDATE_POINTERS_SLOTS_MAIN))).p_(c"evacuate.update_pointers.weak".p(), self.current_scope(ScopeId::MC_EVACUATE_UPDATE_POINTERS_WEAK))).p_(c"finish".p(), self.current_scope(ScopeId::MC_FINISH))).p_(c"finish.sweep_array_buffers".p(), self.current_scope(ScopeId::MC_FINISH_SWEEP_ARRAY_BUFFERS))).p_(c"mark".p(), self.current_scope(ScopeId::MC_MARK))).p_(c"mark.finish_incremental".p(), self.current_scope(ScopeId::MC_MARK_FINISH_INCREMENTAL))).p_(c"mark.roots".p(), self.current_scope(ScopeId::MC_MARK_ROOTS))).p_(c"mark.full_closure_parallel".p(), self.current_scope(ScopeId::MC_MARK_FULL_CLOSURE_PARALLEL))).p_(c"mark.full_closure".p(), self.current_scope(ScopeId::MC_MARK_FULL_CLOSURE))).p_(c"mark.ephemeron.marking".p(), self.current_scope(ScopeId::MC_MARK_WEAK_CLOSURE_EPHEMERON_MARKING))).p_(c"mark.ephemeron.linear".p(), self.current_scope(ScopeId::MC_MARK_WEAK_CLOSURE_EPHEMERON_LINEAR))).p_(c"mark.embedder_prologue".p(), self.current_scope(ScopeId::MC_MARK_EMBEDDER_PROLOGUE))).p_(c"mark.embedder_tracing".p(), self.current_scope(ScopeId::MC_MARK_EMBEDDER_TRACING))).p_(c"mark.js_global_proxies".p(), self.current.found_js_global_proxies)).p_(c"prologue".p(), self.current_scope(ScopeId::MC_PROLOGUE))).p_(c"sweep".p(), self.current_scope(ScopeId::MC_SWEEP))).p_(c"sweep.code".p(), self.current_scope(ScopeId::MC_SWEEP_CODE))).p_(c"sweep.map".p(), self.current_scope(ScopeId::MC_SWEEP_MAP))).p_(c"sweep.new".p(), self.current_scope(ScopeId::MC_SWEEP_NEW))).p_(c"sweep.new_lo".p(), self.current_scope(ScopeId::MC_SWEEP_NEW_LO))).p_(c"sweep.old".p(), self.current_scope(ScopeId::MC_SWEEP_OLD))).p_(c"sweep.start_jobs".p(), self.current_scope(ScopeId::MC_SWEEP_START_JOBS))).p__2(c"is_incremental".p(), matches!(self.current.type_, GCTracerEventType::INCREMENTAL_MARK_COMPACTOR))).p_(c"incremental".p(), self.current_scope(ScopeId::MC_INCREMENTAL))).p_(c"incremental.finalize.external.prologue".p(), self.current_scope(ScopeId::MC_INCREMENTAL_EXTERNAL_PROLOGUE))).p_(c"incremental.finalize.external.epilogue".p(), self.current_scope(ScopeId::MC_INCREMENTAL_EXTERNAL_EPILOGUE))).p_(c"incremental.layout_change".p(), self.current_scope(ScopeId::MC_INCREMENTAL_LAYOUT_CHANGE))).p_(c"incremental.sweep_array_buffers".p(), self.current_scope(ScopeId::MC_INCREMENTAL_START))).p_(c"incremental.sweeping".p(), self.current_scope(ScopeId::MC_INCREMENTAL_SWEEPING))).p_(c"incremental.embedder_tracing".p(), self.current_scope(ScopeId::MC_INCREMENTAL_EMBEDDER_TRACING))).p_(c"incremental_wrapper_tracing_longest_step".p(), self.incremental_scope(ScopeId::MC_INCREMENTAL_EMBEDDER_TRACING).longest_step.in_milliseconds_f())).p_(c"incremental_longest_step".p(), self.incremental_scope(ScopeId::MC_INCREMENTAL).longest_step.in_milliseconds_f())).p_(c"incremental_steps_count".p(), self.incremental_scope(ScopeId::MC_INCREMENTAL).steps)).p_(c"incremental_marking_throughput".p(), self.incremental_marking_speed_in_bytes_per_millisecond())).p_(c"incremental_walltime_duration".p(), incremental_walltime_duration.in_milliseconds_f())).p_(c"background.mark".p(), self.current_scope(ScopeId::MC_BACKGROUND_MARKING))).p_(c"background.sweep".p(), self.current_scope(ScopeId::MC_BACKGROUND_SWEEPING))).p_(c"background.evacuate.copy".p(), self.current_scope(ScopeId::MC_BACKGROUND_EVACUATE_COPY))).p_(c"background.evacuate.update_pointers".p(), self.current_scope(ScopeId::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS))).p_(c"conservative_stack_scanning".p(), self.current_scope(ScopeId::CONSERVATIVE_STACK_SCANNING))).p_(c"compaction_speed".p(), Ptr::to(&mut self.compaction_speed_in_bytes_per_millisecond()).value_or_move(Ptr::to(&mut 0.0)));
            }
            GCTracerEventType::START => {}
        }
        rt::object!(string, json_str = json.object_end().to_string());
        if V8_FLAGS.trace_gc_nvp.to_value() {
            self.heap.isolate().print_with_timestamp(c"GC: %s\n".p(), rt::va!(json_str.c_str()));
        }
        self.heap.is_gc_tracing_category_enabled();
    }

    pub unsafe fn record_incremental_marking_speed(&self, bytes: usize, duration: TimeDelta) {
        rt::dcheck!(!GCTracerEvent::is_young_generation_event(self.current.type_));
        if duration.is_zero() || bytes == 0 {
            return;
        }
        let current_speed = bytes as f64 / duration.in_milliseconds_f();
        if self.recorded_major_incremental_marking_speed == 0.0 {
            self.m().recorded_major_incremental_marking_speed = current_speed;
        } else {
            self.m().recorded_major_incremental_marking_speed =
                (self.recorded_major_incremental_marking_speed + current_speed) / 2.0;
        }
    }

    pub unsafe fn record_time_to_incremental_marking_task(&self, mut time_to_task: TimeDelta) {
        if !self.average_time_to_incremental_marking_task.base.has_value() {
            self.average_time_to_incremental_marking_task.emplace::<Ptr<TimeDelta>, _>(time_to_task.p());
        } else {
            self.average_time_to_incremental_marking_task
                .assign_value((*self.average_time_to_incremental_marking_task.value_mut()).add(time_to_task).div(2));
        }
    }

    /// Returns the average time between scheduling and invocation of an
    /// incremental marking task.
    pub unsafe fn average_time_to_incremental_marking_task(&self) -> optional_3<TimeDelta> {
        self.average_time_to_incremental_marking_task
    }

    pub unsafe fn record_embedder_marking_speed(&self, bytes: usize, duration: TimeDelta) {
        self.recorded_embedder_marking.push(Ptr::to(&mut BytesAndDuration::with_bytes(bytes, duration)));
    }

    pub unsafe fn record_mutator_utilization(
        &self,
        mark_compact_end_time: TimeTicks,
        mark_compact_duration: TimeDelta,
    ) {
        self.m().total_duration_since_last_mark_compact =
            mark_compact_end_time.sub(self.previous_mark_compact_end_time);
        // DCHECK_GE(total_duration_since_last_mark_compact, base::TimeDelta());
        let mutator_duration = self.total_duration_since_last_mark_compact.sub(mark_compact_duration);
        // DCHECK_GE(mutator_duration, base::TimeDelta());
        if self.average_mark_compact_duration == 0.0 && self.average_mutator_duration == 0.0 {
            // This is the first event with mutator and mark-compact durations.
            self.m().average_mark_compact_duration = mark_compact_duration.in_milliseconds_f();
            self.m().average_mutator_duration = mutator_duration.in_milliseconds_f();
        } else {
            self.m().average_mark_compact_duration =
                (self.average_mark_compact_duration + mark_compact_duration.in_milliseconds_f()) / 2.0;
            self.m().average_mutator_duration =
                (self.average_mutator_duration + mutator_duration.in_milliseconds_f()) / 2.0;
        }
        self.m().current_mark_compact_mutator_utilization = if !self.total_duration_since_last_mark_compact.is_zero() {
            mutator_duration.in_milliseconds_f() / self.total_duration_since_last_mark_compact.in_milliseconds_f()
        } else {
            0.0
        };
        self.m().previous_mark_compact_end_time = mark_compact_end_time;
    }

    /// Returns average mutator utilization with respect to mark-compact
    /// garbage collections. This ignores scavenger.
    pub unsafe fn average_mark_compact_mutator_utilization(&self) -> f64 {
        let average_total_duration = self.average_mark_compact_duration + self.average_mutator_duration;
        if average_total_duration == 0.0 {
            return 1.0;
        }
        self.average_mutator_duration / average_total_duration
    }

    pub unsafe fn current_mark_compact_mutator_utilization(&self) -> f64 {
        self.current_mark_compact_mutator_utilization
    }

    /// Compute the average incremental marking speed in bytes/millisecond.
    /// Returns a conservative value if no events have been recorded.
    pub unsafe fn incremental_marking_speed_in_bytes_per_millisecond(&self) -> f64 {
        if self.recorded_major_incremental_marking_speed != 0.0 {
            return self.recorded_major_incremental_marking_speed;
        }
        if !self.current.incremental_marking_duration.is_zero() {
            return self.current.incremental_marking_bytes as f64
                / self.current.incremental_marking_duration.in_milliseconds_f();
        }
        Self::CONSERVATIVE_SPEED_IN_BYTES_PER_MILLISECOND
    }

    /// Compute the average embedder speed in bytes/millisecond.
    /// Returns nullopt if no events have been recorded.
    pub unsafe fn embedder_speed_in_bytes_per_millisecond(&self) -> optional_2<f64> {
        bounded_average_speed(self.recorded_embedder_marking.p())
    }

    /// Average estimaged young generation speed in bytes/millisecond. This factors
    /// in concurrency and assumes that the level of concurrency provided by the
    /// embedder is stable. E.g., receiving lower concurrency than previously
    /// recorded events will yield in lower current speed.
    ///
    /// Returns nullopt if no events have been recorded.
    pub unsafe fn young_generation_speed_in_bytes_per_millisecond(
        &self,
        mode: YoungGenerationSpeedMode,
    ) -> optional_2<f64> {
        match mode {
            YoungGenerationSpeedMode::UpToAndIncludingAtomicPause => {
                bounded_average_speed(self.recorded_minor_gc_per_thread.p())
            }
            YoungGenerationSpeedMode::OnlyAtomicPause => bounded_average_speed(self.recorded_minor_gc_atomic_pause.p()),
        }
    }

    /// Compute the average compaction speed in bytes/millisecond.
    /// Returns nullopt if not enough events have been recorded.
    pub unsafe fn compaction_speed_in_bytes_per_millisecond(&self) -> optional_2<f64> {
        bounded_average_speed(self.recorded_compactions.p())
    }

    /// Compute the average mark-sweep speed in bytes/millisecond.
    /// Returns nullopt if no events have been recorded.
    pub unsafe fn mark_compact_speed_in_bytes_per_millisecond(&self) -> optional_2<f64> {
        bounded_average_speed(self.recorded_mark_compacts.p())
    }

    /// Compute the average incremental mark-sweep finalize speed in
    /// bytes/millisecond.
    /// Returns nullopt if no events have been recorded.
    pub unsafe fn final_incremental_mark_compact_speed_in_bytes_per_millisecond(&self) -> optional_2<f64> {
        bounded_average_speed(self.recorded_incremental_mark_compacts.p())
    }

    /// Compute the overall old generation mark compact speed including incremental
    /// steps and the final mark-compact step.
    pub unsafe fn old_generation_speed_in_bytes_per_millisecond(&self) -> optional_2<f64> {
        if V8_FLAGS.gc_speed_uses_counters.to_value() {
            return bounded_average_speed(self.recorded_major_totals.p());
        }
        let minimum_marking_speed: f64 = 0.5;
        if self.combined_mark_compact_speed_cache.has_value() {
            return self.combined_mark_compact_speed_cache;
        }
        // mark_compact speed is more stable than incremental marking speed, because
        // there might not be many incremental marking steps because of concurrent
        // marking.
        self.m().combined_mark_compact_speed_cache = self.mark_compact_speed_in_bytes_per_millisecond();
        if self.combined_mark_compact_speed_cache.has_value() {
            return self.combined_mark_compact_speed_cache;
        }
        let speed1 = self.incremental_marking_speed_in_bytes_per_millisecond();
        let speed2 = Ptr::to(&mut self.final_incremental_mark_compact_speed_in_bytes_per_millisecond())
            .value_or_move(Ptr::to(&mut 0.0));
        if speed1 < minimum_marking_speed || speed2 < minimum_marking_speed {
            // No data for the incremental marking speed.
            // Return the non-incremental mark-compact speed.
            self.m().combined_mark_compact_speed_cache = self.mark_compact_speed_in_bytes_per_millisecond();
        } else {
            // Combine the speed of incremental step and the speed of the final step.
            // 1 / (1 / speed1 + 1 / speed2) = speed1 * speed2 / (speed1 + speed2).
            self.m().combined_mark_compact_speed_cache = optional_2::from_value(speed1 * speed2 / (speed1 + speed2));
        }
        self.combined_mark_compact_speed_cache
    }

    /// Allocation throughput in the new space in bytes/millisecond.
    /// Returns 0 if no allocation events have been recorded.
    pub unsafe fn new_space_allocation_throughput_in_bytes_per_millisecond(&self) -> f64 {
        bounded_throughput(self.new_generation_allocations.p())
    }

    /// Allocation throughput in the old generation in bytes/millisecond.
    /// Returns 0 if no allocation events have been recorded.
    pub unsafe fn old_generation_allocation_throughput_in_bytes_per_millisecond(&self) -> f64 {
        bounded_throughput(self.old_generation_allocations.p())
    }

    /// Allocation throughput in the embedder in bytes/millisecond.
    /// Returns 0 if no allocation events have been recorded.
    pub unsafe fn embedder_allocation_throughput_in_bytes_per_millisecond(&self) -> f64 {
        bounded_throughput(self.embedder_generation_allocations.p())
    }

    /// Allocation throughput in external memory in bytes/millisecond.
    /// Returns 0 if no allocation events have been recorded.
    pub unsafe fn external_allocation_throughput_in_bytes_per_millisecond(&self) -> f64 {
        bounded_throughput(self.external_allocations.p())
    }

    /// Allocation throughput in heap in bytes/millisecond in the last time_ms
    /// milliseconds.
    /// Returns 0 if no allocation events have been recorded.
    pub unsafe fn allocation_throughput_in_bytes_per_millisecond(&self) -> f64 {
        self.new_space_allocation_throughput_in_bytes_per_millisecond()
            + self.old_generation_allocation_throughput_in_bytes_per_millisecond()
    }

    /// Computes the average survival ratio based on the last recorded survival
    /// events.
    /// Returns 0 if no events have been recorded.
    pub unsafe fn average_survival_ratio(&self) -> f64 {
        if self.recorded_survival_ratios.empty() {
            return 0.0;
        }
        let sum = self.recorded_survival_ratios.reduce(|a: f64, b: f64| a + b, 0.0);
        sum / self.recorded_survival_ratios.size() as i32 as f64
    }

    /// Returns true if at least one survival event was recorded.
    pub unsafe fn survival_events_recorded(&self) -> bool { !self.recorded_survival_ratios.empty() }

    /// Discard all recorded survival events.
    pub unsafe fn reset_survival_events(&self) { self.recorded_survival_ratios.clear(); }

    pub unsafe fn notify_incremental_marking_start(&self) {
        self.m().current.incremental_marking_start_time = TimeTicks::now();
        if !self.start_of_observable_pause.to_bool() {}
    }

    pub unsafe fn fetch_background_counters(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.background_scopes_mutex.p()));
        let mut i = ScopeId::FIRST_BACKGROUND_SCOPE as i32;
        while i <= ScopeId::LAST_BACKGROUND_SCOPE as i32 {
            self.current
                .scopes
                .p()
                .cast::<TimeDelta>()
                .offset(i as isize)
                .add_assign(*self.background_scopes.p().cast::<TimeDelta>().offset(i as isize));
            *self.background_scopes.p().cast::<TimeDelta>().offset(i as isize).m() = TimeDelta::new();
            i += 1;
        }
    }
}

#[inline(always)]
pub unsafe fn truncate_to_ms(delta: TimeDelta) -> i32 { delta.in_milliseconds() as i32 }

impl GCTracer {
    pub unsafe fn record_gc_phases_histograms(&self, mode: RecordGCPhasesInfoMode) {
        let counters = self.heap.isolate().counters();
        if matches!(mode, RecordGCPhasesInfoMode::Finalize) {
            rt::dcheck!(ScopeId::FIRST_TOP_MC_SCOPE == ScopeId::MC_CLEAR);
            counters.gc_finalize_clear().add_sample(truncate_to_ms(self.current.scopes[ScopeId::MC_CLEAR as usize]));
            counters
                .gc_finalize_epilogue()
                .add_sample(truncate_to_ms(self.current.scopes[ScopeId::MC_EPILOGUE as usize]));
            counters
                .gc_finalize_evacuate()
                .add_sample(truncate_to_ms(self.current.scopes[ScopeId::MC_EVACUATE as usize]));
            counters.gc_finalize_finish().add_sample(truncate_to_ms(self.current.scopes[ScopeId::MC_FINISH as usize]));
            counters.gc_finalize_mark().add_sample(truncate_to_ms(self.current.scopes[ScopeId::MC_MARK as usize]));
            counters
                .gc_finalize_prologue()
                .add_sample(truncate_to_ms(self.current.scopes[ScopeId::MC_PROLOGUE as usize]));
            counters.gc_finalize_sweep().add_sample(truncate_to_ms(self.current.scopes[ScopeId::MC_SWEEP as usize]));
            if !self.current.incremental_marking_duration.is_zero() {
                self.heap
                    .isolate()
                    .counters()
                    .incremental_marking_sum()
                    .add_sample(truncate_to_ms(self.current.incremental_marking_duration));
            }
            rt::dcheck!(ScopeId::LAST_TOP_MC_SCOPE == ScopeId::MC_SWEEP);
        } else if matches!(mode, RecordGCPhasesInfoMode::Scavenger) {
            counters
                .gc_scavenger_scavenge_main()
                .add_sample(truncate_to_ms(self.current.scopes[ScopeId::SCAVENGER_SCAVENGE_PARALLEL as usize]));
            counters
                .gc_scavenger_scavenge_roots()
                .add_sample(truncate_to_ms(self.current.scopes[ScopeId::SCAVENGER_SCAVENGE_ROOTS as usize]));
        }
    }

    /// Update counters for an entire full GC cycle. Exact accounting of events
    /// within a GC is not necessary which is why the recording takes place at the
    /// end of the atomic pause.
    pub unsafe fn record_gc_sum_counters(&self) {
        let atomic_pause_duration = self.current.scopes[ScopeId::MARK_COMPACTOR as usize];
        let incremental_marking = self.incremental_scopes[ScopeId::MC_INCREMENTAL_LAYOUT_CHANGE as usize]
            .duration
            .add(self.incremental_scopes[ScopeId::MC_INCREMENTAL_START as usize].duration)
            .add(self.current.incremental_marking_duration);
        let incremental_sweeping = self.incremental_scopes[ScopeId::MC_INCREMENTAL_SWEEPING as usize].duration;
        let overall_duration = atomic_pause_duration.add(incremental_marking).add(incremental_sweeping);
        let background_duration: TimeDelta;
        let marking_background_duration: TimeDelta;
        {
            let _guard = rt::scoped(MutexGuard::new(self.background_scopes_mutex.p()));
            background_duration = self.background_scopes[ScopeId::MC_BACKGROUND_EVACUATE_COPY as usize]
                .add(self.background_scopes[ScopeId::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS as usize])
                .add(self.background_scopes[ScopeId::MC_BACKGROUND_MARKING as usize])
                .add(self.background_scopes[ScopeId::MC_BACKGROUND_SWEEPING as usize]);
            marking_background_duration = self.background_scopes[ScopeId::MC_BACKGROUND_MARKING as usize];
        }
        self.recorded_major_totals
            .push(Ptr::to(&mut BytesAndDuration::with_bytes(self.current.end_object_size, overall_duration)));
        // Emit trace event counters.
    }

    pub unsafe fn record_gc_size_counters(&self) {}
}

pub unsafe fn copy_time_metrics(metrics: Ptr<GarbageCollectionPhases>, cppgc_metrics: Ptr<IncrementalPhases>) {
    // Allow for uninitialized values (-1), in case incremental marking/sweeping
    // were not used.
    rt::dcheck!(-1 <= cppgc_metrics.mark_duration_us);
    metrics.m().mark_wall_clock_duration_in_us = cppgc_metrics.mark_duration_us;
    rt::dcheck!(-1 <= cppgc_metrics.sweep_duration_us);
    metrics.m().sweep_wall_clock_duration_in_us = cppgc_metrics.sweep_duration_us;
    // The total duration is initialized, even if both incremental
    // marking and sweeping were not used.
    metrics.m().total_wall_clock_duration_in_us =
        metrics.mark_wall_clock_duration_in_us.max(0).wrapping_add(metrics.sweep_wall_clock_duration_in_us.max(0));
}

pub unsafe fn copy_time_metrics_gc_cycle_phases(
    metrics: Ptr<GarbageCollectionPhases>,
    cppgc_metrics: Ptr<GCCyclePhases>,
) {
    rt::dcheck!(-1 != cppgc_metrics.compact_duration_us);
    metrics.m().compact_wall_clock_duration_in_us = cppgc_metrics.compact_duration_us;
    rt::dcheck!(-1 != cppgc_metrics.mark_duration_us);
    metrics.m().mark_wall_clock_duration_in_us = cppgc_metrics.mark_duration_us;
    rt::dcheck!(-1 != cppgc_metrics.sweep_duration_us);
    metrics.m().sweep_wall_clock_duration_in_us = cppgc_metrics.sweep_duration_us;
    rt::dcheck!(-1 != cppgc_metrics.weak_duration_us);
    metrics.m().weak_wall_clock_duration_in_us = cppgc_metrics.weak_duration_us;
    metrics.m().total_wall_clock_duration_in_us = metrics
        .compact_wall_clock_duration_in_us
        .wrapping_add(metrics.mark_wall_clock_duration_in_us)
        .wrapping_add(metrics.sweep_wall_clock_duration_in_us)
        .wrapping_add(metrics.weak_wall_clock_duration_in_us);
}

pub unsafe fn copy_size_metrics(metrics: Ptr<GarbageCollectionSizes>, cppgc_metrics: Ptr<GCCycleSizes>) {
    rt::dcheck!(-1 != cppgc_metrics.after_bytes);
    metrics.m().bytes_after = cppgc_metrics.after_bytes;
    rt::dcheck!(-1 != cppgc_metrics.before_bytes);
    metrics.m().bytes_before = cppgc_metrics.before_bytes;
    rt::dcheck!(-1 != cppgc_metrics.freed_bytes);
    metrics.m().bytes_freed = cppgc_metrics.freed_bytes;
}

pub unsafe fn get_context_id(isolate: Ptr<Isolate>) -> RecorderContextId {
    rt::dcheck!(!isolate.is_null());
    if isolate.context().base.is_null() {
        return RecorderContextId::empty();
    }
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.get_or_register_recorder_context_id(DirectHandle::from_handle(isolate.native_context()))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn flush_batched_events<EventType: Copy>(
    batched_events: Ptr<GarbageCollectionBatchedEvents<EventType>>,
    isolate: Ptr<Isolate>,
) where
    Recorder: DynAddMainThreadEvent<GarbageCollectionBatchedEvents<EventType>>,
{
    // DCHECK_NOT_NULL(isolate->metrics_recorder());
    // DCHECK(!batched_events.events.empty());
    isolate.metrics_recorder().add_main_thread_event(batched_events, get_context_id(isolate));
    batched_events.assign_move(Ptr::to(
        &mut rt::scoped(GarbageCollectionBatchedEvents::<EventType> {
            events: vector::<EventType, allocator<EventType>>::new(),
        })
        .0,
    ));
}

impl GCTracer {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn report_full_cycle_to_recorder(&self) {
        rt::dcheck!(!GCTracerEvent::is_young_generation_event(self.current.type_));
        rt::dcheck!(matches!(self.current.state, EventState::NOT_RUNNING));
        let cpp_heap = CppHeap::from(self.heap.cpp_heap());
        rt::dcheck!(cpp_heap.get_metric_recorder().full_gc_metrics_report_pending());
        let recorder = self.heap.isolate().metrics_recorder();
        // DCHECK_NOT_NULL(recorder);
        if !recorder.has_embedder_recorder() {
            self.incremental_mark_batched_events.assign_move(Ptr::to(
                &mut rt::scoped(GarbageCollectionFullMainThreadBatchedIncrementalMark { events: vector::new() }).0,
            ));
            self.incremental_sweep_batched_events.assign_move(Ptr::to(
                &mut rt::scoped(GarbageCollectionFullMainThreadBatchedIncrementalSweep { events: vector::new() }).0,
            ));
            cpp_heap.get_metric_recorder().clear_cached_events();
            return;
        }
        if !self.incremental_mark_batched_events.events.empty() {
            flush_batched_events(self.incremental_mark_batched_events.p(), self.heap.isolate());
        }
        if !self.incremental_sweep_batched_events.events.empty() {
            flush_batched_events(self.incremental_sweep_batched_events.p(), self.heap.isolate());
        }
        rt::local!(event = GarbageCollectionFullCycle::construct());
        event.m().reason = self.current.gc_reason as i32;
        event.m().incremental_marking_reason = self.current.incremental_marking_reason as i32;
        event.m().growing_mode = self.current.growing_mode as i32;
        event.m().priority = self.current.priority;
        event.m().reduce_memory = self.current.reduce_memory;
        event.m().is_loading = self.current.is_loading;
        event.m().is_input_handling = self.current.is_input_handling;
        // Managed C++ heap statistics:
        cpp_heap.get_metric_recorder().flush_batched_incremental_events();
        let optional_cppgc_event = cpp_heap.get_metric_recorder().extract_last_full_gc_event();
        // DCHECK(optional_cppgc_event.has_value());
        rt::dcheck!(!cpp_heap.get_metric_recorder().full_gc_metrics_report_pending());
        let cppgc_event = optional_cppgc_event.value_gc_cycle();
        rt::dcheck!(matches!(cppgc_event.type_, GCCycleType::Major));
        copy_time_metrics_gc_cycle_phases(event.total_cpp.p(), cppgc_event.total.p());
        copy_time_metrics_gc_cycle_phases(event.main_thread_cpp.p(), cppgc_event.main_thread.p());
        copy_time_metrics_gc_cycle_phases(event.main_thread_atomic_cpp.p(), cppgc_event.main_thread_atomic.p());
        copy_time_metrics(event.main_thread_incremental_cpp.p(), cppgc_event.main_thread_incremental.p());
        copy_size_metrics(event.objects_cpp.p(), cppgc_event.objects.p());
        copy_size_metrics(event.memory_cpp.p(), cppgc_event.memory.p());
        rt::dcheck!(-1.0 != cppgc_event.collection_rate_in_percent);
        event.m().collection_rate_cpp_in_percent = cppgc_event.collection_rate_in_percent;
        rt::dcheck!(-1.0 != cppgc_event.efficiency_in_bytes_per_us);
        event.m().efficiency_cpp_in_bytes_per_us = cppgc_event.efficiency_in_bytes_per_us;
        rt::dcheck!(-1.0 != cppgc_event.main_thread_efficiency_in_bytes_per_us);
        event.m().main_thread_efficiency_cpp_in_bytes_per_us = cppgc_event.main_thread_efficiency_in_bytes_per_us;
        if self.total_duration_since_last_mark_compact.is_zero() {
            event.m().collection_weight_cpp_in_percent = 0.0;
            event.m().main_thread_collection_weight_cpp_in_percent = 0.0;
        } else {
            event.m().collection_weight_cpp_in_percent = event.total_cpp.total_wall_clock_duration_in_us as f64
                / self.total_duration_since_last_mark_compact.in_microseconds() as f64;
            event.m().main_thread_collection_weight_cpp_in_percent =
                event.main_thread_cpp.total_wall_clock_duration_in_us as f64
                    / self.total_duration_since_last_mark_compact.in_microseconds() as f64;
        }
        // Unified heap statistics:
        let atomic_pause_duration = self.current.scopes[ScopeId::MARK_COMPACTOR as usize];
        let incremental_marking = self.current.incremental_scopes[ScopeId::MC_INCREMENTAL_LAYOUT_CHANGE as usize]
            .duration
            .add(self.current.incremental_scopes[ScopeId::MC_INCREMENTAL_START as usize].duration)
            .add(self.current.incremental_marking_duration);
        let incremental_sweeping = self.current.incremental_scopes[ScopeId::MC_INCREMENTAL_SWEEPING as usize].duration;
        let overall_duration = atomic_pause_duration.add(incremental_marking).add(incremental_sweeping);
        let marking_background_duration = self.current.scopes[ScopeId::MC_BACKGROUND_MARKING as usize];
        let sweeping_background_duration = self.current.scopes[ScopeId::MC_BACKGROUND_SWEEPING as usize];
        let compact_background_duration = self.current.scopes[ScopeId::MC_BACKGROUND_EVACUATE_COPY as usize]
            .add(self.current.scopes[ScopeId::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS as usize]);
        let background_duration =
            marking_background_duration.add(sweeping_background_duration).add(compact_background_duration);
        let atomic_marking_duration =
            self.current.scopes[ScopeId::MC_PROLOGUE as usize].add(self.current.scopes[ScopeId::MC_MARK as usize]);
        let marking_duration = atomic_marking_duration.add(incremental_marking);
        let weak_duration = self.current.scopes[ScopeId::MC_CLEAR as usize];
        let compact_duration = self.current.scopes[ScopeId::MC_EVACUATE as usize]
            .add(self.current.scopes[ScopeId::MC_FINISH as usize])
            .add(self.current.scopes[ScopeId::MC_EPILOGUE as usize]);
        let atomic_sweeping_duration = self.current.scopes[ScopeId::MC_SWEEP as usize];
        let sweeping_duration = atomic_sweeping_duration.add(incremental_sweeping);
        event.m().main_thread_atomic.total_wall_clock_duration_in_us = atomic_pause_duration.in_microseconds();
        event.m().main_thread.total_wall_clock_duration_in_us = overall_duration.in_microseconds();
        event.m().total.total_wall_clock_duration_in_us = overall_duration.add(background_duration).in_microseconds();
        event.m().main_thread_atomic.mark_wall_clock_duration_in_us = atomic_marking_duration.in_microseconds();
        event.m().main_thread.mark_wall_clock_duration_in_us = marking_duration.in_microseconds();
        event.m().total.mark_wall_clock_duration_in_us =
            marking_duration.add(marking_background_duration).in_microseconds();
        event.m().total.weak_wall_clock_duration_in_us = weak_duration.in_microseconds();
        event.m().main_thread.weak_wall_clock_duration_in_us = event.total.weak_wall_clock_duration_in_us;
        event.m().main_thread_atomic.weak_wall_clock_duration_in_us = event.main_thread.weak_wall_clock_duration_in_us;
        event.m().main_thread.compact_wall_clock_duration_in_us = compact_duration.in_microseconds();
        event.m().main_thread_atomic.compact_wall_clock_duration_in_us =
            event.main_thread.compact_wall_clock_duration_in_us;
        event.m().total.compact_wall_clock_duration_in_us =
            compact_duration.add(compact_background_duration).in_microseconds();
        event.m().main_thread_atomic.sweep_wall_clock_duration_in_us = atomic_sweeping_duration.in_microseconds();
        event.m().main_thread.sweep_wall_clock_duration_in_us = sweeping_duration.in_microseconds();
        event.m().total.sweep_wall_clock_duration_in_us =
            sweeping_duration.add(sweeping_background_duration).in_microseconds();
        if matches!(self.current.type_, GCTracerEventType::INCREMENTAL_MARK_COMPACTOR) {
            event.m().main_thread_incremental.mark_wall_clock_duration_in_us = incremental_marking.in_microseconds();
            event.m().incremental_marking_start_stop_wall_clock_duration_in_us =
                self.current.start_time.sub(self.current.incremental_marking_start_time).in_microseconds();
        } else {
            rt::dcheck!(incremental_marking.is_zero());
            event.m().main_thread_incremental.mark_wall_clock_duration_in_us = -1;
        }
        // TODO(chromium:1154636): We always report the value of incremental sweeping,
        // even if it is zero.
        event.m().main_thread_incremental.sweep_wall_clock_duration_in_us = incremental_sweeping.in_microseconds();
        // Objects:
        event.m().objects.bytes_before = self.current.start_object_size as isize;
        event.m().objects.bytes_after = self.current.end_object_size as isize;
        event.m().objects.bytes_freed =
            self.current.start_object_size.wrapping_sub(self.current.end_object_size) as isize;
        // Memory:
        event.m().memory.bytes_before = self.current.start_memory_size as isize;
        event.m().memory.bytes_after = self.current.end_memory_size as isize;
        event.m().memory.bytes_freed = if self.current.start_memory_size > self.current.end_memory_size {
            self.current.start_memory_size.wrapping_sub(self.current.end_memory_size)
        } else {
            0usize
        } as isize;
        // Old generation Consumed Bytes:
        event.m().old_generation_consumed.bytes_baseline = self.current.old_generation_consumed_baseline as isize;
        event.m().old_generation_consumed.bytes_limit = self.current.old_generation_consumed_limit as isize;
        event.m().old_generation_consumed.bytes_current = self.current.old_generation_consumed_current as isize;
        event.m().old_generation_consumed.bytes_max = self.current.max_old_generation_memory as isize;
        // Global Consumed Bytes:
        event.m().global_consumed.bytes_baseline = self.current.global_consumed_baseline as isize;
        event.m().global_consumed.bytes_limit = self.current.global_consumed_limit as isize;
        event.m().global_consumed.bytes_current = self.current.global_consumed_current as isize;
        event.m().global_consumed.bytes_max = self.current.max_global_memory as isize;
        // External memory Bytes
        event.m().external_memory_bytes = self.current.external_memory_bytes as isize;
        event.m().found_js_global_proxies = self.current.found_js_global_proxies as isize;
        // Collection Rate:
        if event.objects.bytes_before == 0 {
            event.m().collection_rate_in_percent = 0.0;
        } else {
            event.m().collection_rate_in_percent = event.objects.bytes_freed as f64 / event.objects.bytes_before as f64;
        }
        // Efficiency:
        if event.objects.bytes_freed == 0 {
            event.m().efficiency_in_bytes_per_us = 0.0;
            event.m().main_thread_efficiency_in_bytes_per_us = 0.0;
        } else {
            // Here, event.main_thread or even event.total can be
            // zero if the clock resolution is not small enough and the entire GC was
            // very short, so the timed value was zero. This appears to happen on
            // Windows, see crbug.com/1338256 and crbug.com/1339180. In this case, we
            // are only here if the number of freed bytes is nonzero and the division
            // below produces an infinite value.
            event.m().efficiency_in_bytes_per_us =
                event.objects.bytes_freed as f64 / event.total.total_wall_clock_duration_in_us as f64;
            event.m().main_thread_efficiency_in_bytes_per_us =
                event.objects.bytes_freed as f64 / event.main_thread.total_wall_clock_duration_in_us as f64;
        }
        if self.total_duration_since_last_mark_compact.is_zero() {
            event.m().collection_weight_in_percent = 0.0;
            event.m().main_thread_collection_weight_in_percent = 0.0;
        } else {
            event.m().total_duration_since_last_mark_compact =
                self.total_duration_since_last_mark_compact.in_microseconds();
            event.m().collection_weight_in_percent = event.total.total_wall_clock_duration_in_us as f64
                / self.total_duration_since_last_mark_compact.in_microseconds() as f64;
            event.m().main_thread_collection_weight_in_percent = event.main_thread.total_wall_clock_duration_in_us
                as f64
                / self.total_duration_since_last_mark_compact.in_microseconds() as f64;
        }
        recorder.add_main_thread_event(event, get_context_id(self.heap.isolate()));
    }

    pub unsafe fn report_incremental_marking_step_to_recorder(&self, v8_duration: f64) {
        rt::dcheck!(matches!(self.current.type_, GCTracerEventType::INCREMENTAL_MARK_COMPACTOR));
        let recorder = self.heap.isolate().metrics_recorder();
        // DCHECK_NOT_NULL(recorder);
        if !recorder.has_embedder_recorder() {
            return;
        }
        self.incremental_mark_batched_events.events.emplace_back();
        let cppgc_event =
            CppHeap::from(self.heap.cpp_heap()).get_metric_recorder().extract_last_incremental_mark_event();
        if cppgc_event.base.has_value() {
            // DCHECK_NE(-1, cppgc_event.value().duration_us);
            self.incremental_mark_batched_events.events.back_mut().m().cpp_wall_clock_duration_in_us =
                cppgc_event.value().duration_us;
        }
        self.incremental_mark_batched_events.events.back_mut().m().wall_clock_duration_in_us =
            rt::f64_to_isize(v8_duration * TimeConstants::MICROSECONDS_PER_MILLISECOND as f64);
        if self.incremental_mark_batched_events.events.size() == MAX_BATCHED_EVENTS as usize {
            flush_batched_events(self.incremental_mark_batched_events.p(), self.heap.isolate());
        }
    }
}

pub const MAX_BATCHED_EVENTS: i32 = MetricRecorderAdapter::MAX_BATCHED_EVENTS;

impl GCTracer {
    pub unsafe fn report_incremental_sweeping_step_to_recorder(&self, v8_duration: f64) {
        let recorder = self.heap.isolate().metrics_recorder();
        // DCHECK_NOT_NULL(recorder);
        if !recorder.has_embedder_recorder() {
            return;
        }
        self.incremental_sweep_batched_events.events.emplace_back();
        self.incremental_sweep_batched_events.events.back_mut().m().wall_clock_duration_in_us =
            rt::f64_to_isize(v8_duration * TimeConstants::MICROSECONDS_PER_MILLISECOND as f64);
        if self.incremental_sweep_batched_events.events.size()
            == REPORT_INCREMENTAL_SWEEPING_STEP_TO_RECORDER_MAX_BATCHED_EVENTS as usize
        {
            flush_batched_events(self.incremental_sweep_batched_events.p(), self.heap.isolate());
        }
    }
}

pub const REPORT_INCREMENTAL_SWEEPING_STEP_TO_RECORDER_MAX_BATCHED_EVENTS: i32 =
    MetricRecorderAdapter::MAX_BATCHED_EVENTS;

impl GCTracer {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn report_young_cycle_to_recorder(&self) {
        rt::dcheck!(GCTracerEvent::is_young_generation_event(self.current.type_));
        rt::dcheck!(matches!(self.current.state, EventState::NOT_RUNNING));
        let recorder = self.heap.isolate().metrics_recorder();
        // DCHECK_NOT_NULL(recorder);
        let cpp_heap = CppHeap::from(self.heap.cpp_heap());
        if !recorder.has_embedder_recorder() {
            cpp_heap.get_metric_recorder().clear_cached_young_events();
            return;
        }
        rt::local!(event = GarbageCollectionYoungCycle::construct());
        // Reason:
        event.m().reason = self.current.gc_reason as i32;
        event.m().priority = self.current.priority;
        // Managed C++ heap statistics:
        if cpp_heap.generational_gc_supported() {
            let metric_recorder = cpp_heap.get_metric_recorder();
            let optional_cppgc_event = metric_recorder.extract_last_young_gc_event();
            // We bail out from Oilpan's young GC if the full GC is already in progress.
            // Check here if the young generation event was reported.
            if optional_cppgc_event.to_bool_3() {
                rt::dcheck!(!metric_recorder.young_gc_metrics_report_pending());
                let cppgc_event = optional_cppgc_event.value_gc_cycle();
                rt::dcheck!(matches!(cppgc_event.type_, GCCycleType::Minor));
                copy_time_metrics_gc_cycle_phases(event.total_cpp.p(), cppgc_event.total.p());
                copy_size_metrics(event.objects_cpp.p(), cppgc_event.objects.p());
                copy_size_metrics(event.memory_cpp.p(), cppgc_event.memory.p());
                rt::dcheck!(-1.0 != cppgc_event.collection_rate_in_percent);
                event.m().collection_rate_cpp_in_percent = cppgc_event.collection_rate_in_percent;
                rt::dcheck!(-1.0 != cppgc_event.efficiency_in_bytes_per_us);
                event.m().efficiency_cpp_in_bytes_per_us = cppgc_event.efficiency_in_bytes_per_us;
                rt::dcheck!(-1.0 != cppgc_event.main_thread_efficiency_in_bytes_per_us);
                event.m().main_thread_efficiency_cpp_in_bytes_per_us =
                    cppgc_event.main_thread_efficiency_in_bytes_per_us;
            }
        }
        // Total:
        let total_wall_clock_duration = young_generation_wall_time(self.current.p());
        // TODO(chromium:1154636): Consider adding BACKGROUND_YOUNG_ARRAY_BUFFER_SWEEP
        // (both for the case of the scavenger and the minor mark-sweeper).
        event.m().total_wall_clock_duration_in_us = total_wall_clock_duration.in_microseconds();
        // MainThread:
        let main_thread_wall_clock_duration = self.current.scopes[ScopeId::SCAVENGER as usize]
            .add(self.current.scopes[ScopeId::MINOR_MARK_SWEEPER as usize]);
        event.m().main_thread_wall_clock_duration_in_us = main_thread_wall_clock_duration.in_microseconds();
        // Collection Rate:
        if self.current.young_object_size == 0 {
            event.m().collection_rate_in_percent = 0.0;
        } else {
            event.m().collection_rate_in_percent =
                self.current.survived_young_object_size as f64 / self.current.young_object_size as f64;
        }
        // Efficiency:
        //
        // It's possible that time durations are rounded/clamped to zero, in which
        // case we report infinity efficiency.
        let freed_bytes = self.current.young_object_size.wrapping_sub(self.current.survived_young_object_size) as f64;
        event.m().efficiency_in_bytes_per_us = if total_wall_clock_duration.is_zero() {
            f64::INFINITY
        } else {
            freed_bytes / total_wall_clock_duration.in_microseconds() as f64
        };
        event.m().main_thread_efficiency_in_bytes_per_us = if main_thread_wall_clock_duration.is_zero() {
            f64::INFINITY
        } else {
            freed_bytes / main_thread_wall_clock_duration.in_microseconds() as f64
        };
        recorder.add_main_thread_event(event, get_context_id(self.heap.isolate()));
    }

    pub unsafe fn get_current_collector(&self) -> GarbageCollector {
        match self.current.type_ {
            GCTracerEventType::SCAVENGER => GarbageCollector::SCAVENGER,
            GCTracerEventType::MARK_COMPACTOR | GCTracerEventType::INCREMENTAL_MARK_COMPACTOR => {
                GarbageCollector::MARK_COMPACTOR
            }
            GCTracerEventType::MINOR_MARK_SWEEPER | GCTracerEventType::INCREMENTAL_MINOR_MARK_SWEEPER => {
                GarbageCollector::MINOR_MARK_SWEEPER
            }
            GCTracerEventType::START => unreachable!(),
        }
    }

    pub unsafe fn update_current_event_priority(&self, priority: IsolatePriority) {
        // If the priority is changed, reset the priority field to denote a mixed
        // priority cycle.
        if !self.current.priority.has_value() || eq_value_isolate_priority(self.current.priority.p(), priority.p()) {
            return;
        }
        self.current.priority.assign(NULLOPT);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/gc_tracer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
