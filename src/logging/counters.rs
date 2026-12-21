// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/counters.cc, src/logging/counters.h

use std::ptr;
use crate::include::v8_callbacks::LogEventStatus;
use crate::include::v8_internal::{
    GARBAGE_COLLECTION_REASON_MAX_VALUE, GB, KB, MAX_CPP_HEAP_POINTERS, MAX_EXTERNAL_POINTERS, MAX_TRUSTED_POINTERS,
};
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicBool, AtomicPtr, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE,
    MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{allocator, enable_shared_from_this};
use crate::lib::variant::{
    CopyAssignmentStatsCounterUpdate, UnionTimedHistogramUpdate, VariantStatsCounterUpdate, __impl, get_if_2,
    get_stats_counter_update,
};
use crate::lib::vector::vector;
use crate::src::base::atomic_utils::as_atomic_ptr;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::TimeDelta;
use crate::src::common::globals::MAX_JS_DISPATCH_ENTRIES;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::logging::counters_scopes::NestedTimedHistogramScope;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::runtime_call_stats::{RuntimeCallStats, WorkerThreadRuntimeCallStats};
use rt::{Place as _, Ptr, Text as _};

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsTable {
    pub lookup_function: Option<unsafe fn(*const i8) -> *mut i32>,
    pub create_histogram_function: Option<unsafe fn(*const i8, i32, i32, usize) -> *mut rt::c_void>,
    pub add_histogram_sample_function: Option<unsafe fn(*mut rt::c_void, i32)>,
}

impl StatsTable {
    #[cfg(not(feature = "libv8.so"))]
    /// Register an application-defined function to create histograms for
    /// recording subsequent histogram samples.
    #[inline]
    pub unsafe fn set_create_histogram_function(
        &self,
        f: Option<unsafe fn(*const i8, i32, i32, usize) -> *mut rt::c_void>,
    ) {
        self.m().create_histogram_function = f;
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Register an application-defined function to add a sample
    /// to a histogram created with create_histogram function.
    #[inline]
    pub unsafe fn set_add_histogram_sample_function(&self, f: Option<unsafe fn(*mut rt::c_void, i32)>) {
        self.m().add_histogram_sample_function = f;
    }

    /// Lookup the location of a counter by name.  If the lookup
    /// is successful, returns a non-nullptr pointer for writing the
    /// value of the counter.  Each thread calling this function
    /// may receive a different location to store it's counter.
    /// The return value must not be cached and reused across
    /// threads, although a single thread is free to cache it.
    #[inline]
    pub unsafe fn find_location(&self, name: Ptr<i8>) -> Ptr<i32> {
        if self.lookup_function.is_none() {
            return Ptr::null();
        }
        Ptr::new(rt::known(self.lookup_function)(name.raw()))
    }

    /// Create a histogram by name. If the create is successful,
    /// returns a non-nullptr pointer for use with add_histogram_sample
    /// function. min and max define the expected minimum and maximum
    /// sample values. buckets is the maximum number of buckets
    /// that the samples will be grouped into.
    #[inline]
    pub unsafe fn create_histogram(&self, name: Ptr<i8>, min: i32, max: i32, buckets: usize) -> Ptr<rt::c_void> {
        if self.create_histogram_function.is_none() {
            return Ptr::null();
        }
        Ptr::new(rt::known(self.create_histogram_function)(name.raw(), min, max, buckets))
    }

    /// Add a sample to a histogram created with the create_histogram
    /// function.
    #[inline]
    pub unsafe fn add_histogram_sample(&self, histogram: Ptr<rt::c_void>, sample: i32) {
        if self.add_histogram_sample_function.is_none() {
            return;
        }
        rt::known(self.add_histogram_sample_function)(histogram.raw(), sample);
    }
}

#[cfg(not(feature = "libv8.so"))]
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
    pub counters: Ptr<Counters>,
    pub name: Ptr<i8>,
    /// A pointer to an atomic, set atomically in {get_ptr}.
    pub ptr: AtomicPtr<Ptr<atomic<i32, __atomic_base<i32>>>>,
}

impl StatsCounter {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            counters: Ptr::null(),
            name: Ptr::null(),
            ptr: AtomicPtr::<Ptr<atomic<i32, __atomic_base<i32>>>>::from_value(Ptr::null()),
        }
    }

    #[inline]
    pub unsafe fn set(&self, value: i32) { self.get_ptr().store(value, MEMORY_ORDER_RELAXED); }

    #[inline]
    pub unsafe fn get(&self) -> i32 { self.get_ptr().load(MEMORY_ORDER_SEQ_CST) }

    #[inline]
    pub unsafe fn increment(&self, value: i32) { self.get_ptr().fetch_add(value, MEMORY_ORDER_RELAXED); }

    #[inline]
    pub unsafe fn decrement(&self, value: i32) { self.get_ptr().fetch_sub(value, MEMORY_ORDER_RELAXED); }

    /// Get the internal pointer to the counter. This is used
    /// by the code generator to emit code that manipulates a
    /// given counter without calling the runtime system.
    #[inline]
    pub unsafe fn get_internal_pointer(&self) -> Ptr<atomic<i32, __atomic_base<i32>>> { self.get_ptr() }

    #[inline]
    pub unsafe fn initialize(&self, name: Ptr<i8>, counters: Ptr<Counters>) {
        rt::dcheck!(self.counters.is_null());
        rt::dcheck!(!counters.is_null());
        // Counter names always start with "c:V8.".
        rt::dcheck!(0 == rt::memcmp(name.cast::<rt::c_void>(), c"c:V8.".p().cast::<rt::c_void>(), 5usize));
        self.m().counters = counters;
        self.m().name = name;
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Reset the cached internal pointer.
    #[inline]
    pub unsafe fn reset(&self) { self.ptr.store(Ptr::null(), MEMORY_ORDER_RELAXED); }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns the cached address of this counter location.
    #[inline]
    pub unsafe fn get_ptr(&self) -> Ptr<atomic<i32, __atomic_base<i32>>> {
        let ptr = self.ptr.load(MEMORY_ORDER_ACQUIRE);
        if !ptr.is_null() {
            return ptr;
        }
        self.setup_ptr_from_stats_table()
    }
}

#[cfg(not(feature = "libv8.so"))]
/// A Histogram represents a dynamically created histogram in the
/// StatsTable.  Note: This class is thread safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Histogram {
    pub name: Ptr<i8>,
    pub min: i32,
    pub max: i32,
    pub num_buckets: i32,
    pub histogram: AtomicPtr<Ptr<rt::c_void>>,
    pub counters: Ptr<Counters>,
    pub mutex: Mutex,
}

impl Histogram {
    #[inline]
    pub unsafe fn destroy(&self) { self.mutex.destroy(); }

    /// Returns true if this histogram is enabled.
    #[inline]
    pub unsafe fn enabled(&self) -> bool { !self.histogram.to_value().is_null() }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<i8> { self.name }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().histogram = AtomicPtr::<Ptr<rt::c_void>>::new();
        self.mutex.construct();
    }

    #[inline]
    pub unsafe fn initialize(&self, name: Ptr<i8>, min: i32, max: i32, num_buckets: i32, counters: Ptr<Counters>) {
        self.m().name = name;
        self.m().min = min;
        self.m().max = max;
        self.m().num_buckets = num_buckets;
        self.histogram.assign(Ptr::null());
        self.m().counters = counters;
        rt::dcheck!(!self.counters.is_null());
    }

    #[inline]
    pub unsafe fn counters(&self) -> Ptr<Counters> { self.counters }

    /// Reset the cached internal pointer to nullptr; the histogram will be
    /// created lazily, the first time it is needed.
    #[inline]
    pub unsafe fn reset(&self) { self.histogram.assign(Ptr::null()); }

    /// Lazily create the histogram, if it has not been created yet.
    #[inline]
    pub unsafe fn ensure_created(&self, create_new: bool) {
        if create_new && self.histogram.load(MEMORY_ORDER_ACQUIRE).is_null() {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            if self.histogram.load(MEMORY_ORDER_RELAXED).is_null() {
                self.histogram.store(self.create_histogram(), MEMORY_ORDER_RELEASE);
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

rt::derives!(PercentageHistogram, base: Histogram);

impl PercentageHistogram {
    #[inline]
    pub unsafe fn construct(&self) { Histogram::construct(self); }

    #[inline]
    pub unsafe fn destroy(&self) { Histogram::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LegacyMemoryHistogram {
    pub base: Histogram,
}

rt::derives!(LegacyMemoryHistogram, base: Histogram);

impl LegacyMemoryHistogram {
    #[inline]
    pub unsafe fn construct(&self) { Histogram::construct(self); }

    #[inline]
    pub unsafe fn destroy(&self) { Histogram::destroy(self); }
}

impl TimedHistogramResolution {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::MILLISECOND as i32 || number > Self::MICROSECOND as i32 {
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

rt::derives!(TimedHistogram, base: Histogram);

impl TimedHistogram {
    #[inline]
    pub unsafe fn destroy(&self) { Histogram::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) { Histogram::construct(self); }

    #[inline]
    pub unsafe fn initialize(
        &self,
        name: Ptr<i8>,
        min: i32,
        max: i32,
        resolution: TimedHistogramResolution,
        num_buckets: i32,
        counters: Ptr<Counters>,
    ) {
        Histogram::initialize(self, name, min, max, num_buckets, counters);
        self.m().resolution = resolution;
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
    pub current: Ptr<NestedTimedHistogramScope>,
}

rt::derives!(NestedTimedHistogram, base: TimedHistogram);

impl NestedTimedHistogram {
    #[inline]
    pub unsafe fn destroy(&self) { TimedHistogram::destroy(self); }

    /// Note: public for testing purposes only.
    #[inline]
    pub unsafe fn construct_with_name(
        &self,
        name: Ptr<i8>,
        min: i32,
        max: i32,
        resolution: TimedHistogramResolution,
        num_buckets: i32,
        counters: Ptr<Counters>,
    ) {
        *self.m() = rt::zeroed!(Self);
        self.construct();
        self.initialize(name, min, max, resolution, num_buckets, counters);
    }

    #[inline]
    pub unsafe fn enter(&self, next: Ptr<NestedTimedHistogramScope>) -> Ptr<NestedTimedHistogramScope> {
        let previous = self.current;
        self.m().current = next;
        previous
    }

    #[inline]
    pub unsafe fn leave(&self, previous: Ptr<NestedTimedHistogramScope>) { self.m().current = previous; }

    #[inline]
    pub unsafe fn construct(&self) {
        TimedHistogram::construct(self);
        self.m().current = Ptr::null();
    }
}

impl rt::Destroy for NestedTimedHistogram {
    #[inline(always)]
    unsafe fn destroy(this: *mut NestedTimedHistogram) { NestedTimedHistogram::destroy(&*this) }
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

rt::derives!(AggregatableHistogramTimer, base: Histogram);

impl AggregatableHistogramTimer {
    #[inline]
    pub unsafe fn destroy(&self) { Histogram::destroy(self); }

    /// Start/stop the "outer" scope.
    #[inline]
    pub unsafe fn start(&self) { self.m().time = TimeDelta::new(); }

    #[inline]
    pub unsafe fn stop(&self) {
        if !self.time.eq(TimeDelta::new()) {
            // Only add non-zero samples, since zero samples represent situations
            // where there were no aggregated samples added.
            self.add_sample(self.time.in_microseconds() as i32);
        }
    }

    /// Add a time value ("inner" scope).
    #[inline]
    pub unsafe fn add(&self, other: TimeDelta) { self.time.add_assign(other); }

    #[inline]
    pub unsafe fn construct(&self) {
        Histogram::construct(self);
        self.m().time = TimeDelta::new();
    }
}

/// A helper class for use with AggregatableHistogramTimer. This is the
/// // outer-most timer scope used with an AggregatableHistogramTimer. It will
/// // aggregate the information from the inner AggregatedHistogramTimerScope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatingHistogramTimerScope {
    pub histogram: Ptr<AggregatableHistogramTimer>,
}

impl AggregatingHistogramTimerScope {
    #[inline]
    pub unsafe fn new(histogram: Ptr<AggregatableHistogramTimer>) -> Self {
        let this = Self { histogram };
        this.histogram.start();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.histogram.stop(); }
}

impl rt::Destroy for AggregatingHistogramTimerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregatingHistogramTimerScope) { AggregatingHistogramTimerScope::destroy(&*this) }
}

/// A helper class for use with AggregatableHistogramTimer, the "inner" scope
/// // which defines the events to be timed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedHistogramTimerScope {
    pub timer: ElapsedTimer,
    pub histogram: Ptr<AggregatableHistogramTimer>,
}

impl AggregatedHistogramTimerScope {
    #[inline]
    pub unsafe fn new(histogram: Ptr<AggregatableHistogramTimer>) -> Self {
        let this = Self { timer: ElapsedTimer::new(), histogram };
        this.timer.start();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { (*self.histogram).add(self.timer.elapsed()); }
}

impl rt::Destroy for AggregatedHistogramTimerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregatedHistogramTimerScope) { AggregatedHistogramTimerScope::destroy(&*this) }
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
    pub isolate: Ptr<Isolate>,
    pub stats_table: StatsTable,
}

rt::derives!(Counters, base: enable_shared_from_this<Counters>);

impl Counters {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.heap_sample_total_used.destroy();
        self.heap_sample_total_committed.destroy();
        self.external_fragmentation_total.destroy();
        self.compile_lazy.destroy();
        self.deserialize_script_on_background_classic.destroy();
        self.deserialize_script_on_background_module.destroy();
        self.deserialize_script_on_background.destroy();
        self.compile_function_on_background.destroy();
        self.compile_script_on_background_classic.destroy();
        self.compile_script_on_background_module.destroy();
        self.compile_script_on_background.destroy();
        self.compile_script_streaming_finalization.destroy();
        self.compile_script_no_cache_because_cache_too_cold.destroy();
        self.compile_script_no_cache_because_script_too_small.destroy();
        self.compile_script_no_cache_because_inline_script.destroy();
        self.compile_script_no_cache_other.destroy();
        self.compile_script_consume_failed.destroy();
        self.compile_script_with_consume_cache.destroy();
        self.compile_script_with_isolate_cache_hit.destroy();
        self.compile_script_with_produce_cache.destroy();
        self.wasm_lazy_compile_time.destroy();
        self.wasm_instantiate_asm_module_time.destroy();
        self.wasm_instantiate_wasm_module_time.destroy();
        self.wasm_compile_huge_function_time.destroy();
        self.wasm_compile_wasm_function_time.destroy();
        self.wasm_compile_asm_function_time.destroy();
        self.wasm_streaming_finish_wasm_module_time.destroy();
        self.wasm_streaming_compile_wasm_module_time.destroy();
        self.wasm_async_compile_wasm_module_time.destroy();
        self.wasm_compile_wasm_module_time.destroy();
        self.wasm_compile_asm_module_time.destroy();
        self.turbofan_osr_total_time.destroy();
        self.turbofan_osr_finalize.destroy();
        self.turbofan_osr_execute.destroy();
        self.turbofan_osr_prepare.destroy();
        self.turbofan_optimize_concurrent_total_time.destroy();
        self.turbofan_optimize_non_concurrent_total_time.destroy();
        self.turbofan_optimize_total_time.destroy();
        self.turbofan_optimize_total_background.destroy();
        self.turbofan_optimize_total_foreground.destroy();
        self.turbofan_optimize_finalize.destroy();
        self.turbofan_optimize_execute.destroy();
        self.turbofan_optimize_prepare.destroy();
        self.maglev_optimize_total_time.destroy();
        self.maglev_optimize_finalize.destroy();
        self.maglev_optimize_execute.destroy();
        self.maglev_optimize_prepare.destroy();
        self.gc_time_to_collection_on_background.destroy();
        self.gc_time_to_safepoint.destroy();
        self.gc_time_to_global_safepoint.destroy();
        self.measure_memory_delay_ms.destroy();
        self.gc_finalize_non_incremental_memory_measure_background.destroy();
        self.gc_finalize_non_incremental_memory_measure_foreground.destroy();
        self.gc_finalize_non_incremental_memory_measure.destroy();
        self.gc_finalize_non_incremental_memory_reducing_background.destroy();
        self.gc_finalize_non_incremental_memory_reducing_foreground.destroy();
        self.gc_finalize_non_incremental_memory_reducing.destroy();
        self.gc_finalize_non_incremental_regular_background.destroy();
        self.gc_finalize_non_incremental_regular_foreground.destroy();
        self.gc_finalize_non_incremental_regular.destroy();
        self.gc_finalize_incremental_memory_measure_background.destroy();
        self.gc_finalize_incremental_memory_measure_foreground.destroy();
        self.gc_finalize_incremental_memory_measure.destroy();
        self.gc_finalize_incremental_memory_reducing_background.destroy();
        self.gc_finalize_incremental_memory_reducing_foreground.destroy();
        self.gc_finalize_incremental_memory_reducing.destroy();
        self.gc_finalize_incremental_regular_background.destroy();
        self.gc_finalize_incremental_regular_foreground.destroy();
        self.gc_finalize_incremental_regular.destroy();
        self.execute.destroy();
        self.compile_script_main_thread_classic.destroy();
        self.compile_script_main_thread_module.destroy();
        self.compile_script_main_thread.destroy();
        self.compile_script_classic.destroy();
        self.compile_script_module.destroy();
        self.compile_script.destroy();
        self.snapshot_deserialize_context.destroy();
        self.snapshot_deserialize_isolate.destroy();
        self.snapshot_deserialize_rospace.destroy();
        self.snapshot_decompress.destroy();
        self.compile_deserialize_main_thread_classic.destroy();
        self.compile_deserialize_main_thread_module.destroy();
        self.compile_deserialize_main_thread.destroy();
        self.compile_deserialize_classic.destroy();
        self.compile_deserialize_module.destroy();
        self.compile_deserialize.destroy();
        self.compile_serialize.destroy();
        self.compile_eval.destroy();
        self.compile.destroy();
        self.collect_source_positions.destroy();
        self.gc_low_memory_notification.destroy();
        self.gc_minor_incremental_marking_start.destroy();
        self.gc_incremental_marking_start.destroy();
        self.gc_incremental_marking.destroy();
        self.esm_import_graph_depth.destroy();
        self.esm_modules_per_page.destroy();
        self.wasm_compilation_method.destroy();
        self.external_pointer_table_compaction_outcome.destroy();
        self.js_dispatch_table_entries_count.destroy();
        self.cppheap_pointers_count.destroy();
        self.trusted_pointers_count.destroy();
        self.external_pointers_count.destroy();
        self.wasm_cache_count.destroy();
        self.regexp_backtracks.destroy();
        self.turbofan_ticks.destroy();
        self.wasm_avx2_support.destroy();
        self.wasm_memory_protection_keys_support.destroy();
        self.liftoff_bailout_reasons.destroy();
        self.wasm_modules_per_engine.destroy();
        self.wasm_modules_per_isolate.destroy();
        self.wasm_revec_conversion_percent.destroy();
        self.wasm_deopts_per_function.destroy();
        self.wasm_deopts_executed.destroy();
        self.wasm_module_num_code_spaces.destroy();
        self.wasm_module_num_triggered_code_gcs.destroy();
        self.wasm_module_freed_code_size_percent.destroy();
        self.wasm_engine_metadata_size_kb.destroy();
        self.wasm_module_metadata_size_kb.destroy();
        self.wasm_module_code_size_kb.destroy();
        self.wasm_module_code_size_mb.destroy();
        self.wasm_memory_allocation_result.destroy();
        self.compile_script_cache_behaviour.destroy();
        self.asm_module_size_bytes.destroy();
        self.wasm_compile_huge_function_peak_memory_bytes.destroy();
        self.wasm_wasm_module_size_bytes.destroy();
        self.wasm_wasm_huge_function_size_bytes.destroy();
        self.array_buffer_new_size_failures.destroy();
        self.array_buffer_big_allocations.destroy();
        self.wasm_functions_per_wasm_module.destroy();
        self.wasm_functions_per_asm_module.destroy();
        self.gc_scavenger_scavenge_roots.destroy();
        self.gc_scavenger_scavenge_main.destroy();
        self.gc_finalize_sweep.destroy();
        self.gc_finalize_prologue.destroy();
        self.gc_finalize_mark.destroy();
        self.gc_finalize_finish.destroy();
        self.gc_finalize_evacuate.destroy();
        self.gc_finalize_epilogue.destroy();
        self.gc_finalize_clear.destroy();
        self.mark_compact_reason.destroy();
        self.incremental_marking_sum.destroy();
        self.incremental_marking_reason.destroy();
        self.code_cache_reject_reason.destroy();
        enable_shared_from_this::<Self>::destroy(self);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Register an application-defined function to add a sample
    /// to a histogram. Will be used in all subsequent sample additions.
    /// Note: Must be called on the main thread.
    #[inline]
    pub unsafe fn set_add_histogram_sample_function(&self, f: Option<unsafe fn(*mut rt::c_void, i32)>) {
        self.stats_table.set_add_histogram_sample_function(f);
    }

    #[inline]
    pub unsafe fn array_buffer_big_allocations(&self) -> Ptr<Histogram> {
        self.array_buffer_big_allocations.ensure_created(true);
        self.array_buffer_big_allocations.p()
    }

    #[inline]
    pub unsafe fn array_buffer_new_size_failures(&self) -> Ptr<Histogram> {
        self.array_buffer_new_size_failures.ensure_created(true);
        self.array_buffer_new_size_failures.p()
    }

    #[inline]
    pub unsafe fn code_cache_reject_reason(&self) -> Ptr<Histogram> {
        self.code_cache_reject_reason.ensure_created(true);
        self.code_cache_reject_reason.p()
    }

    #[inline]
    pub unsafe fn compile_script_cache_behaviour(&self) -> Ptr<Histogram> {
        self.compile_script_cache_behaviour.ensure_created(true);
        self.compile_script_cache_behaviour.p()
    }

    #[inline]
    pub unsafe fn cppheap_pointers_count(&self) -> Ptr<Histogram> {
        self.cppheap_pointers_count.ensure_created(true);
        self.cppheap_pointers_count.p()
    }

    #[inline]
    pub unsafe fn esm_import_graph_depth(&self) -> Ptr<Histogram> {
        self.esm_import_graph_depth.ensure_created(true);
        self.esm_import_graph_depth.p()
    }

    #[inline]
    pub unsafe fn esm_modules_per_page(&self) -> Ptr<Histogram> {
        self.esm_modules_per_page.ensure_created(true);
        self.esm_modules_per_page.p()
    }

    #[inline]
    pub unsafe fn external_pointer_table_compaction_outcome(&self) -> Ptr<Histogram> {
        self.external_pointer_table_compaction_outcome.ensure_created(true);
        self.external_pointer_table_compaction_outcome.p()
    }

    #[inline]
    pub unsafe fn external_pointers_count(&self) -> Ptr<Histogram> {
        self.external_pointers_count.ensure_created(true);
        self.external_pointers_count.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_clear(&self) -> Ptr<Histogram> {
        self.gc_finalize_clear.ensure_created(true);
        self.gc_finalize_clear.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_epilogue(&self) -> Ptr<Histogram> {
        self.gc_finalize_epilogue.ensure_created(true);
        self.gc_finalize_epilogue.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_evacuate(&self) -> Ptr<Histogram> {
        self.gc_finalize_evacuate.ensure_created(true);
        self.gc_finalize_evacuate.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_finish(&self) -> Ptr<Histogram> {
        self.gc_finalize_finish.ensure_created(true);
        self.gc_finalize_finish.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_mark(&self) -> Ptr<Histogram> {
        self.gc_finalize_mark.ensure_created(true);
        self.gc_finalize_mark.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_prologue(&self) -> Ptr<Histogram> {
        self.gc_finalize_prologue.ensure_created(true);
        self.gc_finalize_prologue.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_sweep(&self) -> Ptr<Histogram> {
        self.gc_finalize_sweep.ensure_created(true);
        self.gc_finalize_sweep.p()
    }

    #[inline]
    pub unsafe fn gc_scavenger_scavenge_main(&self) -> Ptr<Histogram> {
        self.gc_scavenger_scavenge_main.ensure_created(true);
        self.gc_scavenger_scavenge_main.p()
    }

    #[inline]
    pub unsafe fn gc_scavenger_scavenge_roots(&self) -> Ptr<Histogram> {
        self.gc_scavenger_scavenge_roots.ensure_created(true);
        self.gc_scavenger_scavenge_roots.p()
    }

    #[inline]
    pub unsafe fn incremental_marking_reason(&self) -> Ptr<Histogram> {
        self.incremental_marking_reason.ensure_created(true);
        self.incremental_marking_reason.p()
    }

    #[inline]
    pub unsafe fn incremental_marking_sum(&self) -> Ptr<Histogram> {
        self.incremental_marking_sum.ensure_created(true);
        self.incremental_marking_sum.p()
    }

    #[inline]
    pub unsafe fn js_dispatch_table_entries_count(&self) -> Ptr<Histogram> {
        self.js_dispatch_table_entries_count.ensure_created(true);
        self.js_dispatch_table_entries_count.p()
    }

    #[inline]
    pub unsafe fn liftoff_bailout_reasons(&self) -> Ptr<Histogram> {
        self.liftoff_bailout_reasons.ensure_created(true);
        self.liftoff_bailout_reasons.p()
    }

    pub unsafe fn liftoff_bailout_reasons_plain(p0: *mut Self) -> *mut Histogram {
        (*p0).liftoff_bailout_reasons().raw()
    }

    #[inline]
    pub unsafe fn mark_compact_reason(&self) -> Ptr<Histogram> {
        self.mark_compact_reason.ensure_created(true);
        self.mark_compact_reason.p()
    }

    #[inline]
    pub unsafe fn regexp_backtracks(&self) -> Ptr<Histogram> {
        self.regexp_backtracks.ensure_created(true);
        self.regexp_backtracks.p()
    }

    #[inline]
    pub unsafe fn trusted_pointers_count(&self) -> Ptr<Histogram> {
        self.trusted_pointers_count.ensure_created(true);
        self.trusted_pointers_count.p()
    }

    #[inline]
    pub unsafe fn turbofan_ticks(&self) -> Ptr<Histogram> {
        self.turbofan_ticks.ensure_created(true);
        self.turbofan_ticks.p()
    }

    #[inline]
    pub unsafe fn wasm_avx2_support(&self) -> Ptr<Histogram> {
        self.wasm_avx2_support.ensure_created(true);
        self.wasm_avx2_support.p()
    }

    #[inline]
    pub unsafe fn wasm_cache_count(&self) -> Ptr<Histogram> {
        self.wasm_cache_count.ensure_created(true);
        self.wasm_cache_count.p()
    }

    pub unsafe fn wasm_cache_count_plain(p0: *mut Self) -> *mut Histogram { (*p0).wasm_cache_count().raw() }

    #[inline]
    pub unsafe fn wasm_compilation_method(&self) -> Ptr<Histogram> {
        self.wasm_compilation_method.ensure_created(true);
        self.wasm_compilation_method.p()
    }

    #[inline]
    pub unsafe fn wasm_compile_huge_function_peak_memory_bytes(&self) -> Ptr<Histogram> {
        self.wasm_compile_huge_function_peak_memory_bytes.ensure_created(true);
        self.wasm_compile_huge_function_peak_memory_bytes.p()
    }

    pub unsafe fn wasm_compile_huge_function_peak_memory_bytes_plain(p0: *mut Self) -> *mut Histogram {
        (*p0).wasm_compile_huge_function_peak_memory_bytes().raw()
    }

    #[inline]
    pub unsafe fn wasm_deopts_executed(&self) -> Ptr<Histogram> {
        self.wasm_deopts_executed.ensure_created(true);
        self.wasm_deopts_executed.p()
    }

    #[inline]
    pub unsafe fn wasm_deopts_per_function(&self) -> Ptr<Histogram> {
        self.wasm_deopts_per_function.ensure_created(true);
        self.wasm_deopts_per_function.p()
    }

    pub unsafe fn wasm_deopts_per_function_plain(p0: *mut Self) -> *mut Histogram {
        (*p0).wasm_deopts_per_function().raw()
    }

    #[inline]
    pub unsafe fn wasm_engine_metadata_size_kb(&self) -> Ptr<Histogram> {
        self.wasm_engine_metadata_size_kb.ensure_created(true);
        self.wasm_engine_metadata_size_kb.p()
    }

    #[inline]
    pub unsafe fn wasm_functions_per_wasm_module(&self) -> Ptr<Histogram> {
        self.wasm_functions_per_wasm_module.ensure_created(true);
        self.wasm_functions_per_wasm_module.p()
    }

    pub unsafe fn wasm_functions_per_wasm_module_plain(p0: *mut Self) -> *mut Histogram {
        (*p0).wasm_functions_per_wasm_module().raw()
    }

    #[inline]
    pub unsafe fn wasm_memory_allocation_result(&self) -> Ptr<Histogram> {
        self.wasm_memory_allocation_result.ensure_created(true);
        self.wasm_memory_allocation_result.p()
    }

    #[inline]
    pub unsafe fn wasm_memory_protection_keys_support(&self) -> Ptr<Histogram> {
        self.wasm_memory_protection_keys_support.ensure_created(true);
        self.wasm_memory_protection_keys_support.p()
    }

    #[inline]
    pub unsafe fn wasm_module_code_size_kb(&self) -> Ptr<Histogram> {
        self.wasm_module_code_size_kb.ensure_created(true);
        self.wasm_module_code_size_kb.p()
    }

    #[inline]
    pub unsafe fn wasm_module_code_size_mb(&self) -> Ptr<Histogram> {
        self.wasm_module_code_size_mb.ensure_created(true);
        self.wasm_module_code_size_mb.p()
    }

    #[inline]
    pub unsafe fn wasm_module_freed_code_size_percent(&self) -> Ptr<Histogram> {
        self.wasm_module_freed_code_size_percent.ensure_created(true);
        self.wasm_module_freed_code_size_percent.p()
    }

    #[inline]
    pub unsafe fn wasm_module_metadata_size_kb(&self) -> Ptr<Histogram> {
        self.wasm_module_metadata_size_kb.ensure_created(true);
        self.wasm_module_metadata_size_kb.p()
    }

    #[inline]
    pub unsafe fn wasm_module_num_code_spaces(&self) -> Ptr<Histogram> {
        self.wasm_module_num_code_spaces.ensure_created(true);
        self.wasm_module_num_code_spaces.p()
    }

    pub unsafe fn wasm_module_num_code_spaces_plain(p0: *mut Self) -> *mut Histogram {
        (*p0).wasm_module_num_code_spaces().raw()
    }

    #[inline]
    pub unsafe fn wasm_module_num_triggered_code_gcs(&self) -> Ptr<Histogram> {
        self.wasm_module_num_triggered_code_gcs.ensure_created(true);
        self.wasm_module_num_triggered_code_gcs.p()
    }

    #[inline]
    pub unsafe fn wasm_modules_per_engine(&self) -> Ptr<Histogram> {
        self.wasm_modules_per_engine.ensure_created(true);
        self.wasm_modules_per_engine.p()
    }

    #[inline]
    pub unsafe fn wasm_modules_per_isolate(&self) -> Ptr<Histogram> {
        self.wasm_modules_per_isolate.ensure_created(true);
        self.wasm_modules_per_isolate.p()
    }

    #[inline]
    pub unsafe fn wasm_revec_conversion_percent(&self) -> Ptr<Histogram> {
        self.wasm_revec_conversion_percent.ensure_created(true);
        self.wasm_revec_conversion_percent.p()
    }

    pub unsafe fn wasm_revec_conversion_percent_plain(p0: *mut Self) -> *mut Histogram {
        (*p0).wasm_revec_conversion_percent().raw()
    }

    #[inline]
    pub unsafe fn wasm_wasm_huge_function_size_bytes(&self) -> Ptr<Histogram> {
        self.wasm_wasm_huge_function_size_bytes.ensure_created(true);
        self.wasm_wasm_huge_function_size_bytes.p()
    }

    pub unsafe fn wasm_wasm_huge_function_size_bytes_plain(p0: *mut Self) -> *mut Histogram {
        (*p0).wasm_wasm_huge_function_size_bytes().raw()
    }

    #[inline]
    pub unsafe fn wasm_wasm_module_size_bytes(&self) -> Ptr<Histogram> {
        self.wasm_wasm_module_size_bytes.ensure_created(true);
        self.wasm_wasm_module_size_bytes.p()
    }

    pub unsafe fn wasm_wasm_module_size_bytes_plain(p0: *mut Self) -> *mut Histogram {
        (*p0).wasm_wasm_module_size_bytes().raw()
    }

    #[inline]
    pub unsafe fn collect_source_positions(&self) -> Ptr<NestedTimedHistogram> {
        self.collect_source_positions.ensure_created(true);
        self.collect_source_positions.p()
    }

    #[inline]
    pub unsafe fn compile(&self) -> Ptr<NestedTimedHistogram> {
        self.compile.ensure_created(true);
        self.compile.p()
    }

    #[inline]
    pub unsafe fn compile_deserialize(&self) -> Ptr<NestedTimedHistogram> {
        self.compile_deserialize.ensure_created(true);
        self.compile_deserialize.p()
    }

    #[inline]
    pub unsafe fn compile_deserialize_classic(&self) -> Ptr<NestedTimedHistogram> {
        self.compile_deserialize_classic.ensure_created(true);
        self.compile_deserialize_classic.p()
    }

    #[inline]
    pub unsafe fn compile_deserialize_main_thread(&self) -> Ptr<NestedTimedHistogram> {
        self.compile_deserialize_main_thread.ensure_created(true);
        self.compile_deserialize_main_thread.p()
    }

    #[inline]
    pub unsafe fn compile_deserialize_main_thread_classic(&self) -> Ptr<NestedTimedHistogram> {
        self.compile_deserialize_main_thread_classic.ensure_created(true);
        self.compile_deserialize_main_thread_classic.p()
    }

    #[inline]
    pub unsafe fn compile_deserialize_main_thread_module(&self) -> Ptr<NestedTimedHistogram> {
        self.compile_deserialize_main_thread_module.ensure_created(true);
        self.compile_deserialize_main_thread_module.p()
    }

    #[inline]
    pub unsafe fn compile_deserialize_module(&self) -> Ptr<NestedTimedHistogram> {
        self.compile_deserialize_module.ensure_created(true);
        self.compile_deserialize_module.p()
    }

    #[inline]
    pub unsafe fn compile_eval(&self) -> Ptr<NestedTimedHistogram> {
        self.compile_eval.ensure_created(true);
        self.compile_eval.p()
    }

    #[inline]
    pub unsafe fn compile_script(&self) -> Ptr<NestedTimedHistogram> {
        self.compile_script.ensure_created(true);
        self.compile_script.p()
    }

    #[inline]
    pub unsafe fn compile_script_classic(&self) -> Ptr<NestedTimedHistogram> {
        self.compile_script_classic.ensure_created(true);
        self.compile_script_classic.p()
    }

    #[inline]
    pub unsafe fn compile_script_main_thread(&self) -> Ptr<NestedTimedHistogram> {
        self.compile_script_main_thread.ensure_created(true);
        self.compile_script_main_thread.p()
    }

    #[inline]
    pub unsafe fn compile_script_main_thread_classic(&self) -> Ptr<NestedTimedHistogram> {
        self.compile_script_main_thread_classic.ensure_created(true);
        self.compile_script_main_thread_classic.p()
    }

    #[inline]
    pub unsafe fn compile_script_main_thread_module(&self) -> Ptr<NestedTimedHistogram> {
        self.compile_script_main_thread_module.ensure_created(true);
        self.compile_script_main_thread_module.p()
    }

    #[inline]
    pub unsafe fn compile_script_module(&self) -> Ptr<NestedTimedHistogram> {
        self.compile_script_module.ensure_created(true);
        self.compile_script_module.p()
    }

    #[inline]
    pub unsafe fn compile_serialize(&self) -> Ptr<NestedTimedHistogram> {
        self.compile_serialize.ensure_created(true);
        self.compile_serialize.p()
    }

    #[inline]
    pub unsafe fn gc_incremental_marking(&self) -> Ptr<NestedTimedHistogram> {
        self.gc_incremental_marking.ensure_created(true);
        self.gc_incremental_marking.p()
    }

    #[inline]
    pub unsafe fn gc_incremental_marking_start(&self) -> Ptr<NestedTimedHistogram> {
        self.gc_incremental_marking_start.ensure_created(true);
        self.gc_incremental_marking_start.p()
    }

    #[inline]
    pub unsafe fn gc_low_memory_notification(&self) -> Ptr<NestedTimedHistogram> {
        self.gc_low_memory_notification.ensure_created(true);
        self.gc_low_memory_notification.p()
    }

    #[inline]
    pub unsafe fn gc_minor_incremental_marking_start(&self) -> Ptr<NestedTimedHistogram> {
        self.gc_minor_incremental_marking_start.ensure_created(true);
        self.gc_minor_incremental_marking_start.p()
    }

    #[inline]
    pub unsafe fn snapshot_deserialize_context(&self) -> Ptr<NestedTimedHistogram> {
        self.snapshot_deserialize_context.ensure_created(true);
        self.snapshot_deserialize_context.p()
    }

    #[inline]
    pub unsafe fn snapshot_deserialize_isolate(&self) -> Ptr<NestedTimedHistogram> {
        self.snapshot_deserialize_isolate.ensure_created(true);
        self.snapshot_deserialize_isolate.p()
    }

    #[inline]
    pub unsafe fn snapshot_deserialize_rospace(&self) -> Ptr<NestedTimedHistogram> {
        self.snapshot_deserialize_rospace.ensure_created(true);
        self.snapshot_deserialize_rospace.p()
    }

    #[inline]
    pub unsafe fn execute(&self) -> Ptr<NestedTimedHistogram> {
        self.execute.ensure_created(V8_FLAGS.slow_histograms.to_value());
        self.execute.p()
    }

    #[inline]
    pub unsafe fn compile_function_on_background(&self) -> Ptr<TimedHistogram> {
        self.compile_function_on_background.ensure_created(true);
        self.compile_function_on_background.p()
    }

    #[inline]
    pub unsafe fn compile_script_consume_failed(&self) -> Ptr<TimedHistogram> {
        self.compile_script_consume_failed.ensure_created(true);
        self.compile_script_consume_failed.p()
    }

    #[inline]
    pub unsafe fn compile_script_no_cache_because_cache_too_cold(&self) -> Ptr<TimedHistogram> {
        self.compile_script_no_cache_because_cache_too_cold.ensure_created(true);
        self.compile_script_no_cache_because_cache_too_cold.p()
    }

    #[inline]
    pub unsafe fn compile_script_no_cache_because_inline_script(&self) -> Ptr<TimedHistogram> {
        self.compile_script_no_cache_because_inline_script.ensure_created(true);
        self.compile_script_no_cache_because_inline_script.p()
    }

    #[inline]
    pub unsafe fn compile_script_no_cache_because_script_too_small(&self) -> Ptr<TimedHistogram> {
        self.compile_script_no_cache_because_script_too_small.ensure_created(true);
        self.compile_script_no_cache_because_script_too_small.p()
    }

    #[inline]
    pub unsafe fn compile_script_no_cache_other(&self) -> Ptr<TimedHistogram> {
        self.compile_script_no_cache_other.ensure_created(true);
        self.compile_script_no_cache_other.p()
    }

    #[inline]
    pub unsafe fn compile_script_on_background(&self) -> Ptr<TimedHistogram> {
        self.compile_script_on_background.ensure_created(true);
        self.compile_script_on_background.p()
    }

    #[inline]
    pub unsafe fn compile_script_on_background_classic(&self) -> Ptr<TimedHistogram> {
        self.compile_script_on_background_classic.ensure_created(true);
        self.compile_script_on_background_classic.p()
    }

    #[inline]
    pub unsafe fn compile_script_on_background_module(&self) -> Ptr<TimedHistogram> {
        self.compile_script_on_background_module.ensure_created(true);
        self.compile_script_on_background_module.p()
    }

    #[inline]
    pub unsafe fn compile_script_streaming_finalization(&self) -> Ptr<TimedHistogram> {
        self.compile_script_streaming_finalization.ensure_created(true);
        self.compile_script_streaming_finalization.p()
    }

    #[inline]
    pub unsafe fn compile_script_with_consume_cache(&self) -> Ptr<TimedHistogram> {
        self.compile_script_with_consume_cache.ensure_created(true);
        self.compile_script_with_consume_cache.p()
    }

    #[inline]
    pub unsafe fn compile_script_with_isolate_cache_hit(&self) -> Ptr<TimedHistogram> {
        self.compile_script_with_isolate_cache_hit.ensure_created(true);
        self.compile_script_with_isolate_cache_hit.p()
    }

    #[inline]
    pub unsafe fn compile_script_with_produce_cache(&self) -> Ptr<TimedHistogram> {
        self.compile_script_with_produce_cache.ensure_created(true);
        self.compile_script_with_produce_cache.p()
    }

    #[inline]
    pub unsafe fn deserialize_script_on_background(&self) -> Ptr<TimedHistogram> {
        self.deserialize_script_on_background.ensure_created(true);
        self.deserialize_script_on_background.p()
    }

    #[inline]
    pub unsafe fn deserialize_script_on_background_classic(&self) -> Ptr<TimedHistogram> {
        self.deserialize_script_on_background_classic.ensure_created(true);
        self.deserialize_script_on_background_classic.p()
    }

    #[inline]
    pub unsafe fn deserialize_script_on_background_module(&self) -> Ptr<TimedHistogram> {
        self.deserialize_script_on_background_module.ensure_created(true);
        self.deserialize_script_on_background_module.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_memory_measure(&self) -> Ptr<TimedHistogram> {
        self.gc_finalize_incremental_memory_measure.ensure_created(true);
        self.gc_finalize_incremental_memory_measure.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_memory_measure_background(&self) -> Ptr<TimedHistogram> {
        self.gc_finalize_incremental_memory_measure_background.ensure_created(true);
        self.gc_finalize_incremental_memory_measure_background.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_memory_measure_foreground(&self) -> Ptr<TimedHistogram> {
        self.gc_finalize_incremental_memory_measure_foreground.ensure_created(true);
        self.gc_finalize_incremental_memory_measure_foreground.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_memory_reducing(&self) -> Ptr<TimedHistogram> {
        self.gc_finalize_incremental_memory_reducing.ensure_created(true);
        self.gc_finalize_incremental_memory_reducing.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_memory_reducing_background(&self) -> Ptr<TimedHistogram> {
        self.gc_finalize_incremental_memory_reducing_background.ensure_created(true);
        self.gc_finalize_incremental_memory_reducing_background.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_memory_reducing_foreground(&self) -> Ptr<TimedHistogram> {
        self.gc_finalize_incremental_memory_reducing_foreground.ensure_created(true);
        self.gc_finalize_incremental_memory_reducing_foreground.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_regular(&self) -> Ptr<TimedHistogram> {
        self.gc_finalize_incremental_regular.ensure_created(true);
        self.gc_finalize_incremental_regular.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_regular_background(&self) -> Ptr<TimedHistogram> {
        self.gc_finalize_incremental_regular_background.ensure_created(true);
        self.gc_finalize_incremental_regular_background.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_regular_foreground(&self) -> Ptr<TimedHistogram> {
        self.gc_finalize_incremental_regular_foreground.ensure_created(true);
        self.gc_finalize_incremental_regular_foreground.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_memory_measure(&self) -> Ptr<TimedHistogram> {
        self.gc_finalize_non_incremental_memory_measure.ensure_created(true);
        self.gc_finalize_non_incremental_memory_measure.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_memory_measure_background(&self) -> Ptr<TimedHistogram> {
        self.gc_finalize_non_incremental_memory_measure_background.ensure_created(true);
        self.gc_finalize_non_incremental_memory_measure_background.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_memory_measure_foreground(&self) -> Ptr<TimedHistogram> {
        self.gc_finalize_non_incremental_memory_measure_foreground.ensure_created(true);
        self.gc_finalize_non_incremental_memory_measure_foreground.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_memory_reducing(&self) -> Ptr<TimedHistogram> {
        self.gc_finalize_non_incremental_memory_reducing.ensure_created(true);
        self.gc_finalize_non_incremental_memory_reducing.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_memory_reducing_background(&self) -> Ptr<TimedHistogram> {
        self.gc_finalize_non_incremental_memory_reducing_background.ensure_created(true);
        self.gc_finalize_non_incremental_memory_reducing_background.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_memory_reducing_foreground(&self) -> Ptr<TimedHistogram> {
        self.gc_finalize_non_incremental_memory_reducing_foreground.ensure_created(true);
        self.gc_finalize_non_incremental_memory_reducing_foreground.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_regular(&self) -> Ptr<TimedHistogram> {
        self.gc_finalize_non_incremental_regular.ensure_created(true);
        self.gc_finalize_non_incremental_regular.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_regular_background(&self) -> Ptr<TimedHistogram> {
        self.gc_finalize_non_incremental_regular_background.ensure_created(true);
        self.gc_finalize_non_incremental_regular_background.p()
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_regular_foreground(&self) -> Ptr<TimedHistogram> {
        self.gc_finalize_non_incremental_regular_foreground.ensure_created(true);
        self.gc_finalize_non_incremental_regular_foreground.p()
    }

    #[inline]
    pub unsafe fn gc_time_to_collection_on_background(&self) -> Ptr<TimedHistogram> {
        self.gc_time_to_collection_on_background.ensure_created(true);
        self.gc_time_to_collection_on_background.p()
    }

    #[inline]
    pub unsafe fn gc_time_to_global_safepoint(&self) -> Ptr<TimedHistogram> {
        self.gc_time_to_global_safepoint.ensure_created(true);
        self.gc_time_to_global_safepoint.p()
    }

    #[inline]
    pub unsafe fn gc_time_to_safepoint(&self) -> Ptr<TimedHistogram> {
        self.gc_time_to_safepoint.ensure_created(true);
        self.gc_time_to_safepoint.p()
    }

    #[inline]
    pub unsafe fn maglev_optimize_execute(&self) -> Ptr<TimedHistogram> {
        self.maglev_optimize_execute.ensure_created(true);
        self.maglev_optimize_execute.p()
    }

    #[inline]
    pub unsafe fn maglev_optimize_finalize(&self) -> Ptr<TimedHistogram> {
        self.maglev_optimize_finalize.ensure_created(true);
        self.maglev_optimize_finalize.p()
    }

    #[inline]
    pub unsafe fn maglev_optimize_prepare(&self) -> Ptr<TimedHistogram> {
        self.maglev_optimize_prepare.ensure_created(true);
        self.maglev_optimize_prepare.p()
    }

    #[inline]
    pub unsafe fn maglev_optimize_total_time(&self) -> Ptr<TimedHistogram> {
        self.maglev_optimize_total_time.ensure_created(true);
        self.maglev_optimize_total_time.p()
    }

    #[inline]
    pub unsafe fn measure_memory_delay_ms(&self) -> Ptr<TimedHistogram> {
        self.measure_memory_delay_ms.ensure_created(true);
        self.measure_memory_delay_ms.p()
    }

    #[inline]
    pub unsafe fn turbofan_optimize_concurrent_total_time(&self) -> Ptr<TimedHistogram> {
        self.turbofan_optimize_concurrent_total_time.ensure_created(true);
        self.turbofan_optimize_concurrent_total_time.p()
    }

    #[inline]
    pub unsafe fn turbofan_optimize_execute(&self) -> Ptr<TimedHistogram> {
        self.turbofan_optimize_execute.ensure_created(true);
        self.turbofan_optimize_execute.p()
    }

    #[inline]
    pub unsafe fn turbofan_optimize_finalize(&self) -> Ptr<TimedHistogram> {
        self.turbofan_optimize_finalize.ensure_created(true);
        self.turbofan_optimize_finalize.p()
    }

    #[inline]
    pub unsafe fn turbofan_optimize_non_concurrent_total_time(&self) -> Ptr<TimedHistogram> {
        self.turbofan_optimize_non_concurrent_total_time.ensure_created(true);
        self.turbofan_optimize_non_concurrent_total_time.p()
    }

    #[inline]
    pub unsafe fn turbofan_optimize_prepare(&self) -> Ptr<TimedHistogram> {
        self.turbofan_optimize_prepare.ensure_created(true);
        self.turbofan_optimize_prepare.p()
    }

    #[inline]
    pub unsafe fn turbofan_optimize_total_background(&self) -> Ptr<TimedHistogram> {
        self.turbofan_optimize_total_background.ensure_created(true);
        self.turbofan_optimize_total_background.p()
    }

    #[inline]
    pub unsafe fn turbofan_optimize_total_foreground(&self) -> Ptr<TimedHistogram> {
        self.turbofan_optimize_total_foreground.ensure_created(true);
        self.turbofan_optimize_total_foreground.p()
    }

    #[inline]
    pub unsafe fn turbofan_optimize_total_time(&self) -> Ptr<TimedHistogram> {
        self.turbofan_optimize_total_time.ensure_created(true);
        self.turbofan_optimize_total_time.p()
    }

    #[inline]
    pub unsafe fn turbofan_osr_execute(&self) -> Ptr<TimedHistogram> {
        self.turbofan_osr_execute.ensure_created(true);
        self.turbofan_osr_execute.p()
    }

    #[inline]
    pub unsafe fn turbofan_osr_finalize(&self) -> Ptr<TimedHistogram> {
        self.turbofan_osr_finalize.ensure_created(true);
        self.turbofan_osr_finalize.p()
    }

    #[inline]
    pub unsafe fn turbofan_osr_prepare(&self) -> Ptr<TimedHistogram> {
        self.turbofan_osr_prepare.ensure_created(true);
        self.turbofan_osr_prepare.p()
    }

    #[inline]
    pub unsafe fn turbofan_osr_total_time(&self) -> Ptr<TimedHistogram> {
        self.turbofan_osr_total_time.ensure_created(true);
        self.turbofan_osr_total_time.p()
    }

    #[inline]
    pub unsafe fn wasm_async_compile_wasm_module_time(&self) -> Ptr<TimedHistogram> {
        self.wasm_async_compile_wasm_module_time.ensure_created(true);
        self.wasm_async_compile_wasm_module_time.p()
    }

    #[inline]
    pub unsafe fn wasm_compile_huge_function_time(&self) -> Ptr<TimedHistogram> {
        self.wasm_compile_huge_function_time.ensure_created(true);
        self.wasm_compile_huge_function_time.p()
    }

    pub unsafe fn wasm_compile_huge_function_time_plain(p0: *mut Self) -> *mut TimedHistogram {
        (*p0).wasm_compile_huge_function_time().raw()
    }

    #[inline]
    pub unsafe fn wasm_compile_wasm_function_time(&self) -> Ptr<TimedHistogram> {
        self.wasm_compile_wasm_function_time.ensure_created(true);
        self.wasm_compile_wasm_function_time.p()
    }

    pub unsafe fn wasm_compile_wasm_function_time_plain(p0: *mut Self) -> *mut TimedHistogram {
        (*p0).wasm_compile_wasm_function_time().raw()
    }

    #[inline]
    pub unsafe fn wasm_compile_wasm_module_time(&self) -> Ptr<TimedHistogram> {
        self.wasm_compile_wasm_module_time.ensure_created(true);
        self.wasm_compile_wasm_module_time.p()
    }

    #[inline]
    pub unsafe fn wasm_instantiate_wasm_module_time(&self) -> Ptr<TimedHistogram> {
        self.wasm_instantiate_wasm_module_time.ensure_created(true);
        self.wasm_instantiate_wasm_module_time.p()
    }

    #[inline]
    pub unsafe fn wasm_lazy_compile_time(&self) -> Ptr<TimedHistogram> {
        self.wasm_lazy_compile_time.ensure_created(true);
        self.wasm_lazy_compile_time.p()
    }

    #[inline]
    pub unsafe fn wasm_streaming_compile_wasm_module_time(&self) -> Ptr<TimedHistogram> {
        self.wasm_streaming_compile_wasm_module_time.ensure_created(true);
        self.wasm_streaming_compile_wasm_module_time.p()
    }

    #[inline]
    pub unsafe fn wasm_streaming_finish_wasm_module_time(&self) -> Ptr<TimedHistogram> {
        self.wasm_streaming_finish_wasm_module_time.ensure_created(true);
        self.wasm_streaming_finish_wasm_module_time.p()
    }

    #[inline]
    pub unsafe fn compile_lazy(&self) -> Ptr<AggregatableHistogramTimer> {
        self.compile_lazy.ensure_created(true);
        self.compile_lazy.p()
    }

    #[inline]
    pub unsafe fn external_fragmentation_total(&self) -> Ptr<PercentageHistogram> {
        self.external_fragmentation_total.ensure_created(true);
        self.external_fragmentation_total.p()
    }

    #[inline]
    pub unsafe fn heap_sample_total_committed(&self) -> Ptr<LegacyMemoryHistogram> {
        self.heap_sample_total_committed.ensure_created(true);
        self.heap_sample_total_committed.p()
    }

    #[inline]
    pub unsafe fn heap_sample_total_used(&self) -> Ptr<LegacyMemoryHistogram> {
        self.heap_sample_total_used.ensure_created(true);
        self.heap_sample_total_used.p()
    }

    #[inline]
    pub unsafe fn alive_after_last_gc(&self) -> Ptr<StatsCounter> { self.alive_after_last_gc.p() }

    #[inline]
    pub unsafe fn code_space_bytes_available(&self) -> Ptr<StatsCounter> { self.code_space_bytes_available.p() }

    #[inline]
    pub unsafe fn code_space_bytes_committed(&self) -> Ptr<StatsCounter> { self.code_space_bytes_committed.p() }

    #[inline]
    pub unsafe fn code_space_bytes_used(&self) -> Ptr<StatsCounter> { self.code_space_bytes_used.p() }

    #[inline]
    pub unsafe fn compilation_cache_hits(&self) -> Ptr<StatsCounter> { self.compilation_cache_hits.p() }

    #[inline]
    pub unsafe fn compilation_cache_misses(&self) -> Ptr<StatsCounter> { self.compilation_cache_misses.p() }

    #[inline]
    pub unsafe fn compilation_cache_partial_hits(&self) -> Ptr<StatsCounter> { self.compilation_cache_partial_hits.p() }

    #[inline]
    pub unsafe fn deopts(&self) -> Ptr<StatsCounter> { self.deopts.p() }

    #[inline]
    pub unsafe fn enum_cache_hits(&self) -> Ptr<StatsCounter> { self.enum_cache_hits.p() }

    #[inline]
    pub unsafe fn enum_cache_misses(&self) -> Ptr<StatsCounter> { self.enum_cache_misses.p() }

    #[inline]
    pub unsafe fn gc_compactor_caused_by_oldspace_exhaustion(&self) -> Ptr<StatsCounter> {
        self.gc_compactor_caused_by_oldspace_exhaustion.p()
    }

    #[inline]
    pub unsafe fn gc_compactor_caused_by_promoted_data(&self) -> Ptr<StatsCounter> {
        self.gc_compactor_caused_by_promoted_data.p()
    }

    #[inline]
    pub unsafe fn gc_compactor_caused_by_request(&self) -> Ptr<StatsCounter> { self.gc_compactor_caused_by_request.p() }

    #[inline]
    pub unsafe fn global_handles(&self) -> Ptr<StatsCounter> { self.global_handles.p() }

    #[inline]
    pub unsafe fn lo_space_bytes_available(&self) -> Ptr<StatsCounter> { self.lo_space_bytes_available.p() }

    #[inline]
    pub unsafe fn lo_space_bytes_committed(&self) -> Ptr<StatsCounter> { self.lo_space_bytes_committed.p() }

    #[inline]
    pub unsafe fn lo_space_bytes_used(&self) -> Ptr<StatsCounter> { self.lo_space_bytes_used.p() }

    #[inline]
    pub unsafe fn map_space_bytes_available(&self) -> Ptr<StatsCounter> { self.map_space_bytes_available.p() }

    #[inline]
    pub unsafe fn map_space_bytes_committed(&self) -> Ptr<StatsCounter> { self.map_space_bytes_committed.p() }

    #[inline]
    pub unsafe fn map_space_bytes_used(&self) -> Ptr<StatsCounter> { self.map_space_bytes_used.p() }

    #[inline]
    pub unsafe fn maps_created(&self) -> Ptr<StatsCounter> { self.maps_created.p() }

    #[inline]
    pub unsafe fn megamorphic_stub_cache_updates(&self) -> Ptr<StatsCounter> { self.megamorphic_stub_cache_updates.p() }

    #[inline]
    pub unsafe fn new_space_bytes_available(&self) -> Ptr<StatsCounter> { self.new_space_bytes_available.p() }

    #[inline]
    pub unsafe fn new_space_bytes_committed(&self) -> Ptr<StatsCounter> { self.new_space_bytes_committed.p() }

    #[inline]
    pub unsafe fn new_space_bytes_used(&self) -> Ptr<StatsCounter> { self.new_space_bytes_used.p() }

    #[inline]
    pub unsafe fn objs_since_last_full(&self) -> Ptr<StatsCounter> { self.objs_since_last_full.p() }

    #[inline]
    pub unsafe fn objs_since_last_young(&self) -> Ptr<StatsCounter> { self.objs_since_last_young.p() }

    #[inline]
    pub unsafe fn old_space_bytes_available(&self) -> Ptr<StatsCounter> { self.old_space_bytes_available.p() }

    #[inline]
    pub unsafe fn old_space_bytes_committed(&self) -> Ptr<StatsCounter> { self.old_space_bytes_committed.p() }

    #[inline]
    pub unsafe fn old_space_bytes_used(&self) -> Ptr<StatsCounter> { self.old_space_bytes_used.p() }

    #[inline]
    pub unsafe fn regexp_entry_runtime(&self) -> Ptr<StatsCounter> { self.regexp_entry_runtime.p() }

    #[inline]
    pub unsafe fn stack_interrupts(&self) -> Ptr<StatsCounter> { self.stack_interrupts.p() }

    #[inline]
    pub unsafe fn utility_deopts(&self) -> Ptr<StatsCounter> { self.utility_deopts.p() }

    #[inline]
    pub unsafe fn wasm_compiled_export_wrapper(&self) -> Ptr<StatsCounter> { self.wasm_compiled_export_wrapper.p() }

    #[inline]
    pub unsafe fn wasm_deopt_data_size(&self) -> Ptr<StatsCounter> { self.wasm_deopt_data_size.p() }

    pub unsafe fn wasm_deopt_data_size_plain(p0: *mut Self) -> *mut StatsCounter { (*p0).wasm_deopt_data_size().raw() }

    #[inline]
    pub unsafe fn wasm_generated_code_size(&self) -> Ptr<StatsCounter> { self.wasm_generated_code_size.p() }

    pub unsafe fn wasm_generated_code_size_plain(p0: *mut Self) -> *mut StatsCounter {
        (*p0).wasm_generated_code_size().raw()
    }

    #[inline]
    pub unsafe fn wasm_lazily_compiled_functions(&self) -> Ptr<StatsCounter> { self.wasm_lazily_compiled_functions.p() }

    #[inline]
    pub unsafe fn wasm_reloc_size(&self) -> Ptr<StatsCounter> { self.wasm_reloc_size.p() }

    pub unsafe fn wasm_reloc_size_plain(p0: *mut Self) -> *mut StatsCounter { (*p0).wasm_reloc_size().raw() }

    #[inline]
    pub unsafe fn megamorphic_stub_cache_misses(&self) -> Ptr<StatsCounter> { self.megamorphic_stub_cache_misses.p() }

    #[inline]
    pub unsafe fn megamorphic_stub_cache_probes(&self) -> Ptr<StatsCounter> { self.megamorphic_stub_cache_probes.p() }

    #[inline]
    pub unsafe fn number_string_cache_double_misses(&self) -> Ptr<StatsCounter> {
        self.number_string_cache_double_misses.p()
    }

    #[inline]
    pub unsafe fn number_string_cache_double_probes(&self) -> Ptr<StatsCounter> {
        self.number_string_cache_double_probes.p()
    }

    #[inline]
    pub unsafe fn number_string_cache_smi_misses(&self) -> Ptr<StatsCounter> { self.number_string_cache_smi_misses.p() }

    #[inline]
    pub unsafe fn number_string_cache_smi_probes(&self) -> Ptr<StatsCounter> { self.number_string_cache_smi_probes.p() }

    #[inline]
    pub unsafe fn regexp_entry_native(&self) -> Ptr<StatsCounter> { self.regexp_entry_native.p() }

    #[inline]
    pub unsafe fn write_barriers(&self) -> Ptr<StatsCounter> { self.write_barriers.p() }

    #[inline]
    pub unsafe fn runtime_call_stats(&self) -> Ptr<RuntimeCallStats> { Ptr::null() }

    #[inline]
    pub unsafe fn worker_thread_runtime_call_stats(&self) -> Ptr<WorkerThreadRuntimeCallStats> { Ptr::null() }

    #[inline]
    pub unsafe fn find_location(&self, name: Ptr<i8>) -> Ptr<i32> { self.stats_table.find_location(name) }

    #[inline]
    pub unsafe fn create_histogram(&self, name: Ptr<i8>, min: i32, max: i32, buckets: usize) -> Ptr<rt::c_void> {
        self.stats_table.create_histogram(name, min, max, buckets)
    }

    #[inline]
    pub unsafe fn add_histogram_sample(&self, histogram: Ptr<rt::c_void>, sample: i32) {
        self.stats_table.add_histogram_sample(histogram, sample);
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountersVisitor {
    pub vptr: Ptr<rt::Table>,
    pub counters: Ptr<Counters>,
}

impl CountersVisitor {
    #[inline]
    pub unsafe fn new(counters: Ptr<Counters>) -> Self {
        Self { vptr: Ptr::new(rt::table!(COUNTERS_VISITOR_VTABLE)), counters }
    }

    #[inline]
    pub unsafe fn counters(&self) -> Ptr<Counters> { self.counters }

    #[inline(always)]
    pub unsafe fn dyn_visit_histograms(&self) {
        ((*self.p().cast::<Ptr<CountersVisitorVtable>>()).visit_histograms)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_stats_counters(&self) {
        ((*self.p().cast::<Ptr<CountersVisitorVtable>>()).visit_stats_counters)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_histogram(&self, histogram: Ptr<Histogram>, caption: Ptr<i8>) {
        ((*self.p().cast::<Ptr<CountersVisitorVtable>>()).visit_histogram)(
            self.p().raw(),
            histogram.raw(),
            caption.raw(),
        )
    }

    #[inline]
    pub unsafe fn visit_histogram(&self, histogram: Ptr<Histogram>, caption: Ptr<i8>) {}

    #[inline(always)]
    pub unsafe fn dyn_visit_stats_counter(&self, counter: Ptr<StatsCounter>, caption: Ptr<i8>) {
        ((*self.p().cast::<Ptr<CountersVisitorVtable>>()).visit_stats_counter)(
            self.p().raw(),
            counter.raw(),
            caption.raw(),
        )
    }

    #[inline]
    pub unsafe fn visit_stats_counter(&self, counter: Ptr<StatsCounter>, caption: Ptr<i8>) {}

    #[inline(always)]
    pub unsafe fn dyn_visit_histogram_(
        &self,
        histogram: Ptr<Histogram>,
        caption: Ptr<i8>,
        min: i32,
        max: i32,
        num_buckets: i32,
    ) {
        ((*self.p().cast::<Ptr<CountersVisitorVtable>>()).visit)(
            self.p().raw(),
            histogram.raw(),
            caption.raw(),
            min,
            max,
            num_buckets,
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_timed_histogram(
        &self,
        histogram: Ptr<TimedHistogram>,
        caption: Ptr<i8>,
        max: i32,
        res: TimedHistogramResolution,
    ) {
        ((*self.p().cast::<Ptr<CountersVisitorVtable>>()).visit_2)(
            self.p().raw(),
            histogram.raw(),
            caption.raw(),
            max,
            res as i32,
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_nested_timed_histogram(
        &self,
        histogram: Ptr<NestedTimedHistogram>,
        caption: Ptr<i8>,
        max: i32,
        res: TimedHistogramResolution,
    ) {
        ((*self.p().cast::<Ptr<CountersVisitorVtable>>()).visit_3)(
            self.p().raw(),
            histogram.raw(),
            caption.raw(),
            max,
            res as i32,
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_visit(&self, histogram: Ptr<AggregatableHistogramTimer>, caption: Ptr<i8>) {
        ((*self.p().cast::<Ptr<CountersVisitorVtable>>()).visit_4)(self.p().raw(), histogram.raw(), caption.raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_percentage_histogram(&self, histogram: Ptr<PercentageHistogram>, caption: Ptr<i8>) {
        ((*self.p().cast::<Ptr<CountersVisitorVtable>>()).visit_5)(self.p().raw(), histogram.raw(), caption.raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_legacy_memory_histogram(&self, histogram: Ptr<LegacyMemoryHistogram>, caption: Ptr<i8>) {
        ((*self.p().cast::<Ptr<CountersVisitorVtable>>()).visit_6)(self.p().raw(), histogram.raw(), caption.raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_stats_counter_(&self, counter: Ptr<StatsCounter>, caption: Ptr<i8>) {
        ((*self.p().cast::<Ptr<CountersVisitorVtable>>()).visit_7)(self.p().raw(), counter.raw(), caption.raw())
    }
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
    type_info: ptr::null(),
    slots: CountersVisitorVtable {
        visit_histograms: |p0| unsafe { (*p0).visit_histograms() },
        visit_stats_counters: |p0| unsafe { (*p0).visit_stats_counters() },
        visit_histogram: |p0, p1, p2| unsafe { (*p0).visit_histogram(Ptr::new(p1), Ptr::new(p2)) },
        visit_stats_counter: |p0, p1, p2| unsafe { (*p0).visit_stats_counter(Ptr::new(p1), Ptr::new(p2)) },
        visit: |p0, p1, p2, p3, p4, p5| unsafe { (*p0).visit_histogram_(Ptr::new(p1), Ptr::new(p2), p3, p4, p5) },
        visit_2: |p0, p1, p2, p3, p4| unsafe {
            (*p0).visit_timed_histogram(Ptr::new(p1), Ptr::new(p2), p3, TimedHistogramResolution::from_raw(p4))
        },
        visit_3: |p0, p1, p2, p3, p4| unsafe {
            (*p0).visit_nested_timed_histogram(Ptr::new(p1), Ptr::new(p2), p3, TimedHistogramResolution::from_raw(p4))
        },
        visit_4: |p0, p1, p2| unsafe { (*p0).visit(Ptr::new(p1), Ptr::new(p2)) },
        visit_5: |p0, p1, p2| unsafe { (*p0).visit_percentage_histogram(Ptr::new(p1), Ptr::new(p2)) },
        visit_6: |p0, p1, p2| unsafe { (*p0).visit_legacy_memory_histogram(Ptr::new(p1), Ptr::new(p2)) },
        visit_7: |p0, p1, p2| unsafe { (*p0).visit_stats_counter_(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountersInitializer {
    pub base: CountersVisitor,
}

rt::derives!(CountersInitializer, base: CountersVisitor);

impl CountersInitializer {
    #[inline]
    pub unsafe fn new(p1: Ptr<Counters>) -> Self {
        let mut this = Self { base: CountersVisitor::new(p1) };
        this.vptr = Ptr::new(rt::table!(COUNTERS_INITIALIZER_VTABLE));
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
        type_info: ptr::null(),
        slots: CountersInitializerVtable {
            visit_histograms: |p0| unsafe { Ptr::new(p0 as *mut CountersVisitor).visit_histograms() },
            visit_stats_counters: |p0| unsafe { Ptr::new(p0 as *mut CountersVisitor).visit_stats_counters() },
            visit_histogram: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CountersVisitor).visit_histogram(Ptr::new(p1), Ptr::new(p2))
            },
            visit_stats_counter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CountersVisitor).visit_stats_counter(Ptr::new(p1), Ptr::new(p2))
            },
            visit: |p0, p1, p2, p3, p4, p5| unsafe { (*p0).visit_histogram(Ptr::new(p1), Ptr::new(p2), p3, p4, p5) },
            visit_2: |p0, p1, p2, p3, p4| unsafe {
                (*p0).visit_timed_histogram(Ptr::new(p1), Ptr::new(p2), p3, TimedHistogramResolution::from_raw(p4))
            },
            visit_3: |p0, p1, p2, p3, p4| unsafe {
                (*p0).visit_nested_timed_histogram(
                    Ptr::new(p1),
                    Ptr::new(p2),
                    p3,
                    TimedHistogramResolution::from_raw(p4),
                )
            },
            visit_4: |p0, p1, p2| unsafe { (*p0).visit_aggregatable_histogram_timer(Ptr::new(p1), Ptr::new(p2)) },
            visit_5: |p0, p1, p2| unsafe { (*p0).visit(Ptr::new(p1), Ptr::new(p2)) },
            visit_6: |p0, p1, p2| unsafe { (*p0).visit_legacy_memory_histogram(Ptr::new(p1), Ptr::new(p2)) },
            visit_7: |p0, p1, p2| unsafe { (*p0).visit_stats_counter(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCounterResetter {
    pub base: CountersVisitor,
}

rt::derives!(StatsCounterResetter, base: CountersVisitor);

impl StatsCounterResetter {
    #[inline]
    pub unsafe fn new(p1: Ptr<Counters>) -> Self {
        let mut this = Self { base: CountersVisitor::new(p1) };
        this.vptr = Ptr::new(rt::table!(STATS_COUNTER_RESETTER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_histograms(&self) {}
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
        type_info: ptr::null(),
        slots: StatsCounterResetterVtable {
            visit_histograms: |p0| unsafe { (*p0).visit_histograms() },
            visit_stats_counters: |p0| unsafe { Ptr::new(p0 as *mut CountersVisitor).visit_stats_counters() },
            visit_histogram: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CountersVisitor).visit_histogram(Ptr::new(p1), Ptr::new(p2))
            },
            visit_stats_counter: |p0, p1, p2| unsafe { (*p0).visit_stats_counter(Ptr::new(p1), Ptr::new(p2)) },
            visit: |p0, p1, p2, p3, p4, p5| unsafe {
                Ptr::new(p0 as *mut CountersVisitor).visit_histogram_(Ptr::new(p1), Ptr::new(p2), p3, p4, p5)
            },
            visit_2: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut CountersVisitor).visit_timed_histogram(
                    Ptr::new(p1),
                    Ptr::new(p2),
                    p3,
                    TimedHistogramResolution::from_raw(p4),
                )
            },
            visit_3: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut CountersVisitor).visit_nested_timed_histogram(
                    Ptr::new(p1),
                    Ptr::new(p2),
                    p3,
                    TimedHistogramResolution::from_raw(p4),
                )
            },
            visit_4: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut CountersVisitor).visit(Ptr::new(p1), Ptr::new(p2)) },
            visit_5: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CountersVisitor).visit_percentage_histogram(Ptr::new(p1), Ptr::new(p2))
            },
            visit_6: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CountersVisitor).visit_legacy_memory_histogram(Ptr::new(p1), Ptr::new(p2))
            },
            visit_7: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CountersVisitor).visit_stats_counter_(Ptr::new(p1), Ptr::new(p2))
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HistogramResetter {
    pub base: CountersVisitor,
}

rt::derives!(HistogramResetter, base: CountersVisitor);

impl HistogramResetter {
    #[inline]
    pub unsafe fn new(p1: Ptr<Counters>) -> Self {
        let mut this = Self { base: CountersVisitor::new(p1) };
        this.vptr = Ptr::new(rt::table!(HISTOGRAM_RESETTER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_stats_counters(&self) {}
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
        type_info: ptr::null(),
        slots: HistogramResetterVtable {
            visit_histograms: |p0| unsafe { Ptr::new(p0 as *mut CountersVisitor).visit_histograms() },
            visit_stats_counters: |p0| unsafe { (*p0).visit_stats_counters() },
            visit_histogram: |p0, p1, p2| unsafe { (*p0).visit_histogram(Ptr::new(p1), Ptr::new(p2)) },
            visit_stats_counter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CountersVisitor).visit_stats_counter(Ptr::new(p1), Ptr::new(p2))
            },
            visit: |p0, p1, p2, p3, p4, p5| unsafe {
                Ptr::new(p0 as *mut CountersVisitor).visit_histogram_(Ptr::new(p1), Ptr::new(p2), p3, p4, p5)
            },
            visit_2: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut CountersVisitor).visit_timed_histogram(
                    Ptr::new(p1),
                    Ptr::new(p2),
                    p3,
                    TimedHistogramResolution::from_raw(p4),
                )
            },
            visit_3: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut CountersVisitor).visit_nested_timed_histogram(
                    Ptr::new(p1),
                    Ptr::new(p2),
                    p3,
                    TimedHistogramResolution::from_raw(p4),
                )
            },
            visit_4: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut CountersVisitor).visit(Ptr::new(p1), Ptr::new(p2)) },
            visit_5: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CountersVisitor).visit_percentage_histogram(Ptr::new(p1), Ptr::new(p2))
            },
            visit_6: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CountersVisitor).visit_legacy_memory_histogram(Ptr::new(p1), Ptr::new(p2))
            },
            visit_7: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CountersVisitor).visit_stats_counter_(Ptr::new(p1), Ptr::new(p2))
            },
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
    pub has_updates: AtomicBool,
    pub mutex: Mutex,
    pub outstanding_updates: vector<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>>,
}

impl DelayedCounterUpdates {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().has_updates = AtomicBool::new();
        self.mutex.construct();
        self.m().outstanding_updates = vector::<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.outstanding_updates.destroy();
        self.mutex.destroy();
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
    pub unsafe fn publish(&self, isolate: Ptr<Isolate>) {
        if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.has_updates, MEMORY_ORDER_RELAXED) {
            return;
        }
        self.publish_impl(isolate);
    }

    #[inline]
    pub unsafe fn add_sample(&self, fn_: rt::MemberFn, sample: i32) {
        let _mutex_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.outstanding_updates.push_back(Ptr::to(&mut VariantStatsCounterUpdate::from_0_move(Ptr::to(
            &mut HistogramUpdate { fn_, sample },
        ))));
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.has_updates, true, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn add_timed_sample(&self, fn_: rt::MemberFn, sample: TimeDelta) {
        let _mutex_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.outstanding_updates.push_back(Ptr::to(&mut VariantStatsCounterUpdate::from_timed_histogram_update(
            Ptr::to(&mut TimedHistogramUpdate { fn_, sample }),
        )));
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.has_updates, true, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn add_increment(&self, fn_: rt::MemberFn, increment: i32) {
        let _mutex_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.outstanding_updates.push_back(Ptr::to(&mut VariantStatsCounterUpdate::from_2::<
            Ptr<StatsCounterUpdate>,
            StatsCounterUpdate,
        >(Ptr::to(&mut StatsCounterUpdate {
            fn_,
            increment,
        }))));
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.has_updates, true, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn add_all(&self, other: Ptr<Self>) {
        // No need to take `other`'s mutex, as it's an r-value ref, so unshared.
        if other.outstanding_updates.empty() {
            return;
        }
        let _mutex_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.outstanding_updates.empty() {
            self.outstanding_updates.swap(other.outstanding_updates.p());
        } else {
            self.outstanding_updates.insert_copy_with_last_wrap_iter_ptr_4(
                __wrap_iter::from_ptr(self.outstanding_updates.end_mut()),
                other.outstanding_updates.begin_mut(),
                other.outstanding_updates.end_mut(),
            );
            other.outstanding_updates.clear();
        }
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.has_updates, true, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn estimate_current_memory_consumption(&self) -> usize {
        let _mutex_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        size_of::<Ptr<Self>>()
            .wrapping_add(self.outstanding_updates.capacity().wrapping_mul(size_of::<VariantStatsCounterUpdate>()))
    }
}

impl rt::Destroy for DelayedCounterUpdates {
    #[inline(always)]
    unsafe fn destroy(this: *mut DelayedCounterUpdates) { DelayedCounterUpdates::destroy(&*this) }
}

impl StatsTable {
    pub unsafe fn construct(&self, counters: Ptr<Counters>) {
        self.m().lookup_function = None;
        self.m().create_histogram_function = None;
        self.m().add_histogram_sample_function = None;
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Register an application-defined function for recording
    /// subsequent counter statistics.
    pub unsafe fn set_counter_function(&self, f: Option<unsafe fn(*const i8) -> *mut i32>) {
        self.m().lookup_function = f;
    }
}

pub static UNUSED_COUNTER_DUMP: rt::Global<atomic<i32, __atomic_base<i32>>> = rt::Global::zeroed();

impl StatsCounter {
    pub unsafe fn enabled(&self) -> bool { self.get_ptr() != UNUSED_COUNTER_DUMP.p() }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(never)]
    pub unsafe fn setup_ptr_from_stats_table(&self) -> Ptr<atomic<i32, __atomic_base<i32>>> {
        // {Init} must have been called.
        rt::dcheck!(!self.counters.is_null());
        rt::dcheck!(!self.name.is_null());
        let location = self.counters.find_location(self.name);
        let ptr: Ptr<atomic<i32, __atomic_base<i32>>> =
            if !location.is_null() { as_atomic_ptr(location) } else { UNUSED_COUNTER_DUMP.p() };
        self.ptr.store(ptr, MEMORY_ORDER_RELEASE);
        ptr
    }
}

impl Histogram {
    pub unsafe fn add_sample(&self, sample: i32) {
        if self.enabled() {
            self.counters.add_histogram_sample(self.histogram.to_value(), sample);
        }
    }

    pub unsafe fn create_histogram(&self) -> Ptr<rt::c_void> {
        self.counters.create_histogram(self.name, self.min, self.max, self.num_buckets as usize)
    }
}

impl TimedHistogram {
    pub unsafe fn stop(&self, timer: Ptr<ElapsedTimer>) {
        rt::dcheck!(Histogram::enabled(self));
        self.add_timed_sample(timer.elapsed());
        timer.stop();
    }

    pub unsafe fn add_timed_sample(&self, sample: TimeDelta) {
        if self.enabled() {
            let sample_int: isize = if matches!(self.resolution, TimedHistogramResolution::MICROSECOND) {
                sample.in_microseconds()
            } else {
                sample.in_milliseconds()
            };
            self.add_sample(sample_int as i32);
        }
    }

    /// Records a TimeDelta::max() result. Useful to record percentage of tasks
    /// that never got to run in a given scenario. Log if isolate non-null.
    pub unsafe fn record_abandon(&self, timer: Ptr<ElapsedTimer>, isolate: Ptr<Isolate>) {
        if self.enabled() {
            rt::dcheck!(timer.is_started());
            timer.stop();
            let sample: isize = if matches!(self.resolution, TimedHistogramResolution::MICROSECOND) {
                TimeDelta::max().in_microseconds()
            } else {
                TimeDelta::max().in_milliseconds()
            };
            self.add_sample(sample as i32);
        }
        if !isolate.is_null() {
            V8FileLogger::call_event_logger(isolate, self.name(), LogEventStatus::End, true);
        }
    }
}

pub const DEFAULT_TIMED_HISTOGRAM_NUM_BUCKETS: i32 = 50;

impl CountersInitializer {
    pub unsafe fn visit_histogram(
        &self,
        histogram: Ptr<Histogram>,
        caption: Ptr<i8>,
        min: i32,
        max: i32,
        num_buckets: i32,
    ) {
        histogram.initialize(caption, min, max, num_buckets, self.counters());
    }

    pub unsafe fn visit(&self, histogram: Ptr<PercentageHistogram>, caption: Ptr<i8>) {
        histogram.initialize(caption, 0, 101, 100, self.counters());
    }

    pub unsafe fn visit_legacy_memory_histogram(&self, histogram: Ptr<LegacyMemoryHistogram>, caption: Ptr<i8>) {
        // Exponential histogram assigns bucket limits to points
        // p[1], p[2], ... p[n] such that p[i+1] / p[i] = constant.
        // The constant factor is equal to the n-th root of (high / low),
        // where the n is the number of buckets, the low is the lower limit,
        // the high is the upper limit.
        // For n = 50, low = 1000, high = 500000: the factor = 1.13.
        histogram.initialize(caption, 1000, 500000, 50, self.counters());
    }

    pub unsafe fn visit_timed_histogram(
        &self,
        histogram: Ptr<TimedHistogram>,
        caption: Ptr<i8>,
        max: i32,
        res: TimedHistogramResolution,
    ) {
        histogram.initialize(caption, 0, max, res, DEFAULT_TIMED_HISTOGRAM_NUM_BUCKETS, self.counters());
    }

    pub unsafe fn visit_nested_timed_histogram(
        &self,
        histogram: Ptr<NestedTimedHistogram>,
        caption: Ptr<i8>,
        max: i32,
        res: TimedHistogramResolution,
    ) {
        histogram.initialize(caption, 0, max, res, DEFAULT_TIMED_HISTOGRAM_NUM_BUCKETS, self.counters());
    }

    pub unsafe fn visit_aggregatable_histogram_timer(
        &self,
        histogram: Ptr<AggregatableHistogramTimer>,
        caption: Ptr<i8>,
    ) {
        histogram.initialize(caption, 0, 10000000, DEFAULT_TIMED_HISTOGRAM_NUM_BUCKETS, self.counters());
    }

    pub unsafe fn visit_stats_counter(&self, counter: Ptr<StatsCounter>, caption: Ptr<i8>) {
        counter.initialize(caption, self.counters());
    }
}

impl Counters {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        *self.p().cast::<enable_shared_from_this<Self>>().m() = enable_shared_from_this::new();
        self.code_cache_reject_reason.construct();
        self.incremental_marking_reason.construct();
        self.incremental_marking_sum.construct();
        self.mark_compact_reason.construct();
        self.gc_finalize_clear.construct();
        self.gc_finalize_epilogue.construct();
        self.gc_finalize_evacuate.construct();
        self.gc_finalize_finish.construct();
        self.gc_finalize_mark.construct();
        self.gc_finalize_prologue.construct();
        self.gc_finalize_sweep.construct();
        self.gc_scavenger_scavenge_main.construct();
        self.gc_scavenger_scavenge_roots.construct();
        self.wasm_functions_per_asm_module.construct();
        self.wasm_functions_per_wasm_module.construct();
        self.array_buffer_big_allocations.construct();
        self.array_buffer_new_size_failures.construct();
        self.wasm_wasm_huge_function_size_bytes.construct();
        self.wasm_wasm_module_size_bytes.construct();
        self.wasm_compile_huge_function_peak_memory_bytes.construct();
        self.asm_module_size_bytes.construct();
        self.compile_script_cache_behaviour.construct();
        self.wasm_memory_allocation_result.construct();
        self.wasm_module_code_size_mb.construct();
        self.wasm_module_code_size_kb.construct();
        self.wasm_module_metadata_size_kb.construct();
        self.wasm_engine_metadata_size_kb.construct();
        self.wasm_module_freed_code_size_percent.construct();
        self.wasm_module_num_triggered_code_gcs.construct();
        self.wasm_module_num_code_spaces.construct();
        self.wasm_deopts_executed.construct();
        self.wasm_deopts_per_function.construct();
        self.wasm_revec_conversion_percent.construct();
        self.wasm_modules_per_isolate.construct();
        self.wasm_modules_per_engine.construct();
        self.liftoff_bailout_reasons.construct();
        self.wasm_memory_protection_keys_support.construct();
        self.wasm_avx2_support.construct();
        self.turbofan_ticks.construct();
        self.regexp_backtracks.construct();
        self.wasm_cache_count.construct();
        self.external_pointers_count.construct();
        self.trusted_pointers_count.construct();
        self.cppheap_pointers_count.construct();
        self.js_dispatch_table_entries_count.construct();
        self.external_pointer_table_compaction_outcome.construct();
        self.wasm_compilation_method.construct();
        self.esm_modules_per_page.construct();
        self.esm_import_graph_depth.construct();
        self.gc_incremental_marking.construct();
        self.gc_incremental_marking_start.construct();
        self.gc_minor_incremental_marking_start.construct();
        self.gc_low_memory_notification.construct();
        self.collect_source_positions.construct();
        self.compile.construct();
        self.compile_eval.construct();
        self.compile_serialize.construct();
        self.compile_deserialize.construct();
        self.compile_deserialize_module.construct();
        self.compile_deserialize_classic.construct();
        self.compile_deserialize_main_thread.construct();
        self.compile_deserialize_main_thread_module.construct();
        self.compile_deserialize_main_thread_classic.construct();
        self.snapshot_decompress.construct();
        self.snapshot_deserialize_rospace.construct();
        self.snapshot_deserialize_isolate.construct();
        self.snapshot_deserialize_context.construct();
        self.compile_script.construct();
        self.compile_script_module.construct();
        self.compile_script_classic.construct();
        self.compile_script_main_thread.construct();
        self.compile_script_main_thread_module.construct();
        self.compile_script_main_thread_classic.construct();
        self.execute.construct();
        self.gc_finalize_incremental_regular.construct();
        self.gc_finalize_incremental_regular_foreground.construct();
        self.gc_finalize_incremental_regular_background.construct();
        self.gc_finalize_incremental_memory_reducing.construct();
        self.gc_finalize_incremental_memory_reducing_foreground.construct();
        self.gc_finalize_incremental_memory_reducing_background.construct();
        self.gc_finalize_incremental_memory_measure.construct();
        self.gc_finalize_incremental_memory_measure_foreground.construct();
        self.gc_finalize_incremental_memory_measure_background.construct();
        self.gc_finalize_non_incremental_regular.construct();
        self.gc_finalize_non_incremental_regular_foreground.construct();
        self.gc_finalize_non_incremental_regular_background.construct();
        self.gc_finalize_non_incremental_memory_reducing.construct();
        self.gc_finalize_non_incremental_memory_reducing_foreground.construct();
        self.gc_finalize_non_incremental_memory_reducing_background.construct();
        self.gc_finalize_non_incremental_memory_measure.construct();
        self.gc_finalize_non_incremental_memory_measure_foreground.construct();
        self.gc_finalize_non_incremental_memory_measure_background.construct();
        self.measure_memory_delay_ms.construct();
        self.gc_time_to_global_safepoint.construct();
        self.gc_time_to_safepoint.construct();
        self.gc_time_to_collection_on_background.construct();
        self.maglev_optimize_prepare.construct();
        self.maglev_optimize_execute.construct();
        self.maglev_optimize_finalize.construct();
        self.maglev_optimize_total_time.construct();
        self.turbofan_optimize_prepare.construct();
        self.turbofan_optimize_execute.construct();
        self.turbofan_optimize_finalize.construct();
        self.turbofan_optimize_total_foreground.construct();
        self.turbofan_optimize_total_background.construct();
        self.turbofan_optimize_total_time.construct();
        self.turbofan_optimize_non_concurrent_total_time.construct();
        self.turbofan_optimize_concurrent_total_time.construct();
        self.turbofan_osr_prepare.construct();
        self.turbofan_osr_execute.construct();
        self.turbofan_osr_finalize.construct();
        self.turbofan_osr_total_time.construct();
        self.wasm_compile_asm_module_time.construct();
        self.wasm_compile_wasm_module_time.construct();
        self.wasm_async_compile_wasm_module_time.construct();
        self.wasm_streaming_compile_wasm_module_time.construct();
        self.wasm_streaming_finish_wasm_module_time.construct();
        self.wasm_compile_asm_function_time.construct();
        self.wasm_compile_wasm_function_time.construct();
        self.wasm_compile_huge_function_time.construct();
        self.wasm_instantiate_wasm_module_time.construct();
        self.wasm_instantiate_asm_module_time.construct();
        self.wasm_lazy_compile_time.construct();
        self.compile_script_with_produce_cache.construct();
        self.compile_script_with_isolate_cache_hit.construct();
        self.compile_script_with_consume_cache.construct();
        self.compile_script_consume_failed.construct();
        self.compile_script_no_cache_other.construct();
        self.compile_script_no_cache_because_inline_script.construct();
        self.compile_script_no_cache_because_script_too_small.construct();
        self.compile_script_no_cache_because_cache_too_cold.construct();
        self.compile_script_streaming_finalization.construct();
        self.compile_script_on_background.construct();
        self.compile_script_on_background_module.construct();
        self.compile_script_on_background_classic.construct();
        self.compile_function_on_background.construct();
        self.deserialize_script_on_background.construct();
        self.deserialize_script_on_background_module.construct();
        self.deserialize_script_on_background_classic.construct();
        self.compile_lazy.construct();
        self.external_fragmentation_total.construct();
        self.heap_sample_total_committed.construct();
        self.heap_sample_total_used.construct();
        self.m().global_handles = StatsCounter::new();
        self.m().alive_after_last_gc = StatsCounter::new();
        self.m().compilation_cache_hits = StatsCounter::new();
        self.m().compilation_cache_misses = StatsCounter::new();
        self.m().compilation_cache_partial_hits = StatsCounter::new();
        self.m().deopts = StatsCounter::new();
        self.m().utility_deopts = StatsCounter::new();
        self.m().objs_since_last_young = StatsCounter::new();
        self.m().objs_since_last_full = StatsCounter::new();
        self.m().gc_compactor_caused_by_request = StatsCounter::new();
        self.m().gc_compactor_caused_by_promoted_data = StatsCounter::new();
        self.m().gc_compactor_caused_by_oldspace_exhaustion = StatsCounter::new();
        self.m().enum_cache_hits = StatsCounter::new();
        self.m().enum_cache_misses = StatsCounter::new();
        self.m().maps_created = StatsCounter::new();
        self.m().megamorphic_stub_cache_updates = StatsCounter::new();
        self.m().regexp_entry_runtime = StatsCounter::new();
        self.m().stack_interrupts = StatsCounter::new();
        self.m().new_space_bytes_available = StatsCounter::new();
        self.m().new_space_bytes_committed = StatsCounter::new();
        self.m().new_space_bytes_used = StatsCounter::new();
        self.m().old_space_bytes_available = StatsCounter::new();
        self.m().old_space_bytes_committed = StatsCounter::new();
        self.m().old_space_bytes_used = StatsCounter::new();
        self.m().code_space_bytes_available = StatsCounter::new();
        self.m().code_space_bytes_committed = StatsCounter::new();
        self.m().code_space_bytes_used = StatsCounter::new();
        self.m().map_space_bytes_available = StatsCounter::new();
        self.m().map_space_bytes_committed = StatsCounter::new();
        self.m().map_space_bytes_used = StatsCounter::new();
        self.m().lo_space_bytes_available = StatsCounter::new();
        self.m().lo_space_bytes_committed = StatsCounter::new();
        self.m().lo_space_bytes_used = StatsCounter::new();
        self.m().wasm_generated_code_size = StatsCounter::new();
        self.m().wasm_reloc_size = StatsCounter::new();
        self.m().wasm_deopt_data_size = StatsCounter::new();
        self.m().wasm_lazily_compiled_functions = StatsCounter::new();
        self.m().wasm_compiled_export_wrapper = StatsCounter::new();
        self.m().write_barriers = StatsCounter::new();
        self.m().regexp_entry_native = StatsCounter::new();
        self.m().megamorphic_stub_cache_probes = StatsCounter::new();
        self.m().megamorphic_stub_cache_misses = StatsCounter::new();
        self.m().number_string_cache_smi_probes = StatsCounter::new();
        self.m().number_string_cache_smi_misses = StatsCounter::new();
        self.m().number_string_cache_double_probes = StatsCounter::new();
        self.m().number_string_cache_double_misses = StatsCounter::new();
        self.m().isolate = isolate;
        self.stats_table.construct(self.p());
        let init = CountersInitializer::new(self.p());
        init.start();
    }
}

impl StatsCounterResetter {
    pub unsafe fn visit_stats_counter(&self, counter: Ptr<StatsCounter>, caption: Ptr<i8>) { counter.reset(); }
}

#[cfg(not(feature = "libv8.so"))]
impl Counters {
    /// Register an application-defined function for recording
    /// subsequent counter statistics. Note: Must be called on the main
    /// thread.
    pub unsafe fn reset_counter_function(&self, f: Option<unsafe fn(*const i8) -> *mut i32>) {
        self.stats_table.set_counter_function(f);
        let resetter = StatsCounterResetter::new(self.p());
        resetter.start();
    }
}

impl HistogramResetter {
    pub unsafe fn visit_histogram(&self, histogram: Ptr<Histogram>, caption: Ptr<i8>) { histogram.reset(); }
}

#[cfg(not(feature = "libv8.so"))]
impl Counters {
    /// Register an application-defined function to create histograms for
    /// recording subsequent histogram samples. Note: Must be called on
    /// the main thread.
    pub unsafe fn reset_create_histogram_function(
        &self,
        f: Option<unsafe fn(*const i8, i32, i32, usize) -> *mut rt::c_void>,
    ) {
        self.stats_table.set_create_histogram_function(f);
        let resetter = HistogramResetter::new(self.p());
        resetter.start();
    }
}

impl CountersVisitor {
    pub unsafe fn start(&self) {
        self.dyn_visit_stats_counters();
        self.dyn_visit_histograms();
    }

    pub unsafe fn visit_histograms(&self) {
        self.dyn_visit_histogram_(
            self.counters().code_cache_reject_reason.p(),
            c"V8.CodeCacheRejectReason".p(),
            1,
            9,
            9,
        );
        self.dyn_visit_histogram_(
            self.counters().incremental_marking_reason.p(),
            c"V8.GCIncrementalMarkingReason".p(),
            0,
            GARBAGE_COLLECTION_REASON_MAX_VALUE,
            GARBAGE_COLLECTION_REASON_MAX_VALUE + 1,
        );
        self.dyn_visit_histogram_(
            self.counters().incremental_marking_sum.p(),
            c"V8.GCIncrementalMarkingSum".p(),
            0,
            10000,
            101,
        );
        self.dyn_visit_histogram_(
            self.counters().mark_compact_reason.p(),
            c"V8.GCMarkCompactReason".p(),
            0,
            GARBAGE_COLLECTION_REASON_MAX_VALUE,
            GARBAGE_COLLECTION_REASON_MAX_VALUE + 1,
        );
        self.dyn_visit_histogram_(self.counters().gc_finalize_clear.p(), c"V8.GCFinalizeMC.Clear".p(), 0, 10000, 101);
        self.dyn_visit_histogram_(
            self.counters().gc_finalize_epilogue.p(),
            c"V8.GCFinalizeMC.Epilogue".p(),
            0,
            10000,
            101,
        );
        self.dyn_visit_histogram_(
            self.counters().gc_finalize_evacuate.p(),
            c"V8.GCFinalizeMC.Evacuate".p(),
            0,
            10000,
            101,
        );
        self.dyn_visit_histogram_(self.counters().gc_finalize_finish.p(), c"V8.GCFinalizeMC.Finish".p(), 0, 10000, 101);
        self.dyn_visit_histogram_(self.counters().gc_finalize_mark.p(), c"V8.GCFinalizeMC.Mark".p(), 0, 10000, 101);
        self.dyn_visit_histogram_(
            self.counters().gc_finalize_prologue.p(),
            c"V8.GCFinalizeMC.Prologue".p(),
            0,
            10000,
            101,
        );
        self.dyn_visit_histogram_(self.counters().gc_finalize_sweep.p(), c"V8.GCFinalizeMC.Sweep".p(), 0, 10000, 101);
        self.dyn_visit_histogram_(
            self.counters().gc_scavenger_scavenge_main.p(),
            c"V8.GCScavenger.ScavengeMain".p(),
            0,
            10000,
            101,
        );
        self.dyn_visit_histogram_(
            self.counters().gc_scavenger_scavenge_roots.p(),
            c"V8.GCScavenger.ScavengeRoots".p(),
            0,
            10000,
            101,
        );
        self.dyn_visit_histogram_(
            self.counters().wasm_functions_per_asm_module.p(),
            c"V8.WasmFunctionsPerModule.asm".p(),
            1,
            1000000,
            51,
        );
        self.dyn_visit_histogram_(
            self.counters().wasm_functions_per_wasm_module.p(),
            c"V8.WasmFunctionsPerModule.wasm".p(),
            1,
            1000000,
            51,
        );
        self.dyn_visit_histogram_(
            self.counters().array_buffer_big_allocations.p(),
            c"V8.ArrayBufferLargeAllocations".p(),
            0,
            4096,
            13,
        );
        self.dyn_visit_histogram_(
            self.counters().array_buffer_new_size_failures.p(),
            c"V8.ArrayBufferNewSizeFailures".p(),
            0,
            4096,
            13,
        );
        self.dyn_visit_histogram_(
            self.counters().wasm_wasm_huge_function_size_bytes.p(),
            c"V8.WasmHugeFunctionSizeBytes.wasm".p(),
            100 * KB,
            GB,
            51,
        );
        self.dyn_visit_histogram_(
            self.counters().wasm_wasm_module_size_bytes.p(),
            c"V8.WasmModuleSizeBytes.wasm".p(),
            1,
            GB,
            51,
        );
        self.dyn_visit_histogram_(
            self.counters().wasm_compile_huge_function_peak_memory_bytes.p(),
            c"V8.WasmCompileHugeFunctionPeakMemoryBytes".p(),
            1,
            GB,
            51,
        );
        self.dyn_visit_histogram_(self.counters().asm_module_size_bytes.p(), c"V8.AsmModuleSizeBytes".p(), 1, GB, 51);
        self.dyn_visit_histogram_(
            self.counters().compile_script_cache_behaviour.p(),
            c"V8.CompileScript.CacheBehaviour".p(),
            0,
            22,
            23,
        );
        self.dyn_visit_histogram_(
            self.counters().wasm_memory_allocation_result.p(),
            c"V8.WasmMemoryAllocationResult".p(),
            0,
            3,
            4,
        );
        self.dyn_visit_histogram_(
            self.counters().wasm_module_code_size_mb.p(),
            c"V8.WasmModuleCodeSizeMiB".p(),
            0,
            1024,
            64,
        );
        self.dyn_visit_histogram_(
            self.counters().wasm_module_code_size_kb.p(),
            c"V8.WasmModuleCodeSizeKiB".p(),
            0,
            1024 * 100,
            101,
        );
        self.dyn_visit_histogram_(
            self.counters().wasm_module_metadata_size_kb.p(),
            c"V8.WasmModuleMetadataSizeKiB".p(),
            0,
            1024 * 100,
            101,
        );
        self.dyn_visit_histogram_(
            self.counters().wasm_engine_metadata_size_kb.p(),
            c"V8.WasmEngineMetadataSizeKiB".p(),
            0,
            1024 * 100,
            101,
        );
        self.dyn_visit_histogram_(
            self.counters().wasm_module_freed_code_size_percent.p(),
            c"V8.WasmModuleCodeSizePercentFreed".p(),
            0,
            100,
            32,
        );
        self.dyn_visit_histogram_(
            self.counters().wasm_module_num_triggered_code_gcs.p(),
            c"V8.WasmModuleNumberOfCodeGCsTriggered".p(),
            1,
            128,
            20,
        );
        self.dyn_visit_histogram_(
            self.counters().wasm_module_num_code_spaces.p(),
            c"V8.WasmModuleNumberOfCodeSpaces".p(),
            1,
            128,
            20,
        );
        self.dyn_visit_histogram_(
            self.counters().wasm_deopts_executed.p(),
            c"V8.WasmDeoptsExecutedCount".p(),
            0,
            10000,
            51,
        );
        self.dyn_visit_histogram_(
            self.counters().wasm_deopts_per_function.p(),
            c"V8.WasmDeoptsPerFunction".p(),
            0,
            500,
            21,
        );
        self.dyn_visit_histogram_(
            self.counters().wasm_revec_conversion_percent.p(),
            c"V8.WasmRevecConversionPercent".p(),
            0,
            101,
            32,
        );
        self.dyn_visit_histogram_(
            self.counters().wasm_modules_per_isolate.p(),
            c"V8.WasmModulesPerIsolate".p(),
            1,
            1024,
            30,
        );
        self.dyn_visit_histogram_(
            self.counters().wasm_modules_per_engine.p(),
            c"V8.WasmModulesPerEngine".p(),
            1,
            1024,
            30,
        );
        self.dyn_visit_histogram_(
            self.counters().liftoff_bailout_reasons.p(),
            c"V8.LiftoffBailoutReasons".p(),
            0,
            20,
            21,
        );
        self.dyn_visit_histogram_(
            self.counters().wasm_memory_protection_keys_support.p(),
            c"V8.WasmMemoryProtectionKeysSupport".p(),
            0,
            1,
            2,
        );
        self.dyn_visit_histogram_(self.counters().wasm_avx2_support.p(), c"V8.WasmAvx2Support".p(), 0, 1, 2);
        self.dyn_visit_histogram_(self.counters().turbofan_ticks.p(), c"V8.TurboFan1KTicks".p(), 0, 100000, 200);
        self.dyn_visit_histogram_(self.counters().regexp_backtracks.p(), c"V8.RegExpBacktracks".p(), 1, 100000000, 50);
        self.dyn_visit_histogram_(self.counters().wasm_cache_count.p(), c"V8.WasmCacheCount".p(), 0, 100, 101);
        self.dyn_visit_histogram_(
            self.counters().external_pointers_count.p(),
            c"V8.SandboxedExternalPointersCount".p(),
            0,
            MAX_EXTERNAL_POINTERS as i32,
            101,
        );
        self.dyn_visit_histogram_(
            self.counters().trusted_pointers_count.p(),
            c"V8.SandboxedTrustedPointersCount".p(),
            0,
            MAX_TRUSTED_POINTERS as i32,
            101,
        );
        self.dyn_visit_histogram_(
            self.counters().cppheap_pointers_count.p(),
            c"V8.SandboxedCppHeapPointersCount".p(),
            0,
            MAX_CPP_HEAP_POINTERS as i32,
            101,
        );
        self.dyn_visit_histogram_(
            self.counters().js_dispatch_table_entries_count.p(),
            c"V8.JSDispatchTableEntriesCount".p(),
            0,
            MAX_JS_DISPATCH_ENTRIES as i32,
            101,
        );
        self.dyn_visit_histogram_(
            self.counters().external_pointer_table_compaction_outcome.p(),
            c"V8.ExternalPointerTableCompactionOutcome".p(),
            0,
            2,
            3,
        );
        self.dyn_visit_histogram_(
            self.counters().wasm_compilation_method.p(),
            c"V8.WasmCompilationMethod".p(),
            0,
            4,
            5,
        );
        self.dyn_visit_histogram_(self.counters().esm_modules_per_page.p(), c"V8.ESMModulesPerPage".p(), 1, 1024, 30);
        self.dyn_visit_histogram_(
            self.counters().esm_import_graph_depth.p(),
            c"V8.ESMImportGraphDepth".p(),
            1,
            128,
            20,
        );
        self.dyn_visit_percentage_histogram(
            self.counters().external_fragmentation_total.p(),
            c"V8.MemoryExternalFragmentationTotal".p(),
        );
        self.dyn_visit_legacy_memory_histogram(
            self.counters().heap_sample_total_committed.p(),
            c"V8.MemoryHeapSampleTotalCommitted".p(),
        );
        self.dyn_visit_legacy_memory_histogram(
            self.counters().heap_sample_total_used.p(),
            c"V8.MemoryHeapSampleTotalUsed".p(),
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().gc_incremental_marking.p(),
            c"V8.GCIncrementalMarking".p(),
            10000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().gc_incremental_marking_start.p(),
            c"V8.GCIncrementalMarkingStart".p(),
            10000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().gc_minor_incremental_marking_start.p(),
            c"V8.GCMinorIncrementalMarkingStart".p(),
            10000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().gc_low_memory_notification.p(),
            c"V8.GCLowMemoryNotification".p(),
            10000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().collect_source_positions.p(),
            c"V8.CollectSourcePositions".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().compile.p(),
            c"V8.CompileMicroSeconds".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().compile_eval.p(),
            c"V8.CompileEvalMicroSeconds".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().compile_serialize.p(),
            c"V8.CompileSerializeMicroSeconds".p(),
            100000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().compile_deserialize.p(),
            c"V8.CompileDeserializeMicroSeconds".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().compile_deserialize_module.p(),
            c"V8.CompileDeserializeMicroSeconds.Module".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().compile_deserialize_classic.p(),
            c"V8.CompileDeserializeMicroSeconds.Classic".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().compile_deserialize_main_thread.p(),
            c"V8.CompileDeserializeMicroSeconds.MainThread".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().compile_deserialize_main_thread_module.p(),
            c"V8.CompileDeserializeMicroSeconds.MainThread.Module".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().compile_deserialize_main_thread_classic.p(),
            c"V8.CompileDeserializeMicroSeconds.MainThread.Classic".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().snapshot_decompress.p(),
            c"V8.SnapshotDecompressMicroSeconds".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().snapshot_deserialize_rospace.p(),
            c"V8.SnapshotDeserializeRoSpaceMicroSeconds".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().snapshot_deserialize_isolate.p(),
            c"V8.SnapshotDeserializeIsolateMicroSeconds".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().snapshot_deserialize_context.p(),
            c"V8.SnapshotDeserializeContextMicroSeconds".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().compile_script.p(),
            c"V8.CompileScriptMicroSeconds".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().compile_script_module.p(),
            c"V8.CompileScriptMicroSeconds.Module".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().compile_script_classic.p(),
            c"V8.CompileScriptMicroSeconds.Classic".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().compile_script_main_thread.p(),
            c"V8.CompileScriptMicroSeconds.MainThread".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().compile_script_main_thread_module.p(),
            c"V8.CompileScriptMicroSeconds.MainThread.Module".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().compile_script_main_thread_classic.p(),
            c"V8.CompileScriptMicroSeconds.MainThread.Classic".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_nested_timed_histogram(
            self.counters().execute.p(),
            c"V8.ExecuteMicroSeconds".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().gc_finalize_incremental_regular.p(),
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.Regular".p(),
            10000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().gc_finalize_incremental_regular_foreground.p(),
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.Regular.Foreground".p(),
            10000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().gc_finalize_incremental_regular_background.p(),
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.Regular.Background".p(),
            10000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().gc_finalize_incremental_memory_reducing.p(),
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.ReduceMemory".p(),
            10000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().gc_finalize_incremental_memory_reducing_foreground.p(),
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.ReduceMemory.Foreground".p(),
            10000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().gc_finalize_incremental_memory_reducing_background.p(),
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.ReduceMemory.Background".p(),
            10000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().gc_finalize_incremental_memory_measure.p(),
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.MeasureMemory".p(),
            10000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().gc_finalize_incremental_memory_measure_foreground.p(),
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.MeasureMemory .Foreground".p(),
            10000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().gc_finalize_incremental_memory_measure_background.p(),
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.MeasureMemory .Background".p(),
            10000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().gc_finalize_non_incremental_regular.p(),
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.Regular".p(),
            10000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().gc_finalize_non_incremental_regular_foreground.p(),
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.Regular.Foreground".p(),
            10000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().gc_finalize_non_incremental_regular_background.p(),
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.Regular.Background".p(),
            10000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().gc_finalize_non_incremental_memory_reducing.p(),
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.ReduceMemory".p(),
            10000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().gc_finalize_non_incremental_memory_reducing_foreground.p(),
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.ReduceMemory .Foreground".p(),
            10000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().gc_finalize_non_incremental_memory_reducing_background.p(),
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.ReduceMemory .Background".p(),
            10000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().gc_finalize_non_incremental_memory_measure.p(),
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.MeasureMemory".p(),
            10000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().gc_finalize_non_incremental_memory_measure_foreground.p(),
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.MeasureMemory .Foreground".p(),
            10000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().gc_finalize_non_incremental_memory_measure_background.p(),
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.MeasureMemory .Background".p(),
            10000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().measure_memory_delay_ms.p(),
            c"V8.MeasureMemoryDelayMilliseconds".p(),
            100000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().gc_time_to_global_safepoint.p(),
            c"V8.GC.TimeToGlobalSafepoint".p(),
            10000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().gc_time_to_safepoint.p(),
            c"V8.GC.TimeToSafepoint".p(),
            10000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().gc_time_to_collection_on_background.p(),
            c"V8.GC.TimeToCollectionOnBackground".p(),
            10000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().maglev_optimize_prepare.p(),
            c"V8.MaglevOptimizePrepare".p(),
            100000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().maglev_optimize_execute.p(),
            c"V8.MaglevOptimizeExecute".p(),
            100000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().maglev_optimize_finalize.p(),
            c"V8.MaglevOptimizeFinalize".p(),
            100000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().maglev_optimize_total_time.p(),
            c"V8.MaglevOptimizeTotalTime".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().turbofan_optimize_prepare.p(),
            c"V8.TurboFanOptimizePrepare".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().turbofan_optimize_execute.p(),
            c"V8.TurboFanOptimizeExecute".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().turbofan_optimize_finalize.p(),
            c"V8.TurboFanOptimizeFinalize".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().turbofan_optimize_total_foreground.p(),
            c"V8.TurboFanOptimizeTotalForeground".p(),
            10000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().turbofan_optimize_total_background.p(),
            c"V8.TurboFanOptimizeTotalBackground".p(),
            10000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().turbofan_optimize_total_time.p(),
            c"V8.TurboFanOptimizeTotalTime".p(),
            10000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().turbofan_optimize_non_concurrent_total_time.p(),
            c"V8.TurboFanOptimizeNonConcurrentTotalTime".p(),
            10000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().turbofan_optimize_concurrent_total_time.p(),
            c"V8.TurboFanOptimizeConcurrentTotalTime".p(),
            10000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().turbofan_osr_prepare.p(),
            c"V8.TurboFanOptimizeForOnStackReplacementPrepare".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().turbofan_osr_execute.p(),
            c"V8.TurboFanOptimizeForOnStackReplacementExecute".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().turbofan_osr_finalize.p(),
            c"V8.TurboFanOptimizeForOnStackReplacementFinalize".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().turbofan_osr_total_time.p(),
            c"V8.TurboFanOptimizeForOnStackReplacementTotalTime".p(),
            10000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().wasm_compile_asm_module_time.p(),
            c"V8.WasmCompileModuleMicroSeconds.asm".p(),
            10000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().wasm_compile_wasm_module_time.p(),
            c"V8.WasmCompileModuleMicroSeconds.wasm".p(),
            10000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().wasm_async_compile_wasm_module_time.p(),
            c"V8.WasmCompileModuleAsyncMicroSeconds".p(),
            100000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().wasm_streaming_compile_wasm_module_time.p(),
            c"V8.WasmCompileModuleStreamingMicroSeconds".p(),
            100000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().wasm_streaming_finish_wasm_module_time.p(),
            c"V8.WasmFinishModuleStreamingMicroSeconds".p(),
            100000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().wasm_compile_asm_function_time.p(),
            c"V8.WasmCompileFunctionMicroSeconds.asm".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().wasm_compile_wasm_function_time.p(),
            c"V8.WasmCompileFunctionMicroSeconds.wasm".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().wasm_compile_huge_function_time.p(),
            c"V8.WasmCompileHugeFunctionMilliSeconds".p(),
            100000,
            TimedHistogramResolution::MILLISECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().wasm_instantiate_wasm_module_time.p(),
            c"V8.WasmInstantiateModuleMicroSeconds.wasm".p(),
            10000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().wasm_instantiate_asm_module_time.p(),
            c"V8.WasmInstantiateModuleMicroSeconds.asm".p(),
            10000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().wasm_lazy_compile_time.p(),
            c"V8.WasmLazyCompileTimeMicroSeconds".p(),
            100000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().compile_script_with_produce_cache.p(),
            c"V8.CompileScriptMicroSeconds.ProduceCache".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().compile_script_with_isolate_cache_hit.p(),
            c"V8.CompileScriptMicroSeconds.IsolateCacheHit".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().compile_script_with_consume_cache.p(),
            c"V8.CompileScriptMicroSeconds.ConsumeCache".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().compile_script_consume_failed.p(),
            c"V8.CompileScriptMicroSeconds.ConsumeCache.Failed".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().compile_script_no_cache_other.p(),
            c"V8.CompileScriptMicroSeconds.NoCache.Other".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().compile_script_no_cache_because_inline_script.p(),
            c"V8.CompileScriptMicroSeconds.NoCache.InlineScript".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().compile_script_no_cache_because_script_too_small.p(),
            c"V8.CompileScriptMicroSeconds.NoCache.ScriptTooSmall".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().compile_script_no_cache_because_cache_too_cold.p(),
            c"V8.CompileScriptMicroSeconds.NoCache.CacheTooCold".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().compile_script_streaming_finalization.p(),
            c"V8.CompileScriptMicroSeconds.StreamingFinalization".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().compile_script_on_background.p(),
            c"V8.CompileScriptMicroSeconds.BackgroundThread".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().compile_script_on_background_module.p(),
            c"V8.CompileScriptMicroSeconds.BackgroundThread.Module".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().compile_script_on_background_classic.p(),
            c"V8.CompileScriptMicroSeconds.BackgroundThread.Classic".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().compile_function_on_background.p(),
            c"V8.CompileFunctionMicroSeconds.BackgroundThread".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().deserialize_script_on_background.p(),
            c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().deserialize_script_on_background_module.p(),
            c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Module".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit_timed_histogram(
            self.counters().deserialize_script_on_background_classic.p(),
            c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Classic".p(),
            1000000,
            TimedHistogramResolution::MICROSECOND,
        );
        self.dyn_visit(self.counters().compile_lazy.p(), c"V8.CompileLazyMicroSeconds".p());
    }

    pub unsafe fn visit_stats_counters(&self) {
        self.dyn_visit_stats_counter_(self.counters().global_handles.p(), c"c:V8.GlobalHandles".p());
        self.dyn_visit_stats_counter_(self.counters().alive_after_last_gc.p(), c"c:V8.AliveAfterLastGC".p());
        self.dyn_visit_stats_counter_(self.counters().compilation_cache_hits.p(), c"c:V8.CompilationCacheHits".p());
        self.dyn_visit_stats_counter_(self.counters().compilation_cache_misses.p(), c"c:V8.CompilationCacheMisses".p());
        self.dyn_visit_stats_counter_(
            self.counters().compilation_cache_partial_hits.p(),
            c"c:V8.CompilationCachePartialHits".p(),
        );
        self.dyn_visit_stats_counter_(self.counters().deopts.p(), c"c:V8.Deopts".p());
        self.dyn_visit_stats_counter_(self.counters().utility_deopts.p(), c"c:V8.UtilityDeopts".p());
        self.dyn_visit_stats_counter_(self.counters().objs_since_last_young.p(), c"c:V8.ObjsSinceLastYoung".p());
        self.dyn_visit_stats_counter_(self.counters().objs_since_last_full.p(), c"c:V8.ObjsSinceLastFull".p());
        self.dyn_visit_stats_counter_(
            self.counters().gc_compactor_caused_by_request.p(),
            c"c:V8.GCCompactorCausedByRequest".p(),
        );
        self.dyn_visit_stats_counter_(
            self.counters().gc_compactor_caused_by_promoted_data.p(),
            c"c:V8.GCCompactorCausedByPromotedData".p(),
        );
        self.dyn_visit_stats_counter_(
            self.counters().gc_compactor_caused_by_oldspace_exhaustion.p(),
            c"c:V8.GCCompactorCausedByOldspaceExhaustion".p(),
        );
        self.dyn_visit_stats_counter_(self.counters().enum_cache_hits.p(), c"c:V8.EnumCacheHits".p());
        self.dyn_visit_stats_counter_(self.counters().enum_cache_misses.p(), c"c:V8.EnumCacheMisses".p());
        self.dyn_visit_stats_counter_(self.counters().maps_created.p(), c"c:V8.MapsCreated".p());
        self.dyn_visit_stats_counter_(
            self.counters().megamorphic_stub_cache_updates.p(),
            c"c:V8.MegamorphicStubCacheUpdates".p(),
        );
        self.dyn_visit_stats_counter_(self.counters().regexp_entry_runtime.p(), c"c:V8.RegExpEntryRuntime".p());
        self.dyn_visit_stats_counter_(self.counters().stack_interrupts.p(), c"c:V8.StackInterrupts".p());
        self.dyn_visit_stats_counter_(
            self.counters().new_space_bytes_available.p(),
            c"c:V8.MemoryNewSpaceBytesAvailable".p(),
        );
        self.dyn_visit_stats_counter_(
            self.counters().new_space_bytes_committed.p(),
            c"c:V8.MemoryNewSpaceBytesCommitted".p(),
        );
        self.dyn_visit_stats_counter_(self.counters().new_space_bytes_used.p(), c"c:V8.MemoryNewSpaceBytesUsed".p());
        self.dyn_visit_stats_counter_(
            self.counters().old_space_bytes_available.p(),
            c"c:V8.MemoryOldSpaceBytesAvailable".p(),
        );
        self.dyn_visit_stats_counter_(
            self.counters().old_space_bytes_committed.p(),
            c"c:V8.MemoryOldSpaceBytesCommitted".p(),
        );
        self.dyn_visit_stats_counter_(self.counters().old_space_bytes_used.p(), c"c:V8.MemoryOldSpaceBytesUsed".p());
        self.dyn_visit_stats_counter_(
            self.counters().code_space_bytes_available.p(),
            c"c:V8.MemoryCodeSpaceBytesAvailable".p(),
        );
        self.dyn_visit_stats_counter_(
            self.counters().code_space_bytes_committed.p(),
            c"c:V8.MemoryCodeSpaceBytesCommitted".p(),
        );
        self.dyn_visit_stats_counter_(self.counters().code_space_bytes_used.p(), c"c:V8.MemoryCodeSpaceBytesUsed".p());
        self.dyn_visit_stats_counter_(
            self.counters().map_space_bytes_available.p(),
            c"c:V8.MemoryMapSpaceBytesAvailable".p(),
        );
        self.dyn_visit_stats_counter_(
            self.counters().map_space_bytes_committed.p(),
            c"c:V8.MemoryMapSpaceBytesCommitted".p(),
        );
        self.dyn_visit_stats_counter_(self.counters().map_space_bytes_used.p(), c"c:V8.MemoryMapSpaceBytesUsed".p());
        self.dyn_visit_stats_counter_(
            self.counters().lo_space_bytes_available.p(),
            c"c:V8.MemoryLoSpaceBytesAvailable".p(),
        );
        self.dyn_visit_stats_counter_(
            self.counters().lo_space_bytes_committed.p(),
            c"c:V8.MemoryLoSpaceBytesCommitted".p(),
        );
        self.dyn_visit_stats_counter_(self.counters().lo_space_bytes_used.p(), c"c:V8.MemoryLoSpaceBytesUsed".p());
        self.dyn_visit_stats_counter_(self.counters().wasm_generated_code_size.p(), c"c:V8.WasmGeneratedCodeBytes".p());
        self.dyn_visit_stats_counter_(self.counters().wasm_reloc_size.p(), c"c:V8.WasmRelocBytes".p());
        self.dyn_visit_stats_counter_(self.counters().wasm_deopt_data_size.p(), c"c:V8.WasmDeoptDataBytes".p());
        self.dyn_visit_stats_counter_(
            self.counters().wasm_lazily_compiled_functions.p(),
            c"c:V8.WasmLazilyCompiledFunctions".p(),
        );
        self.dyn_visit_stats_counter_(
            self.counters().wasm_compiled_export_wrapper.p(),
            c"c:V8.WasmCompiledExportWrappers".p(),
        );
        self.dyn_visit_stats_counter_(self.counters().write_barriers.p(), c"c:V8.WriteBarriers".p());
        self.dyn_visit_stats_counter_(self.counters().regexp_entry_native.p(), c"c:V8.RegExpEntryNative".p());
        self.dyn_visit_stats_counter_(
            self.counters().megamorphic_stub_cache_probes.p(),
            c"c:V8.MegamorphicStubCacheProbes".p(),
        );
        self.dyn_visit_stats_counter_(
            self.counters().megamorphic_stub_cache_misses.p(),
            c"c:V8.MegamorphicStubCacheMisses".p(),
        );
        self.dyn_visit_stats_counter_(
            self.counters().number_string_cache_smi_probes.p(),
            c"c:V8.NumberStringCacheSmiProbes".p(),
        );
        self.dyn_visit_stats_counter_(
            self.counters().number_string_cache_smi_misses.p(),
            c"c:V8.NumberStringCacheSmiMisses".p(),
        );
        self.dyn_visit_stats_counter_(
            self.counters().number_string_cache_double_probes.p(),
            c"c:V8.NumberStringCacheDoubleProbes".p(),
        );
        self.dyn_visit_stats_counter_(
            self.counters().number_string_cache_double_misses.p(),
            c"c:V8.NumberStringCacheDoubleMisses".p(),
        );
    }

    pub unsafe fn visit_histogram_(
        &self,
        histogram: Ptr<Histogram>,
        caption: Ptr<i8>,
        min: i32,
        max: i32,
        num_buckets: i32,
    ) {
        self.dyn_visit_histogram(histogram, caption);
    }

    pub unsafe fn visit_timed_histogram(
        &self,
        histogram: Ptr<TimedHistogram>,
        caption: Ptr<i8>,
        max: i32,
        res: TimedHistogramResolution,
    ) {
        self.dyn_visit_histogram(histogram.cast(), caption);
    }

    pub unsafe fn visit_nested_timed_histogram(
        &self,
        histogram: Ptr<NestedTimedHistogram>,
        caption: Ptr<i8>,
        max: i32,
        res: TimedHistogramResolution,
    ) {
        self.dyn_visit_histogram(histogram.base.base.p(), caption);
    }

    pub unsafe fn visit(&self, histogram: Ptr<AggregatableHistogramTimer>, caption: Ptr<i8>) {
        self.dyn_visit_histogram(histogram.cast(), caption);
    }

    pub unsafe fn visit_percentage_histogram(&self, histogram: Ptr<PercentageHistogram>, caption: Ptr<i8>) {
        self.dyn_visit_histogram(histogram.cast(), caption);
    }

    pub unsafe fn visit_legacy_memory_histogram(&self, histogram: Ptr<LegacyMemoryHistogram>, caption: Ptr<i8>) {
        self.dyn_visit_histogram(histogram.cast(), caption);
    }

    pub unsafe fn visit_stats_counter_(&self, counter: Ptr<StatsCounter>, caption: Ptr<i8>) {
        self.dyn_visit_stats_counter(counter, caption);
    }
}

impl DelayedCounterUpdates {
    #[inline(never)]
    pub unsafe fn publish_impl(&self, isolate: Ptr<Isolate>) {
        rt::scoped!(vector<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>>, updates = vector::<VariantStatsCounterUpdate, allocator<VariantStatsCounterUpdate>>::new());
        {
            let _mutex_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            updates.swap(self.outstanding_updates.p());
            AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
                &self.has_updates,
                false,
                MEMORY_ORDER_RELAXED,
            );
        }
        for update in rt::each(updates.begin_mut().__i, updates.end_mut().__i) {
            let histogram_update =
                get_if_2::<HistogramUpdate, _, 0, Ptr<__impl<CopyAssignmentStatsCounterUpdate>>, ()>(update);
            if !histogram_update.is_null() {
                let object = isolate.counters();
                let histogram =
                    Ptr::new(histogram_update.fn_.get::<unsafe fn(*mut Counters) -> *mut Histogram, _>(object)(
                        histogram_update.fn_.adjust(object).raw(),
                    ));
                histogram.add_sample(histogram_update.sample);
            } else {
                let timed_histogram_update = get_if_2::<
                    TimedHistogramUpdate,
                    _,
                    1,
                    Ptr<__impl<CopyAssignmentStatsCounterUpdate>>,
                    Ptr<UnionTimedHistogramUpdate>,
                >(update);
                if !timed_histogram_update.is_null() {
                    let object = isolate.counters();
                    let histogram = Ptr::new(timed_histogram_update
                        .fn_
                        .get::<unsafe fn(*mut Counters) -> *mut TimedHistogram, _>(object)(
                        timed_histogram_update.fn_.adjust(object).raw(),
                    ));
                    histogram.add_timed_sample(timed_histogram_update.sample);
                } else {
                    let stats_counter_update = *get_stats_counter_update(update);
                    let object = isolate.counters();
                    let stats_counter = Ptr::new(stats_counter_update
                        .fn_
                        .get::<unsafe fn(*mut Counters) -> *mut StatsCounter, _>(object)(
                        stats_counter_update.fn_.adjust(object).raw(),
                    ));
                    stats_counter.increment(stats_counter_update.increment);
                }
            }
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/logging/counters.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
