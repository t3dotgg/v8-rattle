// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/gc-tracer-inl.h, src/heap/gc-tracer.cc, src/heap/gc-tracer.h

use crate::builtin::__va_list_tag;
use crate::include::v8_internal::{GB, MB};
use crate::include::v8_isolate::IsolatePriority;
use crate::include::v8_maybe::Dtor;
use crate::include::v8_metrics::{
    GarbageCollectionBatchedEvents, GarbageCollectionFullCycle, GarbageCollectionFullMainThreadBatchedIncrementalMark,
    GarbageCollectionFullMainThreadBatchedIncrementalSweep, GarbageCollectionPhases, GarbageCollectionSizes,
    GarbageCollectionYoungCycle, RecorderContextId,
};
use crate::include::v8_platform::JobDelegate;
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::compare::{CmpUnspecifiedParam, gt_strong_ordering_2};
use crate::lib::memory::{allocator, default_delete, make_unique, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalDestructBaseTrue, optional};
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
use crate::src::copies::base::logging::cmp_ge_impl_time_delta;
use crate::src::copies::lib::optional::eq_value_isolate_priority;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::base::bytes::{BytesAndDuration, SmoothedBytesAndDuration, average_speed};
use crate::src::heap::base::unsafe_json_emitter::UnsafeJsonEmitter;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::metric_recorder::{GCCycle, GCCyclePhases, GCCycleSizes, IncrementalPhases};
use crate::src::heap::cppgc_js::cpp_heap::{CppHeap, MetricRecorderAdapter};
use crate::src::heap::heap::{Heap, PagedSpaceIterator};
use crate::src::heap::heap_controller::HeapLimits;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::large_spaces::LargeObjectSpace;
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::heap::memory_balancer::MemoryBalancer;
use crate::src::heap::new_spaces::{NewSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::logging::counters::{Counters, Histogram, TimedHistogram};
use crate::src::logging::tracing_flags::TRACING_FLAGS_GC;
use crate::src::tracing::trace_event_no_perfetto::NamedTrack;
use crate::src::tracing::tracing_category_observer::TracingCategoryObserver;
use crate::src::utils::utils::print_isolate;
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_metrics::Recorder;
#[cfg(not(feature = "libv8.so"))]
use crate::src::logging::metrics;
#[cfg(not(feature = "libv8.so"))]
use crate::src::logging::metrics::DynAddMainThreadEvent;
#[cfg(feature = "dchecks")]
use crate::{src::heap::cppgc_internal::metric_recorder::GCCycleType};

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
    pub heap: *mut Heap,
    /// Current tracer event. Populated during Start/Stop cycle. Valid after stop()
    /// has returned.
    pub current: GCTracerEvent,
    /// Previous tracer event.
    pub previous: GCTracerEvent,
    /// The starting time of the observable pause if set.
    pub start_of_observable_pause: optional<TimeTicks>,
    pub epoch: u32,
    /// Incremental marking speed for major GCs. Marking for minor GCs is ignored.
    pub recorded_major_incremental_marking_speed: f64,
    pub average_time_to_incremental_marking_task: optional<TimeDelta>,
    /// This is not the general last marking start time as it's only updated when
    /// we reach the minimum threshold for code flushing which is 1 sec.
    pub last_marking_start_time_for_code_flushing: optional<TimeTicks>,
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
    pub combined_mark_compact_speed_cache: optional<f64>,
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
    pub tracer: *mut GCTracer,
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
    unsafe fn destroy(this: *mut GCTracerScope) { GCTracerScope::destroy(this) }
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
    pub collector_reason: *const i8,
    /// The Isolate's priority during the current GC cycle. The priority is set
    /// when the cycle starts. If the priority changes before the cycle is
    /// finished, the priority will be reset to denote a mixed priority.
    pub priority: optional<IsolatePriority>,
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
    pub trace_event_name: *const i8,
    pub type_timer: *mut TimedHistogram,
    pub type_priority_timer: *mut TimedHistogram,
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
    pub unsafe fn mode(this: *const Self) -> RecordGCPhasesInfoMode { (*this).mode }

    /// The timers are based on Gc types and the kinds of GC being invoked.
    #[inline]
    pub unsafe fn type_timer(this: *const Self) -> *mut TimedHistogram { (*this).type_timer }

    #[inline]
    pub unsafe fn type_priority_timer(this: *const Self) -> *mut TimedHistogram { (*this).type_priority_timer }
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
    pub unsafe fn add_assign(this: *mut Self, delta: TimeDelta) -> *mut Self {
        (*this).steps = (*this).steps.wrapping_add(1);
        TimeDelta::add_assign(&raw mut (*this).duration, delta);
        if gt_strong_ordering_2(delta.cmp((*this).longest_step), CmpUnspecifiedParam { _empty: 0 }) {
            (*this).longest_step = delta;
        }
        this
    }
}

impl GCTracerScope {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn new(tracer: *mut GCTracer, scope: ScopeId, delegate: *mut JobDelegate) -> Self {
        Self::with_thread_kind(
            tracer,
            scope,
            if JobDelegate::is_joining_thread(delegate) { ThreadKind::Main } else { ThreadKind::Background },
        )
    }

    #[inline(always)]
    // DCHECK_IMPLIES(thread_kind == ThreadKind::Main, LocalHeap::Current()->is_main_thread());
    pub unsafe fn with_thread_kind(tracer: *mut GCTracer, scope: ScopeId, thread_kind: ThreadKind) -> Self {
        Self { tracer, scope, start_time: TimeTicks::now() }
    }

    #[inline(always)]
    pub unsafe fn destroy(this: *mut Self) {
        let duration = TimeTicks::now().base.sub((*this).start_time);
        GCTracer::add_scope_sample((*this).tracer, (*this).scope, duration);
        if matches!((*this).scope, ScopeId::MC_INCREMENTAL | ScopeId::MC_INCREMENTAL_START) {
            // DCHECK_EQ(thread_kind, ThreadKind::Main);
            let long_task_stats = Isolate::get_current_long_task_stats((*(*(*this).tracer).heap).isolate);
            let v = TimeDelta::in_microseconds(&raw const duration);
            (*long_task_stats).gc_full_incremental_wall_clock_duration_us =
                (*long_task_stats).gc_full_incremental_wall_clock_duration_us.wrapping_add(v);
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
    pub unsafe fn current_epoch(this: *const Self) -> u32 { (*this).epoch }

    /// Statistics for background scopes are kept out of the current event and only
    /// copied there via fetch_background_counters(). This method here is thread-safe
    /// but may return out-of-date numbers as it only considers data from the
    /// current Event.
    #[inline(always)]
    // DCHECK_GT(Scope::NUMBER_OF_SCOPES, id);
    pub unsafe fn current_scope(this: *const Self, id: ScopeId) -> f64 {
        TimeDelta::in_milliseconds_f((&raw const (*this).current.scopes as *const TimeDelta).offset(id as isize))
    }

    #[inline(always)]
    pub unsafe fn incremental_scope(this: *const Self, id: ScopeId) -> *const IncrementalInfos {
        (&raw const (*this).incremental_scopes as *const IncrementalInfos)
            .offset(GCTracerScope::incremental_offset(id) as isize)
    }

    #[inline(always)]
    pub unsafe fn add_scope_sample(this: *mut Self, id: ScopeId, duration: TimeDelta) {
        if ScopeId::FIRST_INCREMENTAL_SCOPE as i32 <= id as i32 && id as i32 <= ScopeId::LAST_INCREMENTAL_SCOPE as i32 {
            IncrementalInfos::add_assign(
                (&raw mut (*this).incremental_scopes as *mut IncrementalInfos)
                    .offset(GCTracerScope::incremental_offset(id) as isize),
                duration,
            );
        } else if ScopeId::FIRST_BACKGROUND_SCOPE as i32 <= id as i32
            && id as i32 <= ScopeId::LAST_BACKGROUND_SCOPE as i32
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).background_scopes_mutex));
            TimeDelta::add_assign((&raw mut (*this).background_scopes as *mut TimeDelta).offset(id as isize), duration);
        } else {
            rt::dcheck!(ScopeId::NUMBER_OF_SCOPES as i32 > id as i32);
            TimeDelta::add_assign((&raw mut (*this).current.scopes as *mut TimeDelta).offset(id as isize), duration);
        }
    }
}

pub unsafe fn count_total_holes_size(heap: *mut Heap) -> usize {
    let mut holes_size: usize = 0;
    let mut spaces = PagedSpaceIterator::new(heap);
    let mut space = PagedSpaceIterator::next(&raw mut spaces);
    while !space.is_null() {
        rt::dcheck!(
            holes_size
                .wrapping_add(PagedSpaceBase::waste(space as *const PagedSpaceBase))
                .wrapping_add(PagedSpaceBase::available(space as *const PagedSpaceBase))
                >= holes_size
        );
        holes_size = holes_size.wrapping_add(
            PagedSpaceBase::waste(space as *const PagedSpaceBase)
                .wrapping_add(PagedSpaceBase::available(space as *const PagedSpaceBase)),
        );
        space = PagedSpaceIterator::next(&raw mut spaces);
    }
    holes_size
}

pub static GLOBAL_EPOCH: rt::Global<atomic<u32, AtomicBaseTrue<u32>>> = rt::Global::zeroed();

pub unsafe fn next_epoch() -> u32 {
    AtomicBaseTrue::fetch_add(GLOBAL_EPOCH.p() as *mut AtomicBaseTrue<u32>, 1, MEMORY_ORDER_RELAXED).wrapping_add(1)
}

pub unsafe fn bounded_average_speed(buffer: *const BytesAndDurationBuffer) -> optional<f64> {
    let min_non_empty_speed_in_bytes_per_ms: usize = 1;
    let max_speed_in_bytes_per_ms = GB as usize;
    average_speed(
        buffer,
        BytesAndDuration::new(),
        optional::from_nullopt_t(NULLOPT),
        min_non_empty_speed_in_bytes_per_ms,
        max_speed_in_bytes_per_ms,
    )
}

pub unsafe fn bounded_throughput(buffer: *const SmoothedBytesAndDuration) -> f64 {
    let max_speed_in_bytes_per_ms: f64 = 1073741824.0;
    rt::min(SmoothedBytesAndDuration::get_throughput(buffer), max_speed_in_bytes_per_ms)
}

impl GCTracerEvent {
    pub unsafe fn construct(
        this: *mut Self,
        type_: GCTracerEventType,
        state: EventState,
        gc_reason: GarbageCollectionReason,
        collector_reason: *const i8,
        priority: IsolatePriority,
    ) {
        (*this).type_ = type_;
        (*this).state = state;
        (*this).gc_reason = gc_reason;
        (*this).incremental_marking_reason = GarbageCollectionReason::Unknown;
        (*this).collector_reason = collector_reason;
        (*this).priority = optional::from_value_ref(priority);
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
            &raw mut (*this).incremental_scopes as *mut IncrementalInfos,
            rt::len(&raw const (*this).incremental_scopes),
            |e_2| *e_2 = IncrementalInfos::new(),
        );
    }
}

pub unsafe fn to_string(type_: GCTracerEventType, short_name: bool) -> *const i8 {
    match type_ {
        GCTracerEventType::SCAVENGER => {
            if short_name {
                c"s".as_ptr()
            } else {
                c"Scavenge".as_ptr()
            }
        }
        GCTracerEventType::MARK_COMPACTOR => {
            if short_name {
                c"mc".as_ptr()
            } else {
                c"Mark-Compact".as_ptr()
            }
        }
        GCTracerEventType::INCREMENTAL_MARK_COMPACTOR => {
            if short_name {
                c"mc".as_ptr()
            } else {
                c"Incremental Mark-Compact".as_ptr()
            }
        }
        GCTracerEventType::MINOR_MARK_SWEEPER => {
            if short_name {
                c"mms".as_ptr()
            } else {
                c"Minor Mark-Sweep".as_ptr()
            }
        }
        GCTracerEventType::INCREMENTAL_MINOR_MARK_SWEEPER => {
            if short_name {
                c"mms".as_ptr()
            } else {
                c"Incremental Minor Mark-Sweep".as_ptr()
            }
        }
        GCTracerEventType::START => {
            if short_name {
                c"st".as_ptr()
            } else {
                c"Start".as_ptr()
            }
        }
    }
}

impl RecordGCPhasesInfo {
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        collector: GarbageCollector,
        reason: GarbageCollectionReason,
    ) {
        if Heap::is_young_generation_collector(collector) {
            (*this).type_timer = ptr::null_mut();
            (*this).type_priority_timer = ptr::null_mut();
            if !V8_FLAGS.minor_ms.to_value() {
                (*this).mode = RecordGCPhasesInfoMode::Scavenger;
                (*this).trace_event_name = c"V8.GCScavenger".as_ptr();
            } else {
                (*this).mode = RecordGCPhasesInfoMode::None_;
                (*this).trace_event_name = c"V8.GCMinorMS".as_ptr();
            }
        } else {
            rt::dcheck!(matches!(collector, GarbageCollector::MARK_COMPACTOR));
            let counters = Isolate::counters(Heap::isolate(heap));
            let in_background = Isolate::is_backgrounded(Heap::isolate(heap));
            let is_incremental = !IncrementalMarking::is_stopped(Heap::incremental_marking(heap));
            (*this).mode = RecordGCPhasesInfoMode::None_;
            // The following block selects histogram counters to emit. The trace event
            // name should be changed when metrics are updated.
            //
            // Memory reducing GCs take priority over memory measurement GCs. They can
            // happen at the same time when measuring memory is folded into a memory
            // reducing GC.
            if is_incremental {
                if Heap::should_reduce_memory(heap) {
                    (*this).type_timer = Counters::gc_finalize_incremental_memory_reducing(counters);
                    (*this).type_priority_timer = if in_background {
                        Counters::gc_finalize_incremental_memory_reducing_background(counters)
                    } else {
                        Counters::gc_finalize_incremental_memory_reducing_foreground(counters)
                    };
                    (*this).trace_event_name = c"V8.GCFinalizeMCReduceMemory".as_ptr();
                } else if matches!(reason, GarbageCollectionReason::MeasureMemory) {
                    (*this).type_timer = Counters::gc_finalize_incremental_memory_measure(counters);
                    (*this).type_priority_timer = if in_background {
                        Counters::gc_finalize_incremental_memory_measure_background(counters)
                    } else {
                        Counters::gc_finalize_incremental_memory_measure_foreground(counters)
                    };
                    (*this).trace_event_name = c"V8.GCFinalizeMCMeasureMemory".as_ptr();
                } else {
                    (*this).type_timer = Counters::gc_finalize_incremental_regular(counters);
                    (*this).type_priority_timer = if in_background {
                        Counters::gc_finalize_incremental_regular_background(counters)
                    } else {
                        Counters::gc_finalize_incremental_regular_foreground(counters)
                    };
                    (*this).trace_event_name = c"V8.GCFinalizeMC".as_ptr();
                    (*this).mode = RecordGCPhasesInfoMode::Finalize;
                }
            } else {
                (*this).trace_event_name = c"V8.GCCompactor".as_ptr();
                if Heap::should_reduce_memory(heap) {
                    (*this).type_timer = Counters::gc_finalize_non_incremental_memory_reducing(counters);
                    (*this).type_priority_timer = if in_background {
                        Counters::gc_finalize_non_incremental_memory_reducing_background(counters)
                    } else {
                        Counters::gc_finalize_non_incremental_memory_reducing_foreground(counters)
                    };
                } else if matches!(reason, GarbageCollectionReason::MeasureMemory) {
                    (*this).type_timer = Counters::gc_finalize_non_incremental_memory_measure(counters);
                    (*this).type_priority_timer = if in_background {
                        Counters::gc_finalize_non_incremental_memory_measure_background(counters)
                    } else {
                        Counters::gc_finalize_non_incremental_memory_measure_foreground(counters)
                    };
                } else {
                    (*this).type_timer = Counters::gc_finalize_non_incremental_regular(counters);
                    (*this).type_priority_timer = if in_background {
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
        _ = NamedTrack::new::<*const i8>(c"GCPhase".as_ptr());
        _ = NamedTrack::new::<*const i8>(c"GCState".as_ptr());
        _ = NamedTrack::new::<*const i8>(c"Priority".as_ptr());
        this
    }
}

impl GCTracer {
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        startup_time: TimeTicks,
        initial_gc_reason: GarbageCollectionReason,
    ) {
        (*this).heap = heap;
        GCTracerEvent::construct(
            &raw mut (*this).current,
            GCTracerEventType::START,
            EventState::NOT_RUNNING,
            initial_gc_reason,
            ptr::null(),
            Isolate::priority(Heap::isolate((*this).heap)),
        );
        (*this).previous = (*this).current;
        (*this).start_of_observable_pause = optional::new();
        (*this).epoch = 0;
        (*this).recorded_major_incremental_marking_speed = 0.0;
        (*this).average_time_to_incremental_marking_task = optional::new();
        (*this).last_marking_start_time_for_code_flushing = optional::new();
        (*this).code_flushing_increase_s = 0;
        rt::construct_array(
            &raw mut (*this).incremental_scopes as *mut IncrementalInfos,
            rt::len(&raw const (*this).incremental_scopes),
            |e_1| *e_1 = IncrementalInfos::new(),
        );
        (*this).allocation_time = startup_time;
        (*this).new_space_allocation_counter_bytes = 0;
        (*this).old_generation_allocation_counter_bytes = 0;
        (*this).embedder_allocation_counter_bytes = 0;
        (*this).external_allocation_counter_bytes = 0;
        (*this).combined_mark_compact_speed_cache = optional::<f64>::new_f64();
        (*this).average_mutator_duration = 0.0;
        (*this).average_mark_compact_duration = 0.0;
        (*this).current_mark_compact_mutator_utilization = 1.0;
        (*this).previous_mark_compact_end_time = startup_time;
        (*this).total_duration_since_last_mark_compact = TimeDelta::new();
        BytesAndDurationBuffer::construct(&raw mut (*this).recorded_compactions);
        BytesAndDurationBuffer::construct(&raw mut (*this).recorded_incremental_mark_compacts);
        BytesAndDurationBuffer::construct(&raw mut (*this).recorded_mark_compacts);
        BytesAndDurationBuffer::construct(&raw mut (*this).recorded_major_totals);
        BytesAndDurationBuffer::construct(&raw mut (*this).recorded_embedder_marking);
        (*this).new_generation_allocations = SmoothedBytesAndDuration::new(
            Self::SMOOTHED_ALLOCATION_SPEED_INCREASE_DECAY_RATE,
            Self::SMOOTHED_ALLOCATION_SPEED_DECLINE_DECAY_RATE,
        );
        (*this).old_generation_allocations = SmoothedBytesAndDuration::new(
            Self::SMOOTHED_ALLOCATION_SPEED_INCREASE_DECAY_RATE,
            Self::SMOOTHED_ALLOCATION_SPEED_DECLINE_DECAY_RATE,
        );
        (*this).embedder_generation_allocations = SmoothedBytesAndDuration::new(
            Self::SMOOTHED_ALLOCATION_SPEED_INCREASE_DECAY_RATE,
            Self::SMOOTHED_ALLOCATION_SPEED_DECLINE_DECAY_RATE,
        );
        (*this).external_allocations = SmoothedBytesAndDuration::new(
            Self::SMOOTHED_ALLOCATION_SPEED_INCREASE_DECAY_RATE,
            Self::SMOOTHED_ALLOCATION_SPEED_DECLINE_DECAY_RATE,
        );
        BytesAndDurationBuffer::construct(&raw mut (*this).recorded_minor_gc_per_thread);
        BytesAndDurationBuffer::construct(&raw mut (*this).recorded_minor_gc_atomic_pause);
        (*this).recorded_survival_ratios = RingBuffer::<f64>::new();
        (*this).notified_full_sweeping_completed = false;
        (*this).notified_full_cppgc_completed = false;
        (*this).full_cppgc_completed_during_minor_gc = false;
        (*this).notified_young_sweeping_completed = false;
        (*this).notified_young_cppgc_completed = false;
        (*this).notified_young_cppgc_running = false;
        (*this).young_gc_during_full_gc_sweeping = false;
        (*this).incremental_mark_batched_events = GarbageCollectionFullMainThreadBatchedIncrementalMark::new();
        (*this).incremental_sweep_batched_events = GarbageCollectionFullMainThreadBatchedIncrementalSweep::new();
        Mutex::construct(&raw mut (*this).background_scopes_mutex);
        rt::construct_array(
            &raw mut (*this).background_scopes as *mut TimeDelta,
            rt::len(&raw const (*this).background_scopes),
            |e_2| *e_2 = TimeDelta::new(),
        );
        (*this).named_tracks = make_unique(NamedTracks::new(*Heap::tracing_track(heap)));
        // All accesses to incremental_marking_scope assume that incremental marking
        // scopes come first.
        const { assert!(0 == ScopeId::FIRST_INCREMENTAL_SCOPE as i32) };
        // We assume that MC_INCREMENTAL is the first scope so that we can properly
        // map it to RuntimeCallStats.
        const { assert!(0 == ScopeId::MC_INCREMENTAL as i32) };
        // Starting a new cycle will make the current event the previous event.
        // Setting the current end time here allows us to refer back to a previous
        // event's end time to compute time spent in mutator.
        (*this).current.end_time = (*this).previous_mark_compact_end_time;
    }

    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::destroy_3(&raw mut (*this).named_tracks);
        Mutex::destroy(&raw mut (*this).background_scopes_mutex);
        GarbageCollectionFullMainThreadBatchedIncrementalSweep::destroy(
            &raw mut (*this).incremental_sweep_batched_events,
        );
        GarbageCollectionFullMainThreadBatchedIncrementalMark::destroy(
            &raw mut (*this).incremental_mark_batched_events,
        );
    }
}

rt::forward!(GCTracer as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl GCTracer {
    pub unsafe fn reset_for_testing(this: *mut Self) {
        let heap = (*this).heap;
        Self::destroy(this);
        Self::construct(this, heap, TimeTicks::now(), GarbageCollectionReason::Testing);
    }

    /// Start and stop an observable pause.
    pub unsafe fn start_observable_pause(this: *mut Self, mut time: TimeTicks) {
        // DCHECK(!IsInObservablePause());
        optional::emplace(&raw mut (*this).start_of_observable_pause, &raw mut time);
    }

    /// Update the current event if it precedes the start of the observable pause.
    pub unsafe fn update_current_event(
        this: *mut Self,
        gc_reason: GarbageCollectionReason,
        collector_reason: *const i8,
    ) {
        // For incremental marking, the event has already been created and we just
        // need to update a few fields.
        rt::dcheck!(matches!(
            (*this).current.type_,
            GCTracerEventType::INCREMENTAL_MARK_COMPACTOR | GCTracerEventType::INCREMENTAL_MINOR_MARK_SWEEPER
        ));
        rt::dcheck!(matches!((*this).current.state, EventState::ATOMIC));
        // DCHECK(IsInObservablePause());
        rt::dcheck!(!matches!((*this).current.incremental_marking_reason, GarbageCollectionReason::Unknown));
        (*this).current.gc_reason = gc_reason;
        (*this).current.collector_reason = collector_reason;
        // TODO(chromium:1154636): The start_time of the current event contains
        // currently the start time of the observable pause. This should be
        // reconsidered.
        (*this).current.start_time = *optional::value_mut(&raw mut (*this).start_of_observable_pause);
        (*this).current.reduce_memory = Heap::should_reduce_memory((*this).heap);
    }

    /// Start and stop a GC cycle (collecting data and reporting results).
    pub unsafe fn start_cycle(
        this: *mut Self,
        collector: GarbageCollector,
        gc_reason: GarbageCollectionReason,
        collector_reason: *const i8,
        marking: GCTracerMarkingType,
    ) {
        // We cannot start a new cycle while there's another one in its atomic pause.
        rt::dcheck!(!matches!((*this).current.state, EventState::ATOMIC));
        // We cannot start a new cycle while a young generation GC cycle has
        // already interrupted a full GC cycle.
        rt::dcheck!(!(*this).young_gc_during_full_gc_sweeping);
        (*this).young_gc_during_full_gc_sweeping = !matches!((*this).current.state, EventState::NOT_RUNNING);
        check_implies!(
            (*this).young_gc_during_full_gc_sweeping,
            matches!((*this).current.state, EventState::SWEEPING),
            c"young_gc_during_full_gc_sweeping_ implies current_.state == Event::State::SWEEPING"
        );
        if (*this).young_gc_during_full_gc_sweeping {
            // The cases for interruption are: Scavenger, MinorMS interrupting sweeping.
            // In both cases we are fine with fetching background counters now and
            // fixing them up later in stop_atomic_pause().
            Self::fetch_background_counters(this);
        }
        rt::dcheck!(!(*this).young_gc_during_full_gc_sweeping || Heap::is_young_generation_collector(collector));
        rt::dcheck!(
            !(*this).young_gc_during_full_gc_sweeping
                || !GCTracerEvent::is_young_generation_event((*this).current.type_)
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
        rt::dcheck!(
            !!(*this).young_gc_during_full_gc_sweeping || matches!((*this).current.state, EventState::NOT_RUNNING)
        );
        rt::dcheck!(matches!((*this).previous.state, EventState::NOT_RUNNING));
        (*this).previous = (*this).current;
        {
            rt::local!(
                t = GCTracerEvent::construct(
                    type_,
                    EventState::MARKING,
                    gc_reason,
                    collector_reason,
                    Isolate::priority(Heap::isolate((*this).heap))
                )
            );
            (*this).current = *t;
        }
        match marking {
            GCTracerMarkingType::Atomic => {
                // DCHECK(IsInObservablePause());
                // TODO(chromium:1154636): The start_time of the current event contains
                // currently the start time of the observable pause. This should be
                // reconsidered.
                (*this).current.start_time = *optional::value_mut(&raw mut (*this).start_of_observable_pause);
                (*this).current.reduce_memory = Heap::should_reduce_memory((*this).heap);
            }
            GCTracerMarkingType::Incremental => {
                // The current event will be updated later.
                // DCHECK_IMPLIES(Heap::is_young_generation_collector(collector), (v8_flags.minor_ms && collector ==
                //     GarbageCollector::MINOR_MARK_SWEEPER));
                // DCHECK(!IsInObservablePause());
                rt::dcheck!(!matches!(gc_reason, GarbageCollectionReason::Unknown));
                (*this).current.incremental_marking_reason = gc_reason;
            }
        }
        (*this).current.is_loading = Heap::is_loading((*this).heap);
        (*this).current.is_input_handling = Heap::is_input_handling((*this).heap);
        (*this).current.growing_mode = Heap::current_heap_growing_mode((*this).heap);
        if matches!(collector, GarbageCollector::MARK_COMPACTOR) {
            (*this).current.old_generation_consumed_baseline =
                HeapLimits::old_generation_consumed_bytes_at_last_gc(Heap::limits((*this).heap));
            (*this).current.old_generation_consumed_current = Heap::old_generation_consumed_bytes((*this).heap);
            (*this).current.old_generation_consumed_limit =
                HeapLimits::old_generation_allocation_limit(Heap::limits((*this).heap));
            (*this).current.max_old_generation_memory = HeapLimits::max_old_generation_size(Heap::limits((*this).heap));
            (*this).current.global_consumed_baseline =
                HeapLimits::global_consumed_bytes_at_last_gc(Heap::limits((*this).heap));
            (*this).current.global_consumed_current = Heap::global_consumed_bytes((*this).heap);
            (*this).current.global_consumed_limit = HeapLimits::global_allocation_limit(Heap::limits((*this).heap));
            (*this).current.max_global_memory = HeapLimits::max_global_memory_size(Heap::limits((*this).heap));
            (*this).current.external_memory_bytes = Heap::external_memory((*this).heap);
        }
        (*this).epoch = next_epoch();
    }

    /// Start and stop a cycle's atomic pause.
    pub unsafe fn start_atomic_pause(this: *mut Self) {
        rt::dcheck!(matches!((*this).current.state, EventState::MARKING));
        (*this).current.state = EventState::ATOMIC;
    }

    pub unsafe fn start_in_safepoint(this: *mut Self, time: TimeTicks) {
        Self::sample_allocation(
            this,
            (*this).current.start_time,
            Heap::new_space_allocation_counter((*this).heap),
            Heap::old_generation_allocation_counter((*this).heap),
            Heap::embedder_allocation_counter((*this).heap),
            Heap::external_allocation_counter((*this).heap),
        );
        (*this).current.start_object_size = Heap::size_of_objects((*this).heap);
        (*this).current.start_memory_size = MemoryAllocator::size(Heap::memory_allocator_mut((*this).heap));
        (*this).current.start_holes_size = count_total_holes_size((*this).heap);
        (*this).current.start_old_generation_consumed_size = Heap::old_generation_consumed_bytes((*this).heap);
        (*this).current.start_global_consumed_size = Heap::global_consumed_bytes((*this).heap);
        let new_space_size: usize = if !Heap::new_space((*this).heap).is_null() {
            BaseSpace::size(Heap::new_space((*this).heap) as *const BaseSpace)
        } else {
            0
        };
        let new_lo_space_size: usize = if !Heap::new_lo_space((*this).heap).is_null() {
            LargeObjectSpace::size_of_objects(Heap::new_lo_space((*this).heap) as *const LargeObjectSpace)
        } else {
            0
        };
        (*this).current.young_object_size = new_space_size.wrapping_add(new_lo_space_size);
        (*this).current.gc_with_stack = Heap::is_gc_with_stack((*this).heap);
        (*this).current.start_atomic_pause_time = time;
    }

    pub unsafe fn stop_in_safepoint(this: *mut Self, time: TimeTicks) {
        (*this).current.end_object_size = Heap::size_of_objects((*this).heap);
        (*this).current.end_memory_size = MemoryAllocator::size(Heap::memory_allocator_mut((*this).heap));
        (*this).current.end_holes_size = count_total_holes_size((*this).heap);
        (*this).current.end_old_generation_consumed_size = Heap::old_generation_consumed_bytes((*this).heap);
        (*this).current.end_global_consumed_size = Heap::global_consumed_bytes((*this).heap);
        (*this).current.survived_young_object_size = Heap::survived_young_object_size((*this).heap);
        (*this).current.end_atomic_pause_time = time;
        // Do not include the GC pause for calculating the allocation rate. GC pause
        // with heap verification can decrease the allocation rate significantly.
        (*this).allocation_time = time;
        if V8_FLAGS.memory_balancer.to_value() {
            Self::update_memory_balancer_gc_speed(this);
        }
    }

    pub unsafe fn stop_observable_pause(this: *mut Self, collector: GarbageCollector, time: TimeTicks) {
        // DCHECK(IsConsistentWithCollector(collector));
        // DCHECK(IsInObservablePause());
        OptionalDestructBaseTrue::reset(&raw mut (*this).start_of_observable_pause.base.base.base.base.base.base);
        // TODO(chromium:1154636): The end_time of the current event contains
        // currently the end time of the observable pause. This should be
        // reconsidered.
        (*this).current.end_time = time;
        Self::fetch_background_counters(this);
        let duration = (*this).current.end_time.base.sub((*this).current.start_time);
        let long_task_stats = Isolate::get_current_long_task_stats(Heap::isolate((*this).heap));
        let is_young = Heap::is_young_generation_collector(collector);
        if is_young {
            BytesAndDurationBuffer::push(
                &raw mut (*this).recorded_minor_gc_atomic_pause,
                &BytesAndDuration::with_bytes((*this).current.survived_young_object_size, duration),
            );
            let v = TimeDelta::in_microseconds(&raw const duration);
            (*long_task_stats).gc_young_wall_clock_duration_us =
                (*long_task_stats).gc_young_wall_clock_duration_us.wrapping_add(v);
        } else {
            if matches!((*this).current.type_, GCTracerEventType::INCREMENTAL_MARK_COMPACTOR) {
                Self::record_incremental_marking_speed(
                    this,
                    (*this).current.incremental_marking_bytes,
                    (*this).current.incremental_marking_duration,
                );
                BytesAndDurationBuffer::push(
                    &raw mut (*this).recorded_incremental_mark_compacts,
                    &BytesAndDuration::with_bytes((*this).current.end_object_size, duration),
                );
                for i in 0..ScopeId::NUMBER_OF_INCREMENTAL_SCOPES as i32 {
                    *(&raw mut (*this).current.incremental_scopes as *mut IncrementalInfos).offset(i as isize) =
                        *(&raw mut (*this).incremental_scopes as *mut IncrementalInfos).offset(i as isize);
                    *(&raw mut (*this).current.scopes as *mut TimeDelta).offset(i as isize) =
                        (*(&raw mut (*this).incremental_scopes as *mut IncrementalInfos).offset(i as isize)).duration;
                }
            } else {
                BytesAndDurationBuffer::push(
                    &raw mut (*this).recorded_mark_compacts,
                    &BytesAndDuration::with_bytes((*this).current.end_object_size, duration),
                );
                rt::dcheck!(0 == (*this).current.incremental_marking_bytes);
                rt::dcheck!((*this).current.incremental_marking_duration.is_zero());
            }
            Self::record_gc_sum_counters(this);
            optional::assign(&raw mut (*this).combined_mark_compact_speed_cache, NULLOPT);
            let v = TimeDelta::in_microseconds(&raw const duration);
            (*long_task_stats).gc_full_atomic_wall_clock_duration_us =
                (*long_task_stats).gc_full_atomic_wall_clock_duration_us.wrapping_add(v);
            Self::record_mutator_utilization(
                this,
                (*this).current.end_time,
                duration.add((*this).current.incremental_marking_duration),
            );
        }
        Heap::update_total_gc_time((*this).heap, duration);
        if Heap::is_gc_tracing_category_enabled((*this).heap) {
            Self::print_nvp(this);
        } else {
            if V8_FLAGS.trace_gc_ignore_scavenger.to_value() && is_young {
                return;
            }
            if V8_FLAGS.trace_gc_nvp.to_value() {
                Self::print_nvp(this);
            } else {
                Self::print(this);
            }
        }
        // Reset here because Print() still uses these scopes.
        if matches!((*this).current.type_, GCTracerEventType::INCREMENTAL_MARK_COMPACTOR) {
            for i in 0..ScopeId::NUMBER_OF_INCREMENTAL_SCOPES as i32 {
                rt::new_at(
                    (&raw mut (*this).incremental_scopes as *mut IncrementalInfos).offset(i as isize),
                    IncrementalInfos::new(),
                );
            }
        }
        if V8_FLAGS.trace_gc.to_value() {
            Heap::print_short_heap_statistics((*this).heap);
        }
        if (__atomic_base::load(&raw const (*TRACING_FLAGS_GC.p()).base.base, MEMORY_ORDER_RELAXED)
            & TracingCategoryObserver::ENABLED_BY_TRACING)
            != 0
        {
            rt::object!(heap_stats = stringstream::construct());
            Heap::dump_json_heap_statistics((*this).heap, heap_stats);
        }
    }

    pub unsafe fn update_memory_balancer_gc_speed(this: *mut Self) {
        // DCHECK(v8_flags.memory_balancer);
        let major_gc_bytes = (*this).current.start_object_size;
        let atomic_pause_duration =
            (*this).current.end_atomic_pause_time.base.sub((*this).current.start_atomic_pause_time);
        let blocked_time_taken = atomic_pause_duration.add((*this).current.incremental_marking_duration);
        let concurrent_gc_time: TimeDelta = {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).background_scopes_mutex));
            (*this).background_scopes[ScopeId::MC_BACKGROUND_EVACUATE_COPY as usize]
                .add((*this).background_scopes[ScopeId::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS as usize])
                .add((*this).background_scopes[ScopeId::MC_BACKGROUND_MARKING as usize])
                .add((*this).background_scopes[ScopeId::MC_BACKGROUND_SWEEPING as usize])
        };
        let major_gc_duration = blocked_time_taken.add(concurrent_gc_time);
        let major_allocation_duration = (*this)
            .current
            .end_atomic_pause_time
            .base
            .sub((*this).previous_mark_compact_end_time)
            .sub(blocked_time_taken);
        let _cmp = cmp_ge_impl_time_delta(major_allocation_duration, TimeDelta::new());
        rt::check!(_cmp, v8_fatal, c"major_allocation_duration >= base::TimeDelta()");
        MemoryBalancer::update_gc_speed((*(*this).heap).mb.arrow(), major_gc_bytes, major_gc_duration);
    }

    pub unsafe fn stop_atomic_pause(this: *mut Self) {
        rt::dcheck!(matches!((*this).current.state, EventState::ATOMIC));
        (*this).current.state = EventState::SWEEPING;
    }
}

/// Estimate of young generation wall time across all threads up to and including
/// the atomic pause.
#[inline]
pub unsafe fn young_generation_wall_time(event: *const GCTracerEvent) -> TimeDelta {
    // Scavenger events.
    // Minor MS events.
    (*event).scopes[ScopeId::SCAVENGER as usize]
        .add((*event).scopes[ScopeId::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL as usize])
        .add((*event).scopes[ScopeId::MINOR_MS as usize])
        .add((*event).scopes[ScopeId::MINOR_MS_BACKGROUND_MARKING as usize])
}

impl GCTracer {
    pub unsafe fn stop_cycle(this: *mut Self, collector: GarbageCollector) {
        rt::dcheck!(matches!((*this).current.state, EventState::SWEEPING));
        (*this).current.state = EventState::NOT_RUNNING;
        // DCHECK(IsConsistentWithCollector(collector));
        Self::fetch_background_counters(this);
        if Heap::is_young_generation_collector(collector) {
            Self::report_young_cycle_to_recorder(this);
            let per_thread_wall_time = young_generation_wall_time(&raw const (*this).current)
                .div((*this).current.concurrency_estimate as isize);
            BytesAndDurationBuffer::push(
                &raw mut (*this).recorded_minor_gc_per_thread,
                &BytesAndDuration::with_bytes((*this).current.survived_young_object_size, per_thread_wall_time),
            );
            // If a young generation GC interrupted an unfinished full GC cycle, restore
            // the event corresponding to the full GC cycle.
            if (*this).young_gc_during_full_gc_sweeping {
                // Sweeping for full GC could have occurred during the young GC. Copy over
                // any sweeping scope values to the previous event. The full GC sweeping
                // scopes are never reported by young cycles.
                TimeDelta::add_assign(
                    &raw mut (*this).previous.scopes[ScopeId::MC_SWEEP as usize],
                    (*this).current.scopes[ScopeId::MC_SWEEP as usize],
                );
                TimeDelta::add_assign(
                    &raw mut (*this).previous.scopes[ScopeId::MC_BACKGROUND_SWEEPING as usize],
                    (*this).current.scopes[ScopeId::MC_BACKGROUND_SWEEPING as usize],
                );
                swap_mut(&raw mut (*this).current, &raw mut (*this).previous);
                (*this).young_gc_during_full_gc_sweeping = false;
            }
        } else {
            Self::report_full_cycle_to_recorder(this);
            Histogram::add_sample(
                Counters::mark_compact_reason(Isolate::counters(Heap::isolate((*this).heap))),
                (*this).current.gc_reason as i32,
            );
            if V8_FLAGS.trace_gc_freelists.to_value() {
                print_isolate(
                    Heap::isolate((*this).heap) as *mut rt::c_void,
                    c"FreeLists statistics before collection:\n".as_ptr(),
                    rt::va!(),
                );
                Heap::print_free_lists_stats((*this).heap);
            }
        }
    }

    pub unsafe fn stop_full_cycle_if_finished(this: *mut Self) {
        if !matches!((*this).current.state, EventState::SWEEPING) {
            return;
        }
        if !(*this).notified_full_sweeping_completed {
            return;
        }
        if !(*this).notified_full_cppgc_completed {
            return;
        }
        Self::stop_cycle(this, GarbageCollector::MARK_COMPACTOR);
        (*this).notified_full_sweeping_completed = false;
        (*this).notified_full_cppgc_completed = false;
        (*this).full_cppgc_completed_during_minor_gc = false;
    }

    pub unsafe fn stop_young_cycle_if_finished(this: *mut Self) {
        rt::dcheck!(GCTracerEvent::is_young_generation_event((*this).current.type_));
        if !matches!((*this).current.state, EventState::SWEEPING) {
            return;
        }
        if !(*this).notified_young_sweeping_completed {
            return;
        }
        // Check if young cppgc was scheduled but hasn't completed yet.
        if (*this).notified_young_cppgc_running && !(*this).notified_young_cppgc_completed {
            return;
        }
        let was_young_gc_during_full_gc_sweeping_ = (*this).young_gc_during_full_gc_sweeping;
        Self::stop_cycle(
            this,
            if matches!((*this).current.type_, GCTracerEventType::SCAVENGER) {
                GarbageCollector::SCAVENGER
            } else {
                GarbageCollector::MINOR_MARK_SWEEPER
            },
        );
        (*this).notified_young_sweeping_completed = false;
        (*this).notified_young_cppgc_running = false;
        (*this).notified_young_cppgc_completed = false;
        if was_young_gc_during_full_gc_sweeping_ {
            // Check if the full gc cycle is ready to be stopped.
            Self::stop_full_cycle_if_finished(this);
        }
    }

    /// Notify the GC tracer that full/young sweeping is completed. A cycle cannot
    /// be stopped until sweeping is completed and `stop_cycle` would bail out if
    /// `notify*SweepingCompleted` is not called before. These methods also call
    /// `stop_cycle` if all other conditions are also met (e.g. Oilpan sweeping is
    /// also completed).
    pub unsafe fn notify_full_sweeping_completed_and_stop_cycle_if_finished(this: *mut Self) {
        // Notifying twice that V8 sweeping is finished for the same cycle is possible
        // only if Oilpan sweeping is still in progress.
        rt::dcheck!(
            !(*this).notified_full_sweeping_completed
                || (!(*this).notified_full_cppgc_completed || (*this).full_cppgc_completed_during_minor_gc)
        );
        if GCTracerEvent::is_young_generation_event((*this).current.type_) {
            let was_young_gc_during_full_gc_sweeping = (*this).young_gc_during_full_gc_sweeping;
            let was_full_sweeping_notified = (*this).notified_full_sweeping_completed;
            Self::notify_young_sweeping_completed_and_stop_cycle_if_finished(this);
            // notify_young_sweeping_completed_and_stop_cycle_if_finished checks if the full
            // cycle needs to be stopped as well. If full sweeping was already notified,
            // nothing more needs to be done here.
            if !was_young_gc_during_full_gc_sweeping || was_full_sweeping_notified {
                return;
            }
        }
        rt::dcheck!(!GCTracerEvent::is_young_generation_event((*this).current.type_));
        // Sweeping finalization can also be triggered from inside a full GC cycle's
        // atomic pause.
        rt::dcheck!(matches!((*this).current.state, EventState::SWEEPING | EventState::ATOMIC));
        // Stop a full GC cycle only when both v8 and cppgc GCs have finished
        // sweeping. This method is invoked by v8.
        if V8_FLAGS.trace_gc_freelists.to_value() {
            print_isolate(
                Heap::isolate((*this).heap) as *mut rt::c_void,
                c"FreeLists statistics after sweeping completed:\n".as_ptr(),
                rt::va!(),
            );
            Heap::print_free_lists_stats((*this).heap);
        }
        (*this).notified_full_sweeping_completed = true;
        Self::stop_full_cycle_if_finished(this);
    }

    /// Marks young sweeping as complete but doesn't try to call `stop_cycle` even
    /// if possible.
    pub unsafe fn notify_young_sweeping_completed(this: *mut Self) {
        rt::dcheck!(GCTracerEvent::is_young_generation_event((*this).current.type_));
        if FlagValues::VERIFY_HEAP.to_value() || FlagValues::CODE_STATS.to_value() {
            // If heap verification or code stats are enabled, sweeping finalization can
            // also be triggered from inside a full GC cycle's atomic pause.
            rt::dcheck!(matches!(
                (*this).current.type_,
                GCTracerEventType::MINOR_MARK_SWEEPER
                    | GCTracerEventType::INCREMENTAL_MINOR_MARK_SWEEPER
                    | GCTracerEventType::SCAVENGER
            ));
            rt::dcheck!(matches!((*this).current.state, EventState::SWEEPING | EventState::ATOMIC));
            // DCHECK(is_sweeping_in_progress() || (current.type == Event::Type::SCAVENGER));
        }
        rt::dcheck!(!(*this).notified_young_sweeping_completed);
        (*this).notified_young_sweeping_completed = true;
    }

    pub unsafe fn notify_young_sweeping_completed_and_stop_cycle_if_finished(this: *mut Self) {
        if !GCTracerEvent::is_young_generation_event((*this).current.type_) {
            return;
        }
        Self::notify_young_sweeping_completed(this);
        Self::stop_young_cycle_if_finished(this);
    }

    pub unsafe fn notify_full_cpp_gc_completed(this: *mut Self) {
        // Stop a full GC cycle only when both v8 and cppgc GCs have finished
        // sweeping. This method is invoked by cppgc.
        CppHeap::get_metric_recorder(CppHeap::from(Heap::cpp_heap((*this).heap)));
        // DCHECK(metric_recorder->full_gc_metrics_report_pending());
        rt::dcheck!(!(*this).notified_full_cppgc_completed);
        (*this).notified_full_cppgc_completed = true;
        // Cppgc sweeping may finalize during MinorMS sweeping. In that case, delay
        // stopping the cycle until the nested MinorMS cycle is stopped.
        if GCTracerEvent::is_young_generation_event((*this).current.type_) {
            rt::dcheck!((*this).young_gc_during_full_gc_sweeping);
            (*this).full_cppgc_completed_during_minor_gc = true;
            return;
        }
        Self::stop_full_cycle_if_finished(this);
    }

    pub unsafe fn notify_young_cpp_gc_completed(this: *mut Self) {
        // Stop a young GC cycle only when both v8 and cppgc GCs have finished
        // sweeping. This method is invoked by cppgc.
        rt::dcheck!((*this).notified_young_cppgc_running);
        CppHeap::get_metric_recorder(CppHeap::from(Heap::cpp_heap((*this).heap)));
        // DCHECK(metric_recorder->young_gc_metrics_report_pending());
        rt::dcheck!(!(*this).notified_young_cppgc_completed);
        (*this).notified_young_cppgc_completed = true;
        Self::stop_young_cycle_if_finished(this);
    }

    pub unsafe fn notify_young_cpp_gc_running(this: *mut Self) {
        rt::dcheck!(!(*this).notified_young_cppgc_running);
        (*this).notified_young_cppgc_running = true;
    }

    /// Sample and accumulate bytes allocated since the last GC.
    pub unsafe fn sample_allocation(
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
            .max((*this).new_space_allocation_counter_bytes)
            .wrapping_sub((*this).new_space_allocation_counter_bytes);
        let old_generation_allocated_bytes = old_generation_counter_bytes
            .max((*this).old_generation_allocation_counter_bytes)
            .wrapping_sub((*this).old_generation_allocation_counter_bytes);
        let embedder_allocated_bytes = embedder_counter_bytes
            .max((*this).embedder_allocation_counter_bytes)
            .wrapping_sub((*this).embedder_allocation_counter_bytes);
        let external_allocated_bytes = external_counter_bytes
            .max((*this).external_allocation_counter_bytes)
            .wrapping_sub((*this).external_allocation_counter_bytes);
        let allocation_duration = current.base.sub((*this).allocation_time);
        (*this).allocation_time = current;
        (*this).new_space_allocation_counter_bytes = new_space_counter_bytes;
        (*this).old_generation_allocation_counter_bytes = old_generation_counter_bytes;
        (*this).embedder_allocation_counter_bytes = embedder_counter_bytes;
        (*this).external_allocation_counter_bytes = external_counter_bytes;
        SmoothedBytesAndDuration::update(
            &raw mut (*this).new_generation_allocations,
            BytesAndDuration::with_bytes(new_space_allocated_bytes, allocation_duration),
        );
        SmoothedBytesAndDuration::update(
            &raw mut (*this).old_generation_allocations,
            BytesAndDuration::with_bytes(old_generation_allocated_bytes, allocation_duration),
        );
        SmoothedBytesAndDuration::update(
            &raw mut (*this).embedder_generation_allocations,
            BytesAndDuration::with_bytes(embedder_allocated_bytes, allocation_duration),
        );
        SmoothedBytesAndDuration::update(
            &raw mut (*this).external_allocations,
            BytesAndDuration::with_bytes(external_allocated_bytes, allocation_duration),
        );
        if V8_FLAGS.memory_balancer.to_value() {
            MemoryBalancer::update_allocation_rate(
                (*(*this).heap).mb.arrow(),
                old_generation_allocated_bytes,
                allocation_duration,
            );
        }
    }

    pub unsafe fn sample_concurrency_esimate(this: *mut Self, concurrency: usize) {
        // For now, we only expect a single sample.
        rt::dcheck!((*this).current.concurrency_estimate == 1);
        rt::dcheck!(concurrency > 0);
        (*this).current.concurrency_estimate = concurrency;
    }

    /// Invoked when starting marking - either incremental or as part of the atomic
    /// pause. Used for computing/updating code flushing increase.
    pub unsafe fn notify_marking_start(this: *mut Self) {
        let marking_start = TimeTicks::now();
        // Handle code flushing time deltas. Times are incremented conservatively:
        // 1. The first delta is 0s.
        // 2. Any delta is rounded downwards to a full second.
        // 3. 0s-deltas are carried over to the next GC with their precise diff. This
        //    allows for frequent GCs (within a single second) to be attributed
        //    correctly later on.
        // 4. The first non-zero increment after a reset always just increments by 1s.
        let mut code_flushing_increase_s: u16 = 0;
        if (*this).last_marking_start_time_for_code_flushing.base.base.base.base.base.has_value() {
            let diff = marking_start
                .base
                .sub(*optional::value_mut(&raw mut (*this).last_marking_start_time_for_code_flushing));
            if gt_strong_ordering_2(diff.cmp(MAX_DELTA_FOR_SFI_AGE), CmpUnspecifiedParam { _empty: 0 }) {
                code_flushing_increase_s = u16::MAX;
            } else {
                code_flushing_increase_s = TimeDelta::in_seconds(&raw const diff) as u16;
            }
        }
        rt::dcheck!(code_flushing_increase_s <= u16::MAX);
        (*this).code_flushing_increase_s = code_flushing_increase_s;
        if !(*this).last_marking_start_time_for_code_flushing.base.base.base.base.base.has_value()
            || code_flushing_increase_s > 0
        {
            optional::assign_value(&raw mut (*this).last_marking_start_time_for_code_flushing, marking_start);
        }
        if V8_FLAGS.trace_flush_code.to_value() {
            print_isolate(
                Heap::isolate((*this).heap) as *mut rt::c_void,
                c"code flushing: increasing time: %u s\n".as_ptr(),
                rt::va!((*this).code_flushing_increase_s as i32),
            );
        }
    }
}

pub const MAX_DELTA_FOR_SFI_AGE: TimeDelta = TimeDelta { delta: 65535000000 };

impl GCTracer {
    /// Returns the current cycle's code flushing increase in seconds.
    pub unsafe fn code_flushing_increase(this: *const Self) -> u16 { (*this).code_flushing_increase_s }

    pub unsafe fn add_compaction_event(this: *mut Self, duration: f64, live_bytes_compacted: usize) {
        BytesAndDurationBuffer::push(
            &raw mut (*this).recorded_compactions,
            &BytesAndDuration::with_bytes(live_bytes_compacted, TimeDelta::from_milliseconds_d(duration)),
        );
    }

    pub unsafe fn add_survival_ratio(this: *mut Self, promotion_ratio: f64) {
        RingBuffer::<f64>::push(&raw mut (*this).recorded_survival_ratios, promotion_ratio);
    }

    /// Log an incremental marking step.
    pub unsafe fn add_incremental_marking_step(this: *mut Self, duration: f64, bytes: usize) {
        if bytes > 0 {
            (*this).current.incremental_marking_bytes = (*this).current.incremental_marking_bytes.wrapping_add(bytes);
            TimeDelta::add_assign(
                &raw mut (*this).current.incremental_marking_duration,
                TimeDelta::from_milliseconds_d(duration),
            );
        }
        Self::report_incremental_marking_step_to_recorder(this, duration);
    }

    /// Log an incremental marking step.
    pub unsafe fn add_incremental_sweeping_step(this: *mut Self, duration: f64) {
        Self::report_incremental_sweeping_step_to_recorder(this, duration);
    }

    pub unsafe fn increment_js_global_proxy_count(this: *mut Self) {
        relaxed_atomic_increment_isize(&raw mut (*this).current.found_js_global_proxies as *mut isize, 1);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Prints a line and also adds it to the heap's ring buffer so that
    /// it can be included in later crash dumps.
    pub unsafe fn output(this: *const Self, format: *const i8, va_: rt::Varargs) {
        if V8_FLAGS.trace_gc.to_value() {
            let mut arguments = rt::room!([__va_list_tag; 1]);
            rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
            OS::v_print(format, &raw mut arguments as *mut __va_list_tag);
        }
        let buffer_size: i32 = 256;
        rt::local!(raw_buffer, [i8; 256]);
        let buffer = Vector::with_data(raw_buffer as *mut i8, buffer_size as usize);
        let mut arguments2 = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut arguments2 as *mut rt::VaList, va_);
        vsnprintf(<span<i8>>::from_value(buffer), format, &raw mut arguments2 as *mut __va_list_tag);
        Heap::add_to_ring_buffer((*this).heap, buffer.begin());
    }

    /// Print one trace line.
    /// TODO(ernstm): Move to Heap.
    pub unsafe fn print(this: *const Self) {
        let duration = (*this).current.end_time.base.sub((*this).current.start_time);
        let incremental_stats_size: usize = 128;
        let mut incremental_buffer: [i8; 128] = [0; 128];
        if matches!((*this).current.type_, GCTracerEventType::INCREMENTAL_MARK_COMPACTOR) {
            OS::snprintf(&raw mut incremental_buffer as *mut i8, incremental_stats_size, c" (+ %.1f ms in %d steps since start of marking, biggest step %.1f ms, walltime since start of marking %.f ms)".as_ptr(), rt::va!(Self::current_scope(this, ScopeId::MC_INCREMENTAL), (*Self::incremental_scope(this, ScopeId::MC_INCREMENTAL)).steps, TimeDelta::in_milliseconds_f(&raw const (*Self::incremental_scope(this, ScopeId::MC_INCREMENTAL)).longest_step), TimeDelta::in_milliseconds_f(&(*this).current.end_time.base.sub((*this).current.incremental_marking_start_time))));
        }
        let total_external_time = Self::current_scope(this, ScopeId::HEAP_EXTERNAL_WEAK_GLOBAL_HANDLES)
            + Self::current_scope(this, ScopeId::HEAP_EXTERNAL_EPILOGUE)
            + Self::current_scope(this, ScopeId::HEAP_EXTERNAL_PROLOGUE)
            + Self::current_scope(this, ScopeId::MC_INCREMENTAL_EXTERNAL_EPILOGUE)
            + Self::current_scope(this, ScopeId::MC_INCREMENTAL_EXTERNAL_PROLOGUE);
        // Avoid PrintF as Output also appends the string to the tracing ring buffer
        // that gets printed on OOM failures.
        rt::dcheck!(
            !(*this).young_gc_during_full_gc_sweeping
                || GCTracerEvent::is_young_generation_event((*this).current.type_)
        );
        Self::output(this, c"[%d:%p] %8.0f ms: %s%s%s %.1f (%.1f) -> %.1f (%.1f) MB, pooled: %.1f MB, %.2f / %.2f ms%s (average mu = %.3f, current mu = %.3f) %s; %s\n".as_ptr(), rt::va!(OS::get_current_process_id(), Heap::isolate((*this).heap) as *mut rt::c_void, Isolate::time_millis_since_init(Heap::isolate((*this).heap)), to_string((*this).current.type_, false), if (*this).current.reduce_memory { c" (reduce)".as_ptr() } else { rt::EMPTY.as_ptr() }, if (*this).young_gc_during_full_gc_sweeping { c" (during sweeping)".as_ptr() } else { rt::EMPTY.as_ptr() }, (*this).current.start_object_size as f64 / MB as f64, (*this).current.start_memory_size as f64 / MB as f64, (*this).current.end_object_size as f64 / MB as f64, (*this).current.end_memory_size as f64 / MB as f64, MemoryAllocator::get_pooled_chunks_count(Heap::memory_allocator_mut((*this).heap)).wrapping_mul(NormalPage::PAGE_SIZE as usize) as f64 / MB as f64, TimeDelta::in_milliseconds_f(&raw const duration), total_external_time, &raw mut incremental_buffer as *mut i8, Self::average_mark_compact_mutator_utilization(this), Self::current_mark_compact_mutator_utilization(this), to_string_garbage_collection_reason((*this).current.gc_reason), if !(*this).current.collector_reason.is_null() { (*this).current.collector_reason } else { rt::EMPTY.as_ptr() }));
    }

    /// Print one detailed trace line in name=value format.
    /// TODO(ernstm): Move to Heap.
    pub unsafe fn print_nvp(this: *const Self) {
        let duration = (*this).current.end_time.base.sub((*this).current.start_time);
        let spent_in_mutator = (*this).current.start_time.base.sub((*this).previous.end_time);
        let allocated_since_last_gc = (*this).current.start_object_size.wrapping_sub((*this).previous.end_object_size);
        let mut incremental_walltime_duration = TimeDelta::new();
        if matches!((*this).current.type_, GCTracerEventType::INCREMENTAL_MARK_COMPACTOR) {
            incremental_walltime_duration =
                (*this).current.end_time.base.sub((*this).current.incremental_marking_start_time);
        }
        // Avoid data races when printing the background scopes.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).background_scopes_mutex));
        rt::object!(json = UnsafeJsonEmitter::construct());
        UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p::<usize>(UnsafeJsonEmitter::p::<usize>(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p_2::<*const i8>(UnsafeJsonEmitter::p_2(UnsafeJsonEmitter::p_2(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p_2(UnsafeJsonEmitter::p_2(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::object_start(json), c"pause".as_ptr(), TimeDelta::in_milliseconds_f(&raw const duration)), c"mutator".as_ptr(), TimeDelta::in_milliseconds_f(&raw const spent_in_mutator)), c"gc".as_ptr(), to_string((*this).current.type_, true)), c"reduce_memory".as_ptr(), (*this).current.reduce_memory), c"time_to_safepoint".as_ptr(), TimeDelta::in_milliseconds_f(&raw const (*this).current.scopes[ScopeId::TIME_TO_SAFEPOINT as usize])), c"stack".as_ptr(), (*this).current.gc_with_stack), c"reason".as_ptr(), to_string_garbage_collection_reason((*this).current.gc_reason)), c"collector_reason".as_ptr(), if !(*this).current.collector_reason.is_null() { (*this).current.collector_reason } else { rt::EMPTY.as_ptr() }), c"start_object_size".as_ptr(), (*this).current.start_object_size), c"end_object_size".as_ptr(), (*this).current.end_object_size), c"start_memory_size".as_ptr(), (*this).current.start_memory_size), c"end_memory_size".as_ptr(), (*this).current.end_memory_size), c"start_holes_size".as_ptr(), (*this).current.start_holes_size), c"end_holes_size".as_ptr(), (*this).current.end_holes_size), c"start_old_gen_consumed_size".as_ptr(), (*this).current.start_old_generation_consumed_size), c"end_old_gen_consumed_size".as_ptr(), (*this).current.end_old_generation_consumed_size), c"start_global_consumed_size".as_ptr(), (*this).current.start_global_consumed_size), c"end_global_consumed_size".as_ptr(), (*this).current.end_global_consumed_size), c"pool_local_chunks".as_ptr(), MemoryAllocator::get_pooled_chunks_count(Heap::memory_allocator_mut((*this).heap))), c"pool_shared_chunks".as_ptr(), MemoryAllocator::get_shared_pooled_chunks_count(Heap::memory_allocator_mut((*this).heap))), c"pool_total_chunks".as_ptr(), MemoryAllocator::get_total_pooled_chunks_count(Heap::memory_allocator_mut((*this).heap))), c"new_space_capacity".as_ptr(), if !Heap::new_space((*this).heap).is_null() { NewSpace::total_capacity(Heap::new_space((*this).heap)) } else { 0 }), c"new_space_size".as_ptr(), if !Heap::new_space((*this).heap).is_null() { BaseSpace::size(Heap::new_space((*this).heap) as *const BaseSpace) } else { 0 }), c"old_gen_allocation_limit".as_ptr(), HeapLimits::old_generation_allocation_limit(Heap::limits((*this).heap))), c"global_allocation_limit".as_ptr(), HeapLimits::global_allocation_limit(Heap::limits((*this).heap))), c"allocation_throughput".as_ptr(), Self::allocation_throughput_in_bytes_per_millisecond(this)), c"new_space_allocation_throughput".as_ptr(), Self::new_space_allocation_throughput_in_bytes_per_millisecond(this)), c"new_space_survive_rate".as_ptr(), (*(*this).heap).new_space_surviving_rate), c"allocated".as_ptr(), allocated_since_last_gc), c"promoted".as_ptr(), Heap::promoted_objects_size((*this).heap)), c"new_space_survived".as_ptr(), Heap::new_space_surviving_object_size((*this).heap)), c"nodes_died_in_new".as_ptr(), (*(*this).heap).nodes_died_in_new_space), c"nodes_copied_in_new".as_ptr(), (*(*this).heap).nodes_copied_in_new_space), c"nodes_promoted".as_ptr(), (*(*this).heap).nodes_promoted), c"promotion_ratio".as_ptr(), (*(*this).heap).promotion_ratio), c"average_survival_ratio".as_ptr(), Self::average_survival_ratio(this)), c"promotion_rate".as_ptr(), (*(*this).heap).promotion_rate);
        match (*this).current.type_ {
            GCTracerEventType::SCAVENGER => {
                UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p_2(json, c"during_sweeping".as_ptr(), (*this).young_gc_during_full_gc_sweeping), c"heap.prologue".as_ptr(), Self::current_scope(this, ScopeId::HEAP_PROLOGUE)), c"heap.epilogue".as_ptr(), Self::current_scope(this, ScopeId::HEAP_EPILOGUE)), c"heap.external.prologue".as_ptr(), Self::current_scope(this, ScopeId::HEAP_EXTERNAL_PROLOGUE)), c"heap.external.epilogue".as_ptr(), Self::current_scope(this, ScopeId::HEAP_EXTERNAL_EPILOGUE)), c"heap.external_weak_global_handles".as_ptr(), Self::current_scope(this, ScopeId::HEAP_EXTERNAL_WEAK_GLOBAL_HANDLES)), c"complete.sweep_array_buffers".as_ptr(), Self::current_scope(this, ScopeId::SCAVENGER_COMPLETE_SWEEP_ARRAY_BUFFERS)), c"scavenge".as_ptr(), Self::current_scope(this, ScopeId::SCAVENGER_SCAVENGE)), c"scavenge.free_remembered_set".as_ptr(), Self::current_scope(this, ScopeId::SCAVENGER_FREE_REMEMBERED_SET)), c"scavenge.roots".as_ptr(), Self::current_scope(this, ScopeId::SCAVENGER_SCAVENGE_ROOTS)), c"scavenge.weak".as_ptr(), Self::current_scope(this, ScopeId::SCAVENGER_SCAVENGE_WEAK)), c"scavenge.weak_global_handles.identify".as_ptr(), Self::current_scope(this, ScopeId::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_IDENTIFY)), c"scavenge.weak_global_handles.process".as_ptr(), Self::current_scope(this, ScopeId::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_PROCESS)), c"scavenge.parallel".as_ptr(), Self::current_scope(this, ScopeId::SCAVENGER_SCAVENGE_PARALLEL)), c"scavenge.pin_objects_conservative".as_ptr(), Self::current_scope(this, ScopeId::SCAVENGER_SCAVENGE_PIN_OBJECTS_CONSERVATIVE)), c"scavenge.pin_objects_precise".as_ptr(), Self::current_scope(this, ScopeId::SCAVENGER_SCAVENGE_PIN_OBJECTS_PRECISE)), c"scavenge.restore_pinned".as_ptr(), Self::current_scope(this, ScopeId::SCAVENGER_SCAVENGE_RESTORE_AND_QUARANTINE_PINNED)), c"scavenge.sweep_array_buffers".as_ptr(), Self::current_scope(this, ScopeId::SCAVENGER_SWEEP_ARRAY_BUFFERS)), c"scavenge.resize_new_space".as_ptr(), Self::current_scope(this, ScopeId::SCAVENGER_RESIZE_NEW_SPACE)), c"background.scavenge.parallel".as_ptr(), Self::current_scope(this, ScopeId::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL)), c"incremental.steps_count".as_ptr(), (*Self::incremental_scope(this, ScopeId::MC_INCREMENTAL)).steps), c"incremental.steps_took".as_ptr(), Self::current_scope(this, ScopeId::MC_INCREMENTAL)), c"scavenge_throughput".as_ptr(), optional::value_or_move(&mut Self::young_generation_speed_in_bytes_per_millisecond(this, YoungGenerationSpeedMode::OnlyAtomicPause), &mut 0.0)), c"quarantined_size".as_ptr(), SemiSpaceNewSpace::quarantined_size(Heap::semi_space_new_space((*this).heap))), c"quarantined_pages".as_ptr(), SemiSpaceNewSpace::quarantined_page_count(Heap::semi_space_new_space((*this).heap)));
            }
            GCTracerEventType::MINOR_MARK_SWEEPER | GCTracerEventType::INCREMENTAL_MINOR_MARK_SWEEPER => {
                UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(json, c"minor_ms".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS)), c"mark".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_MARK)), c"mark.incremental_seed".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_MARK_INCREMENTAL_SEED)), c"mark.finish_incremental".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_MARK_FINISH_INCREMENTAL)), c"mark.seed".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_MARK_SEED)), c"mark.traced_handles".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_MARK_TRACED_HANDLES)), c"mark.closure_parallel".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_MARK_CLOSURE_PARALLEL)), c"mark.closure".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_MARK_CLOSURE)), c"mark.conservative_stack".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_MARK_CONSERVATIVE_STACK)), c"clear".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_CLEAR)), c"clear.string_table".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_CLEAR_STRING_TABLE)), c"clear.global_handles".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_CLEAR_WEAK_GLOBAL_HANDLES)), c"complete.sweep_array_buffers".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_COMPLETE_SWEEP_ARRAY_BUFFERS)), c"complete.sweeping".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_COMPLETE_SWEEPING)), c"sweep".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_SWEEP)), c"sweep.new".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_SWEEP_NEW)), c"sweep.new_lo".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_SWEEP_NEW_LO)), c"sweep.update_string_table".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_SWEEP_UPDATE_STRING_TABLE)), c"sweep.start_jobs".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_SWEEP_START_JOBS)), c"sweep.array_buffers".as_ptr(), Self::current_scope(this, ScopeId::YOUNG_ARRAY_BUFFER_SWEEP)), c"finish".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_FINISH)), c"finish.ensure_capacity".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_FINISH_ENSURE_CAPACITY)), c"finish.sweep_array_buffers".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_FINISH_SWEEP_ARRAY_BUFFERS)), c"background.mark".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_BACKGROUND_MARKING)), c"background.sweep".as_ptr(), Self::current_scope(this, ScopeId::MINOR_MS_BACKGROUND_SWEEPING)), c"background.sweep.array_buffers".as_ptr(), Self::current_scope(this, ScopeId::BACKGROUND_YOUNG_ARRAY_BUFFER_SWEEP)), c"conservative_stack_scanning".as_ptr(), Self::current_scope(this, ScopeId::CONSERVATIVE_STACK_SCANNING));
            }
            GCTracerEventType::MARK_COMPACTOR | GCTracerEventType::INCREMENTAL_MARK_COMPACTOR => {
                UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p_2(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(UnsafeJsonEmitter::p(json, c"heap.prologue".as_ptr(), Self::current_scope(this, ScopeId::HEAP_PROLOGUE)), c"heap.embedder_tracing_epilogue".as_ptr(), Self::current_scope(this, ScopeId::HEAP_EMBEDDER_TRACING_EPILOGUE)), c"heap.epilogue".as_ptr(), Self::current_scope(this, ScopeId::HEAP_EPILOGUE)), c"heap.external.prologue".as_ptr(), Self::current_scope(this, ScopeId::HEAP_EXTERNAL_PROLOGUE)), c"heap.external.epilogue".as_ptr(), Self::current_scope(this, ScopeId::HEAP_EXTERNAL_EPILOGUE)), c"heap.external.weak_global_handles".as_ptr(), Self::current_scope(this, ScopeId::HEAP_EXTERNAL_WEAK_GLOBAL_HANDLES)), c"clear".as_ptr(), Self::current_scope(this, ScopeId::MC_CLEAR)), c"clear.external_string_table".as_ptr(), Self::current_scope(this, ScopeId::MC_CLEAR_EXTERNAL_STRING_TABLE)), c"clear.weak_global_handles".as_ptr(), Self::current_scope(this, ScopeId::MC_CLEAR_WEAK_GLOBAL_HANDLES)), c"clear.dependent_code".as_ptr(), Self::current_scope(this, ScopeId::MC_CLEAR_DEPENDENT_CODE)), c"clear.maps".as_ptr(), Self::current_scope(this, ScopeId::MC_CLEAR_MAPS)), c"clear.slots_buffer".as_ptr(), Self::current_scope(this, ScopeId::MC_CLEAR_SLOTS_BUFFER)), c"clear.weak_collections".as_ptr(), Self::current_scope(this, ScopeId::MC_CLEAR_WEAK_COLLECTIONS)), c"clear.weak_lists".as_ptr(), Self::current_scope(this, ScopeId::MC_CLEAR_WEAK_LISTS)), c"clear.weak_references_trivial".as_ptr(), Self::current_scope(this, ScopeId::MC_CLEAR_WEAK_REFERENCES_TRIVIAL)), c"clear.weak_references_non_trivial".as_ptr(), Self::current_scope(this, ScopeId::MC_CLEAR_WEAK_REFERENCES_NON_TRIVIAL)), c"clear.js_weak_references".as_ptr(), Self::current_scope(this, ScopeId::MC_CLEAR_JS_WEAK_REFERENCES)), c"clear.join_filter_job".as_ptr(), Self::current_scope(this, ScopeId::MC_CLEAR_WEAK_REFERENCES_JOIN_FILTER_JOB)), c"clear.join_job".as_ptr(), Self::current_scope(this, ScopeId::MC_CLEAR_JOIN_JOB)), c"weakness_handling".as_ptr(), Self::current_scope(this, ScopeId::MC_WEAKNESS_HANDLING)), c"complete.sweep_array_buffers".as_ptr(), Self::current_scope(this, ScopeId::MC_COMPLETE_SWEEP_ARRAY_BUFFERS)), c"complete.sweeping".as_ptr(), Self::current_scope(this, ScopeId::MC_COMPLETE_SWEEPING)), c"epilogue".as_ptr(), Self::current_scope(this, ScopeId::MC_EPILOGUE)), c"evacuate".as_ptr(), Self::current_scope(this, ScopeId::MC_EVACUATE)), c"evacuate.pin_pages".as_ptr(), Self::current_scope(this, ScopeId::MC_EVACUATE_PIN_PAGES)), c"evacuate.candidates".as_ptr(), Self::current_scope(this, ScopeId::MC_EVACUATE_CANDIDATES)), c"evacuate.copy".as_ptr(), Self::current_scope(this, ScopeId::MC_EVACUATE_COPY)), c"evacuate.prologue".as_ptr(), Self::current_scope(this, ScopeId::MC_EVACUATE_PROLOGUE)), c"evacuate.epilogue".as_ptr(), Self::current_scope(this, ScopeId::MC_EVACUATE_EPILOGUE)), c"evacuate.rebalance".as_ptr(), Self::current_scope(this, ScopeId::MC_EVACUATE_REBALANCE)), c"evacuate.update_pointers".as_ptr(), Self::current_scope(this, ScopeId::MC_EVACUATE_UPDATE_POINTERS)), c"evacuate.update_pointers.to_new_roots".as_ptr(), Self::current_scope(this, ScopeId::MC_EVACUATE_UPDATE_POINTERS_TO_NEW_ROOTS)), c"evacuate.update_pointers.slots.main".as_ptr(), Self::current_scope(this, ScopeId::MC_EVACUATE_UPDATE_POINTERS_SLOTS_MAIN)), c"evacuate.update_pointers.weak".as_ptr(), Self::current_scope(this, ScopeId::MC_EVACUATE_UPDATE_POINTERS_WEAK)), c"finish".as_ptr(), Self::current_scope(this, ScopeId::MC_FINISH)), c"finish.sweep_array_buffers".as_ptr(), Self::current_scope(this, ScopeId::MC_FINISH_SWEEP_ARRAY_BUFFERS)), c"mark".as_ptr(), Self::current_scope(this, ScopeId::MC_MARK)), c"mark.finish_incremental".as_ptr(), Self::current_scope(this, ScopeId::MC_MARK_FINISH_INCREMENTAL)), c"mark.roots".as_ptr(), Self::current_scope(this, ScopeId::MC_MARK_ROOTS)), c"mark.full_closure_parallel".as_ptr(), Self::current_scope(this, ScopeId::MC_MARK_FULL_CLOSURE_PARALLEL)), c"mark.full_closure".as_ptr(), Self::current_scope(this, ScopeId::MC_MARK_FULL_CLOSURE)), c"mark.ephemeron.marking".as_ptr(), Self::current_scope(this, ScopeId::MC_MARK_WEAK_CLOSURE_EPHEMERON_MARKING)), c"mark.ephemeron.linear".as_ptr(), Self::current_scope(this, ScopeId::MC_MARK_WEAK_CLOSURE_EPHEMERON_LINEAR)), c"mark.embedder_prologue".as_ptr(), Self::current_scope(this, ScopeId::MC_MARK_EMBEDDER_PROLOGUE)), c"mark.embedder_tracing".as_ptr(), Self::current_scope(this, ScopeId::MC_MARK_EMBEDDER_TRACING)), c"mark.js_global_proxies".as_ptr(), (*this).current.found_js_global_proxies), c"prologue".as_ptr(), Self::current_scope(this, ScopeId::MC_PROLOGUE)), c"sweep".as_ptr(), Self::current_scope(this, ScopeId::MC_SWEEP)), c"sweep.code".as_ptr(), Self::current_scope(this, ScopeId::MC_SWEEP_CODE)), c"sweep.map".as_ptr(), Self::current_scope(this, ScopeId::MC_SWEEP_MAP)), c"sweep.new".as_ptr(), Self::current_scope(this, ScopeId::MC_SWEEP_NEW)), c"sweep.new_lo".as_ptr(), Self::current_scope(this, ScopeId::MC_SWEEP_NEW_LO)), c"sweep.old".as_ptr(), Self::current_scope(this, ScopeId::MC_SWEEP_OLD)), c"sweep.start_jobs".as_ptr(), Self::current_scope(this, ScopeId::MC_SWEEP_START_JOBS)), c"is_incremental".as_ptr(), matches!((*this).current.type_, GCTracerEventType::INCREMENTAL_MARK_COMPACTOR)), c"incremental".as_ptr(), Self::current_scope(this, ScopeId::MC_INCREMENTAL)), c"incremental.finalize.external.prologue".as_ptr(), Self::current_scope(this, ScopeId::MC_INCREMENTAL_EXTERNAL_PROLOGUE)), c"incremental.finalize.external.epilogue".as_ptr(), Self::current_scope(this, ScopeId::MC_INCREMENTAL_EXTERNAL_EPILOGUE)), c"incremental.layout_change".as_ptr(), Self::current_scope(this, ScopeId::MC_INCREMENTAL_LAYOUT_CHANGE)), c"incremental.sweep_array_buffers".as_ptr(), Self::current_scope(this, ScopeId::MC_INCREMENTAL_START)), c"incremental.sweeping".as_ptr(), Self::current_scope(this, ScopeId::MC_INCREMENTAL_SWEEPING)), c"incremental.embedder_tracing".as_ptr(), Self::current_scope(this, ScopeId::MC_INCREMENTAL_EMBEDDER_TRACING)), c"incremental_wrapper_tracing_longest_step".as_ptr(), TimeDelta::in_milliseconds_f(&raw const (*Self::incremental_scope(this, ScopeId::MC_INCREMENTAL_EMBEDDER_TRACING)).longest_step)), c"incremental_longest_step".as_ptr(), TimeDelta::in_milliseconds_f(&raw const (*Self::incremental_scope(this, ScopeId::MC_INCREMENTAL)).longest_step)), c"incremental_steps_count".as_ptr(), (*Self::incremental_scope(this, ScopeId::MC_INCREMENTAL)).steps), c"incremental_marking_throughput".as_ptr(), Self::incremental_marking_speed_in_bytes_per_millisecond(this)), c"incremental_walltime_duration".as_ptr(), TimeDelta::in_milliseconds_f(&raw const incremental_walltime_duration)), c"background.mark".as_ptr(), Self::current_scope(this, ScopeId::MC_BACKGROUND_MARKING)), c"background.sweep".as_ptr(), Self::current_scope(this, ScopeId::MC_BACKGROUND_SWEEPING)), c"background.evacuate.copy".as_ptr(), Self::current_scope(this, ScopeId::MC_BACKGROUND_EVACUATE_COPY)), c"background.evacuate.update_pointers".as_ptr(), Self::current_scope(this, ScopeId::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS)), c"conservative_stack_scanning".as_ptr(), Self::current_scope(this, ScopeId::CONSERVATIVE_STACK_SCANNING)), c"compaction_speed".as_ptr(), optional::value_or_move(&mut Self::compaction_speed_in_bytes_per_millisecond(this), &mut 0.0));
            }
            GCTracerEventType::START => {}
        }
        rt::object!(string, json_str = UnsafeJsonEmitter::to_string(UnsafeJsonEmitter::object_end(json)));
        if V8_FLAGS.trace_gc_nvp.to_value() {
            Isolate::print_with_timestamp(
                Heap::isolate((*this).heap),
                c"GC: %s\n".as_ptr(),
                rt::va!(string::c_str_i8(json_str)),
            );
        }
        Heap::is_gc_tracing_category_enabled((*this).heap);
    }

    pub unsafe fn record_incremental_marking_speed(this: *mut Self, bytes: usize, duration: TimeDelta) {
        rt::dcheck!(!GCTracerEvent::is_young_generation_event((*this).current.type_));
        if duration.is_zero() || bytes == 0 {
            return;
        }
        let current_speed = bytes as f64 / TimeDelta::in_milliseconds_f(&raw const duration);
        if (*this).recorded_major_incremental_marking_speed == 0.0 {
            (*this).recorded_major_incremental_marking_speed = current_speed;
        } else {
            (*this).recorded_major_incremental_marking_speed =
                ((*this).recorded_major_incremental_marking_speed + current_speed) / 2.0;
        }
    }

    pub unsafe fn record_time_to_incremental_marking_task(this: *mut Self, mut time_to_task: TimeDelta) {
        if !(*this).average_time_to_incremental_marking_task.base.base.base.base.base.has_value() {
            optional::emplace(&raw mut (*this).average_time_to_incremental_marking_task, &raw mut time_to_task);
        } else {
            optional::assign_value(
                &raw mut (*this).average_time_to_incremental_marking_task,
                (*optional::value_mut(&raw mut (*this).average_time_to_incremental_marking_task))
                    .add(time_to_task)
                    .div(2),
            );
        }
    }

    /// Returns the average time between scheduling and invocation of an
    /// incremental marking task.
    pub unsafe fn average_time_to_incremental_marking_task(this: *const Self) -> optional<TimeDelta> {
        (*this).average_time_to_incremental_marking_task
    }

    pub unsafe fn record_embedder_marking_speed(this: *mut Self, bytes: usize, duration: TimeDelta) {
        BytesAndDurationBuffer::push(
            &raw mut (*this).recorded_embedder_marking,
            &BytesAndDuration::with_bytes(bytes, duration),
        );
    }

    pub unsafe fn record_mutator_utilization(
        this: *mut Self,
        mark_compact_end_time: TimeTicks,
        mark_compact_duration: TimeDelta,
    ) {
        (*this).total_duration_since_last_mark_compact =
            mark_compact_end_time.base.sub((*this).previous_mark_compact_end_time);
        // DCHECK_GE(total_duration_since_last_mark_compact, base::TimeDelta());
        let mutator_duration = (*this).total_duration_since_last_mark_compact.sub(mark_compact_duration);
        // DCHECK_GE(mutator_duration, base::TimeDelta());
        if (*this).average_mark_compact_duration == 0.0 && (*this).average_mutator_duration == 0.0 {
            // This is the first event with mutator and mark-compact durations.
            (*this).average_mark_compact_duration = TimeDelta::in_milliseconds_f(&raw const mark_compact_duration);
            (*this).average_mutator_duration = TimeDelta::in_milliseconds_f(&raw const mutator_duration);
        } else {
            (*this).average_mark_compact_duration = ((*this).average_mark_compact_duration
                + TimeDelta::in_milliseconds_f(&raw const mark_compact_duration))
                / 2.0;
            (*this).average_mutator_duration =
                ((*this).average_mutator_duration + TimeDelta::in_milliseconds_f(&raw const mutator_duration)) / 2.0;
        }
        (*this).current_mark_compact_mutator_utilization = if !(*this).total_duration_since_last_mark_compact.is_zero()
        {
            TimeDelta::in_milliseconds_f(&raw const mutator_duration)
                / TimeDelta::in_milliseconds_f(&raw const (*this).total_duration_since_last_mark_compact)
        } else {
            0.0
        };
        (*this).previous_mark_compact_end_time = mark_compact_end_time;
    }

    /// Returns average mutator utilization with respect to mark-compact
    /// garbage collections. This ignores scavenger.
    pub unsafe fn average_mark_compact_mutator_utilization(this: *const Self) -> f64 {
        let average_total_duration = (*this).average_mark_compact_duration + (*this).average_mutator_duration;
        if average_total_duration == 0.0 {
            return 1.0;
        }
        (*this).average_mutator_duration / average_total_duration
    }

    pub unsafe fn current_mark_compact_mutator_utilization(this: *const Self) -> f64 {
        (*this).current_mark_compact_mutator_utilization
    }

    /// Compute the average incremental marking speed in bytes/millisecond.
    /// Returns a conservative value if no events have been recorded.
    pub unsafe fn incremental_marking_speed_in_bytes_per_millisecond(this: *const Self) -> f64 {
        if (*this).recorded_major_incremental_marking_speed != 0.0 {
            return (*this).recorded_major_incremental_marking_speed;
        }
        if !(*this).current.incremental_marking_duration.is_zero() {
            return (*this).current.incremental_marking_bytes as f64
                / TimeDelta::in_milliseconds_f(&raw const (*this).current.incremental_marking_duration);
        }
        Self::CONSERVATIVE_SPEED_IN_BYTES_PER_MILLISECOND
    }

    /// Compute the average embedder speed in bytes/millisecond.
    /// Returns nullopt if no events have been recorded.
    pub unsafe fn embedder_speed_in_bytes_per_millisecond(this: *const Self) -> optional<f64> {
        bounded_average_speed(&raw const (*this).recorded_embedder_marking)
    }

    /// Average estimaged young generation speed in bytes/millisecond. This factors
    /// in concurrency and assumes that the level of concurrency provided by the
    /// embedder is stable. E.g., receiving lower concurrency than previously
    /// recorded events will yield in lower current speed.
    ///
    /// Returns nullopt if no events have been recorded.
    pub unsafe fn young_generation_speed_in_bytes_per_millisecond(
        this: *const Self,
        mode: YoungGenerationSpeedMode,
    ) -> optional<f64> {
        match mode {
            YoungGenerationSpeedMode::UpToAndIncludingAtomicPause => {
                bounded_average_speed(&raw const (*this).recorded_minor_gc_per_thread)
            }
            YoungGenerationSpeedMode::OnlyAtomicPause => {
                bounded_average_speed(&raw const (*this).recorded_minor_gc_atomic_pause)
            }
        }
    }

    /// Compute the average compaction speed in bytes/millisecond.
    /// Returns nullopt if not enough events have been recorded.
    pub unsafe fn compaction_speed_in_bytes_per_millisecond(this: *const Self) -> optional<f64> {
        bounded_average_speed(&raw const (*this).recorded_compactions)
    }

    /// Compute the average mark-sweep speed in bytes/millisecond.
    /// Returns nullopt if no events have been recorded.
    pub unsafe fn mark_compact_speed_in_bytes_per_millisecond(this: *const Self) -> optional<f64> {
        bounded_average_speed(&raw const (*this).recorded_mark_compacts)
    }

    /// Compute the average incremental mark-sweep finalize speed in
    /// bytes/millisecond.
    /// Returns nullopt if no events have been recorded.
    pub unsafe fn final_incremental_mark_compact_speed_in_bytes_per_millisecond(this: *const Self) -> optional<f64> {
        bounded_average_speed(&raw const (*this).recorded_incremental_mark_compacts)
    }

    /// Compute the overall old generation mark compact speed including incremental
    /// steps and the final mark-compact step.
    pub unsafe fn old_generation_speed_in_bytes_per_millisecond(this: *mut Self) -> optional<f64> {
        if V8_FLAGS.gc_speed_uses_counters.to_value() {
            return bounded_average_speed(&raw const (*this).recorded_major_totals);
        }
        let minimum_marking_speed: f64 = 0.5;
        if (*this).combined_mark_compact_speed_cache.base.base.base.base.base.has_value() {
            return (*this).combined_mark_compact_speed_cache;
        }
        // mark_compact speed is more stable than incremental marking speed, because
        // there might not be many incremental marking steps because of concurrent
        // marking.
        (*this).combined_mark_compact_speed_cache = Self::mark_compact_speed_in_bytes_per_millisecond(this);
        if (*this).combined_mark_compact_speed_cache.base.base.base.base.base.has_value() {
            return (*this).combined_mark_compact_speed_cache;
        }
        let speed1 = Self::incremental_marking_speed_in_bytes_per_millisecond(this);
        let speed2 = optional::value_or_move(
            &mut Self::final_incremental_mark_compact_speed_in_bytes_per_millisecond(this),
            &mut 0.0,
        );
        if speed1 < minimum_marking_speed || speed2 < minimum_marking_speed {
            // No data for the incremental marking speed.
            // Return the non-incremental mark-compact speed.
            (*this).combined_mark_compact_speed_cache = Self::mark_compact_speed_in_bytes_per_millisecond(this);
        } else {
            // Combine the speed of incremental step and the speed of the final step.
            // 1 / (1 / speed1 + 1 / speed2) = speed1 * speed2 / (speed1 + speed2).
            (*this).combined_mark_compact_speed_cache = optional::from_value(speed1 * speed2 / (speed1 + speed2));
        }
        (*this).combined_mark_compact_speed_cache
    }

    /// Allocation throughput in the new space in bytes/millisecond.
    /// Returns 0 if no allocation events have been recorded.
    pub unsafe fn new_space_allocation_throughput_in_bytes_per_millisecond(this: *const Self) -> f64 {
        bounded_throughput(&raw const (*this).new_generation_allocations)
    }

    /// Allocation throughput in the old generation in bytes/millisecond.
    /// Returns 0 if no allocation events have been recorded.
    pub unsafe fn old_generation_allocation_throughput_in_bytes_per_millisecond(this: *const Self) -> f64 {
        bounded_throughput(&raw const (*this).old_generation_allocations)
    }

    /// Allocation throughput in the embedder in bytes/millisecond.
    /// Returns 0 if no allocation events have been recorded.
    pub unsafe fn embedder_allocation_throughput_in_bytes_per_millisecond(this: *const Self) -> f64 {
        bounded_throughput(&raw const (*this).embedder_generation_allocations)
    }

    /// Allocation throughput in external memory in bytes/millisecond.
    /// Returns 0 if no allocation events have been recorded.
    pub unsafe fn external_allocation_throughput_in_bytes_per_millisecond(this: *const Self) -> f64 {
        bounded_throughput(&raw const (*this).external_allocations)
    }

    /// Allocation throughput in heap in bytes/millisecond in the last time_ms
    /// milliseconds.
    /// Returns 0 if no allocation events have been recorded.
    pub unsafe fn allocation_throughput_in_bytes_per_millisecond(this: *const Self) -> f64 {
        Self::new_space_allocation_throughput_in_bytes_per_millisecond(this)
            + Self::old_generation_allocation_throughput_in_bytes_per_millisecond(this)
    }

    /// Computes the average survival ratio based on the last recorded survival
    /// events.
    /// Returns 0 if no events have been recorded.
    pub unsafe fn average_survival_ratio(this: *const Self) -> f64 {
        if RingBuffer::<f64>::empty(&raw const (*this).recorded_survival_ratios) {
            return 0.0;
        }
        let sum = RingBuffer::<f64>::reduce(&raw const (*this).recorded_survival_ratios, |a: f64, b: f64| a + b, 0.0);
        sum / RingBuffer::<f64>::size(&raw const (*this).recorded_survival_ratios) as i32 as f64
    }

    /// Returns true if at least one survival event was recorded.
    pub unsafe fn survival_events_recorded(this: *const Self) -> bool {
        !RingBuffer::<f64>::empty(&raw const (*this).recorded_survival_ratios)
    }

    /// Discard all recorded survival events.
    pub unsafe fn reset_survival_events(this: *mut Self) {
        RingBuffer::clear(&raw mut (*this).recorded_survival_ratios);
    }

    pub unsafe fn notify_incremental_marking_start(this: *mut Self) {
        (*this).current.incremental_marking_start_time = TimeTicks::now();
        if !(*this).start_of_observable_pause.to_bool() {}
    }

    pub unsafe fn fetch_background_counters(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).background_scopes_mutex));
        let mut i = ScopeId::FIRST_BACKGROUND_SCOPE as i32;
        while i <= ScopeId::LAST_BACKGROUND_SCOPE as i32 {
            TimeDelta::add_assign(
                (&raw mut (*this).current.scopes as *mut TimeDelta).offset(i as isize),
                *(&raw mut (*this).background_scopes as *mut TimeDelta).offset(i as isize),
            );
            *(&raw mut (*this).background_scopes as *mut TimeDelta).offset(i as isize) = TimeDelta::new();
            i += 1;
        }
    }
}

#[inline(always)]
pub unsafe fn truncate_to_ms(delta: TimeDelta) -> i32 { TimeDelta::in_milliseconds(&raw const delta) as i32 }

impl GCTracer {
    pub unsafe fn record_gc_phases_histograms(this: *mut Self, mode: RecordGCPhasesInfoMode) {
        let counters = Isolate::counters(Heap::isolate((*this).heap));
        if matches!(mode, RecordGCPhasesInfoMode::Finalize) {
            rt::dcheck!(ScopeId::FIRST_TOP_MC_SCOPE == ScopeId::MC_CLEAR);
            Histogram::add_sample(
                Counters::gc_finalize_clear(counters),
                truncate_to_ms((*this).current.scopes[ScopeId::MC_CLEAR as usize]),
            );
            Histogram::add_sample(
                Counters::gc_finalize_epilogue(counters),
                truncate_to_ms((*this).current.scopes[ScopeId::MC_EPILOGUE as usize]),
            );
            Histogram::add_sample(
                Counters::gc_finalize_evacuate(counters),
                truncate_to_ms((*this).current.scopes[ScopeId::MC_EVACUATE as usize]),
            );
            Histogram::add_sample(
                Counters::gc_finalize_finish(counters),
                truncate_to_ms((*this).current.scopes[ScopeId::MC_FINISH as usize]),
            );
            Histogram::add_sample(
                Counters::gc_finalize_mark(counters),
                truncate_to_ms((*this).current.scopes[ScopeId::MC_MARK as usize]),
            );
            Histogram::add_sample(
                Counters::gc_finalize_prologue(counters),
                truncate_to_ms((*this).current.scopes[ScopeId::MC_PROLOGUE as usize]),
            );
            Histogram::add_sample(
                Counters::gc_finalize_sweep(counters),
                truncate_to_ms((*this).current.scopes[ScopeId::MC_SWEEP as usize]),
            );
            if !(*this).current.incremental_marking_duration.is_zero() {
                Histogram::add_sample(
                    Counters::incremental_marking_sum(Isolate::counters(Heap::isolate((*this).heap))),
                    truncate_to_ms((*this).current.incremental_marking_duration),
                );
            }
            rt::dcheck!(ScopeId::LAST_TOP_MC_SCOPE == ScopeId::MC_SWEEP);
        } else if matches!(mode, RecordGCPhasesInfoMode::Scavenger) {
            Histogram::add_sample(
                Counters::gc_scavenger_scavenge_main(counters),
                truncate_to_ms((*this).current.scopes[ScopeId::SCAVENGER_SCAVENGE_PARALLEL as usize]),
            );
            Histogram::add_sample(
                Counters::gc_scavenger_scavenge_roots(counters),
                truncate_to_ms((*this).current.scopes[ScopeId::SCAVENGER_SCAVENGE_ROOTS as usize]),
            );
        }
    }

    /// Update counters for an entire full GC cycle. Exact accounting of events
    /// within a GC is not necessary which is why the recording takes place at the
    /// end of the atomic pause.
    pub unsafe fn record_gc_sum_counters(this: *mut Self) {
        let atomic_pause_duration = (*this).current.scopes[ScopeId::MARK_COMPACTOR as usize];
        let incremental_marking = (*this).incremental_scopes[ScopeId::MC_INCREMENTAL_LAYOUT_CHANGE as usize]
            .duration
            .add((*this).incremental_scopes[ScopeId::MC_INCREMENTAL_START as usize].duration)
            .add((*this).current.incremental_marking_duration);
        let incremental_sweeping = (*this).incremental_scopes[ScopeId::MC_INCREMENTAL_SWEEPING as usize].duration;
        let overall_duration = atomic_pause_duration.add(incremental_marking).add(incremental_sweeping);
        let background_duration: TimeDelta;
        let marking_background_duration: TimeDelta;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).background_scopes_mutex));
            background_duration = (*this).background_scopes[ScopeId::MC_BACKGROUND_EVACUATE_COPY as usize]
                .add((*this).background_scopes[ScopeId::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS as usize])
                .add((*this).background_scopes[ScopeId::MC_BACKGROUND_MARKING as usize])
                .add((*this).background_scopes[ScopeId::MC_BACKGROUND_SWEEPING as usize]);
            marking_background_duration = (*this).background_scopes[ScopeId::MC_BACKGROUND_MARKING as usize];
        }
        BytesAndDurationBuffer::push(
            &raw mut (*this).recorded_major_totals,
            &BytesAndDuration::with_bytes((*this).current.end_object_size, overall_duration),
        );
        // Emit trace event counters.
    }

    pub unsafe fn record_gc_size_counters(this: *const Self) {}
}

pub unsafe fn copy_time_metrics(metrics: *mut GarbageCollectionPhases, cppgc_metrics: *const IncrementalPhases) {
    // Allow for uninitialized values (-1), in case incremental marking/sweeping
    // were not used.
    rt::dcheck!(-1 <= (*cppgc_metrics).mark_duration_us);
    (*metrics).mark_wall_clock_duration_in_us = (*cppgc_metrics).mark_duration_us;
    rt::dcheck!(-1 <= (*cppgc_metrics).sweep_duration_us);
    (*metrics).sweep_wall_clock_duration_in_us = (*cppgc_metrics).sweep_duration_us;
    // The total duration is initialized, even if both incremental
    // marking and sweeping were not used.
    (*metrics).total_wall_clock_duration_in_us = (*metrics)
        .mark_wall_clock_duration_in_us
        .max(0)
        .wrapping_add((*metrics).sweep_wall_clock_duration_in_us.max(0));
}

pub unsafe fn copy_time_metrics_gc_cycle_phases(
    metrics: *mut GarbageCollectionPhases,
    cppgc_metrics: *const GCCyclePhases,
) {
    rt::dcheck!(-1 != (*cppgc_metrics).compact_duration_us);
    (*metrics).compact_wall_clock_duration_in_us = (*cppgc_metrics).compact_duration_us;
    rt::dcheck!(-1 != (*cppgc_metrics).base.mark_duration_us);
    (*metrics).mark_wall_clock_duration_in_us = (*cppgc_metrics).base.mark_duration_us;
    rt::dcheck!(-1 != (*cppgc_metrics).base.sweep_duration_us);
    (*metrics).sweep_wall_clock_duration_in_us = (*cppgc_metrics).base.sweep_duration_us;
    rt::dcheck!(-1 != (*cppgc_metrics).weak_duration_us);
    (*metrics).weak_wall_clock_duration_in_us = (*cppgc_metrics).weak_duration_us;
    (*metrics).total_wall_clock_duration_in_us = (*metrics)
        .compact_wall_clock_duration_in_us
        .wrapping_add((*metrics).mark_wall_clock_duration_in_us)
        .wrapping_add((*metrics).sweep_wall_clock_duration_in_us)
        .wrapping_add((*metrics).weak_wall_clock_duration_in_us);
}

pub unsafe fn copy_size_metrics(metrics: *mut GarbageCollectionSizes, cppgc_metrics: *const GCCycleSizes) {
    rt::dcheck!(-1 != (*cppgc_metrics).after_bytes);
    (*metrics).bytes_after = (*cppgc_metrics).after_bytes;
    rt::dcheck!(-1 != (*cppgc_metrics).before_bytes);
    (*metrics).bytes_before = (*cppgc_metrics).before_bytes;
    rt::dcheck!(-1 != (*cppgc_metrics).freed_bytes);
    (*metrics).bytes_freed = (*cppgc_metrics).freed_bytes;
}

pub unsafe fn get_context_id(isolate: *mut Isolate) -> RecorderContextId {
    rt::dcheck!(!isolate.is_null());
    if Isolate::context(isolate).base.is_null() {
        return RecorderContextId::empty();
    }
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::get_or_register_recorder_context_id(isolate, DirectHandle::from_handle(Isolate::native_context(isolate)))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn flush_batched_events<EventType: Copy>(
    batched_events: *mut GarbageCollectionBatchedEvents<EventType>,
    isolate: *mut Isolate,
) where
    Recorder: DynAddMainThreadEvent<GarbageCollectionBatchedEvents<EventType>>,
{
    // DCHECK_NOT_NULL(isolate->metrics_recorder());
    // DCHECK(!batched_events.events.empty());
    metrics::Recorder::add_main_thread_event(
        (*Isolate::metrics_recorder(isolate)).arrow(),
        batched_events,
        get_context_id(isolate),
    );
    GarbageCollectionBatchedEvents::assign_move(
        batched_events,
        &mut rt::scoped(GarbageCollectionBatchedEvents::<EventType> {
            events: vector::<EventType, allocator<EventType>>::new(),
        })
        .0,
    );
}

#[cfg(not(feature = "libv8.so"))]
impl GCTracer {
    pub unsafe fn report_full_cycle_to_recorder(this: *mut Self) {
        rt::dcheck!(!GCTracerEvent::is_young_generation_event((*this).current.type_));
        rt::dcheck!(matches!((*this).current.state, EventState::NOT_RUNNING));
        let cpp_heap = CppHeap::from(Heap::cpp_heap((*this).heap));
        rt::dcheck!(MetricRecorderAdapter::full_gc_metrics_report_pending(CppHeap::get_metric_recorder(cpp_heap)));
        let recorder = Isolate::metrics_recorder(Heap::isolate((*this).heap));
        // DCHECK_NOT_NULL(recorder);
        if !metrics::Recorder::has_embedder_recorder((*recorder).arrow()) {
            GarbageCollectionFullMainThreadBatchedIncrementalMark::assign_move(
                &raw mut (*this).incremental_mark_batched_events,
                &mut rt::scoped(GarbageCollectionFullMainThreadBatchedIncrementalMark { events: vector::new() }).0,
            );
            GarbageCollectionFullMainThreadBatchedIncrementalSweep::assign_move(
                &raw mut (*this).incremental_sweep_batched_events,
                &mut rt::scoped(GarbageCollectionFullMainThreadBatchedIncrementalSweep { events: vector::new() }).0,
            );
            MetricRecorderAdapter::clear_cached_events(CppHeap::get_metric_recorder(cpp_heap));
            return;
        }
        if !vector::empty(&raw const (*this).incremental_mark_batched_events.events) {
            flush_batched_events(&raw mut (*this).incremental_mark_batched_events, Heap::isolate((*this).heap));
        }
        if !vector::empty(&raw const (*this).incremental_sweep_batched_events.events) {
            flush_batched_events(&raw mut (*this).incremental_sweep_batched_events, Heap::isolate((*this).heap));
        }
        rt::local!(event = GarbageCollectionFullCycle::construct());
        (*event).reason = (*this).current.gc_reason as i32;
        (*event).incremental_marking_reason = (*this).current.incremental_marking_reason as i32;
        (*event).growing_mode = (*this).current.growing_mode as i32;
        (*event).priority = (*this).current.priority;
        (*event).reduce_memory = (*this).current.reduce_memory;
        (*event).is_loading = (*this).current.is_loading;
        (*event).is_input_handling = (*this).current.is_input_handling;
        // Managed C++ heap statistics:
        MetricRecorderAdapter::flush_batched_incremental_events(CppHeap::get_metric_recorder(cpp_heap));
        let optional_cppgc_event =
            MetricRecorderAdapter::extract_last_full_gc_event(CppHeap::get_metric_recorder(cpp_heap));
        // DCHECK(optional_cppgc_event.has_value());
        rt::dcheck!(!MetricRecorderAdapter::full_gc_metrics_report_pending(CppHeap::get_metric_recorder(cpp_heap)));
        let cppgc_event = optional::<GCCycle>::value_gc_cycle(&raw const optional_cppgc_event);
        rt::dcheck!(matches!((*cppgc_event).type_, GCCycleType::Major));
        copy_time_metrics_gc_cycle_phases(&raw mut (*event).total_cpp, &raw const (*cppgc_event).total);
        copy_time_metrics_gc_cycle_phases(&raw mut (*event).main_thread_cpp, &raw const (*cppgc_event).main_thread);
        copy_time_metrics_gc_cycle_phases(
            &raw mut (*event).main_thread_atomic_cpp,
            &raw const (*cppgc_event).main_thread_atomic,
        );
        copy_time_metrics(
            &raw mut (*event).main_thread_incremental_cpp,
            &raw const (*cppgc_event).main_thread_incremental,
        );
        copy_size_metrics(&raw mut (*event).objects_cpp, &raw const (*cppgc_event).objects);
        copy_size_metrics(&raw mut (*event).memory_cpp, &raw const (*cppgc_event).memory);
        rt::dcheck!(-1.0 != (*cppgc_event).collection_rate_in_percent);
        (*event).collection_rate_cpp_in_percent = (*cppgc_event).collection_rate_in_percent;
        rt::dcheck!(-1.0 != (*cppgc_event).efficiency_in_bytes_per_us);
        (*event).efficiency_cpp_in_bytes_per_us = (*cppgc_event).efficiency_in_bytes_per_us;
        rt::dcheck!(-1.0 != (*cppgc_event).main_thread_efficiency_in_bytes_per_us);
        (*event).main_thread_efficiency_cpp_in_bytes_per_us = (*cppgc_event).main_thread_efficiency_in_bytes_per_us;
        if (*this).total_duration_since_last_mark_compact.is_zero() {
            (*event).collection_weight_cpp_in_percent = 0.0;
            (*event).main_thread_collection_weight_cpp_in_percent = 0.0;
        } else {
            (*event).collection_weight_cpp_in_percent = (*event).total_cpp.total_wall_clock_duration_in_us as f64
                / TimeDelta::in_microseconds(&raw const (*this).total_duration_since_last_mark_compact) as f64;
            (*event).main_thread_collection_weight_cpp_in_percent =
                (*event).main_thread_cpp.total_wall_clock_duration_in_us as f64
                    / TimeDelta::in_microseconds(&raw const (*this).total_duration_since_last_mark_compact) as f64;
        }
        // Unified heap statistics:
        let atomic_pause_duration = (*this).current.scopes[ScopeId::MARK_COMPACTOR as usize];
        let incremental_marking = (*this).current.incremental_scopes[ScopeId::MC_INCREMENTAL_LAYOUT_CHANGE as usize]
            .duration
            .add((*this).current.incremental_scopes[ScopeId::MC_INCREMENTAL_START as usize].duration)
            .add((*this).current.incremental_marking_duration);
        let incremental_sweeping =
            (*this).current.incremental_scopes[ScopeId::MC_INCREMENTAL_SWEEPING as usize].duration;
        let overall_duration = atomic_pause_duration.add(incremental_marking).add(incremental_sweeping);
        let marking_background_duration = (*this).current.scopes[ScopeId::MC_BACKGROUND_MARKING as usize];
        let sweeping_background_duration = (*this).current.scopes[ScopeId::MC_BACKGROUND_SWEEPING as usize];
        let compact_background_duration = (*this).current.scopes[ScopeId::MC_BACKGROUND_EVACUATE_COPY as usize]
            .add((*this).current.scopes[ScopeId::MC_BACKGROUND_EVACUATE_UPDATE_POINTERS as usize]);
        let background_duration =
            marking_background_duration.add(sweeping_background_duration).add(compact_background_duration);
        let atomic_marking_duration = (*this).current.scopes[ScopeId::MC_PROLOGUE as usize]
            .add((*this).current.scopes[ScopeId::MC_MARK as usize]);
        let marking_duration = atomic_marking_duration.add(incremental_marking);
        let weak_duration = (*this).current.scopes[ScopeId::MC_CLEAR as usize];
        let compact_duration = (*this).current.scopes[ScopeId::MC_EVACUATE as usize]
            .add((*this).current.scopes[ScopeId::MC_FINISH as usize])
            .add((*this).current.scopes[ScopeId::MC_EPILOGUE as usize]);
        let atomic_sweeping_duration = (*this).current.scopes[ScopeId::MC_SWEEP as usize];
        let sweeping_duration = atomic_sweeping_duration.add(incremental_sweeping);
        (*event).main_thread_atomic.total_wall_clock_duration_in_us =
            TimeDelta::in_microseconds(&raw const atomic_pause_duration);
        (*event).main_thread.total_wall_clock_duration_in_us = TimeDelta::in_microseconds(&raw const overall_duration);
        (*event).total.total_wall_clock_duration_in_us =
            TimeDelta::in_microseconds(&overall_duration.add(background_duration));
        (*event).main_thread_atomic.mark_wall_clock_duration_in_us =
            TimeDelta::in_microseconds(&raw const atomic_marking_duration);
        (*event).main_thread.mark_wall_clock_duration_in_us = TimeDelta::in_microseconds(&raw const marking_duration);
        (*event).total.mark_wall_clock_duration_in_us =
            TimeDelta::in_microseconds(&marking_duration.add(marking_background_duration));
        (*event).total.weak_wall_clock_duration_in_us = TimeDelta::in_microseconds(&raw const weak_duration);
        (*event).main_thread.weak_wall_clock_duration_in_us = (*event).total.weak_wall_clock_duration_in_us;
        (*event).main_thread_atomic.weak_wall_clock_duration_in_us =
            (*event).main_thread.weak_wall_clock_duration_in_us;
        (*event).main_thread.compact_wall_clock_duration_in_us =
            TimeDelta::in_microseconds(&raw const compact_duration);
        (*event).main_thread_atomic.compact_wall_clock_duration_in_us =
            (*event).main_thread.compact_wall_clock_duration_in_us;
        (*event).total.compact_wall_clock_duration_in_us =
            TimeDelta::in_microseconds(&compact_duration.add(compact_background_duration));
        (*event).main_thread_atomic.sweep_wall_clock_duration_in_us =
            TimeDelta::in_microseconds(&raw const atomic_sweeping_duration);
        (*event).main_thread.sweep_wall_clock_duration_in_us = TimeDelta::in_microseconds(&raw const sweeping_duration);
        (*event).total.sweep_wall_clock_duration_in_us =
            TimeDelta::in_microseconds(&sweeping_duration.add(sweeping_background_duration));
        if matches!((*this).current.type_, GCTracerEventType::INCREMENTAL_MARK_COMPACTOR) {
            (*event).main_thread_incremental.mark_wall_clock_duration_in_us =
                TimeDelta::in_microseconds(&raw const incremental_marking);
            (*event).incremental_marking_start_stop_wall_clock_duration_in_us = TimeDelta::in_microseconds(
                &(*this).current.start_time.base.sub((*this).current.incremental_marking_start_time),
            );
        } else {
            rt::dcheck!(incremental_marking.is_zero());
            (*event).main_thread_incremental.mark_wall_clock_duration_in_us = -1;
        }
        // TODO(chromium:1154636): We always report the value of incremental sweeping,
        // even if it is zero.
        (*event).main_thread_incremental.sweep_wall_clock_duration_in_us =
            TimeDelta::in_microseconds(&raw const incremental_sweeping);
        // Objects:
        (*event).objects.bytes_before = (*this).current.start_object_size as isize;
        (*event).objects.bytes_after = (*this).current.end_object_size as isize;
        (*event).objects.bytes_freed =
            (*this).current.start_object_size.wrapping_sub((*this).current.end_object_size) as isize;
        // Memory:
        (*event).memory.bytes_before = (*this).current.start_memory_size as isize;
        (*event).memory.bytes_after = (*this).current.end_memory_size as isize;
        (*event).memory.bytes_freed = if (*this).current.start_memory_size > (*this).current.end_memory_size {
            (*this).current.start_memory_size.wrapping_sub((*this).current.end_memory_size)
        } else {
            0usize
        } as isize;
        // Old generation Consumed Bytes:
        (*event).old_generation_consumed.bytes_baseline = (*this).current.old_generation_consumed_baseline as isize;
        (*event).old_generation_consumed.bytes_limit = (*this).current.old_generation_consumed_limit as isize;
        (*event).old_generation_consumed.bytes_current = (*this).current.old_generation_consumed_current as isize;
        (*event).old_generation_consumed.bytes_max = (*this).current.max_old_generation_memory as isize;
        // Global Consumed Bytes:
        (*event).global_consumed.bytes_baseline = (*this).current.global_consumed_baseline as isize;
        (*event).global_consumed.bytes_limit = (*this).current.global_consumed_limit as isize;
        (*event).global_consumed.bytes_current = (*this).current.global_consumed_current as isize;
        (*event).global_consumed.bytes_max = (*this).current.max_global_memory as isize;
        // External memory Bytes
        (*event).external_memory_bytes = (*this).current.external_memory_bytes as isize;
        (*event).found_js_global_proxies = (*this).current.found_js_global_proxies as isize;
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
        if (*this).total_duration_since_last_mark_compact.is_zero() {
            (*event).collection_weight_in_percent = 0.0;
            (*event).main_thread_collection_weight_in_percent = 0.0;
        } else {
            (*event).total_duration_since_last_mark_compact =
                TimeDelta::in_microseconds(&raw const (*this).total_duration_since_last_mark_compact);
            (*event).collection_weight_in_percent = (*event).total.total_wall_clock_duration_in_us as f64
                / TimeDelta::in_microseconds(&raw const (*this).total_duration_since_last_mark_compact) as f64;
            (*event).main_thread_collection_weight_in_percent = (*event).main_thread.total_wall_clock_duration_in_us
                as f64
                / TimeDelta::in_microseconds(&raw const (*this).total_duration_since_last_mark_compact) as f64;
        }
        metrics::Recorder::add_main_thread_event(
            (*recorder).arrow(),
            event,
            get_context_id(Heap::isolate((*this).heap)),
        );
    }

    pub unsafe fn report_incremental_marking_step_to_recorder(this: *mut Self, v8_duration: f64) {
        rt::dcheck!(matches!((*this).current.type_, GCTracerEventType::INCREMENTAL_MARK_COMPACTOR));
        let recorder = Isolate::metrics_recorder(Heap::isolate((*this).heap));
        // DCHECK_NOT_NULL(recorder);
        if !metrics::Recorder::has_embedder_recorder((*recorder).arrow()) {
            return;
        }
        vector::emplace_back(&raw mut (*this).incremental_mark_batched_events.events);
        let cppgc_event = MetricRecorderAdapter::extract_last_incremental_mark_event(CppHeap::get_metric_recorder(
            CppHeap::from(Heap::cpp_heap((*this).heap)),
        ));
        if cppgc_event.base.base.base.base.base.has_value() {
            // DCHECK_NE(-1, cppgc_event.value().duration_us);
            (*vector::back_mut(&raw mut (*this).incremental_mark_batched_events.events))
                .cpp_wall_clock_duration_in_us = (*optional::value(&raw const cppgc_event)).duration_us;
        }
        (*vector::back_mut(&raw mut (*this).incremental_mark_batched_events.events)).wall_clock_duration_in_us =
            rt::f64_to_isize(v8_duration * TimeConstants::MICROSECONDS_PER_MILLISECOND as f64);
        if vector::size(&raw const (*this).incremental_mark_batched_events.events) == MAX_BATCHED_EVENTS as usize {
            flush_batched_events(&raw mut (*this).incremental_mark_batched_events, Heap::isolate((*this).heap));
        }
    }
}

pub const MAX_BATCHED_EVENTS: i32 = MetricRecorderAdapter::MAX_BATCHED_EVENTS;

#[cfg(not(feature = "libv8.so"))]
impl GCTracer {
    pub unsafe fn report_incremental_sweeping_step_to_recorder(this: *mut Self, v8_duration: f64) {
        let recorder = Isolate::metrics_recorder(Heap::isolate((*this).heap));
        // DCHECK_NOT_NULL(recorder);
        if !metrics::Recorder::has_embedder_recorder((*recorder).arrow()) {
            return;
        }
        vector::emplace_back(&raw mut (*this).incremental_sweep_batched_events.events);
        (*vector::back_mut(&raw mut (*this).incremental_sweep_batched_events.events)).wall_clock_duration_in_us =
            rt::f64_to_isize(v8_duration * TimeConstants::MICROSECONDS_PER_MILLISECOND as f64);
        if vector::size(&raw const (*this).incremental_sweep_batched_events.events)
            == REPORT_INCREMENTAL_SWEEPING_STEP_TO_RECORDER_MAX_BATCHED_EVENTS as usize
        {
            flush_batched_events(&raw mut (*this).incremental_sweep_batched_events, Heap::isolate((*this).heap));
        }
    }
}

pub const REPORT_INCREMENTAL_SWEEPING_STEP_TO_RECORDER_MAX_BATCHED_EVENTS: i32 =
    MetricRecorderAdapter::MAX_BATCHED_EVENTS;

impl GCTracer {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn report_young_cycle_to_recorder(this: *mut Self) {
        rt::dcheck!(GCTracerEvent::is_young_generation_event((*this).current.type_));
        rt::dcheck!(matches!((*this).current.state, EventState::NOT_RUNNING));
        let recorder = Isolate::metrics_recorder(Heap::isolate((*this).heap));
        // DCHECK_NOT_NULL(recorder);
        let cpp_heap = CppHeap::from(Heap::cpp_heap((*this).heap));
        if !metrics::Recorder::has_embedder_recorder((*recorder).arrow()) {
            MetricRecorderAdapter::clear_cached_young_events(CppHeap::get_metric_recorder(cpp_heap));
            return;
        }
        rt::local!(event = GarbageCollectionYoungCycle::construct());
        // Reason:
        (*event).reason = (*this).current.gc_reason as i32;
        (*event).priority = (*this).current.priority;
        // Managed C++ heap statistics:
        if HeapBase::generational_gc_supported(cpp_heap as *const HeapBase) {
            let metric_recorder = CppHeap::get_metric_recorder(cpp_heap);
            let optional_cppgc_event = MetricRecorderAdapter::extract_last_young_gc_event(metric_recorder);
            // We bail out from Oilpan's young GC if the full GC is already in progress.
            // Check here if the young generation event was reported.
            if optional::to_bool_3(&raw const optional_cppgc_event) {
                rt::dcheck!(!MetricRecorderAdapter::young_gc_metrics_report_pending(metric_recorder));
                let cppgc_event = optional::<GCCycle>::value_gc_cycle(&raw const optional_cppgc_event);
                rt::dcheck!(matches!((*cppgc_event).type_, GCCycleType::Minor));
                copy_time_metrics_gc_cycle_phases(&raw mut (*event).total_cpp, &raw const (*cppgc_event).total);
                copy_size_metrics(&raw mut (*event).objects_cpp, &raw const (*cppgc_event).objects);
                copy_size_metrics(&raw mut (*event).memory_cpp, &raw const (*cppgc_event).memory);
                rt::dcheck!(-1.0 != (*cppgc_event).collection_rate_in_percent);
                (*event).collection_rate_cpp_in_percent = (*cppgc_event).collection_rate_in_percent;
                rt::dcheck!(-1.0 != (*cppgc_event).efficiency_in_bytes_per_us);
                (*event).efficiency_cpp_in_bytes_per_us = (*cppgc_event).efficiency_in_bytes_per_us;
                rt::dcheck!(-1.0 != (*cppgc_event).main_thread_efficiency_in_bytes_per_us);
                (*event).main_thread_efficiency_cpp_in_bytes_per_us =
                    (*cppgc_event).main_thread_efficiency_in_bytes_per_us;
            }
        }
        // Total:
        let total_wall_clock_duration = young_generation_wall_time(&raw const (*this).current);
        // TODO(chromium:1154636): Consider adding BACKGROUND_YOUNG_ARRAY_BUFFER_SWEEP
        // (both for the case of the scavenger and the minor mark-sweeper).
        (*event).total_wall_clock_duration_in_us = TimeDelta::in_microseconds(&raw const total_wall_clock_duration);
        // MainThread:
        let main_thread_wall_clock_duration = (*this).current.scopes[ScopeId::SCAVENGER as usize]
            .add((*this).current.scopes[ScopeId::MINOR_MARK_SWEEPER as usize]);
        (*event).main_thread_wall_clock_duration_in_us =
            TimeDelta::in_microseconds(&raw const main_thread_wall_clock_duration);
        // Collection Rate:
        if (*this).current.young_object_size == 0 {
            (*event).collection_rate_in_percent = 0.0;
        } else {
            (*event).collection_rate_in_percent =
                (*this).current.survived_young_object_size as f64 / (*this).current.young_object_size as f64;
        }
        // Efficiency:
        //
        // It's possible that time durations are rounded/clamped to zero, in which
        // case we report infinity efficiency.
        let freed_bytes =
            (*this).current.young_object_size.wrapping_sub((*this).current.survived_young_object_size) as f64;
        (*event).efficiency_in_bytes_per_us = if total_wall_clock_duration.is_zero() {
            f64::INFINITY
        } else {
            freed_bytes / TimeDelta::in_microseconds(&raw const total_wall_clock_duration) as f64
        };
        (*event).main_thread_efficiency_in_bytes_per_us = if main_thread_wall_clock_duration.is_zero() {
            f64::INFINITY
        } else {
            freed_bytes / TimeDelta::in_microseconds(&raw const main_thread_wall_clock_duration) as f64
        };
        metrics::Recorder::add_main_thread_event(
            (*recorder).arrow(),
            event,
            get_context_id(Heap::isolate((*this).heap)),
        );
    }

    pub unsafe fn get_current_collector(this: *const Self) -> GarbageCollector {
        match (*this).current.type_ {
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

    pub unsafe fn update_current_event_priority(this: *mut Self, priority: IsolatePriority) {
        // If the priority is changed, reset the priority field to denote a mixed
        // priority cycle.
        if !(*this).current.priority.base.base.base.base.base.has_value()
            || eq_value_isolate_priority(&raw const (*this).current.priority, &raw const priority)
        {
            return;
        }
        optional::assign(&raw mut (*this).current.priority, NULLOPT);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/gc_tracer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
