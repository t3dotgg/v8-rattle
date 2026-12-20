// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/counters.cc, src/logging/counters.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::include::v8_callbacks::LogEventStatus;
use crate::include::v8_internal::{
    GARBAGE_COLLECTION_REASON_MAX_VALUE, GB, KB, MAX_CPP_HEAP_POINTERS, MAX_EXTERNAL_POINTERS, MAX_TRUSTED_POINTERS,
};
use crate::include::v8_locker::Construct;
use crate::lib::atomic::{
    AtomicBaseBool, AtomicBaseI32, AtomicBaseI32AtomicPtr, AtomicBaseTrue, AtomicBaseVoid_2, AtomicI32, AtomicPtr,
    MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, MEMORY_ORDER_SEQ_CST, atomic,
};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::enable_shared_from_this;
use crate::lib::variant::{VariantTimedHistogramUpdate, get_if_5, get_v_3};
use crate::lib::vector::VectorHistogramUpdate;
use crate::src::base::atomic_utils::as_atomic_ptr;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::TimeDelta;
use crate::src::common::globals::MAX_JS_DISPATCH_ENTRIES;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::logging::counters_scopes::NestedTimedHistogramScope;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::runtime_call_stats::{RuntimeCallStats, WorkerThreadRuntimeCallStats};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsTable {
    pub lookup_function: Option<unsafe fn(*const i8) -> *mut i32>,
    pub create_histogram_function: Option<unsafe fn(*const i8, i32, i32, usize) -> *mut rt::c_void>,
    pub add_histogram_sample_function: Option<unsafe fn(*mut rt::c_void, i32)>,
}

impl StatsTable {
    /// Register an application-defined function to create histograms for
    /// recording subsequent histogram samples.
    #[inline]
    pub unsafe fn set_create_histogram_function(
        this: *mut Self,
        f: Option<unsafe fn(*const i8, i32, i32, usize) -> *mut rt::c_void>,
    ) {
        (*this).create_histogram_function = f;
    }

    /// Register an application-defined function to add a sample
    /// to a histogram created with create_histogram function.
    #[inline]
    pub unsafe fn set_add_histogram_sample_function(this: *mut Self, f: Option<unsafe fn(*mut rt::c_void, i32)>) {
        (*this).add_histogram_sample_function = f;
    }

    /// Lookup the location of a counter by name.  If the lookup
    /// is successful, returns a non-nullptr pointer for writing the
    /// value of the counter.  Each thread calling this function
    /// may receive a different location to store it's counter.
    /// The return value must not be cached and reused across
    /// threads, although a single thread is free to cache it.
    #[inline]
    pub unsafe fn find_location(this: *mut Self, name: *const i8) -> *mut i32 {
        if !(*this).lookup_function.is_some() {
            return std::ptr::null_mut::<i32>();
        }
        rt::known((*this).lookup_function)(name)
    }

    /// Create a histogram by name. If the create is successful,
    /// returns a non-nullptr pointer for use with add_histogram_sample
    /// function. min and max define the expected minimum and maximum
    /// sample values. buckets is the maximum number of buckets
    /// that the samples will be grouped into.
    #[inline]
    pub unsafe fn create_histogram(
        this: *mut Self,
        name: *const i8,
        min: i32,
        max: i32,
        buckets: usize,
    ) -> *mut rt::c_void {
        if !(*this).create_histogram_function.is_some() {
            return std::ptr::null_mut::<rt::c_void>();
        }
        rt::known((*this).create_histogram_function)(name, min, max, buckets)
    }

    /// Add a sample to a histogram created with the create_histogram
    /// function.
    #[inline]
    pub unsafe fn add_histogram_sample(this: *mut Self, histogram: *mut rt::c_void, sample: i32) {
        if !(*this).add_histogram_sample_function.is_some() {
            return;
        }
        rt::known((*this).add_histogram_sample_function)(histogram, sample);
    }
}

/// StatsCounters are dynamically created values which can be tracked in the
/// StatsTable. They are designed to be lightweight to create and easy to use.
///
/// Internally, a counter represents a value in a row of a StatsTable.
/// The row has a 32bit value for each process/thread in the table and also
/// a name (stored in the table metadata). Since the storage location can be
/// thread-specific, this class cannot be shared across threads.
/// This class is thread-safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCounter {
    pub counters: *mut Counters,
    pub name: *const i8,
    /// A pointer to an atomic, set atomically in {get_ptr}.
    pub ptr: AtomicPtr<*mut AtomicI32>,
}

impl StatsCounter {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            counters: std::ptr::null_mut::<Counters>(),
            name: std::ptr::null::<i8>(),
            ptr: AtomicPtr::<*mut AtomicI32>::from_d(std::ptr::null_mut::<AtomicI32>()),
        }
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, value: i32) {
        AtomicBaseI32::store(&raw mut (*Self::get_ptr(this)).base.base, value, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> i32 {
        AtomicBaseI32::load(&raw const (*Self::get_ptr(this)).base.base, MEMORY_ORDER_SEQ_CST)
    }

    #[inline]
    pub unsafe fn increment(this: *mut Self, value: i32) {
        AtomicBaseTrue::<i32>::fetch_add(Self::get_ptr(this) as *mut AtomicBaseTrue<i32>, value, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn decrement(this: *mut Self, value: i32) {
        AtomicBaseTrue::<i32>::fetch_sub(Self::get_ptr(this) as *mut AtomicBaseTrue<i32>, value, MEMORY_ORDER_RELAXED);
    }

    /// Get the internal pointer to the counter. This is used
    /// by the code generator to emit code that manipulates a
    /// given counter without calling the runtime system.
    #[inline]
    pub unsafe fn get_internal_pointer(this: *mut Self) -> *mut AtomicI32 { Self::get_ptr(this) }

    #[inline]
    pub unsafe fn initialize(this: *mut Self, name: *const i8, counters: *mut Counters) {
        // Counter names always start with "c:V8.".
        (*this).counters = counters;
        (*this).name = name;
    }

    /// Reset the cached internal pointer.
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        AtomicBaseI32AtomicPtr::store(
            &raw mut (*this).ptr.base,
            std::ptr::null_mut::<AtomicI32>(),
            MEMORY_ORDER_RELAXED,
        );
    }

    /// Returns the cached address of this counter location.
    #[inline]
    pub unsafe fn get_ptr(this: *mut Self) -> *mut AtomicI32 {
        let ptr = AtomicBaseI32AtomicPtr::load(&raw const (*this).ptr.base, MEMORY_ORDER_ACQUIRE);
        if !ptr.is_null() {
            return ptr;
        }
        Self::setup_ptr_from_stats_table(this)
    }
}

/// A Histogram represents a dynamically created histogram in the
/// StatsTable.  Note: This class is thread safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Histogram {
    pub name: *const i8,
    pub min: i32,
    pub max: i32,
    pub num_buckets: i32,
    pub histogram: AtomicPtr<*mut rt::c_void>,
    pub counters: *mut Counters,
    pub mutex: Mutex,
}

impl Histogram {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutex::destroy(&raw mut (*this).mutex); }

    /// Returns true if this histogram is enabled.
    #[inline]
    pub unsafe fn enabled(this: *mut Self) -> bool {
        !AtomicBaseVoid_2::to_void_ptr(&raw const (*this).histogram.base).is_null()
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { (*this).name }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).histogram = AtomicPtr::<*mut rt::c_void>::new();
        Mutex::construct(&raw mut (*this).mutex);
    }

    #[inline]
    pub unsafe fn initialize(
        this: *mut Self,
        name: *const i8,
        min: i32,
        max: i32,
        num_buckets: i32,
        counters: *mut Counters,
    ) {
        (*this).name = name;
        (*this).min = min;
        (*this).max = max;
        (*this).num_buckets = num_buckets;
        AtomicPtr::<*mut rt::c_void>::assign(&raw mut (*this).histogram, std::ptr::null_mut::<rt::c_void>());
        (*this).counters = counters;
    }

    #[inline]
    pub unsafe fn counters(this: *const Self) -> *mut Counters { (*this).counters }

    /// Reset the cached internal pointer to nullptr; the histogram will be
    /// created lazily, the first time it is needed.
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        AtomicPtr::<*mut rt::c_void>::assign(&raw mut (*this).histogram, std::ptr::null_mut::<rt::c_void>());
    }

    /// Lazily create the histogram, if it has not been created yet.
    #[inline]
    pub unsafe fn ensure_created(this: *mut Self, create_new: bool) {
        if create_new && AtomicBaseVoid_2::load(&raw const (*this).histogram.base, MEMORY_ORDER_ACQUIRE).is_null() {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
            if AtomicBaseVoid_2::load(&raw const (*this).histogram.base, MEMORY_ORDER_RELAXED).is_null() {
                AtomicBaseVoid_2::store(
                    &raw mut (*this).histogram.base,
                    Self::create_histogram(this),
                    MEMORY_ORDER_RELEASE,
                );
            }
        }
    }
}

// Dummy classes for better visiting.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PercentageHistogram {
    pub base: Histogram,
}

impl PercentageHistogram {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { Histogram::construct(this as *mut Histogram); }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Histogram::destroy(this as *mut Histogram); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LegacyMemoryHistogram {
    pub base: Histogram,
}

impl LegacyMemoryHistogram {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { Histogram::construct(this as *mut Histogram); }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Histogram::destroy(this as *mut Histogram); }
}

impl TimedHistogramResolution {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn timed_histogram_resolution(number: i32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TimedHistogramResolution {
    MILLISECOND,
    MICROSECOND,
}

/// A thread safe histogram timer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimedHistogram {
    pub base: Histogram,
    pub resolution: TimedHistogramResolution,
}

impl TimedHistogram {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Histogram::destroy(this as *mut Histogram); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) { Histogram::construct(this as *mut Histogram); }

    #[inline]
    pub unsafe fn initialize(
        this: *mut Self,
        name: *const i8,
        min: i32,
        max: i32,
        resolution: TimedHistogramResolution,
        num_buckets: i32,
        counters: *mut Counters,
    ) {
        Histogram::initialize(this as *mut Histogram, name, min, max, num_buckets, counters);
        (*this).resolution = resolution;
    }
}

/// For use with the NestedTimedHistogramScope. 'Nested' here means that scopes
/// may have nested lifetimes while still correctly accounting for time, e.g.:
///
/// void f() {
///   NestedTimedHistogramScope timer(...);
///   ...
///   f();  // Recursive call.
/// }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NestedTimedHistogram {
    pub base: TimedHistogram,
    pub current: *mut NestedTimedHistogramScope,
}

impl NestedTimedHistogram {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TimedHistogram::destroy(this as *mut TimedHistogram); }

    /// Note: public for testing purposes only.
    #[inline]
    pub unsafe fn construct_with_name(
        this: *mut Self,
        name: *const i8,
        min: i32,
        max: i32,
        resolution: TimedHistogramResolution,
        num_buckets: i32,
        counters: *mut Counters,
    ) {
        *this = rt::zeroed!(Self);
        Self::construct(this);
        TimedHistogram::initialize(this as *mut TimedHistogram, name, min, max, resolution, num_buckets, counters);
    }

    #[inline]
    pub unsafe fn enter(this: *mut Self, next: *mut NestedTimedHistogramScope) -> *mut NestedTimedHistogramScope {
        let previous = (*this).current;
        (*this).current = next;
        previous
    }

    #[inline]
    pub unsafe fn leave(this: *mut Self, previous: *mut NestedTimedHistogramScope) { (*this).current = previous; }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TimedHistogram::construct(this as *mut TimedHistogram);
        (*this).current = std::ptr::null_mut::<NestedTimedHistogramScope>();
    }
}

impl rt::Destroy for NestedTimedHistogram {
    #[inline(always)]
    unsafe fn destroy(this: *mut NestedTimedHistogram) { NestedTimedHistogram::destroy(this) }
}

/// A histogram timer that can aggregate events within a larger scope.
///
/// Intended use of this timer is to have an outer (aggregating) and an inner
/// (to be aggregated) scope, where the inner scope measure the time of events,
/// and all those inner scope measurements will be summed up by the outer scope.
/// An example use might be to aggregate the time spent in lazy compilation
/// while running a script.
///
/// Helpers:
/// - AggregatingHistogramTimerScope, the "outer" scope within which
///     times will be summed up.
/// - AggregatedHistogramTimerScope, the "inner" scope which defines the
///     events to be timed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatableHistogramTimer {
    pub base: Histogram,
    pub time: TimeDelta,
}

impl AggregatableHistogramTimer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Histogram::destroy(this as *mut Histogram); }

    /// Start/stop the "outer" scope.
    #[inline]
    pub unsafe fn start(this: *mut Self) { (*this).time = TimeDelta::new(); }

    #[inline]
    pub unsafe fn stop(this: *mut Self) {
        if !(*this).time.eq(TimeDelta::new()) {
            // Only add non-zero samples, since zero samples represent situations
            // where there were no aggregated samples added.
            Histogram::add_sample(this as *mut Histogram, TimeDelta::in_microseconds(&raw const (*this).time) as i32);
        }
    }

    /// Add a time value ("inner" scope).
    #[inline]
    pub unsafe fn add(this: *mut Self, other: TimeDelta) { TimeDelta::add_assign(&raw mut (*this).time, other); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Histogram::construct(this as *mut Histogram);
        (*this).time = TimeDelta::new();
    }
}

/// A helper class for use with AggregatableHistogramTimer. This is the
/// // outer-most timer scope used with an AggregatableHistogramTimer. It will
/// // aggregate the information from the inner AggregatedHistogramTimerScope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatingHistogramTimerScope {
    pub histogram: *mut AggregatableHistogramTimer,
}

impl AggregatingHistogramTimerScope {
    #[inline]
    pub unsafe fn new(histogram: *mut AggregatableHistogramTimer) -> Self {
        let this = Self { histogram };
        AggregatableHistogramTimer::start(this.histogram);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AggregatableHistogramTimer::stop((*this).histogram); }
}

impl rt::Destroy for AggregatingHistogramTimerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregatingHistogramTimerScope) { AggregatingHistogramTimerScope::destroy(this) }
}

/// A helper class for use with AggregatableHistogramTimer, the "inner" scope
/// // which defines the events to be timed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedHistogramTimerScope {
    pub timer: ElapsedTimer,
    pub histogram: *mut AggregatableHistogramTimer,
}

impl AggregatedHistogramTimerScope {
    #[inline]
    pub unsafe fn new(histogram: *mut AggregatableHistogramTimer) -> Self {
        let mut this = Self { timer: ElapsedTimer::new(), histogram };
        ElapsedTimer::start(&raw mut this.timer);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AggregatableHistogramTimer::add((*this).histogram, ElapsedTimer::elapsed(&raw const (*this).timer));
    }
}

impl rt::Destroy for AggregatedHistogramTimerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregatedHistogramTimerScope) { AggregatedHistogramTimerScope::destroy(this) }
}

/// This file contains all the v8 counters that are in use.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Counters {
    pub base: enable_shared_from_this<Counters>,
    pub code_cache_reject_reason: Histogram,
    pub incremental_marking_reason: Histogram,
    pub incremental_marking_sum: Histogram,
    pub mark_compact_reason: Histogram,
    pub gc_finalize_clear: Histogram,
    pub gc_finalize_epilogue: Histogram,
    pub gc_finalize_evacuate: Histogram,
    pub gc_finalize_finish: Histogram,
    pub gc_finalize_mark: Histogram,
    pub gc_finalize_prologue: Histogram,
    pub gc_finalize_sweep: Histogram,
    pub gc_scavenger_scavenge_main: Histogram,
    pub gc_scavenger_scavenge_roots: Histogram,
    pub wasm_functions_per_asm_module: Histogram,
    pub wasm_functions_per_wasm_module: Histogram,
    pub array_buffer_big_allocations: Histogram,
    pub array_buffer_new_size_failures: Histogram,
    pub wasm_wasm_huge_function_size_bytes: Histogram,
    pub wasm_wasm_module_size_bytes: Histogram,
    pub wasm_compile_huge_function_peak_memory_bytes: Histogram,
    pub asm_module_size_bytes: Histogram,
    pub compile_script_cache_behaviour: Histogram,
    pub wasm_memory_allocation_result: Histogram,
    pub wasm_module_code_size_mb: Histogram,
    pub wasm_module_code_size_kb: Histogram,
    pub wasm_module_metadata_size_kb: Histogram,
    pub wasm_engine_metadata_size_kb: Histogram,
    pub wasm_module_freed_code_size_percent: Histogram,
    pub wasm_module_num_triggered_code_gcs: Histogram,
    pub wasm_module_num_code_spaces: Histogram,
    pub wasm_deopts_executed: Histogram,
    pub wasm_deopts_per_function: Histogram,
    pub wasm_revec_conversion_percent: Histogram,
    pub wasm_modules_per_isolate: Histogram,
    pub wasm_modules_per_engine: Histogram,
    pub liftoff_bailout_reasons: Histogram,
    pub wasm_memory_protection_keys_support: Histogram,
    pub wasm_avx2_support: Histogram,
    pub turbofan_ticks: Histogram,
    pub regexp_backtracks: Histogram,
    pub wasm_cache_count: Histogram,
    pub external_pointers_count: Histogram,
    pub trusted_pointers_count: Histogram,
    pub cppheap_pointers_count: Histogram,
    pub js_dispatch_table_entries_count: Histogram,
    pub external_pointer_table_compaction_outcome: Histogram,
    pub wasm_compilation_method: Histogram,
    pub esm_modules_per_page: Histogram,
    pub esm_import_graph_depth: Histogram,
    pub gc_incremental_marking: NestedTimedHistogram,
    pub gc_incremental_marking_start: NestedTimedHistogram,
    pub gc_minor_incremental_marking_start: NestedTimedHistogram,
    pub gc_low_memory_notification: NestedTimedHistogram,
    pub collect_source_positions: NestedTimedHistogram,
    pub compile: NestedTimedHistogram,
    pub compile_eval: NestedTimedHistogram,
    pub compile_serialize: NestedTimedHistogram,
    pub compile_deserialize: NestedTimedHistogram,
    pub compile_deserialize_module: NestedTimedHistogram,
    pub compile_deserialize_classic: NestedTimedHistogram,
    pub compile_deserialize_main_thread: NestedTimedHistogram,
    pub compile_deserialize_main_thread_module: NestedTimedHistogram,
    pub compile_deserialize_main_thread_classic: NestedTimedHistogram,
    pub snapshot_decompress: NestedTimedHistogram,
    pub snapshot_deserialize_rospace: NestedTimedHistogram,
    pub snapshot_deserialize_isolate: NestedTimedHistogram,
    pub snapshot_deserialize_context: NestedTimedHistogram,
    pub compile_script: NestedTimedHistogram,
    pub compile_script_module: NestedTimedHistogram,
    pub compile_script_classic: NestedTimedHistogram,
    pub compile_script_main_thread: NestedTimedHistogram,
    pub compile_script_main_thread_module: NestedTimedHistogram,
    pub compile_script_main_thread_classic: NestedTimedHistogram,
    pub execute: NestedTimedHistogram,
    pub gc_finalize_incremental_regular: TimedHistogram,
    pub gc_finalize_incremental_regular_foreground: TimedHistogram,
    pub gc_finalize_incremental_regular_background: TimedHistogram,
    pub gc_finalize_incremental_memory_reducing: TimedHistogram,
    pub gc_finalize_incremental_memory_reducing_foreground: TimedHistogram,
    pub gc_finalize_incremental_memory_reducing_background: TimedHistogram,
    pub gc_finalize_incremental_memory_measure: TimedHistogram,
    pub gc_finalize_incremental_memory_measure_foreground: TimedHistogram,
    pub gc_finalize_incremental_memory_measure_background: TimedHistogram,
    pub gc_finalize_non_incremental_regular: TimedHistogram,
    pub gc_finalize_non_incremental_regular_foreground: TimedHistogram,
    pub gc_finalize_non_incremental_regular_background: TimedHistogram,
    pub gc_finalize_non_incremental_memory_reducing: TimedHistogram,
    pub gc_finalize_non_incremental_memory_reducing_foreground: TimedHistogram,
    pub gc_finalize_non_incremental_memory_reducing_background: TimedHistogram,
    pub gc_finalize_non_incremental_memory_measure: TimedHistogram,
    pub gc_finalize_non_incremental_memory_measure_foreground: TimedHistogram,
    pub gc_finalize_non_incremental_memory_measure_background: TimedHistogram,
    pub measure_memory_delay_ms: TimedHistogram,
    pub gc_time_to_global_safepoint: TimedHistogram,
    pub gc_time_to_safepoint: TimedHistogram,
    pub gc_time_to_collection_on_background: TimedHistogram,
    pub maglev_optimize_prepare: TimedHistogram,
    pub maglev_optimize_execute: TimedHistogram,
    pub maglev_optimize_finalize: TimedHistogram,
    pub maglev_optimize_total_time: TimedHistogram,
    pub turbofan_optimize_prepare: TimedHistogram,
    pub turbofan_optimize_execute: TimedHistogram,
    pub turbofan_optimize_finalize: TimedHistogram,
    pub turbofan_optimize_total_foreground: TimedHistogram,
    pub turbofan_optimize_total_background: TimedHistogram,
    pub turbofan_optimize_total_time: TimedHistogram,
    pub turbofan_optimize_non_concurrent_total_time: TimedHistogram,
    pub turbofan_optimize_concurrent_total_time: TimedHistogram,
    pub turbofan_osr_prepare: TimedHistogram,
    pub turbofan_osr_execute: TimedHistogram,
    pub turbofan_osr_finalize: TimedHistogram,
    pub turbofan_osr_total_time: TimedHistogram,
    pub wasm_compile_asm_module_time: TimedHistogram,
    pub wasm_compile_wasm_module_time: TimedHistogram,
    pub wasm_async_compile_wasm_module_time: TimedHistogram,
    pub wasm_streaming_compile_wasm_module_time: TimedHistogram,
    pub wasm_streaming_finish_wasm_module_time: TimedHistogram,
    pub wasm_compile_asm_function_time: TimedHistogram,
    pub wasm_compile_wasm_function_time: TimedHistogram,
    pub wasm_compile_huge_function_time: TimedHistogram,
    pub wasm_instantiate_wasm_module_time: TimedHistogram,
    pub wasm_instantiate_asm_module_time: TimedHistogram,
    pub wasm_lazy_compile_time: TimedHistogram,
    pub compile_script_with_produce_cache: TimedHistogram,
    pub compile_script_with_isolate_cache_hit: TimedHistogram,
    pub compile_script_with_consume_cache: TimedHistogram,
    pub compile_script_consume_failed: TimedHistogram,
    pub compile_script_no_cache_other: TimedHistogram,
    pub compile_script_no_cache_because_inline_script: TimedHistogram,
    pub compile_script_no_cache_because_script_too_small: TimedHistogram,
    pub compile_script_no_cache_because_cache_too_cold: TimedHistogram,
    pub compile_script_streaming_finalization: TimedHistogram,
    pub compile_script_on_background: TimedHistogram,
    pub compile_script_on_background_module: TimedHistogram,
    pub compile_script_on_background_classic: TimedHistogram,
    pub compile_function_on_background: TimedHistogram,
    pub deserialize_script_on_background: TimedHistogram,
    pub deserialize_script_on_background_module: TimedHistogram,
    pub deserialize_script_on_background_classic: TimedHistogram,
    pub compile_lazy: AggregatableHistogramTimer,
    pub external_fragmentation_total: PercentageHistogram,
    pub heap_sample_total_committed: LegacyMemoryHistogram,
    pub heap_sample_total_used: LegacyMemoryHistogram,
    pub global_handles: StatsCounter,
    pub alive_after_last_gc: StatsCounter,
    pub compilation_cache_hits: StatsCounter,
    pub compilation_cache_misses: StatsCounter,
    pub compilation_cache_partial_hits: StatsCounter,
    pub deopts: StatsCounter,
    pub utility_deopts: StatsCounter,
    pub objs_since_last_young: StatsCounter,
    pub objs_since_last_full: StatsCounter,
    pub gc_compactor_caused_by_request: StatsCounter,
    pub gc_compactor_caused_by_promoted_data: StatsCounter,
    pub gc_compactor_caused_by_oldspace_exhaustion: StatsCounter,
    pub enum_cache_hits: StatsCounter,
    pub enum_cache_misses: StatsCounter,
    pub maps_created: StatsCounter,
    pub megamorphic_stub_cache_updates: StatsCounter,
    pub regexp_entry_runtime: StatsCounter,
    pub stack_interrupts: StatsCounter,
    pub new_space_bytes_available: StatsCounter,
    pub new_space_bytes_committed: StatsCounter,
    pub new_space_bytes_used: StatsCounter,
    pub old_space_bytes_available: StatsCounter,
    pub old_space_bytes_committed: StatsCounter,
    pub old_space_bytes_used: StatsCounter,
    pub code_space_bytes_available: StatsCounter,
    pub code_space_bytes_committed: StatsCounter,
    pub code_space_bytes_used: StatsCounter,
    pub map_space_bytes_available: StatsCounter,
    pub map_space_bytes_committed: StatsCounter,
    pub map_space_bytes_used: StatsCounter,
    pub lo_space_bytes_available: StatsCounter,
    pub lo_space_bytes_committed: StatsCounter,
    pub lo_space_bytes_used: StatsCounter,
    pub wasm_generated_code_size: StatsCounter,
    pub wasm_reloc_size: StatsCounter,
    pub wasm_deopt_data_size: StatsCounter,
    pub wasm_lazily_compiled_functions: StatsCounter,
    pub wasm_compiled_export_wrapper: StatsCounter,
    pub write_barriers: StatsCounter,
    pub regexp_entry_native: StatsCounter,
    pub megamorphic_stub_cache_probes: StatsCounter,
    pub megamorphic_stub_cache_misses: StatsCounter,
    pub number_string_cache_smi_probes: StatsCounter,
    pub number_string_cache_smi_misses: StatsCounter,
    pub number_string_cache_double_probes: StatsCounter,
    pub number_string_cache_double_misses: StatsCounter,
    pub isolate: *mut Isolate,
    pub stats_table: StatsTable,
}

impl Counters {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LegacyMemoryHistogram::destroy(&raw mut (*this).heap_sample_total_used);
        LegacyMemoryHistogram::destroy(&raw mut (*this).heap_sample_total_committed);
        PercentageHistogram::destroy(&raw mut (*this).external_fragmentation_total);
        AggregatableHistogramTimer::destroy(&raw mut (*this).compile_lazy);
        TimedHistogram::destroy(&raw mut (*this).deserialize_script_on_background_classic);
        TimedHistogram::destroy(&raw mut (*this).deserialize_script_on_background_module);
        TimedHistogram::destroy(&raw mut (*this).deserialize_script_on_background);
        TimedHistogram::destroy(&raw mut (*this).compile_function_on_background);
        TimedHistogram::destroy(&raw mut (*this).compile_script_on_background_classic);
        TimedHistogram::destroy(&raw mut (*this).compile_script_on_background_module);
        TimedHistogram::destroy(&raw mut (*this).compile_script_on_background);
        TimedHistogram::destroy(&raw mut (*this).compile_script_streaming_finalization);
        TimedHistogram::destroy(&raw mut (*this).compile_script_no_cache_because_cache_too_cold);
        TimedHistogram::destroy(&raw mut (*this).compile_script_no_cache_because_script_too_small);
        TimedHistogram::destroy(&raw mut (*this).compile_script_no_cache_because_inline_script);
        TimedHistogram::destroy(&raw mut (*this).compile_script_no_cache_other);
        TimedHistogram::destroy(&raw mut (*this).compile_script_consume_failed);
        TimedHistogram::destroy(&raw mut (*this).compile_script_with_consume_cache);
        TimedHistogram::destroy(&raw mut (*this).compile_script_with_isolate_cache_hit);
        TimedHistogram::destroy(&raw mut (*this).compile_script_with_produce_cache);
        TimedHistogram::destroy(&raw mut (*this).wasm_lazy_compile_time);
        TimedHistogram::destroy(&raw mut (*this).wasm_instantiate_asm_module_time);
        TimedHistogram::destroy(&raw mut (*this).wasm_instantiate_wasm_module_time);
        TimedHistogram::destroy(&raw mut (*this).wasm_compile_huge_function_time);
        TimedHistogram::destroy(&raw mut (*this).wasm_compile_wasm_function_time);
        TimedHistogram::destroy(&raw mut (*this).wasm_compile_asm_function_time);
        TimedHistogram::destroy(&raw mut (*this).wasm_streaming_finish_wasm_module_time);
        TimedHistogram::destroy(&raw mut (*this).wasm_streaming_compile_wasm_module_time);
        TimedHistogram::destroy(&raw mut (*this).wasm_async_compile_wasm_module_time);
        TimedHistogram::destroy(&raw mut (*this).wasm_compile_wasm_module_time);
        TimedHistogram::destroy(&raw mut (*this).wasm_compile_asm_module_time);
        TimedHistogram::destroy(&raw mut (*this).turbofan_osr_total_time);
        TimedHistogram::destroy(&raw mut (*this).turbofan_osr_finalize);
        TimedHistogram::destroy(&raw mut (*this).turbofan_osr_execute);
        TimedHistogram::destroy(&raw mut (*this).turbofan_osr_prepare);
        TimedHistogram::destroy(&raw mut (*this).turbofan_optimize_concurrent_total_time);
        TimedHistogram::destroy(&raw mut (*this).turbofan_optimize_non_concurrent_total_time);
        TimedHistogram::destroy(&raw mut (*this).turbofan_optimize_total_time);
        TimedHistogram::destroy(&raw mut (*this).turbofan_optimize_total_background);
        TimedHistogram::destroy(&raw mut (*this).turbofan_optimize_total_foreground);
        TimedHistogram::destroy(&raw mut (*this).turbofan_optimize_finalize);
        TimedHistogram::destroy(&raw mut (*this).turbofan_optimize_execute);
        TimedHistogram::destroy(&raw mut (*this).turbofan_optimize_prepare);
        TimedHistogram::destroy(&raw mut (*this).maglev_optimize_total_time);
        TimedHistogram::destroy(&raw mut (*this).maglev_optimize_finalize);
        TimedHistogram::destroy(&raw mut (*this).maglev_optimize_execute);
        TimedHistogram::destroy(&raw mut (*this).maglev_optimize_prepare);
        TimedHistogram::destroy(&raw mut (*this).gc_time_to_collection_on_background);
        TimedHistogram::destroy(&raw mut (*this).gc_time_to_safepoint);
        TimedHistogram::destroy(&raw mut (*this).gc_time_to_global_safepoint);
        TimedHistogram::destroy(&raw mut (*this).measure_memory_delay_ms);
        TimedHistogram::destroy(&raw mut (*this).gc_finalize_non_incremental_memory_measure_background);
        TimedHistogram::destroy(&raw mut (*this).gc_finalize_non_incremental_memory_measure_foreground);
        TimedHistogram::destroy(&raw mut (*this).gc_finalize_non_incremental_memory_measure);
        TimedHistogram::destroy(&raw mut (*this).gc_finalize_non_incremental_memory_reducing_background);
        TimedHistogram::destroy(&raw mut (*this).gc_finalize_non_incremental_memory_reducing_foreground);
        TimedHistogram::destroy(&raw mut (*this).gc_finalize_non_incremental_memory_reducing);
        TimedHistogram::destroy(&raw mut (*this).gc_finalize_non_incremental_regular_background);
        TimedHistogram::destroy(&raw mut (*this).gc_finalize_non_incremental_regular_foreground);
        TimedHistogram::destroy(&raw mut (*this).gc_finalize_non_incremental_regular);
        TimedHistogram::destroy(&raw mut (*this).gc_finalize_incremental_memory_measure_background);
        TimedHistogram::destroy(&raw mut (*this).gc_finalize_incremental_memory_measure_foreground);
        TimedHistogram::destroy(&raw mut (*this).gc_finalize_incremental_memory_measure);
        TimedHistogram::destroy(&raw mut (*this).gc_finalize_incremental_memory_reducing_background);
        TimedHistogram::destroy(&raw mut (*this).gc_finalize_incremental_memory_reducing_foreground);
        TimedHistogram::destroy(&raw mut (*this).gc_finalize_incremental_memory_reducing);
        TimedHistogram::destroy(&raw mut (*this).gc_finalize_incremental_regular_background);
        TimedHistogram::destroy(&raw mut (*this).gc_finalize_incremental_regular_foreground);
        TimedHistogram::destroy(&raw mut (*this).gc_finalize_incremental_regular);
        NestedTimedHistogram::destroy(&raw mut (*this).execute);
        NestedTimedHistogram::destroy(&raw mut (*this).compile_script_main_thread_classic);
        NestedTimedHistogram::destroy(&raw mut (*this).compile_script_main_thread_module);
        NestedTimedHistogram::destroy(&raw mut (*this).compile_script_main_thread);
        NestedTimedHistogram::destroy(&raw mut (*this).compile_script_classic);
        NestedTimedHistogram::destroy(&raw mut (*this).compile_script_module);
        NestedTimedHistogram::destroy(&raw mut (*this).compile_script);
        NestedTimedHistogram::destroy(&raw mut (*this).snapshot_deserialize_context);
        NestedTimedHistogram::destroy(&raw mut (*this).snapshot_deserialize_isolate);
        NestedTimedHistogram::destroy(&raw mut (*this).snapshot_deserialize_rospace);
        NestedTimedHistogram::destroy(&raw mut (*this).snapshot_decompress);
        NestedTimedHistogram::destroy(&raw mut (*this).compile_deserialize_main_thread_classic);
        NestedTimedHistogram::destroy(&raw mut (*this).compile_deserialize_main_thread_module);
        NestedTimedHistogram::destroy(&raw mut (*this).compile_deserialize_main_thread);
        NestedTimedHistogram::destroy(&raw mut (*this).compile_deserialize_classic);
        NestedTimedHistogram::destroy(&raw mut (*this).compile_deserialize_module);
        NestedTimedHistogram::destroy(&raw mut (*this).compile_deserialize);
        NestedTimedHistogram::destroy(&raw mut (*this).compile_serialize);
        NestedTimedHistogram::destroy(&raw mut (*this).compile_eval);
        NestedTimedHistogram::destroy(&raw mut (*this).compile);
        NestedTimedHistogram::destroy(&raw mut (*this).collect_source_positions);
        NestedTimedHistogram::destroy(&raw mut (*this).gc_low_memory_notification);
        NestedTimedHistogram::destroy(&raw mut (*this).gc_minor_incremental_marking_start);
        NestedTimedHistogram::destroy(&raw mut (*this).gc_incremental_marking_start);
        NestedTimedHistogram::destroy(&raw mut (*this).gc_incremental_marking);
        Histogram::destroy(&raw mut (*this).esm_import_graph_depth);
        Histogram::destroy(&raw mut (*this).esm_modules_per_page);
        Histogram::destroy(&raw mut (*this).wasm_compilation_method);
        Histogram::destroy(&raw mut (*this).external_pointer_table_compaction_outcome);
        Histogram::destroy(&raw mut (*this).js_dispatch_table_entries_count);
        Histogram::destroy(&raw mut (*this).cppheap_pointers_count);
        Histogram::destroy(&raw mut (*this).trusted_pointers_count);
        Histogram::destroy(&raw mut (*this).external_pointers_count);
        Histogram::destroy(&raw mut (*this).wasm_cache_count);
        Histogram::destroy(&raw mut (*this).regexp_backtracks);
        Histogram::destroy(&raw mut (*this).turbofan_ticks);
        Histogram::destroy(&raw mut (*this).wasm_avx2_support);
        Histogram::destroy(&raw mut (*this).wasm_memory_protection_keys_support);
        Histogram::destroy(&raw mut (*this).liftoff_bailout_reasons);
        Histogram::destroy(&raw mut (*this).wasm_modules_per_engine);
        Histogram::destroy(&raw mut (*this).wasm_modules_per_isolate);
        Histogram::destroy(&raw mut (*this).wasm_revec_conversion_percent);
        Histogram::destroy(&raw mut (*this).wasm_deopts_per_function);
        Histogram::destroy(&raw mut (*this).wasm_deopts_executed);
        Histogram::destroy(&raw mut (*this).wasm_module_num_code_spaces);
        Histogram::destroy(&raw mut (*this).wasm_module_num_triggered_code_gcs);
        Histogram::destroy(&raw mut (*this).wasm_module_freed_code_size_percent);
        Histogram::destroy(&raw mut (*this).wasm_engine_metadata_size_kb);
        Histogram::destroy(&raw mut (*this).wasm_module_metadata_size_kb);
        Histogram::destroy(&raw mut (*this).wasm_module_code_size_kb);
        Histogram::destroy(&raw mut (*this).wasm_module_code_size_mb);
        Histogram::destroy(&raw mut (*this).wasm_memory_allocation_result);
        Histogram::destroy(&raw mut (*this).compile_script_cache_behaviour);
        Histogram::destroy(&raw mut (*this).asm_module_size_bytes);
        Histogram::destroy(&raw mut (*this).wasm_compile_huge_function_peak_memory_bytes);
        Histogram::destroy(&raw mut (*this).wasm_wasm_module_size_bytes);
        Histogram::destroy(&raw mut (*this).wasm_wasm_huge_function_size_bytes);
        Histogram::destroy(&raw mut (*this).array_buffer_new_size_failures);
        Histogram::destroy(&raw mut (*this).array_buffer_big_allocations);
        Histogram::destroy(&raw mut (*this).wasm_functions_per_wasm_module);
        Histogram::destroy(&raw mut (*this).wasm_functions_per_asm_module);
        Histogram::destroy(&raw mut (*this).gc_scavenger_scavenge_roots);
        Histogram::destroy(&raw mut (*this).gc_scavenger_scavenge_main);
        Histogram::destroy(&raw mut (*this).gc_finalize_sweep);
        Histogram::destroy(&raw mut (*this).gc_finalize_prologue);
        Histogram::destroy(&raw mut (*this).gc_finalize_mark);
        Histogram::destroy(&raw mut (*this).gc_finalize_finish);
        Histogram::destroy(&raw mut (*this).gc_finalize_evacuate);
        Histogram::destroy(&raw mut (*this).gc_finalize_epilogue);
        Histogram::destroy(&raw mut (*this).gc_finalize_clear);
        Histogram::destroy(&raw mut (*this).mark_compact_reason);
        Histogram::destroy(&raw mut (*this).incremental_marking_sum);
        Histogram::destroy(&raw mut (*this).incremental_marking_reason);
        Histogram::destroy(&raw mut (*this).code_cache_reject_reason);
        enable_shared_from_this::<Self>::destroy(this as *mut enable_shared_from_this<Self>);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for Counters {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Counters::destroy(this) }
}

impl Counters {
    /// Register an application-defined function to add a sample
    /// to a histogram. Will be used in all subsequent sample additions.
    /// Note: Must be called on the main thread.
    #[inline]
    pub unsafe fn set_add_histogram_sample_function(this: *mut Self, f: Option<unsafe fn(*mut rt::c_void, i32)>) {
        StatsTable::set_add_histogram_sample_function(&raw mut (*this).stats_table, f);
    }

    #[inline]
    pub unsafe fn array_buffer_big_allocations(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).array_buffer_big_allocations, true);
        &raw mut (*this).array_buffer_big_allocations
    }

    #[inline]
    pub unsafe fn array_buffer_new_size_failures(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).array_buffer_new_size_failures, true);
        &raw mut (*this).array_buffer_new_size_failures
    }

    #[inline]
    pub unsafe fn code_cache_reject_reason(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).code_cache_reject_reason, true);
        &raw mut (*this).code_cache_reject_reason
    }

    #[inline]
    pub unsafe fn compile_script_cache_behaviour(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).compile_script_cache_behaviour, true);
        &raw mut (*this).compile_script_cache_behaviour
    }

    #[inline]
    pub unsafe fn cppheap_pointers_count(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).cppheap_pointers_count, true);
        &raw mut (*this).cppheap_pointers_count
    }

    #[inline]
    pub unsafe fn esm_import_graph_depth(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).esm_import_graph_depth, true);
        &raw mut (*this).esm_import_graph_depth
    }

    #[inline]
    pub unsafe fn esm_modules_per_page(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).esm_modules_per_page, true);
        &raw mut (*this).esm_modules_per_page
    }

    #[inline]
    pub unsafe fn external_pointer_table_compaction_outcome(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).external_pointer_table_compaction_outcome, true);
        &raw mut (*this).external_pointer_table_compaction_outcome
    }

    #[inline]
    pub unsafe fn external_pointers_count(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).external_pointers_count, true);
        &raw mut (*this).external_pointers_count
    }

    #[inline]
    pub unsafe fn gc_finalize_clear(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_clear, true);
        &raw mut (*this).gc_finalize_clear
    }

    #[inline]
    pub unsafe fn gc_finalize_epilogue(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_epilogue, true);
        &raw mut (*this).gc_finalize_epilogue
    }

    #[inline]
    pub unsafe fn gc_finalize_evacuate(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_evacuate, true);
        &raw mut (*this).gc_finalize_evacuate
    }

    #[inline]
    pub unsafe fn gc_finalize_finish(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_finish, true);
        &raw mut (*this).gc_finalize_finish
    }

    #[inline]
    pub unsafe fn gc_finalize_mark(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_mark, true);
        &raw mut (*this).gc_finalize_mark
    }

    #[inline]
    pub unsafe fn gc_finalize_prologue(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_prologue, true);
        &raw mut (*this).gc_finalize_prologue
    }

    #[inline]
    pub unsafe fn gc_finalize_sweep(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_sweep, true);
        &raw mut (*this).gc_finalize_sweep
    }

    #[inline]
    pub unsafe fn gc_scavenger_scavenge_main(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).gc_scavenger_scavenge_main, true);
        &raw mut (*this).gc_scavenger_scavenge_main
    }

    #[inline]
    pub unsafe fn gc_scavenger_scavenge_roots(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).gc_scavenger_scavenge_roots, true);
        &raw mut (*this).gc_scavenger_scavenge_roots
    }

    #[inline]
    pub unsafe fn incremental_marking_reason(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).incremental_marking_reason, true);
        &raw mut (*this).incremental_marking_reason
    }

    #[inline]
    pub unsafe fn incremental_marking_sum(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).incremental_marking_sum, true);
        &raw mut (*this).incremental_marking_sum
    }

    #[inline]
    pub unsafe fn js_dispatch_table_entries_count(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).js_dispatch_table_entries_count, true);
        &raw mut (*this).js_dispatch_table_entries_count
    }

    #[inline]
    pub unsafe fn liftoff_bailout_reasons(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).liftoff_bailout_reasons, true);
        &raw mut (*this).liftoff_bailout_reasons
    }

    #[inline]
    pub unsafe fn mark_compact_reason(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).mark_compact_reason, true);
        &raw mut (*this).mark_compact_reason
    }

    #[inline]
    pub unsafe fn regexp_backtracks(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).regexp_backtracks, true);
        &raw mut (*this).regexp_backtracks
    }

    #[inline]
    pub unsafe fn trusted_pointers_count(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).trusted_pointers_count, true);
        &raw mut (*this).trusted_pointers_count
    }

    #[inline]
    pub unsafe fn turbofan_ticks(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).turbofan_ticks, true);
        &raw mut (*this).turbofan_ticks
    }

    #[inline]
    pub unsafe fn wasm_avx2_support(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).wasm_avx2_support, true);
        &raw mut (*this).wasm_avx2_support
    }

    #[inline]
    pub unsafe fn wasm_cache_count(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).wasm_cache_count, true);
        &raw mut (*this).wasm_cache_count
    }

    #[inline]
    pub unsafe fn wasm_compilation_method(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).wasm_compilation_method, true);
        &raw mut (*this).wasm_compilation_method
    }

    #[inline]
    pub unsafe fn wasm_compile_huge_function_peak_memory_bytes(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).wasm_compile_huge_function_peak_memory_bytes, true);
        &raw mut (*this).wasm_compile_huge_function_peak_memory_bytes
    }

    #[inline]
    pub unsafe fn wasm_deopts_executed(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).wasm_deopts_executed, true);
        &raw mut (*this).wasm_deopts_executed
    }

    #[inline]
    pub unsafe fn wasm_deopts_per_function(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).wasm_deopts_per_function, true);
        &raw mut (*this).wasm_deopts_per_function
    }

    #[inline]
    pub unsafe fn wasm_engine_metadata_size_kb(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).wasm_engine_metadata_size_kb, true);
        &raw mut (*this).wasm_engine_metadata_size_kb
    }

    #[inline]
    pub unsafe fn wasm_functions_per_wasm_module(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).wasm_functions_per_wasm_module, true);
        &raw mut (*this).wasm_functions_per_wasm_module
    }

    #[inline]
    pub unsafe fn wasm_memory_allocation_result(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).wasm_memory_allocation_result, true);
        &raw mut (*this).wasm_memory_allocation_result
    }

    #[inline]
    pub unsafe fn wasm_memory_protection_keys_support(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).wasm_memory_protection_keys_support, true);
        &raw mut (*this).wasm_memory_protection_keys_support
    }

    #[inline]
    pub unsafe fn wasm_module_code_size_kb(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).wasm_module_code_size_kb, true);
        &raw mut (*this).wasm_module_code_size_kb
    }

    #[inline]
    pub unsafe fn wasm_module_code_size_mb(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).wasm_module_code_size_mb, true);
        &raw mut (*this).wasm_module_code_size_mb
    }

    #[inline]
    pub unsafe fn wasm_module_freed_code_size_percent(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).wasm_module_freed_code_size_percent, true);
        &raw mut (*this).wasm_module_freed_code_size_percent
    }

    #[inline]
    pub unsafe fn wasm_module_metadata_size_kb(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).wasm_module_metadata_size_kb, true);
        &raw mut (*this).wasm_module_metadata_size_kb
    }

    #[inline]
    pub unsafe fn wasm_module_num_code_spaces(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).wasm_module_num_code_spaces, true);
        &raw mut (*this).wasm_module_num_code_spaces
    }

    #[inline]
    pub unsafe fn wasm_module_num_triggered_code_gcs(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).wasm_module_num_triggered_code_gcs, true);
        &raw mut (*this).wasm_module_num_triggered_code_gcs
    }

    #[inline]
    pub unsafe fn wasm_modules_per_engine(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).wasm_modules_per_engine, true);
        &raw mut (*this).wasm_modules_per_engine
    }

    #[inline]
    pub unsafe fn wasm_modules_per_isolate(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).wasm_modules_per_isolate, true);
        &raw mut (*this).wasm_modules_per_isolate
    }

    #[inline]
    pub unsafe fn wasm_revec_conversion_percent(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).wasm_revec_conversion_percent, true);
        &raw mut (*this).wasm_revec_conversion_percent
    }

    #[inline]
    pub unsafe fn wasm_wasm_huge_function_size_bytes(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).wasm_wasm_huge_function_size_bytes, true);
        &raw mut (*this).wasm_wasm_huge_function_size_bytes
    }

    #[inline]
    pub unsafe fn wasm_wasm_module_size_bytes(this: *mut Self) -> *mut Histogram {
        Histogram::ensure_created(&raw mut (*this).wasm_wasm_module_size_bytes, true);
        &raw mut (*this).wasm_wasm_module_size_bytes
    }

    #[inline]
    pub unsafe fn collect_source_positions(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).collect_source_positions.base.base, true);
        &raw mut (*this).collect_source_positions
    }

    #[inline]
    pub unsafe fn compile(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile.base.base, true);
        &raw mut (*this).compile
    }

    #[inline]
    pub unsafe fn compile_deserialize(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_deserialize.base.base, true);
        &raw mut (*this).compile_deserialize
    }

    #[inline]
    pub unsafe fn compile_deserialize_classic(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_deserialize_classic.base.base, true);
        &raw mut (*this).compile_deserialize_classic
    }

    #[inline]
    pub unsafe fn compile_deserialize_main_thread(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_deserialize_main_thread.base.base, true);
        &raw mut (*this).compile_deserialize_main_thread
    }

    #[inline]
    pub unsafe fn compile_deserialize_main_thread_classic(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_deserialize_main_thread_classic.base.base, true);
        &raw mut (*this).compile_deserialize_main_thread_classic
    }

    #[inline]
    pub unsafe fn compile_deserialize_main_thread_module(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_deserialize_main_thread_module.base.base, true);
        &raw mut (*this).compile_deserialize_main_thread_module
    }

    #[inline]
    pub unsafe fn compile_deserialize_module(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_deserialize_module.base.base, true);
        &raw mut (*this).compile_deserialize_module
    }

    #[inline]
    pub unsafe fn compile_eval(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_eval.base.base, true);
        &raw mut (*this).compile_eval
    }

    #[inline]
    pub unsafe fn compile_script(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_script.base.base, true);
        &raw mut (*this).compile_script
    }

    #[inline]
    pub unsafe fn compile_script_classic(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_script_classic.base.base, true);
        &raw mut (*this).compile_script_classic
    }

    #[inline]
    pub unsafe fn compile_script_main_thread(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_script_main_thread.base.base, true);
        &raw mut (*this).compile_script_main_thread
    }

    #[inline]
    pub unsafe fn compile_script_main_thread_classic(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_script_main_thread_classic.base.base, true);
        &raw mut (*this).compile_script_main_thread_classic
    }

    #[inline]
    pub unsafe fn compile_script_main_thread_module(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_script_main_thread_module.base.base, true);
        &raw mut (*this).compile_script_main_thread_module
    }

    #[inline]
    pub unsafe fn compile_script_module(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_script_module.base.base, true);
        &raw mut (*this).compile_script_module
    }

    #[inline]
    pub unsafe fn compile_serialize(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_serialize.base.base, true);
        &raw mut (*this).compile_serialize
    }

    #[inline]
    pub unsafe fn gc_incremental_marking(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_incremental_marking.base.base, true);
        &raw mut (*this).gc_incremental_marking
    }

    #[inline]
    pub unsafe fn gc_incremental_marking_start(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_incremental_marking_start.base.base, true);
        &raw mut (*this).gc_incremental_marking_start
    }

    #[inline]
    pub unsafe fn gc_low_memory_notification(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_low_memory_notification.base.base, true);
        &raw mut (*this).gc_low_memory_notification
    }

    #[inline]
    pub unsafe fn gc_minor_incremental_marking_start(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_minor_incremental_marking_start.base.base, true);
        &raw mut (*this).gc_minor_incremental_marking_start
    }

    #[inline]
    pub unsafe fn snapshot_deserialize_context(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).snapshot_deserialize_context.base.base, true);
        &raw mut (*this).snapshot_deserialize_context
    }

    #[inline]
    pub unsafe fn snapshot_deserialize_isolate(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).snapshot_deserialize_isolate.base.base, true);
        &raw mut (*this).snapshot_deserialize_isolate
    }

    #[inline]
    pub unsafe fn snapshot_deserialize_rospace(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).snapshot_deserialize_rospace.base.base, true);
        &raw mut (*this).snapshot_deserialize_rospace
    }

    #[inline]
    pub unsafe fn execute(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::ensure_created(&raw mut (*this).execute.base.base, (*V8_FLAGS.p()).slow_histograms.to_bool());
        &raw mut (*this).execute
    }

    #[inline]
    pub unsafe fn compile_function_on_background(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_function_on_background.base, true);
        &raw mut (*this).compile_function_on_background
    }

    #[inline]
    pub unsafe fn compile_script_consume_failed(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_script_consume_failed.base, true);
        &raw mut (*this).compile_script_consume_failed
    }

    #[inline]
    pub unsafe fn compile_script_no_cache_because_cache_too_cold(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_script_no_cache_because_cache_too_cold.base, true);
        &raw mut (*this).compile_script_no_cache_because_cache_too_cold
    }

    #[inline]
    pub unsafe fn compile_script_no_cache_because_inline_script(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_script_no_cache_because_inline_script.base, true);
        &raw mut (*this).compile_script_no_cache_because_inline_script
    }

    #[inline]
    pub unsafe fn compile_script_no_cache_because_script_too_small(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_script_no_cache_because_script_too_small.base, true);
        &raw mut (*this).compile_script_no_cache_because_script_too_small
    }

    #[inline]
    pub unsafe fn compile_script_no_cache_other(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_script_no_cache_other.base, true);
        &raw mut (*this).compile_script_no_cache_other
    }

    #[inline]
    pub unsafe fn compile_script_on_background(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_script_on_background.base, true);
        &raw mut (*this).compile_script_on_background
    }

    #[inline]
    pub unsafe fn compile_script_on_background_classic(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_script_on_background_classic.base, true);
        &raw mut (*this).compile_script_on_background_classic
    }

    #[inline]
    pub unsafe fn compile_script_on_background_module(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_script_on_background_module.base, true);
        &raw mut (*this).compile_script_on_background_module
    }

    #[inline]
    pub unsafe fn compile_script_streaming_finalization(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_script_streaming_finalization.base, true);
        &raw mut (*this).compile_script_streaming_finalization
    }

    #[inline]
    pub unsafe fn compile_script_with_consume_cache(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_script_with_consume_cache.base, true);
        &raw mut (*this).compile_script_with_consume_cache
    }

    #[inline]
    pub unsafe fn compile_script_with_isolate_cache_hit(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_script_with_isolate_cache_hit.base, true);
        &raw mut (*this).compile_script_with_isolate_cache_hit
    }

    #[inline]
    pub unsafe fn compile_script_with_produce_cache(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).compile_script_with_produce_cache.base, true);
        &raw mut (*this).compile_script_with_produce_cache
    }

    #[inline]
    pub unsafe fn deserialize_script_on_background(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).deserialize_script_on_background.base, true);
        &raw mut (*this).deserialize_script_on_background
    }

    #[inline]
    pub unsafe fn deserialize_script_on_background_classic(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).deserialize_script_on_background_classic.base, true);
        &raw mut (*this).deserialize_script_on_background_classic
    }

    #[inline]
    pub unsafe fn deserialize_script_on_background_module(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).deserialize_script_on_background_module.base, true);
        &raw mut (*this).deserialize_script_on_background_module
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_memory_measure(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_incremental_memory_measure.base, true);
        &raw mut (*this).gc_finalize_incremental_memory_measure
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_memory_measure_background(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_incremental_memory_measure_background.base, true);
        &raw mut (*this).gc_finalize_incremental_memory_measure_background
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_memory_measure_foreground(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_incremental_memory_measure_foreground.base, true);
        &raw mut (*this).gc_finalize_incremental_memory_measure_foreground
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_memory_reducing(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_incremental_memory_reducing.base, true);
        &raw mut (*this).gc_finalize_incremental_memory_reducing
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_memory_reducing_background(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_incremental_memory_reducing_background.base, true);
        &raw mut (*this).gc_finalize_incremental_memory_reducing_background
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_memory_reducing_foreground(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_incremental_memory_reducing_foreground.base, true);
        &raw mut (*this).gc_finalize_incremental_memory_reducing_foreground
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_regular(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_incremental_regular.base, true);
        &raw mut (*this).gc_finalize_incremental_regular
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_regular_background(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_incremental_regular_background.base, true);
        &raw mut (*this).gc_finalize_incremental_regular_background
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_regular_foreground(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_incremental_regular_foreground.base, true);
        &raw mut (*this).gc_finalize_incremental_regular_foreground
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_memory_measure(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_non_incremental_memory_measure.base, true);
        &raw mut (*this).gc_finalize_non_incremental_memory_measure
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_memory_measure_background(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_non_incremental_memory_measure_background.base, true);
        &raw mut (*this).gc_finalize_non_incremental_memory_measure_background
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_memory_measure_foreground(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_non_incremental_memory_measure_foreground.base, true);
        &raw mut (*this).gc_finalize_non_incremental_memory_measure_foreground
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_memory_reducing(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_non_incremental_memory_reducing.base, true);
        &raw mut (*this).gc_finalize_non_incremental_memory_reducing
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_memory_reducing_background(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_non_incremental_memory_reducing_background.base, true);
        &raw mut (*this).gc_finalize_non_incremental_memory_reducing_background
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_memory_reducing_foreground(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_non_incremental_memory_reducing_foreground.base, true);
        &raw mut (*this).gc_finalize_non_incremental_memory_reducing_foreground
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_regular(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_non_incremental_regular.base, true);
        &raw mut (*this).gc_finalize_non_incremental_regular
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_regular_background(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_non_incremental_regular_background.base, true);
        &raw mut (*this).gc_finalize_non_incremental_regular_background
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_regular_foreground(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_finalize_non_incremental_regular_foreground.base, true);
        &raw mut (*this).gc_finalize_non_incremental_regular_foreground
    }

    #[inline]
    pub unsafe fn gc_time_to_collection_on_background(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_time_to_collection_on_background.base, true);
        &raw mut (*this).gc_time_to_collection_on_background
    }

    #[inline]
    pub unsafe fn gc_time_to_global_safepoint(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_time_to_global_safepoint.base, true);
        &raw mut (*this).gc_time_to_global_safepoint
    }

    #[inline]
    pub unsafe fn gc_time_to_safepoint(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).gc_time_to_safepoint.base, true);
        &raw mut (*this).gc_time_to_safepoint
    }

    #[inline]
    pub unsafe fn maglev_optimize_execute(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).maglev_optimize_execute.base, true);
        &raw mut (*this).maglev_optimize_execute
    }

    #[inline]
    pub unsafe fn maglev_optimize_finalize(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).maglev_optimize_finalize.base, true);
        &raw mut (*this).maglev_optimize_finalize
    }

    #[inline]
    pub unsafe fn maglev_optimize_prepare(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).maglev_optimize_prepare.base, true);
        &raw mut (*this).maglev_optimize_prepare
    }

    #[inline]
    pub unsafe fn maglev_optimize_total_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).maglev_optimize_total_time.base, true);
        &raw mut (*this).maglev_optimize_total_time
    }

    #[inline]
    pub unsafe fn measure_memory_delay_ms(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).measure_memory_delay_ms.base, true);
        &raw mut (*this).measure_memory_delay_ms
    }

    #[inline]
    pub unsafe fn turbofan_optimize_concurrent_total_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).turbofan_optimize_concurrent_total_time.base, true);
        &raw mut (*this).turbofan_optimize_concurrent_total_time
    }

    #[inline]
    pub unsafe fn turbofan_optimize_execute(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).turbofan_optimize_execute.base, true);
        &raw mut (*this).turbofan_optimize_execute
    }

    #[inline]
    pub unsafe fn turbofan_optimize_finalize(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).turbofan_optimize_finalize.base, true);
        &raw mut (*this).turbofan_optimize_finalize
    }

    #[inline]
    pub unsafe fn turbofan_optimize_non_concurrent_total_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).turbofan_optimize_non_concurrent_total_time.base, true);
        &raw mut (*this).turbofan_optimize_non_concurrent_total_time
    }

    #[inline]
    pub unsafe fn turbofan_optimize_prepare(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).turbofan_optimize_prepare.base, true);
        &raw mut (*this).turbofan_optimize_prepare
    }

    #[inline]
    pub unsafe fn turbofan_optimize_total_background(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).turbofan_optimize_total_background.base, true);
        &raw mut (*this).turbofan_optimize_total_background
    }

    #[inline]
    pub unsafe fn turbofan_optimize_total_foreground(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).turbofan_optimize_total_foreground.base, true);
        &raw mut (*this).turbofan_optimize_total_foreground
    }

    #[inline]
    pub unsafe fn turbofan_optimize_total_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).turbofan_optimize_total_time.base, true);
        &raw mut (*this).turbofan_optimize_total_time
    }

    #[inline]
    pub unsafe fn turbofan_osr_execute(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).turbofan_osr_execute.base, true);
        &raw mut (*this).turbofan_osr_execute
    }

    #[inline]
    pub unsafe fn turbofan_osr_finalize(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).turbofan_osr_finalize.base, true);
        &raw mut (*this).turbofan_osr_finalize
    }

    #[inline]
    pub unsafe fn turbofan_osr_prepare(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).turbofan_osr_prepare.base, true);
        &raw mut (*this).turbofan_osr_prepare
    }

    #[inline]
    pub unsafe fn turbofan_osr_total_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).turbofan_osr_total_time.base, true);
        &raw mut (*this).turbofan_osr_total_time
    }

    #[inline]
    pub unsafe fn wasm_async_compile_wasm_module_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).wasm_async_compile_wasm_module_time.base, true);
        &raw mut (*this).wasm_async_compile_wasm_module_time
    }

    #[inline]
    pub unsafe fn wasm_compile_huge_function_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).wasm_compile_huge_function_time.base, true);
        &raw mut (*this).wasm_compile_huge_function_time
    }

    #[inline]
    pub unsafe fn wasm_compile_wasm_function_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).wasm_compile_wasm_function_time.base, true);
        &raw mut (*this).wasm_compile_wasm_function_time
    }

    #[inline]
    pub unsafe fn wasm_compile_wasm_module_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).wasm_compile_wasm_module_time.base, true);
        &raw mut (*this).wasm_compile_wasm_module_time
    }

    #[inline]
    pub unsafe fn wasm_instantiate_wasm_module_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).wasm_instantiate_wasm_module_time.base, true);
        &raw mut (*this).wasm_instantiate_wasm_module_time
    }

    #[inline]
    pub unsafe fn wasm_lazy_compile_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).wasm_lazy_compile_time.base, true);
        &raw mut (*this).wasm_lazy_compile_time
    }

    #[inline]
    pub unsafe fn wasm_streaming_compile_wasm_module_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).wasm_streaming_compile_wasm_module_time.base, true);
        &raw mut (*this).wasm_streaming_compile_wasm_module_time
    }

    #[inline]
    pub unsafe fn wasm_streaming_finish_wasm_module_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::ensure_created(&raw mut (*this).wasm_streaming_finish_wasm_module_time.base, true);
        &raw mut (*this).wasm_streaming_finish_wasm_module_time
    }

    #[inline]
    pub unsafe fn compile_lazy(this: *mut Self) -> *mut AggregatableHistogramTimer {
        Histogram::ensure_created(&raw mut (*this).compile_lazy.base, true);
        &raw mut (*this).compile_lazy
    }

    #[inline]
    pub unsafe fn external_fragmentation_total(this: *mut Self) -> *mut PercentageHistogram {
        Histogram::ensure_created(&raw mut (*this).external_fragmentation_total.base, true);
        &raw mut (*this).external_fragmentation_total
    }

    #[inline]
    pub unsafe fn heap_sample_total_committed(this: *mut Self) -> *mut LegacyMemoryHistogram {
        Histogram::ensure_created(&raw mut (*this).heap_sample_total_committed.base, true);
        &raw mut (*this).heap_sample_total_committed
    }

    #[inline]
    pub unsafe fn heap_sample_total_used(this: *mut Self) -> *mut LegacyMemoryHistogram {
        Histogram::ensure_created(&raw mut (*this).heap_sample_total_used.base, true);
        &raw mut (*this).heap_sample_total_used
    }

    #[inline]
    pub unsafe fn alive_after_last_gc(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).alive_after_last_gc }

    #[inline]
    pub unsafe fn code_space_bytes_available(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).code_space_bytes_available
    }

    #[inline]
    pub unsafe fn code_space_bytes_committed(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).code_space_bytes_committed
    }

    #[inline]
    pub unsafe fn code_space_bytes_used(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).code_space_bytes_used }

    #[inline]
    pub unsafe fn compilation_cache_hits(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).compilation_cache_hits
    }

    #[inline]
    pub unsafe fn compilation_cache_misses(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).compilation_cache_misses
    }

    #[inline]
    pub unsafe fn compilation_cache_partial_hits(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).compilation_cache_partial_hits
    }

    #[inline]
    pub unsafe fn deopts(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).deopts }

    #[inline]
    pub unsafe fn enum_cache_hits(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).enum_cache_hits }

    #[inline]
    pub unsafe fn enum_cache_misses(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).enum_cache_misses }

    #[inline]
    pub unsafe fn gc_compactor_caused_by_oldspace_exhaustion(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).gc_compactor_caused_by_oldspace_exhaustion
    }

    #[inline]
    pub unsafe fn gc_compactor_caused_by_promoted_data(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).gc_compactor_caused_by_promoted_data
    }

    #[inline]
    pub unsafe fn gc_compactor_caused_by_request(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).gc_compactor_caused_by_request
    }

    #[inline]
    pub unsafe fn global_handles(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).global_handles }

    #[inline]
    pub unsafe fn lo_space_bytes_available(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).lo_space_bytes_available
    }

    #[inline]
    pub unsafe fn lo_space_bytes_committed(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).lo_space_bytes_committed
    }

    #[inline]
    pub unsafe fn lo_space_bytes_used(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).lo_space_bytes_used }

    #[inline]
    pub unsafe fn map_space_bytes_available(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).map_space_bytes_available
    }

    #[inline]
    pub unsafe fn map_space_bytes_committed(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).map_space_bytes_committed
    }

    #[inline]
    pub unsafe fn map_space_bytes_used(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).map_space_bytes_used }

    #[inline]
    pub unsafe fn maps_created(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).maps_created }

    #[inline]
    pub unsafe fn megamorphic_stub_cache_updates(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).megamorphic_stub_cache_updates
    }

    #[inline]
    pub unsafe fn new_space_bytes_available(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).new_space_bytes_available
    }

    #[inline]
    pub unsafe fn new_space_bytes_committed(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).new_space_bytes_committed
    }

    #[inline]
    pub unsafe fn new_space_bytes_used(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).new_space_bytes_used }

    #[inline]
    pub unsafe fn objs_since_last_full(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).objs_since_last_full }

    #[inline]
    pub unsafe fn objs_since_last_young(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).objs_since_last_young }

    #[inline]
    pub unsafe fn old_space_bytes_available(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).old_space_bytes_available
    }

    #[inline]
    pub unsafe fn old_space_bytes_committed(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).old_space_bytes_committed
    }

    #[inline]
    pub unsafe fn old_space_bytes_used(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).old_space_bytes_used }

    #[inline]
    pub unsafe fn regexp_entry_runtime(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).regexp_entry_runtime }

    #[inline]
    pub unsafe fn stack_interrupts(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).stack_interrupts }

    #[inline]
    pub unsafe fn utility_deopts(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).utility_deopts }

    #[inline]
    pub unsafe fn wasm_compiled_export_wrapper(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).wasm_compiled_export_wrapper
    }

    #[inline]
    pub unsafe fn wasm_deopt_data_size(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).wasm_deopt_data_size }

    #[inline]
    pub unsafe fn wasm_generated_code_size(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).wasm_generated_code_size
    }

    #[inline]
    pub unsafe fn wasm_lazily_compiled_functions(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).wasm_lazily_compiled_functions
    }

    #[inline]
    pub unsafe fn wasm_reloc_size(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).wasm_reloc_size }

    #[inline]
    pub unsafe fn megamorphic_stub_cache_misses(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).megamorphic_stub_cache_misses
    }

    #[inline]
    pub unsafe fn megamorphic_stub_cache_probes(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).megamorphic_stub_cache_probes
    }

    #[inline]
    pub unsafe fn number_string_cache_double_misses(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).number_string_cache_double_misses
    }

    #[inline]
    pub unsafe fn number_string_cache_double_probes(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).number_string_cache_double_probes
    }

    #[inline]
    pub unsafe fn number_string_cache_smi_misses(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).number_string_cache_smi_misses
    }

    #[inline]
    pub unsafe fn number_string_cache_smi_probes(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).number_string_cache_smi_probes
    }

    #[inline]
    pub unsafe fn regexp_entry_native(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).regexp_entry_native }

    #[inline]
    pub unsafe fn write_barriers(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).write_barriers }

    #[inline]
    pub unsafe fn runtime_call_stats(this: *mut Self) -> *mut RuntimeCallStats {
        std::ptr::null_mut::<RuntimeCallStats>()
    }

    #[inline]
    pub unsafe fn worker_thread_runtime_call_stats(this: *mut Self) -> *mut WorkerThreadRuntimeCallStats {
        std::ptr::null_mut::<WorkerThreadRuntimeCallStats>()
    }

    #[inline]
    pub unsafe fn find_location(this: *mut Self, name: *const i8) -> *mut i32 {
        StatsTable::find_location(&raw mut (*this).stats_table, name)
    }

    #[inline]
    pub unsafe fn create_histogram(
        this: *mut Self,
        name: *const i8,
        min: i32,
        max: i32,
        buckets: usize,
    ) -> *mut rt::c_void {
        StatsTable::create_histogram(&raw mut (*this).stats_table, name, min, max, buckets)
    }

    #[inline]
    pub unsafe fn add_histogram_sample(this: *mut Self, histogram: *mut rt::c_void, sample: i32) {
        StatsTable::add_histogram_sample(&raw mut (*this).stats_table, histogram, sample);
    }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountersVisitor {
    pub vptr: *const rt::Table,
    pub counters: *mut Counters,
}

impl CountersVisitor {
    #[inline]
    pub unsafe fn new(counters: *mut Counters) -> Self {
        Self { vptr: &raw const COUNTERS_VISITOR_VTABLE.0.0.slots as *const rt::Table, counters }
    }

    #[inline]
    pub unsafe fn counters(this: *mut Self) -> *mut Counters { (*this).counters }

    #[inline]
    pub unsafe fn visit_histogram(this: *mut Self, histogram: *mut Histogram, caption: *const i8) {}

    #[inline]
    pub unsafe fn visit_stats_counter(this: *mut Self, counter: *mut StatsCounter, caption: *const i8) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountersVisitorVtable {
    pub visit_histograms: unsafe fn(*mut CountersVisitor),
    pub visit_stats_counters: unsafe fn(*mut CountersVisitor),
    pub visit_histogram: unsafe fn(*mut CountersVisitor, *mut Histogram, *const i8),
    pub visit_stats_counter: unsafe fn(*mut CountersVisitor, *mut StatsCounter, *const i8),
    pub visit: unsafe fn(*mut CountersVisitor, *mut Histogram, *const i8, i32, i32, i32),
    pub visit_2: unsafe fn(*mut CountersVisitor, *mut TimedHistogram, *const i8, i32, i32),
    pub visit_3: unsafe fn(*mut CountersVisitor, *mut NestedTimedHistogram, *const i8, i32, i32),
    pub visit_4: unsafe fn(*mut CountersVisitor, *mut AggregatableHistogramTimer, *const i8),
    pub visit_5: unsafe fn(*mut CountersVisitor, *mut PercentageHistogram, *const i8),
    pub visit_6: unsafe fn(*mut CountersVisitor, *mut LegacyMemoryHistogram, *const i8),
    pub visit_7: unsafe fn(*mut CountersVisitor, *mut StatsCounter, *const i8),
}

pub static COUNTERS_VISITOR_VTABLE: rt::Const<(rt::VTable<CountersVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CountersVisitorVtable {
        visit_histograms: CountersVisitor::visit_histograms,
        visit_stats_counters: CountersVisitor::visit_stats_counters,
        visit_histogram: CountersVisitor::visit_histogram,
        visit_stats_counter: CountersVisitor::visit_stats_counter,
        visit: CountersVisitor::visit_histogram_,
        visit_2: |p0, p1, p2, p3, p4| unsafe {
            CountersVisitor::visit_timed_histogram(
                p0,
                p1,
                p2,
                p3,
                TimedHistogramResolution::timed_histogram_resolution(p4),
            )
        },
        visit_3: |p0, p1, p2, p3, p4| unsafe {
            CountersVisitor::visit_nested_timed_histogram(
                p0,
                p1,
                p2,
                p3,
                TimedHistogramResolution::timed_histogram_resolution(p4),
            )
        },
        visit_4: CountersVisitor::visit,
        visit_5: CountersVisitor::visit_percentage_histogram,
        visit_6: CountersVisitor::visit_legacy_memory_histogram,
        visit_7: CountersVisitor::visit_stats_counter_,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountersInitializer {
    pub base: CountersVisitor,
}

impl CountersInitializer {
    #[inline]
    pub unsafe fn new(p1: *mut Counters) -> Self {
        let mut this = Self { base: CountersVisitor::new(p1) };
        this.base.vptr = &raw const COUNTERS_INITIALIZER_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountersInitializerVtable {
    pub visit_histograms: unsafe fn(*mut CountersInitializer),
    pub visit_stats_counters: unsafe fn(*mut CountersInitializer),
    pub visit_histogram: unsafe fn(*mut CountersInitializer, *mut Histogram, *const i8),
    pub visit_stats_counter: unsafe fn(*mut CountersInitializer, *mut StatsCounter, *const i8),
    pub visit: unsafe fn(*mut CountersInitializer, *mut Histogram, *const i8, i32, i32, i32),
    pub visit_2: unsafe fn(*mut CountersInitializer, *mut TimedHistogram, *const i8, i32, i32),
    pub visit_3: unsafe fn(*mut CountersInitializer, *mut NestedTimedHistogram, *const i8, i32, i32),
    pub visit_4: unsafe fn(*mut CountersInitializer, *mut AggregatableHistogramTimer, *const i8),
    pub visit_5: unsafe fn(*mut CountersInitializer, *mut PercentageHistogram, *const i8),
    pub visit_6: unsafe fn(*mut CountersInitializer, *mut LegacyMemoryHistogram, *const i8),
    pub visit_7: unsafe fn(*mut CountersInitializer, *mut StatsCounter, *const i8),
}

pub static COUNTERS_INITIALIZER_VTABLE: rt::Const<(rt::VTable<CountersInitializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CountersInitializerVtable {
            visit_histograms: |p0| unsafe { CountersVisitor::visit_histograms(p0 as *mut CountersVisitor) },
            visit_stats_counters: |p0| unsafe { CountersVisitor::visit_stats_counters(p0 as *mut CountersVisitor) },
            visit_histogram: |p0, p1, p2| unsafe {
                CountersVisitor::visit_histogram(p0 as *mut CountersVisitor, p1, p2)
            },
            visit_stats_counter: |p0, p1, p2| unsafe {
                CountersVisitor::visit_stats_counter(p0 as *mut CountersVisitor, p1, p2)
            },
            visit: CountersInitializer::visit_histogram,
            visit_2: |p0, p1, p2, p3, p4| unsafe {
                CountersInitializer::visit_timed_histogram(
                    p0,
                    p1,
                    p2,
                    p3,
                    TimedHistogramResolution::timed_histogram_resolution(p4),
                )
            },
            visit_3: |p0, p1, p2, p3, p4| unsafe {
                CountersInitializer::visit_nested_timed_histogram(
                    p0,
                    p1,
                    p2,
                    p3,
                    TimedHistogramResolution::timed_histogram_resolution(p4),
                )
            },
            visit_4: CountersInitializer::visit_aggregatable_histogram_timer,
            visit_5: CountersInitializer::visit,
            visit_6: CountersInitializer::visit_legacy_memory_histogram,
            visit_7: CountersInitializer::visit_stats_counter,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCounterResetter {
    pub base: CountersVisitor,
}

impl StatsCounterResetter {
    #[inline]
    pub unsafe fn new(p1: *mut Counters) -> Self {
        let mut this = Self { base: CountersVisitor::new(p1) };
        this.base.vptr = &raw const STATS_COUNTER_RESETTER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_histograms(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCounterResetterVtable {
    pub visit_histograms: unsafe fn(*mut StatsCounterResetter),
    pub visit_stats_counters: unsafe fn(*mut StatsCounterResetter),
    pub visit_histogram: unsafe fn(*mut StatsCounterResetter, *mut Histogram, *const i8),
    pub visit_stats_counter: unsafe fn(*mut StatsCounterResetter, *mut StatsCounter, *const i8),
    pub visit: unsafe fn(*mut StatsCounterResetter, *mut Histogram, *const i8, i32, i32, i32),
    pub visit_2: unsafe fn(*mut StatsCounterResetter, *mut TimedHistogram, *const i8, i32, i32),
    pub visit_3: unsafe fn(*mut StatsCounterResetter, *mut NestedTimedHistogram, *const i8, i32, i32),
    pub visit_4: unsafe fn(*mut StatsCounterResetter, *mut AggregatableHistogramTimer, *const i8),
    pub visit_5: unsafe fn(*mut StatsCounterResetter, *mut PercentageHistogram, *const i8),
    pub visit_6: unsafe fn(*mut StatsCounterResetter, *mut LegacyMemoryHistogram, *const i8),
    pub visit_7: unsafe fn(*mut StatsCounterResetter, *mut StatsCounter, *const i8),
}

pub static STATS_COUNTER_RESETTER_VTABLE: rt::Const<(rt::VTable<StatsCounterResetterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StatsCounterResetterVtable {
            visit_histograms: StatsCounterResetter::visit_histograms,
            visit_stats_counters: |p0| unsafe { CountersVisitor::visit_stats_counters(p0 as *mut CountersVisitor) },
            visit_histogram: |p0, p1, p2| unsafe {
                CountersVisitor::visit_histogram(p0 as *mut CountersVisitor, p1, p2)
            },
            visit_stats_counter: StatsCounterResetter::visit_stats_counter,
            visit: |p0, p1, p2, p3, p4, p5| unsafe {
                CountersVisitor::visit_histogram_(p0 as *mut CountersVisitor, p1, p2, p3, p4, p5)
            },
            visit_2: |p0, p1, p2, p3, p4| unsafe {
                CountersVisitor::visit_timed_histogram(
                    p0 as *mut CountersVisitor,
                    p1,
                    p2,
                    p3,
                    TimedHistogramResolution::timed_histogram_resolution(p4),
                )
            },
            visit_3: |p0, p1, p2, p3, p4| unsafe {
                CountersVisitor::visit_nested_timed_histogram(
                    p0 as *mut CountersVisitor,
                    p1,
                    p2,
                    p3,
                    TimedHistogramResolution::timed_histogram_resolution(p4),
                )
            },
            visit_4: |p0, p1, p2| unsafe { CountersVisitor::visit(p0 as *mut CountersVisitor, p1, p2) },
            visit_5: |p0, p1, p2| unsafe {
                CountersVisitor::visit_percentage_histogram(p0 as *mut CountersVisitor, p1, p2)
            },
            visit_6: |p0, p1, p2| unsafe {
                CountersVisitor::visit_legacy_memory_histogram(p0 as *mut CountersVisitor, p1, p2)
            },
            visit_7: |p0, p1, p2| unsafe { CountersVisitor::visit_stats_counter_(p0 as *mut CountersVisitor, p1, p2) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HistogramResetter {
    pub base: CountersVisitor,
}

impl HistogramResetter {
    #[inline]
    pub unsafe fn new(p1: *mut Counters) -> Self {
        let mut this = Self { base: CountersVisitor::new(p1) };
        this.base.vptr = &raw const HISTOGRAM_RESETTER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_stats_counters(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HistogramResetterVtable {
    pub visit_histograms: unsafe fn(*mut HistogramResetter),
    pub visit_stats_counters: unsafe fn(*mut HistogramResetter),
    pub visit_histogram: unsafe fn(*mut HistogramResetter, *mut Histogram, *const i8),
    pub visit_stats_counter: unsafe fn(*mut HistogramResetter, *mut StatsCounter, *const i8),
    pub visit: unsafe fn(*mut HistogramResetter, *mut Histogram, *const i8, i32, i32, i32),
    pub visit_2: unsafe fn(*mut HistogramResetter, *mut TimedHistogram, *const i8, i32, i32),
    pub visit_3: unsafe fn(*mut HistogramResetter, *mut NestedTimedHistogram, *const i8, i32, i32),
    pub visit_4: unsafe fn(*mut HistogramResetter, *mut AggregatableHistogramTimer, *const i8),
    pub visit_5: unsafe fn(*mut HistogramResetter, *mut PercentageHistogram, *const i8),
    pub visit_6: unsafe fn(*mut HistogramResetter, *mut LegacyMemoryHistogram, *const i8),
    pub visit_7: unsafe fn(*mut HistogramResetter, *mut StatsCounter, *const i8),
}

pub static HISTOGRAM_RESETTER_VTABLE: rt::Const<(rt::VTable<HistogramResetterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HistogramResetterVtable {
            visit_histograms: |p0| unsafe { CountersVisitor::visit_histograms(p0 as *mut CountersVisitor) },
            visit_stats_counters: HistogramResetter::visit_stats_counters,
            visit_histogram: HistogramResetter::visit_histogram,
            visit_stats_counter: |p0, p1, p2| unsafe {
                CountersVisitor::visit_stats_counter(p0 as *mut CountersVisitor, p1, p2)
            },
            visit: |p0, p1, p2, p3, p4, p5| unsafe {
                CountersVisitor::visit_histogram_(p0 as *mut CountersVisitor, p1, p2, p3, p4, p5)
            },
            visit_2: |p0, p1, p2, p3, p4| unsafe {
                CountersVisitor::visit_timed_histogram(
                    p0 as *mut CountersVisitor,
                    p1,
                    p2,
                    p3,
                    TimedHistogramResolution::timed_histogram_resolution(p4),
                )
            },
            visit_3: |p0, p1, p2, p3, p4| unsafe {
                CountersVisitor::visit_nested_timed_histogram(
                    p0 as *mut CountersVisitor,
                    p1,
                    p2,
                    p3,
                    TimedHistogramResolution::timed_histogram_resolution(p4),
                )
            },
            visit_4: |p0, p1, p2| unsafe { CountersVisitor::visit(p0 as *mut CountersVisitor, p1, p2) },
            visit_5: |p0, p1, p2| unsafe {
                CountersVisitor::visit_percentage_histogram(p0 as *mut CountersVisitor, p1, p2)
            },
            visit_6: |p0, p1, p2| unsafe {
                CountersVisitor::visit_legacy_memory_histogram(p0 as *mut CountersVisitor, p1, p2)
            },
            visit_7: |p0, p1, p2| unsafe { CountersVisitor::visit_stats_counter_(p0 as *mut CountersVisitor, p1, p2) },
        },
    },));

/// Stores histogram samples and other counter updates and allows to publish them
/// later in a given Isolate.
/// This is useful for data which is collected in background work and/or when no
/// isolate is available (yet). To easily support adding data from background
/// threads, this class is synchronized automatically via an internal mutex.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedCounterUpdates {
    /// `has_updates` enables the fast path in `publish` for the common case that
    /// no counter updates are outstanding.
    pub has_updates: atomic<bool, AtomicBaseBool>,
    pub mutex: Mutex,
    pub outstanding_updates: VectorHistogramUpdate,
}

impl DelayedCounterUpdates {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).has_updates = atomic::<bool, AtomicBaseBool>::new_bool();
        Mutex::construct(&raw mut (*this).mutex);
        (*this).outstanding_updates = VectorHistogramUpdate::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorHistogramUpdate::destroy(&raw mut (*this).outstanding_updates);
        Mutex::destroy(&raw mut (*this).mutex);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HistogramUpdate {
    pub fn_: rt::MemberFn,
    pub sample: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimedHistogramUpdate {
    pub fn_: rt::MemberFn,
    pub sample: TimeDelta,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCounterUpdate {
    pub fn_: rt::MemberFn,
    pub increment: i32,
}

impl DelayedCounterUpdates {
    /// `publish` will add any outstanding samples to the given isolate.
    #[inline]
    pub unsafe fn publish(this: *mut Self, isolate: *mut Isolate) {
        if !AtomicBaseBool::load(&raw const (*this).has_updates.base, MEMORY_ORDER_RELAXED) {
            return;
        }
        Self::publish_impl(this, isolate);
    }

    #[inline]
    pub unsafe fn add_sample(this: *mut Self, fn_: rt::MemberFn, sample: i32) {
        let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        VectorHistogramUpdate::push_back_move_move_2(
            &raw mut (*this).outstanding_updates,
            &mut VariantTimedHistogramUpdate::from_arg::<*mut HistogramUpdate>(&mut HistogramUpdate { fn_, sample }),
        );
        AtomicBaseBool::store(&raw mut (*this).has_updates.base, true, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn add_timed_sample(this: *mut Self, fn_: rt::MemberFn, sample: TimeDelta) {
        let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        VectorHistogramUpdate::push_back_move_move_2(
            &raw mut (*this).outstanding_updates,
            &mut VariantTimedHistogramUpdate::from_arg_timed_histogram_update(&mut TimedHistogramUpdate {
                fn_,
                sample,
            }),
        );
        AtomicBaseBool::store(&raw mut (*this).has_updates.base, true, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn add_increment(this: *mut Self, fn_: rt::MemberFn, increment: i32) {
        let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        VectorHistogramUpdate::push_back_move_move_2(
            &raw mut (*this).outstanding_updates,
            &mut VariantTimedHistogramUpdate::from_arg_stats_counter_update(&mut StatsCounterUpdate { fn_, increment }),
        );
        AtomicBaseBool::store(&raw mut (*this).has_updates.base, true, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn add_all(this: *mut Self, other: *mut Self) {
        // No need to take `other`'s mutex, as it's an r-value ref, so unshared.
        if VectorHistogramUpdate::empty(&raw const (*other).outstanding_updates) {
            return;
        }
        let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        if VectorHistogramUpdate::empty(&raw const (*this).outstanding_updates) {
            VectorHistogramUpdate::swap(&raw mut (*this).outstanding_updates, &raw mut (*other).outstanding_updates);
        } else {
            VectorHistogramUpdate::insert_with_last_histogram_update(
                &raw mut (*this).outstanding_updates,
                __wrap_iter::<*const VariantTimedHistogramUpdate>::from_ptr(VectorHistogramUpdate::end(
                    &raw mut (*this).outstanding_updates,
                )),
                VectorHistogramUpdate::begin(&raw mut (*other).outstanding_updates),
                VectorHistogramUpdate::end(&raw mut (*other).outstanding_updates),
            );
            VectorHistogramUpdate::clear(&raw mut (*other).outstanding_updates);
        }
        AtomicBaseBool::store(&raw mut (*this).has_updates.base, true, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn estimate_current_memory_consumption(this: *const Self) -> usize {
        let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex));
        size_of::<*const Self>().wrapping_add(
            VectorHistogramUpdate::capacity(&raw const (*this).outstanding_updates)
                .wrapping_mul(size_of::<VariantTimedHistogramUpdate>()),
        )
    }
}

impl rt::Destroy for DelayedCounterUpdates {
    #[inline(always)]
    unsafe fn destroy(this: *mut DelayedCounterUpdates) { DelayedCounterUpdates::destroy(this) }
}

impl StatsTable {
    pub unsafe fn construct(this: *mut Self, counters: *mut Counters) {
        (*this).lookup_function = None;
        (*this).create_histogram_function = None;
        (*this).add_histogram_sample_function = None;
    }

    /// Register an application-defined function for recording
    /// subsequent counter statistics.
    pub unsafe fn set_counter_function(this: *mut Self, f: Option<unsafe fn(*const i8) -> *mut i32>) {
        (*this).lookup_function = f;
    }
}

pub static UNUSED_COUNTER_DUMP: rt::Global<AtomicI32> = rt::Global::zeroed();

impl StatsCounter {
    pub unsafe fn enabled(this: *mut Self) -> bool { Self::get_ptr(this) != UNUSED_COUNTER_DUMP.p() }

    #[inline(never)]
    pub unsafe fn setup_ptr_from_stats_table(this: *mut Self) -> *mut AtomicI32 {
        // {Init} must have been called.
        let location = Counters::find_location((*this).counters, (*this).name);
        let ptr: *mut AtomicI32 = if !location.is_null() { as_atomic_ptr(location) } else { UNUSED_COUNTER_DUMP.p() };
        AtomicBaseI32AtomicPtr::store(&raw mut (*this).ptr.base, ptr, MEMORY_ORDER_RELEASE);
        ptr
    }
}

impl Histogram {
    pub unsafe fn add_sample(this: *mut Self, sample: i32) {
        if Self::enabled(this) {
            Counters::add_histogram_sample(
                (*this).counters,
                AtomicBaseVoid_2::to_void_ptr(&raw const (*this).histogram.base),
                sample,
            );
        }
    }

    pub unsafe fn create_histogram(this: *const Self) -> *mut rt::c_void {
        Counters::create_histogram(
            (*this).counters,
            (*this).name,
            (*this).min,
            (*this).max,
            (*this).num_buckets as usize,
        )
    }
}

impl TimedHistogram {
    pub unsafe fn stop(this: *mut Self, timer: *mut ElapsedTimer) {
        Self::add_timed_sample(this, ElapsedTimer::elapsed(timer));
        ElapsedTimer::stop(timer);
    }

    pub unsafe fn add_timed_sample(this: *mut Self, sample: TimeDelta) {
        if Histogram::enabled(this as *mut Histogram) {
            let sample_int: isize = if matches!((*this).resolution, TimedHistogramResolution::MICROSECOND) {
                TimeDelta::in_microseconds(&raw const sample)
            } else {
                TimeDelta::in_milliseconds(&raw const sample)
            };
            Histogram::add_sample(this as *mut Histogram, sample_int as i32);
        }
    }

    /// Records a TimeDelta::Max() result. Useful to record percentage of tasks
    /// that never got to run in a given scenario. Log if isolate non-null.
    pub unsafe fn record_abandon(this: *mut Self, timer: *mut ElapsedTimer, isolate: *mut Isolate) {
        if Histogram::enabled(this as *mut Histogram) {
            ElapsedTimer::stop(timer);
            let sample: isize = if matches!((*this).resolution, TimedHistogramResolution::MICROSECOND) {
                TimeDelta::in_microseconds(&TimeDelta::max())
            } else {
                TimeDelta::in_milliseconds(&TimeDelta::max())
            };
            Histogram::add_sample(this as *mut Histogram, sample as i32);
        }
        if !isolate.is_null() {
            V8FileLogger::call_event_logger(
                isolate,
                Histogram::name(this as *const Histogram),
                LogEventStatus::End,
                true,
            );
        }
    }
}

pub const DEFAULT_TIMED_HISTOGRAM_NUM_BUCKETS: i32 = 50;

impl CountersInitializer {
    pub unsafe fn visit_histogram(
        this: *mut Self,
        histogram: *mut Histogram,
        caption: *const i8,
        min: i32,
        max: i32,
        num_buckets: i32,
    ) {
        Histogram::initialize(
            histogram,
            caption,
            min,
            max,
            num_buckets,
            CountersVisitor::counters(this as *mut CountersVisitor),
        );
    }

    pub unsafe fn visit(this: *mut Self, histogram: *mut PercentageHistogram, caption: *const i8) {
        Histogram::initialize(
            histogram as *mut Histogram,
            caption,
            0,
            101,
            100,
            CountersVisitor::counters(this as *mut CountersVisitor),
        );
    }

    pub unsafe fn visit_legacy_memory_histogram(
        this: *mut Self,
        histogram: *mut LegacyMemoryHistogram,
        caption: *const i8,
    ) {
        // Exponential histogram assigns bucket limits to points
        // p[1], p[2], ... p[n] such that p[i+1] / p[i] = constant.
        // The constant factor is equal to the n-th root of (high / low),
        // where the n is the number of buckets, the low is the lower limit,
        // the high is the upper limit.
        // For n = 50, low = 1000, high = 500000: the factor = 1.13.
        Histogram::initialize(
            histogram as *mut Histogram,
            caption,
            1000,
            500000,
            50,
            CountersVisitor::counters(this as *mut CountersVisitor),
        );
    }

    pub unsafe fn visit_timed_histogram(
        this: *mut Self,
        histogram: *mut TimedHistogram,
        caption: *const i8,
        max: i32,
        res: TimedHistogramResolution,
    ) {
        TimedHistogram::initialize(
            histogram,
            caption,
            0,
            max,
            res,
            DEFAULT_TIMED_HISTOGRAM_NUM_BUCKETS,
            CountersVisitor::counters(this as *mut CountersVisitor),
        );
    }

    pub unsafe fn visit_nested_timed_histogram(
        this: *mut Self,
        histogram: *mut NestedTimedHistogram,
        caption: *const i8,
        max: i32,
        res: TimedHistogramResolution,
    ) {
        TimedHistogram::initialize(
            histogram as *mut TimedHistogram,
            caption,
            0,
            max,
            res,
            DEFAULT_TIMED_HISTOGRAM_NUM_BUCKETS,
            CountersVisitor::counters(this as *mut CountersVisitor),
        );
    }

    pub unsafe fn visit_aggregatable_histogram_timer(
        this: *mut Self,
        histogram: *mut AggregatableHistogramTimer,
        caption: *const i8,
    ) {
        Histogram::initialize(
            histogram as *mut Histogram,
            caption,
            0,
            10000000,
            DEFAULT_TIMED_HISTOGRAM_NUM_BUCKETS,
            CountersVisitor::counters(this as *mut CountersVisitor),
        );
    }

    pub unsafe fn visit_stats_counter(this: *mut Self, counter: *mut StatsCounter, caption: *const i8) {
        StatsCounter::initialize(counter, caption, CountersVisitor::counters(this as *mut CountersVisitor));
    }
}

impl Counters {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        *(this as *mut enable_shared_from_this<Self>) = enable_shared_from_this::<Self>::new();
        Histogram::construct(&raw mut (*this).code_cache_reject_reason);
        Histogram::construct(&raw mut (*this).incremental_marking_reason);
        Histogram::construct(&raw mut (*this).incremental_marking_sum);
        Histogram::construct(&raw mut (*this).mark_compact_reason);
        Histogram::construct(&raw mut (*this).gc_finalize_clear);
        Histogram::construct(&raw mut (*this).gc_finalize_epilogue);
        Histogram::construct(&raw mut (*this).gc_finalize_evacuate);
        Histogram::construct(&raw mut (*this).gc_finalize_finish);
        Histogram::construct(&raw mut (*this).gc_finalize_mark);
        Histogram::construct(&raw mut (*this).gc_finalize_prologue);
        Histogram::construct(&raw mut (*this).gc_finalize_sweep);
        Histogram::construct(&raw mut (*this).gc_scavenger_scavenge_main);
        Histogram::construct(&raw mut (*this).gc_scavenger_scavenge_roots);
        Histogram::construct(&raw mut (*this).wasm_functions_per_asm_module);
        Histogram::construct(&raw mut (*this).wasm_functions_per_wasm_module);
        Histogram::construct(&raw mut (*this).array_buffer_big_allocations);
        Histogram::construct(&raw mut (*this).array_buffer_new_size_failures);
        Histogram::construct(&raw mut (*this).wasm_wasm_huge_function_size_bytes);
        Histogram::construct(&raw mut (*this).wasm_wasm_module_size_bytes);
        Histogram::construct(&raw mut (*this).wasm_compile_huge_function_peak_memory_bytes);
        Histogram::construct(&raw mut (*this).asm_module_size_bytes);
        Histogram::construct(&raw mut (*this).compile_script_cache_behaviour);
        Histogram::construct(&raw mut (*this).wasm_memory_allocation_result);
        Histogram::construct(&raw mut (*this).wasm_module_code_size_mb);
        Histogram::construct(&raw mut (*this).wasm_module_code_size_kb);
        Histogram::construct(&raw mut (*this).wasm_module_metadata_size_kb);
        Histogram::construct(&raw mut (*this).wasm_engine_metadata_size_kb);
        Histogram::construct(&raw mut (*this).wasm_module_freed_code_size_percent);
        Histogram::construct(&raw mut (*this).wasm_module_num_triggered_code_gcs);
        Histogram::construct(&raw mut (*this).wasm_module_num_code_spaces);
        Histogram::construct(&raw mut (*this).wasm_deopts_executed);
        Histogram::construct(&raw mut (*this).wasm_deopts_per_function);
        Histogram::construct(&raw mut (*this).wasm_revec_conversion_percent);
        Histogram::construct(&raw mut (*this).wasm_modules_per_isolate);
        Histogram::construct(&raw mut (*this).wasm_modules_per_engine);
        Histogram::construct(&raw mut (*this).liftoff_bailout_reasons);
        Histogram::construct(&raw mut (*this).wasm_memory_protection_keys_support);
        Histogram::construct(&raw mut (*this).wasm_avx2_support);
        Histogram::construct(&raw mut (*this).turbofan_ticks);
        Histogram::construct(&raw mut (*this).regexp_backtracks);
        Histogram::construct(&raw mut (*this).wasm_cache_count);
        Histogram::construct(&raw mut (*this).external_pointers_count);
        Histogram::construct(&raw mut (*this).trusted_pointers_count);
        Histogram::construct(&raw mut (*this).cppheap_pointers_count);
        Histogram::construct(&raw mut (*this).js_dispatch_table_entries_count);
        Histogram::construct(&raw mut (*this).external_pointer_table_compaction_outcome);
        Histogram::construct(&raw mut (*this).wasm_compilation_method);
        Histogram::construct(&raw mut (*this).esm_modules_per_page);
        Histogram::construct(&raw mut (*this).esm_import_graph_depth);
        NestedTimedHistogram::construct(&raw mut (*this).gc_incremental_marking);
        NestedTimedHistogram::construct(&raw mut (*this).gc_incremental_marking_start);
        NestedTimedHistogram::construct(&raw mut (*this).gc_minor_incremental_marking_start);
        NestedTimedHistogram::construct(&raw mut (*this).gc_low_memory_notification);
        NestedTimedHistogram::construct(&raw mut (*this).collect_source_positions);
        NestedTimedHistogram::construct(&raw mut (*this).compile);
        NestedTimedHistogram::construct(&raw mut (*this).compile_eval);
        NestedTimedHistogram::construct(&raw mut (*this).compile_serialize);
        NestedTimedHistogram::construct(&raw mut (*this).compile_deserialize);
        NestedTimedHistogram::construct(&raw mut (*this).compile_deserialize_module);
        NestedTimedHistogram::construct(&raw mut (*this).compile_deserialize_classic);
        NestedTimedHistogram::construct(&raw mut (*this).compile_deserialize_main_thread);
        NestedTimedHistogram::construct(&raw mut (*this).compile_deserialize_main_thread_module);
        NestedTimedHistogram::construct(&raw mut (*this).compile_deserialize_main_thread_classic);
        NestedTimedHistogram::construct(&raw mut (*this).snapshot_decompress);
        NestedTimedHistogram::construct(&raw mut (*this).snapshot_deserialize_rospace);
        NestedTimedHistogram::construct(&raw mut (*this).snapshot_deserialize_isolate);
        NestedTimedHistogram::construct(&raw mut (*this).snapshot_deserialize_context);
        NestedTimedHistogram::construct(&raw mut (*this).compile_script);
        NestedTimedHistogram::construct(&raw mut (*this).compile_script_module);
        NestedTimedHistogram::construct(&raw mut (*this).compile_script_classic);
        NestedTimedHistogram::construct(&raw mut (*this).compile_script_main_thread);
        NestedTimedHistogram::construct(&raw mut (*this).compile_script_main_thread_module);
        NestedTimedHistogram::construct(&raw mut (*this).compile_script_main_thread_classic);
        NestedTimedHistogram::construct(&raw mut (*this).execute);
        TimedHistogram::construct(&raw mut (*this).gc_finalize_incremental_regular);
        TimedHistogram::construct(&raw mut (*this).gc_finalize_incremental_regular_foreground);
        TimedHistogram::construct(&raw mut (*this).gc_finalize_incremental_regular_background);
        TimedHistogram::construct(&raw mut (*this).gc_finalize_incremental_memory_reducing);
        TimedHistogram::construct(&raw mut (*this).gc_finalize_incremental_memory_reducing_foreground);
        TimedHistogram::construct(&raw mut (*this).gc_finalize_incremental_memory_reducing_background);
        TimedHistogram::construct(&raw mut (*this).gc_finalize_incremental_memory_measure);
        TimedHistogram::construct(&raw mut (*this).gc_finalize_incremental_memory_measure_foreground);
        TimedHistogram::construct(&raw mut (*this).gc_finalize_incremental_memory_measure_background);
        TimedHistogram::construct(&raw mut (*this).gc_finalize_non_incremental_regular);
        TimedHistogram::construct(&raw mut (*this).gc_finalize_non_incremental_regular_foreground);
        TimedHistogram::construct(&raw mut (*this).gc_finalize_non_incremental_regular_background);
        TimedHistogram::construct(&raw mut (*this).gc_finalize_non_incremental_memory_reducing);
        TimedHistogram::construct(&raw mut (*this).gc_finalize_non_incremental_memory_reducing_foreground);
        TimedHistogram::construct(&raw mut (*this).gc_finalize_non_incremental_memory_reducing_background);
        TimedHistogram::construct(&raw mut (*this).gc_finalize_non_incremental_memory_measure);
        TimedHistogram::construct(&raw mut (*this).gc_finalize_non_incremental_memory_measure_foreground);
        TimedHistogram::construct(&raw mut (*this).gc_finalize_non_incremental_memory_measure_background);
        TimedHistogram::construct(&raw mut (*this).measure_memory_delay_ms);
        TimedHistogram::construct(&raw mut (*this).gc_time_to_global_safepoint);
        TimedHistogram::construct(&raw mut (*this).gc_time_to_safepoint);
        TimedHistogram::construct(&raw mut (*this).gc_time_to_collection_on_background);
        TimedHistogram::construct(&raw mut (*this).maglev_optimize_prepare);
        TimedHistogram::construct(&raw mut (*this).maglev_optimize_execute);
        TimedHistogram::construct(&raw mut (*this).maglev_optimize_finalize);
        TimedHistogram::construct(&raw mut (*this).maglev_optimize_total_time);
        TimedHistogram::construct(&raw mut (*this).turbofan_optimize_prepare);
        TimedHistogram::construct(&raw mut (*this).turbofan_optimize_execute);
        TimedHistogram::construct(&raw mut (*this).turbofan_optimize_finalize);
        TimedHistogram::construct(&raw mut (*this).turbofan_optimize_total_foreground);
        TimedHistogram::construct(&raw mut (*this).turbofan_optimize_total_background);
        TimedHistogram::construct(&raw mut (*this).turbofan_optimize_total_time);
        TimedHistogram::construct(&raw mut (*this).turbofan_optimize_non_concurrent_total_time);
        TimedHistogram::construct(&raw mut (*this).turbofan_optimize_concurrent_total_time);
        TimedHistogram::construct(&raw mut (*this).turbofan_osr_prepare);
        TimedHistogram::construct(&raw mut (*this).turbofan_osr_execute);
        TimedHistogram::construct(&raw mut (*this).turbofan_osr_finalize);
        TimedHistogram::construct(&raw mut (*this).turbofan_osr_total_time);
        TimedHistogram::construct(&raw mut (*this).wasm_compile_asm_module_time);
        TimedHistogram::construct(&raw mut (*this).wasm_compile_wasm_module_time);
        TimedHistogram::construct(&raw mut (*this).wasm_async_compile_wasm_module_time);
        TimedHistogram::construct(&raw mut (*this).wasm_streaming_compile_wasm_module_time);
        TimedHistogram::construct(&raw mut (*this).wasm_streaming_finish_wasm_module_time);
        TimedHistogram::construct(&raw mut (*this).wasm_compile_asm_function_time);
        TimedHistogram::construct(&raw mut (*this).wasm_compile_wasm_function_time);
        TimedHistogram::construct(&raw mut (*this).wasm_compile_huge_function_time);
        TimedHistogram::construct(&raw mut (*this).wasm_instantiate_wasm_module_time);
        TimedHistogram::construct(&raw mut (*this).wasm_instantiate_asm_module_time);
        TimedHistogram::construct(&raw mut (*this).wasm_lazy_compile_time);
        TimedHistogram::construct(&raw mut (*this).compile_script_with_produce_cache);
        TimedHistogram::construct(&raw mut (*this).compile_script_with_isolate_cache_hit);
        TimedHistogram::construct(&raw mut (*this).compile_script_with_consume_cache);
        TimedHistogram::construct(&raw mut (*this).compile_script_consume_failed);
        TimedHistogram::construct(&raw mut (*this).compile_script_no_cache_other);
        TimedHistogram::construct(&raw mut (*this).compile_script_no_cache_because_inline_script);
        TimedHistogram::construct(&raw mut (*this).compile_script_no_cache_because_script_too_small);
        TimedHistogram::construct(&raw mut (*this).compile_script_no_cache_because_cache_too_cold);
        TimedHistogram::construct(&raw mut (*this).compile_script_streaming_finalization);
        TimedHistogram::construct(&raw mut (*this).compile_script_on_background);
        TimedHistogram::construct(&raw mut (*this).compile_script_on_background_module);
        TimedHistogram::construct(&raw mut (*this).compile_script_on_background_classic);
        TimedHistogram::construct(&raw mut (*this).compile_function_on_background);
        TimedHistogram::construct(&raw mut (*this).deserialize_script_on_background);
        TimedHistogram::construct(&raw mut (*this).deserialize_script_on_background_module);
        TimedHistogram::construct(&raw mut (*this).deserialize_script_on_background_classic);
        AggregatableHistogramTimer::construct(&raw mut (*this).compile_lazy);
        PercentageHistogram::construct(&raw mut (*this).external_fragmentation_total);
        LegacyMemoryHistogram::construct(&raw mut (*this).heap_sample_total_committed);
        LegacyMemoryHistogram::construct(&raw mut (*this).heap_sample_total_used);
        (*this).global_handles = StatsCounter::new();
        (*this).alive_after_last_gc = StatsCounter::new();
        (*this).compilation_cache_hits = StatsCounter::new();
        (*this).compilation_cache_misses = StatsCounter::new();
        (*this).compilation_cache_partial_hits = StatsCounter::new();
        (*this).deopts = StatsCounter::new();
        (*this).utility_deopts = StatsCounter::new();
        (*this).objs_since_last_young = StatsCounter::new();
        (*this).objs_since_last_full = StatsCounter::new();
        (*this).gc_compactor_caused_by_request = StatsCounter::new();
        (*this).gc_compactor_caused_by_promoted_data = StatsCounter::new();
        (*this).gc_compactor_caused_by_oldspace_exhaustion = StatsCounter::new();
        (*this).enum_cache_hits = StatsCounter::new();
        (*this).enum_cache_misses = StatsCounter::new();
        (*this).maps_created = StatsCounter::new();
        (*this).megamorphic_stub_cache_updates = StatsCounter::new();
        (*this).regexp_entry_runtime = StatsCounter::new();
        (*this).stack_interrupts = StatsCounter::new();
        (*this).new_space_bytes_available = StatsCounter::new();
        (*this).new_space_bytes_committed = StatsCounter::new();
        (*this).new_space_bytes_used = StatsCounter::new();
        (*this).old_space_bytes_available = StatsCounter::new();
        (*this).old_space_bytes_committed = StatsCounter::new();
        (*this).old_space_bytes_used = StatsCounter::new();
        (*this).code_space_bytes_available = StatsCounter::new();
        (*this).code_space_bytes_committed = StatsCounter::new();
        (*this).code_space_bytes_used = StatsCounter::new();
        (*this).map_space_bytes_available = StatsCounter::new();
        (*this).map_space_bytes_committed = StatsCounter::new();
        (*this).map_space_bytes_used = StatsCounter::new();
        (*this).lo_space_bytes_available = StatsCounter::new();
        (*this).lo_space_bytes_committed = StatsCounter::new();
        (*this).lo_space_bytes_used = StatsCounter::new();
        (*this).wasm_generated_code_size = StatsCounter::new();
        (*this).wasm_reloc_size = StatsCounter::new();
        (*this).wasm_deopt_data_size = StatsCounter::new();
        (*this).wasm_lazily_compiled_functions = StatsCounter::new();
        (*this).wasm_compiled_export_wrapper = StatsCounter::new();
        (*this).write_barriers = StatsCounter::new();
        (*this).regexp_entry_native = StatsCounter::new();
        (*this).megamorphic_stub_cache_probes = StatsCounter::new();
        (*this).megamorphic_stub_cache_misses = StatsCounter::new();
        (*this).number_string_cache_smi_probes = StatsCounter::new();
        (*this).number_string_cache_smi_misses = StatsCounter::new();
        (*this).number_string_cache_double_probes = StatsCounter::new();
        (*this).number_string_cache_double_misses = StatsCounter::new();
        (*this).isolate = isolate;
        StatsTable::construct(&raw mut (*this).stats_table, this);
        let mut init = CountersInitializer::new(this);
        CountersVisitor::start(&raw mut init.base);
    }
}

impl Construct<Isolate> for Counters {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, isolate: *mut Isolate) { Counters::construct(this, isolate) }
}

impl StatsCounterResetter {
    pub unsafe fn visit_stats_counter(this: *mut Self, counter: *mut StatsCounter, caption: *const i8) {
        StatsCounter::reset(counter);
    }
}

impl Counters {
    /// Register an application-defined function for recording
    /// subsequent counter statistics. Note: Must be called on the main
    /// thread.
    pub unsafe fn reset_counter_function(this: *mut Self, f: Option<unsafe fn(*const i8) -> *mut i32>) {
        StatsTable::set_counter_function(&raw mut (*this).stats_table, f);
        let mut resetter = StatsCounterResetter::new(this);
        CountersVisitor::start(&raw mut resetter.base);
    }
}

impl HistogramResetter {
    pub unsafe fn visit_histogram(this: *mut Self, histogram: *mut Histogram, caption: *const i8) {
        Histogram::reset(histogram);
    }
}

impl Counters {
    /// Register an application-defined function to create histograms for
    /// recording subsequent histogram samples. Note: Must be called on
    /// the main thread.
    pub unsafe fn reset_create_histogram_function(
        this: *mut Self,
        f: Option<unsafe fn(*const i8, i32, i32, usize) -> *mut rt::c_void>,
    ) {
        StatsTable::set_create_histogram_function(&raw mut (*this).stats_table, f);
        let mut resetter = HistogramResetter::new(this);
        CountersVisitor::start(&raw mut resetter.base);
    }
}

impl CountersVisitor {
    pub unsafe fn start(this: *mut Self) {
        ((**(this as *const *const CountersVisitorVtable)).visit_stats_counters)(this);
        ((**(this as *const *const CountersVisitorVtable)).visit_histograms)(this);
    }

    pub unsafe fn visit_histograms(this: *mut Self) {
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).code_cache_reject_reason,
            c"V8.CodeCacheRejectReason".as_ptr(),
            1,
            9,
            9,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).incremental_marking_reason,
            c"V8.GCIncrementalMarkingReason".as_ptr(),
            0,
            GARBAGE_COLLECTION_REASON_MAX_VALUE,
            GARBAGE_COLLECTION_REASON_MAX_VALUE + 1,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).incremental_marking_sum,
            c"V8.GCIncrementalMarkingSum".as_ptr(),
            0,
            10000,
            101,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).mark_compact_reason,
            c"V8.GCMarkCompactReason".as_ptr(),
            0,
            GARBAGE_COLLECTION_REASON_MAX_VALUE,
            GARBAGE_COLLECTION_REASON_MAX_VALUE + 1,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_clear,
            c"V8.GCFinalizeMC.Clear".as_ptr(),
            0,
            10000,
            101,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_epilogue,
            c"V8.GCFinalizeMC.Epilogue".as_ptr(),
            0,
            10000,
            101,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_evacuate,
            c"V8.GCFinalizeMC.Evacuate".as_ptr(),
            0,
            10000,
            101,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_finish,
            c"V8.GCFinalizeMC.Finish".as_ptr(),
            0,
            10000,
            101,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_mark,
            c"V8.GCFinalizeMC.Mark".as_ptr(),
            0,
            10000,
            101,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_prologue,
            c"V8.GCFinalizeMC.Prologue".as_ptr(),
            0,
            10000,
            101,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_sweep,
            c"V8.GCFinalizeMC.Sweep".as_ptr(),
            0,
            10000,
            101,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).gc_scavenger_scavenge_main,
            c"V8.GCScavenger.ScavengeMain".as_ptr(),
            0,
            10000,
            101,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).gc_scavenger_scavenge_roots,
            c"V8.GCScavenger.ScavengeRoots".as_ptr(),
            0,
            10000,
            101,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_functions_per_asm_module,
            c"V8.WasmFunctionsPerModule.asm".as_ptr(),
            1,
            1000000,
            51,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_functions_per_wasm_module,
            c"V8.WasmFunctionsPerModule.wasm".as_ptr(),
            1,
            1000000,
            51,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).array_buffer_big_allocations,
            c"V8.ArrayBufferLargeAllocations".as_ptr(),
            0,
            4096,
            13,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).array_buffer_new_size_failures,
            c"V8.ArrayBufferNewSizeFailures".as_ptr(),
            0,
            4096,
            13,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_wasm_huge_function_size_bytes,
            c"V8.WasmHugeFunctionSizeBytes.wasm".as_ptr(),
            100 * KB,
            GB,
            51,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_wasm_module_size_bytes,
            c"V8.WasmModuleSizeBytes.wasm".as_ptr(),
            1,
            GB,
            51,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_compile_huge_function_peak_memory_bytes,
            c"V8.WasmCompileHugeFunctionPeakMemoryBytes".as_ptr(),
            1,
            GB,
            51,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).asm_module_size_bytes,
            c"V8.AsmModuleSizeBytes".as_ptr(),
            1,
            GB,
            51,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).compile_script_cache_behaviour,
            c"V8.CompileScript.CacheBehaviour".as_ptr(),
            0,
            22,
            23,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_memory_allocation_result,
            c"V8.WasmMemoryAllocationResult".as_ptr(),
            0,
            3,
            4,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_module_code_size_mb,
            c"V8.WasmModuleCodeSizeMiB".as_ptr(),
            0,
            1024,
            64,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_module_code_size_kb,
            c"V8.WasmModuleCodeSizeKiB".as_ptr(),
            0,
            1024 * 100,
            101,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_module_metadata_size_kb,
            c"V8.WasmModuleMetadataSizeKiB".as_ptr(),
            0,
            1024 * 100,
            101,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_engine_metadata_size_kb,
            c"V8.WasmEngineMetadataSizeKiB".as_ptr(),
            0,
            1024 * 100,
            101,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_module_freed_code_size_percent,
            c"V8.WasmModuleCodeSizePercentFreed".as_ptr(),
            0,
            100,
            32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_module_num_triggered_code_gcs,
            c"V8.WasmModuleNumberOfCodeGCsTriggered".as_ptr(),
            1,
            128,
            20,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_module_num_code_spaces,
            c"V8.WasmModuleNumberOfCodeSpaces".as_ptr(),
            1,
            128,
            20,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_deopts_executed,
            c"V8.WasmDeoptsExecutedCount".as_ptr(),
            0,
            10000,
            51,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_deopts_per_function,
            c"V8.WasmDeoptsPerFunction".as_ptr(),
            0,
            500,
            21,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_revec_conversion_percent,
            c"V8.WasmRevecConversionPercent".as_ptr(),
            0,
            101,
            32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_modules_per_isolate,
            c"V8.WasmModulesPerIsolate".as_ptr(),
            1,
            1024,
            30,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_modules_per_engine,
            c"V8.WasmModulesPerEngine".as_ptr(),
            1,
            1024,
            30,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).liftoff_bailout_reasons,
            c"V8.LiftoffBailoutReasons".as_ptr(),
            0,
            20,
            21,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_memory_protection_keys_support,
            c"V8.WasmMemoryProtectionKeysSupport".as_ptr(),
            0,
            1,
            2,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_avx2_support,
            c"V8.WasmAvx2Support".as_ptr(),
            0,
            1,
            2,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).turbofan_ticks,
            c"V8.TurboFan1KTicks".as_ptr(),
            0,
            100000,
            200,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).regexp_backtracks,
            c"V8.RegExpBacktracks".as_ptr(),
            1,
            100000000,
            50,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_cache_count,
            c"V8.WasmCacheCount".as_ptr(),
            0,
            100,
            101,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).external_pointers_count,
            c"V8.SandboxedExternalPointersCount".as_ptr(),
            0,
            MAX_EXTERNAL_POINTERS as i32,
            101,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).trusted_pointers_count,
            c"V8.SandboxedTrustedPointersCount".as_ptr(),
            0,
            MAX_TRUSTED_POINTERS as i32,
            101,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).cppheap_pointers_count,
            c"V8.SandboxedCppHeapPointersCount".as_ptr(),
            0,
            MAX_CPP_HEAP_POINTERS as i32,
            101,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).js_dispatch_table_entries_count,
            c"V8.JSDispatchTableEntriesCount".as_ptr(),
            0,
            MAX_JS_DISPATCH_ENTRIES as i32,
            101,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).external_pointer_table_compaction_outcome,
            c"V8.ExternalPointerTableCompactionOutcome".as_ptr(),
            0,
            2,
            3,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_compilation_method,
            c"V8.WasmCompilationMethod".as_ptr(),
            0,
            4,
            5,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).esm_modules_per_page,
            c"V8.ESMModulesPerPage".as_ptr(),
            1,
            1024,
            30,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit)(
            this,
            &raw mut (*Self::counters(this)).esm_import_graph_depth,
            c"V8.ESMImportGraphDepth".as_ptr(),
            1,
            128,
            20,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_5)(
            this,
            &raw mut (*Self::counters(this)).external_fragmentation_total,
            c"V8.MemoryExternalFragmentationTotal".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_6)(
            this,
            &raw mut (*Self::counters(this)).heap_sample_total_committed,
            c"V8.MemoryHeapSampleTotalCommitted".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_6)(
            this,
            &raw mut (*Self::counters(this)).heap_sample_total_used,
            c"V8.MemoryHeapSampleTotalUsed".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).gc_incremental_marking,
            c"V8.GCIncrementalMarking".as_ptr(),
            10000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).gc_incremental_marking_start,
            c"V8.GCIncrementalMarkingStart".as_ptr(),
            10000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).gc_minor_incremental_marking_start,
            c"V8.GCMinorIncrementalMarkingStart".as_ptr(),
            10000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).gc_low_memory_notification,
            c"V8.GCLowMemoryNotification".as_ptr(),
            10000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).collect_source_positions,
            c"V8.CollectSourcePositions".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile,
            c"V8.CompileMicroSeconds".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_eval,
            c"V8.CompileEvalMicroSeconds".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_serialize,
            c"V8.CompileSerializeMicroSeconds".as_ptr(),
            100000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_deserialize,
            c"V8.CompileDeserializeMicroSeconds".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_deserialize_module,
            c"V8.CompileDeserializeMicroSeconds.Module".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_deserialize_classic,
            c"V8.CompileDeserializeMicroSeconds.Classic".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_deserialize_main_thread,
            c"V8.CompileDeserializeMicroSeconds.MainThread".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_deserialize_main_thread_module,
            c"V8.CompileDeserializeMicroSeconds.MainThread.Module".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_deserialize_main_thread_classic,
            c"V8.CompileDeserializeMicroSeconds.MainThread.Classic".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).snapshot_decompress,
            c"V8.SnapshotDecompressMicroSeconds".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).snapshot_deserialize_rospace,
            c"V8.SnapshotDeserializeRoSpaceMicroSeconds".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).snapshot_deserialize_isolate,
            c"V8.SnapshotDeserializeIsolateMicroSeconds".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).snapshot_deserialize_context,
            c"V8.SnapshotDeserializeContextMicroSeconds".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_script,
            c"V8.CompileScriptMicroSeconds".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_script_module,
            c"V8.CompileScriptMicroSeconds.Module".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_script_classic,
            c"V8.CompileScriptMicroSeconds.Classic".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_script_main_thread,
            c"V8.CompileScriptMicroSeconds.MainThread".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_script_main_thread_module,
            c"V8.CompileScriptMicroSeconds.MainThread.Module".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_script_main_thread_classic,
            c"V8.CompileScriptMicroSeconds.MainThread.Classic".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_3)(
            this,
            &raw mut (*Self::counters(this)).execute,
            c"V8.ExecuteMicroSeconds".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_incremental_regular,
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.Regular".as_ptr(),
            10000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_incremental_regular_foreground,
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.Regular.Foreground".as_ptr(),
            10000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_incremental_regular_background,
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.Regular.Background".as_ptr(),
            10000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_incremental_memory_reducing,
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.ReduceMemory".as_ptr(),
            10000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_incremental_memory_reducing_foreground,
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.ReduceMemory.Foreground".as_ptr(),
            10000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_incremental_memory_reducing_background,
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.ReduceMemory.Background".as_ptr(),
            10000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_incremental_memory_measure,
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.MeasureMemory".as_ptr(),
            10000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_incremental_memory_measure_foreground,
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.MeasureMemory .Foreground".as_ptr(),
            10000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_incremental_memory_measure_background,
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.MeasureMemory .Background".as_ptr(),
            10000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_non_incremental_regular,
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.Regular".as_ptr(),
            10000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_non_incremental_regular_foreground,
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.Regular.Foreground".as_ptr(),
            10000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_non_incremental_regular_background,
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.Regular.Background".as_ptr(),
            10000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_non_incremental_memory_reducing,
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.ReduceMemory".as_ptr(),
            10000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_non_incremental_memory_reducing_foreground,
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.ReduceMemory .Foreground".as_ptr(),
            10000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_non_incremental_memory_reducing_background,
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.ReduceMemory .Background".as_ptr(),
            10000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_non_incremental_memory_measure,
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.MeasureMemory".as_ptr(),
            10000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_non_incremental_memory_measure_foreground,
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.MeasureMemory .Foreground".as_ptr(),
            10000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_non_incremental_memory_measure_background,
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.MeasureMemory .Background".as_ptr(),
            10000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).measure_memory_delay_ms,
            c"V8.MeasureMemoryDelayMilliseconds".as_ptr(),
            100000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_time_to_global_safepoint,
            c"V8.GC.TimeToGlobalSafepoint".as_ptr(),
            10000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_time_to_safepoint,
            c"V8.GC.TimeToSafepoint".as_ptr(),
            10000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_time_to_collection_on_background,
            c"V8.GC.TimeToCollectionOnBackground".as_ptr(),
            10000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).maglev_optimize_prepare,
            c"V8.MaglevOptimizePrepare".as_ptr(),
            100000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).maglev_optimize_execute,
            c"V8.MaglevOptimizeExecute".as_ptr(),
            100000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).maglev_optimize_finalize,
            c"V8.MaglevOptimizeFinalize".as_ptr(),
            100000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).maglev_optimize_total_time,
            c"V8.MaglevOptimizeTotalTime".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_optimize_prepare,
            c"V8.TurboFanOptimizePrepare".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_optimize_execute,
            c"V8.TurboFanOptimizeExecute".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_optimize_finalize,
            c"V8.TurboFanOptimizeFinalize".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_optimize_total_foreground,
            c"V8.TurboFanOptimizeTotalForeground".as_ptr(),
            10000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_optimize_total_background,
            c"V8.TurboFanOptimizeTotalBackground".as_ptr(),
            10000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_optimize_total_time,
            c"V8.TurboFanOptimizeTotalTime".as_ptr(),
            10000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_optimize_non_concurrent_total_time,
            c"V8.TurboFanOptimizeNonConcurrentTotalTime".as_ptr(),
            10000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_optimize_concurrent_total_time,
            c"V8.TurboFanOptimizeConcurrentTotalTime".as_ptr(),
            10000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_osr_prepare,
            c"V8.TurboFanOptimizeForOnStackReplacementPrepare".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_osr_execute,
            c"V8.TurboFanOptimizeForOnStackReplacementExecute".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_osr_finalize,
            c"V8.TurboFanOptimizeForOnStackReplacementFinalize".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_osr_total_time,
            c"V8.TurboFanOptimizeForOnStackReplacementTotalTime".as_ptr(),
            10000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).wasm_compile_asm_module_time,
            c"V8.WasmCompileModuleMicroSeconds.asm".as_ptr(),
            10000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).wasm_compile_wasm_module_time,
            c"V8.WasmCompileModuleMicroSeconds.wasm".as_ptr(),
            10000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).wasm_async_compile_wasm_module_time,
            c"V8.WasmCompileModuleAsyncMicroSeconds".as_ptr(),
            100000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).wasm_streaming_compile_wasm_module_time,
            c"V8.WasmCompileModuleStreamingMicroSeconds".as_ptr(),
            100000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).wasm_streaming_finish_wasm_module_time,
            c"V8.WasmFinishModuleStreamingMicroSeconds".as_ptr(),
            100000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).wasm_compile_asm_function_time,
            c"V8.WasmCompileFunctionMicroSeconds.asm".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).wasm_compile_wasm_function_time,
            c"V8.WasmCompileFunctionMicroSeconds.wasm".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).wasm_compile_huge_function_time,
            c"V8.WasmCompileHugeFunctionMilliSeconds".as_ptr(),
            100000,
            TimedHistogramResolution::MILLISECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).wasm_instantiate_wasm_module_time,
            c"V8.WasmInstantiateModuleMicroSeconds.wasm".as_ptr(),
            10000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).wasm_instantiate_asm_module_time,
            c"V8.WasmInstantiateModuleMicroSeconds.asm".as_ptr(),
            10000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).wasm_lazy_compile_time,
            c"V8.WasmLazyCompileTimeMicroSeconds".as_ptr(),
            100000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_with_produce_cache,
            c"V8.CompileScriptMicroSeconds.ProduceCache".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_with_isolate_cache_hit,
            c"V8.CompileScriptMicroSeconds.IsolateCacheHit".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_with_consume_cache,
            c"V8.CompileScriptMicroSeconds.ConsumeCache".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_consume_failed,
            c"V8.CompileScriptMicroSeconds.ConsumeCache.Failed".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_no_cache_other,
            c"V8.CompileScriptMicroSeconds.NoCache.Other".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_no_cache_because_inline_script,
            c"V8.CompileScriptMicroSeconds.NoCache.InlineScript".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_no_cache_because_script_too_small,
            c"V8.CompileScriptMicroSeconds.NoCache.ScriptTooSmall".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_no_cache_because_cache_too_cold,
            c"V8.CompileScriptMicroSeconds.NoCache.CacheTooCold".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_streaming_finalization,
            c"V8.CompileScriptMicroSeconds.StreamingFinalization".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_on_background,
            c"V8.CompileScriptMicroSeconds.BackgroundThread".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_on_background_module,
            c"V8.CompileScriptMicroSeconds.BackgroundThread.Module".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_on_background_classic,
            c"V8.CompileScriptMicroSeconds.BackgroundThread.Classic".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_function_on_background,
            c"V8.CompileFunctionMicroSeconds.BackgroundThread".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).deserialize_script_on_background,
            c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).deserialize_script_on_background_module,
            c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Module".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_2)(
            this,
            &raw mut (*Self::counters(this)).deserialize_script_on_background_classic,
            c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Classic".as_ptr(),
            1000000,
            TimedHistogramResolution::MICROSECOND as i32,
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_4)(
            this,
            &raw mut (*Self::counters(this)).compile_lazy,
            c"V8.CompileLazyMicroSeconds".as_ptr(),
        );
    }

    pub unsafe fn visit_stats_counters(this: *mut Self) {
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).global_handles,
            c"c:V8.GlobalHandles".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).alive_after_last_gc,
            c"c:V8.AliveAfterLastGC".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).compilation_cache_hits,
            c"c:V8.CompilationCacheHits".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).compilation_cache_misses,
            c"c:V8.CompilationCacheMisses".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).compilation_cache_partial_hits,
            c"c:V8.CompilationCachePartialHits".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).deopts,
            c"c:V8.Deopts".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).utility_deopts,
            c"c:V8.UtilityDeopts".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).objs_since_last_young,
            c"c:V8.ObjsSinceLastYoung".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).objs_since_last_full,
            c"c:V8.ObjsSinceLastFull".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).gc_compactor_caused_by_request,
            c"c:V8.GCCompactorCausedByRequest".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).gc_compactor_caused_by_promoted_data,
            c"c:V8.GCCompactorCausedByPromotedData".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).gc_compactor_caused_by_oldspace_exhaustion,
            c"c:V8.GCCompactorCausedByOldspaceExhaustion".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).enum_cache_hits,
            c"c:V8.EnumCacheHits".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).enum_cache_misses,
            c"c:V8.EnumCacheMisses".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).maps_created,
            c"c:V8.MapsCreated".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).megamorphic_stub_cache_updates,
            c"c:V8.MegamorphicStubCacheUpdates".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).regexp_entry_runtime,
            c"c:V8.RegExpEntryRuntime".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).stack_interrupts,
            c"c:V8.StackInterrupts".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).new_space_bytes_available,
            c"c:V8.MemoryNewSpaceBytesAvailable".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).new_space_bytes_committed,
            c"c:V8.MemoryNewSpaceBytesCommitted".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).new_space_bytes_used,
            c"c:V8.MemoryNewSpaceBytesUsed".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).old_space_bytes_available,
            c"c:V8.MemoryOldSpaceBytesAvailable".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).old_space_bytes_committed,
            c"c:V8.MemoryOldSpaceBytesCommitted".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).old_space_bytes_used,
            c"c:V8.MemoryOldSpaceBytesUsed".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).code_space_bytes_available,
            c"c:V8.MemoryCodeSpaceBytesAvailable".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).code_space_bytes_committed,
            c"c:V8.MemoryCodeSpaceBytesCommitted".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).code_space_bytes_used,
            c"c:V8.MemoryCodeSpaceBytesUsed".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).map_space_bytes_available,
            c"c:V8.MemoryMapSpaceBytesAvailable".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).map_space_bytes_committed,
            c"c:V8.MemoryMapSpaceBytesCommitted".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).map_space_bytes_used,
            c"c:V8.MemoryMapSpaceBytesUsed".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).lo_space_bytes_available,
            c"c:V8.MemoryLoSpaceBytesAvailable".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).lo_space_bytes_committed,
            c"c:V8.MemoryLoSpaceBytesCommitted".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).lo_space_bytes_used,
            c"c:V8.MemoryLoSpaceBytesUsed".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).wasm_generated_code_size,
            c"c:V8.WasmGeneratedCodeBytes".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).wasm_reloc_size,
            c"c:V8.WasmRelocBytes".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).wasm_deopt_data_size,
            c"c:V8.WasmDeoptDataBytes".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).wasm_lazily_compiled_functions,
            c"c:V8.WasmLazilyCompiledFunctions".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).wasm_compiled_export_wrapper,
            c"c:V8.WasmCompiledExportWrappers".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).write_barriers,
            c"c:V8.WriteBarriers".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).regexp_entry_native,
            c"c:V8.RegExpEntryNative".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).megamorphic_stub_cache_probes,
            c"c:V8.MegamorphicStubCacheProbes".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).megamorphic_stub_cache_misses,
            c"c:V8.MegamorphicStubCacheMisses".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).number_string_cache_smi_probes,
            c"c:V8.NumberStringCacheSmiProbes".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).number_string_cache_smi_misses,
            c"c:V8.NumberStringCacheSmiMisses".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).number_string_cache_double_probes,
            c"c:V8.NumberStringCacheDoubleProbes".as_ptr(),
        );
        ((**(this as *const *const CountersVisitorVtable)).visit_7)(
            this,
            &raw mut (*Self::counters(this)).number_string_cache_double_misses,
            c"c:V8.NumberStringCacheDoubleMisses".as_ptr(),
        );
    }

    pub unsafe fn visit_histogram_(
        this: *mut Self,
        histogram: *mut Histogram,
        caption: *const i8,
        min: i32,
        max: i32,
        num_buckets: i32,
    ) {
        ((**(this as *const *const CountersVisitorVtable)).visit_histogram)(this, histogram, caption);
    }

    pub unsafe fn visit_timed_histogram(
        this: *mut Self,
        histogram: *mut TimedHistogram,
        caption: *const i8,
        max: i32,
        res: TimedHistogramResolution,
    ) {
        ((**(this as *const *const CountersVisitorVtable)).visit_histogram)(this, histogram as *mut Histogram, caption);
    }

    pub unsafe fn visit_nested_timed_histogram(
        this: *mut Self,
        histogram: *mut NestedTimedHistogram,
        caption: *const i8,
        max: i32,
        res: TimedHistogramResolution,
    ) {
        ((**(this as *const *const CountersVisitorVtable)).visit_histogram)(
            this,
            &raw mut (*histogram).base.base,
            caption,
        );
    }

    pub unsafe fn visit(this: *mut Self, histogram: *mut AggregatableHistogramTimer, caption: *const i8) {
        ((**(this as *const *const CountersVisitorVtable)).visit_histogram)(this, histogram as *mut Histogram, caption);
    }

    pub unsafe fn visit_percentage_histogram(this: *mut Self, histogram: *mut PercentageHistogram, caption: *const i8) {
        ((**(this as *const *const CountersVisitorVtable)).visit_histogram)(this, histogram as *mut Histogram, caption);
    }

    pub unsafe fn visit_legacy_memory_histogram(
        this: *mut Self,
        histogram: *mut LegacyMemoryHistogram,
        caption: *const i8,
    ) {
        ((**(this as *const *const CountersVisitorVtable)).visit_histogram)(this, histogram as *mut Histogram, caption);
    }

    pub unsafe fn visit_stats_counter_(this: *mut Self, counter: *mut StatsCounter, caption: *const i8) {
        ((**(this as *const *const CountersVisitorVtable)).visit_stats_counter)(this, counter, caption);
    }
}

impl DelayedCounterUpdates {
    #[inline(never)]
    pub unsafe fn publish_impl(this: *mut Self, isolate: *mut Isolate) {
        rt::scoped!(VectorHistogramUpdate, updates = VectorHistogramUpdate::new());
        {
            let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
            VectorHistogramUpdate::swap(&raw mut updates, &raw mut (*this).outstanding_updates);
            AtomicBaseBool::store(&raw mut (*this).has_updates.base, false, MEMORY_ORDER_RELAXED);
        }
        for update in rt::each(
            VectorHistogramUpdate::begin(&raw mut updates).__i,
            VectorHistogramUpdate::end(&raw mut updates).__i,
        ) {
            let histogram_update = get_if_5::<VariantTimedHistogramUpdate, HistogramUpdate, 0>(update);
            if !histogram_update.is_null() {
                let object = Isolate::counters(isolate);
                let histogram: *mut Histogram =
                    (*histogram_update).fn_.get::<unsafe fn(*mut Counters) -> *mut Histogram, _>(object)(
                        (*histogram_update).fn_.adjust(object),
                    );
                Histogram::add_sample(histogram, (*histogram_update).sample);
            } else {
                let timed_histogram_update = get_if_5::<VariantTimedHistogramUpdate, TimedHistogramUpdate, 1>(update);
                if !timed_histogram_update.is_null() {
                    let object = Isolate::counters(isolate);
                    let histogram: *mut TimedHistogram = (*timed_histogram_update).fn_.get::<unsafe fn(
                        *mut Counters,
                    )
                        -> *mut TimedHistogram, _>(
                        object
                    )(
                        (*timed_histogram_update).fn_.adjust(object)
                    );
                    TimedHistogram::add_timed_sample(histogram, (*timed_histogram_update).sample);
                } else {
                    let stats_counter_update = *get_v_3::<VariantTimedHistogramUpdate, StatsCounterUpdate, 2>(update);
                    let object = Isolate::counters(isolate);
                    let stats_counter: *mut StatsCounter =
                        stats_counter_update.fn_.get::<unsafe fn(*mut Counters) -> *mut StatsCounter, _>(object)(
                            stats_counter_update.fn_.adjust(object),
                        );
                    StatsCounter::increment(stats_counter, stats_counter_update.increment);
                }
            }
        }
    }
}
