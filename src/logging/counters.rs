// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/counters.cc, src/logging/counters.h

use crate::include::v8_callbacks::kEnd;
use crate::include::v8_internal::{
    GB, KB, kGarbageCollectionReasonMaxValue, kMaxCppHeapPointers, kMaxExternalPointers, kMaxTrustedPointers,
};
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __Cr_atomic_d8969,
    __atomic_base_atomic_i32_ptr_0, atomic_i32,
};
use crate::lib::__atomic::memory_order::{
    memory_order_acquire, memory_order_relaxed, memory_order_release, memory_order_seq_cst,
};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::shared_ptr::enable_shared_from_this;
use crate::lib::__vector::vector::vector_aa30;
use crate::lib::variant::{get_d4c6, get_if_530d, get_if_HistogramUpdate_710e, variant_HistogramUpdate_4b84};
use crate::src::base::atomic_utils::AsAtomicPtr_i32;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::TimeDelta;
use crate::src::common::globals::kMaxJSDispatchEntries;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::logging::counters_scopes::NestedTimedHistogramScope;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::runtime_call_stats::{RuntimeCallStats, WorkerThreadRuntimeCallStats};

impl StatsTable {
    pub unsafe fn ctor(this: *mut Self, counters: *mut Counters) {
        (*this).lookup_function_ = None;
        (*this).create_histogram_function_ = None;
        (*this).add_histogram_sample_function_ = None;
    }

    /// Register an application-defined function for recording
    /// subsequent counter statistics.
    pub unsafe fn SetCounterFunction(this: *mut Self, f: Option<unsafe fn(*const i8) -> *mut i32>) {
        (*this).lookup_function_ = f;
    }
}

pub static unused_counter_dump: rt::Global<atomic_i32> = rt::Global::zeroed();

impl StatsCounter {
    pub unsafe fn Enabled(this: *mut Self) -> bool { Self::GetPtr(this) != unused_counter_dump.p() }

    #[inline(never)]
    pub unsafe fn SetupPtrFromStatsTable(this: *mut Self) -> *mut atomic_i32 {
        // {Init} must have been called.
        let location = Counters::FindLocation((*this).counters_, (*this).name_);
        let ptr: *mut atomic_i32 =
            if !location.is_null() { AsAtomicPtr_i32(location) } else { unused_counter_dump.p() };
        __atomic_base_atomic_i32_ptr_0::store(&raw mut (*this).ptr_.base, ptr, memory_order_release);
        ptr
    }
}

impl Histogram {
    pub unsafe fn AddSample(this: *mut Self, sample: i32) {
        if Self::Enabled(this) {
            Counters::AddHistogramSample(
                (*this).counters_,
                <__Cr___atomic_base_65f19<*mut rt::c_void>>::to_void_ptr(&raw const (*this).histogram_.base),
                sample,
            );
        }
    }

    pub unsafe fn CreateHistogram(this: *const Self) -> *mut rt::c_void {
        Counters::CreateHistogram(
            (*this).counters_,
            (*this).name_,
            (*this).min_,
            (*this).max_,
            (*this).num_buckets_ as usize,
        )
    }
}

impl TimedHistogram {
    pub unsafe fn Stop(this: *mut Self, timer: *mut ElapsedTimer) {
        Self::AddTimedSample(this, ElapsedTimer::Elapsed(timer));
        ElapsedTimer::Stop(timer);
    }

    pub unsafe fn AddTimedSample(this: *mut Self, sample: TimeDelta) {
        if Histogram::Enabled(this as *mut Histogram) {
            let sample_int: isize = if (*this).resolution_ == timed_histogram_resolution::MICROSECOND {
                TimeDelta::InMicroseconds(&raw const sample)
            } else {
                TimeDelta::InMilliseconds(&raw const sample)
            };
            Histogram::AddSample(this as *mut Histogram, sample_int as i32);
        }
    }

    /// Records a TimeDelta::Max() result. Useful to record percentage of tasks
    /// that never got to run in a given scenario. Log if isolate non-null.
    pub unsafe fn RecordAbandon(this: *mut Self, timer: *mut ElapsedTimer, isolate: *mut Isolate) {
        if Histogram::Enabled(this as *mut Histogram) {
            ElapsedTimer::Stop(timer);
            let sample: isize = if (*this).resolution_ == timed_histogram_resolution::MICROSECOND {
                TimeDelta::InMicroseconds(&TimeDelta::Max())
            } else {
                TimeDelta::InMilliseconds(&TimeDelta::Max())
            };
            Histogram::AddSample(this as *mut Histogram, sample as i32);
        }
        if !isolate.is_null() {
            V8FileLogger::CallEventLogger(isolate, Histogram::name(this as *const Histogram), kEnd, true);
        }
    }
}

pub const DefaultTimedHistogramNumBuckets: i32 = 50;

impl CountersInitializer {
    pub unsafe fn Visit_Histogram_ptr(
        this: *mut Self,
        histogram: *mut Histogram,
        caption: *const i8,
        min: i32,
        max: i32,
        num_buckets: i32,
    ) {
        Histogram::Initialize(
            histogram,
            caption,
            min,
            max,
            num_buckets,
            CountersVisitor::counters(this as *mut CountersVisitor),
        );
    }

    pub unsafe fn Visit_PercentageHistogram_ptr(
        this: *mut Self,
        histogram: *mut PercentageHistogram,
        caption: *const i8,
    ) {
        Histogram::Initialize(
            histogram as *mut Histogram,
            caption,
            0,
            101,
            100,
            CountersVisitor::counters(this as *mut CountersVisitor),
        );
    }

    pub unsafe fn Visit_LegacyMemoryHistogram_ptr(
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
        Histogram::Initialize(
            histogram as *mut Histogram,
            caption,
            1000,
            500000,
            50,
            CountersVisitor::counters(this as *mut CountersVisitor),
        );
    }

    pub unsafe fn Visit_TimedHistogram_ptr(
        this: *mut Self,
        histogram: *mut TimedHistogram,
        caption: *const i8,
        max: i32,
        res: TimedHistogramResolution,
    ) {
        TimedHistogram::Initialize(
            histogram,
            caption,
            0,
            max,
            res,
            DefaultTimedHistogramNumBuckets,
            CountersVisitor::counters(this as *mut CountersVisitor),
        );
    }

    pub unsafe fn Visit_NestedTimedHistogram_ptr(
        this: *mut Self,
        histogram: *mut NestedTimedHistogram,
        caption: *const i8,
        max: i32,
        res: TimedHistogramResolution,
    ) {
        TimedHistogram::Initialize(
            histogram as *mut TimedHistogram,
            caption,
            0,
            max,
            res,
            DefaultTimedHistogramNumBuckets,
            CountersVisitor::counters(this as *mut CountersVisitor),
        );
    }

    pub unsafe fn Visit_AggregatableHistogramTimer_ptr(
        this: *mut Self,
        histogram: *mut AggregatableHistogramTimer,
        caption: *const i8,
    ) {
        Histogram::Initialize(
            histogram as *mut Histogram,
            caption,
            0,
            10000000,
            DefaultTimedHistogramNumBuckets,
            CountersVisitor::counters(this as *mut CountersVisitor),
        );
    }

    pub unsafe fn Visit(this: *mut Self, counter: *mut StatsCounter, caption: *const i8) {
        StatsCounter::Initialize(counter, caption, CountersVisitor::counters(this as *mut CountersVisitor));
    }
}

impl Counters {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        *(this as *mut enable_shared_from_this<Self>) = enable_shared_from_this::<Self>::new();
        Histogram::ctor(&raw mut (*this).code_cache_reject_reason_);
        Histogram::ctor(&raw mut (*this).incremental_marking_reason_);
        Histogram::ctor(&raw mut (*this).incremental_marking_sum_);
        Histogram::ctor(&raw mut (*this).mark_compact_reason_);
        Histogram::ctor(&raw mut (*this).gc_finalize_clear_);
        Histogram::ctor(&raw mut (*this).gc_finalize_epilogue_);
        Histogram::ctor(&raw mut (*this).gc_finalize_evacuate_);
        Histogram::ctor(&raw mut (*this).gc_finalize_finish_);
        Histogram::ctor(&raw mut (*this).gc_finalize_mark_);
        Histogram::ctor(&raw mut (*this).gc_finalize_prologue_);
        Histogram::ctor(&raw mut (*this).gc_finalize_sweep_);
        Histogram::ctor(&raw mut (*this).gc_scavenger_scavenge_main_);
        Histogram::ctor(&raw mut (*this).gc_scavenger_scavenge_roots_);
        Histogram::ctor(&raw mut (*this).wasm_functions_per_asm_module_);
        Histogram::ctor(&raw mut (*this).wasm_functions_per_wasm_module_);
        Histogram::ctor(&raw mut (*this).array_buffer_big_allocations_);
        Histogram::ctor(&raw mut (*this).array_buffer_new_size_failures_);
        Histogram::ctor(&raw mut (*this).wasm_wasm_huge_function_size_bytes_);
        Histogram::ctor(&raw mut (*this).wasm_wasm_module_size_bytes_);
        Histogram::ctor(&raw mut (*this).wasm_compile_huge_function_peak_memory_bytes_);
        Histogram::ctor(&raw mut (*this).asm_module_size_bytes_);
        Histogram::ctor(&raw mut (*this).compile_script_cache_behaviour_);
        Histogram::ctor(&raw mut (*this).wasm_memory_allocation_result_);
        Histogram::ctor(&raw mut (*this).wasm_module_code_size_mb_);
        Histogram::ctor(&raw mut (*this).wasm_module_code_size_kb_);
        Histogram::ctor(&raw mut (*this).wasm_module_metadata_size_kb_);
        Histogram::ctor(&raw mut (*this).wasm_engine_metadata_size_kb_);
        Histogram::ctor(&raw mut (*this).wasm_module_freed_code_size_percent_);
        Histogram::ctor(&raw mut (*this).wasm_module_num_triggered_code_gcs_);
        Histogram::ctor(&raw mut (*this).wasm_module_num_code_spaces_);
        Histogram::ctor(&raw mut (*this).wasm_deopts_executed_);
        Histogram::ctor(&raw mut (*this).wasm_deopts_per_function_);
        Histogram::ctor(&raw mut (*this).wasm_revec_conversion_percent_);
        Histogram::ctor(&raw mut (*this).wasm_modules_per_isolate_);
        Histogram::ctor(&raw mut (*this).wasm_modules_per_engine_);
        Histogram::ctor(&raw mut (*this).liftoff_bailout_reasons_);
        Histogram::ctor(&raw mut (*this).wasm_memory_protection_keys_support_);
        Histogram::ctor(&raw mut (*this).wasm_avx2_support_);
        Histogram::ctor(&raw mut (*this).turbofan_ticks_);
        Histogram::ctor(&raw mut (*this).regexp_backtracks_);
        Histogram::ctor(&raw mut (*this).wasm_cache_count_);
        Histogram::ctor(&raw mut (*this).external_pointers_count_);
        Histogram::ctor(&raw mut (*this).trusted_pointers_count_);
        Histogram::ctor(&raw mut (*this).cppheap_pointers_count_);
        Histogram::ctor(&raw mut (*this).js_dispatch_table_entries_count_);
        Histogram::ctor(&raw mut (*this).external_pointer_table_compaction_outcome_);
        Histogram::ctor(&raw mut (*this).wasm_compilation_method_);
        Histogram::ctor(&raw mut (*this).esm_modules_per_page_);
        Histogram::ctor(&raw mut (*this).esm_import_graph_depth_);
        NestedTimedHistogram::ctor(&raw mut (*this).gc_incremental_marking_);
        NestedTimedHistogram::ctor(&raw mut (*this).gc_incremental_marking_start_);
        NestedTimedHistogram::ctor(&raw mut (*this).gc_minor_incremental_marking_start_);
        NestedTimedHistogram::ctor(&raw mut (*this).gc_low_memory_notification_);
        NestedTimedHistogram::ctor(&raw mut (*this).collect_source_positions_);
        NestedTimedHistogram::ctor(&raw mut (*this).compile_);
        NestedTimedHistogram::ctor(&raw mut (*this).compile_eval_);
        NestedTimedHistogram::ctor(&raw mut (*this).compile_serialize_);
        NestedTimedHistogram::ctor(&raw mut (*this).compile_deserialize_);
        NestedTimedHistogram::ctor(&raw mut (*this).compile_deserialize_module_);
        NestedTimedHistogram::ctor(&raw mut (*this).compile_deserialize_classic_);
        NestedTimedHistogram::ctor(&raw mut (*this).compile_deserialize_main_thread_);
        NestedTimedHistogram::ctor(&raw mut (*this).compile_deserialize_main_thread_module_);
        NestedTimedHistogram::ctor(&raw mut (*this).compile_deserialize_main_thread_classic_);
        NestedTimedHistogram::ctor(&raw mut (*this).snapshot_decompress_);
        NestedTimedHistogram::ctor(&raw mut (*this).snapshot_deserialize_rospace_);
        NestedTimedHistogram::ctor(&raw mut (*this).snapshot_deserialize_isolate_);
        NestedTimedHistogram::ctor(&raw mut (*this).snapshot_deserialize_context_);
        NestedTimedHistogram::ctor(&raw mut (*this).compile_script_);
        NestedTimedHistogram::ctor(&raw mut (*this).compile_script_module_);
        NestedTimedHistogram::ctor(&raw mut (*this).compile_script_classic_);
        NestedTimedHistogram::ctor(&raw mut (*this).compile_script_main_thread_);
        NestedTimedHistogram::ctor(&raw mut (*this).compile_script_main_thread_module_);
        NestedTimedHistogram::ctor(&raw mut (*this).compile_script_main_thread_classic_);
        NestedTimedHistogram::ctor(&raw mut (*this).execute_);
        TimedHistogram::ctor(&raw mut (*this).gc_finalize_incremental_regular_);
        TimedHistogram::ctor(&raw mut (*this).gc_finalize_incremental_regular_foreground_);
        TimedHistogram::ctor(&raw mut (*this).gc_finalize_incremental_regular_background_);
        TimedHistogram::ctor(&raw mut (*this).gc_finalize_incremental_memory_reducing_);
        TimedHistogram::ctor(&raw mut (*this).gc_finalize_incremental_memory_reducing_foreground_);
        TimedHistogram::ctor(&raw mut (*this).gc_finalize_incremental_memory_reducing_background_);
        TimedHistogram::ctor(&raw mut (*this).gc_finalize_incremental_memory_measure_);
        TimedHistogram::ctor(&raw mut (*this).gc_finalize_incremental_memory_measure_foreground_);
        TimedHistogram::ctor(&raw mut (*this).gc_finalize_incremental_memory_measure_background_);
        TimedHistogram::ctor(&raw mut (*this).gc_finalize_non_incremental_regular_);
        TimedHistogram::ctor(&raw mut (*this).gc_finalize_non_incremental_regular_foreground_);
        TimedHistogram::ctor(&raw mut (*this).gc_finalize_non_incremental_regular_background_);
        TimedHistogram::ctor(&raw mut (*this).gc_finalize_non_incremental_memory_reducing_);
        TimedHistogram::ctor(&raw mut (*this).gc_finalize_non_incremental_memory_reducing_foreground_);
        TimedHistogram::ctor(&raw mut (*this).gc_finalize_non_incremental_memory_reducing_background_);
        TimedHistogram::ctor(&raw mut (*this).gc_finalize_non_incremental_memory_measure_);
        TimedHistogram::ctor(&raw mut (*this).gc_finalize_non_incremental_memory_measure_foreground_);
        TimedHistogram::ctor(&raw mut (*this).gc_finalize_non_incremental_memory_measure_background_);
        TimedHistogram::ctor(&raw mut (*this).measure_memory_delay_ms_);
        TimedHistogram::ctor(&raw mut (*this).gc_time_to_global_safepoint_);
        TimedHistogram::ctor(&raw mut (*this).gc_time_to_safepoint_);
        TimedHistogram::ctor(&raw mut (*this).gc_time_to_collection_on_background_);
        TimedHistogram::ctor(&raw mut (*this).maglev_optimize_prepare_);
        TimedHistogram::ctor(&raw mut (*this).maglev_optimize_execute_);
        TimedHistogram::ctor(&raw mut (*this).maglev_optimize_finalize_);
        TimedHistogram::ctor(&raw mut (*this).maglev_optimize_total_time_);
        TimedHistogram::ctor(&raw mut (*this).turbofan_optimize_prepare_);
        TimedHistogram::ctor(&raw mut (*this).turbofan_optimize_execute_);
        TimedHistogram::ctor(&raw mut (*this).turbofan_optimize_finalize_);
        TimedHistogram::ctor(&raw mut (*this).turbofan_optimize_total_foreground_);
        TimedHistogram::ctor(&raw mut (*this).turbofan_optimize_total_background_);
        TimedHistogram::ctor(&raw mut (*this).turbofan_optimize_total_time_);
        TimedHistogram::ctor(&raw mut (*this).turbofan_optimize_non_concurrent_total_time_);
        TimedHistogram::ctor(&raw mut (*this).turbofan_optimize_concurrent_total_time_);
        TimedHistogram::ctor(&raw mut (*this).turbofan_osr_prepare_);
        TimedHistogram::ctor(&raw mut (*this).turbofan_osr_execute_);
        TimedHistogram::ctor(&raw mut (*this).turbofan_osr_finalize_);
        TimedHistogram::ctor(&raw mut (*this).turbofan_osr_total_time_);
        TimedHistogram::ctor(&raw mut (*this).wasm_compile_asm_module_time_);
        TimedHistogram::ctor(&raw mut (*this).wasm_compile_wasm_module_time_);
        TimedHistogram::ctor(&raw mut (*this).wasm_async_compile_wasm_module_time_);
        TimedHistogram::ctor(&raw mut (*this).wasm_streaming_compile_wasm_module_time_);
        TimedHistogram::ctor(&raw mut (*this).wasm_streaming_finish_wasm_module_time_);
        TimedHistogram::ctor(&raw mut (*this).wasm_compile_asm_function_time_);
        TimedHistogram::ctor(&raw mut (*this).wasm_compile_wasm_function_time_);
        TimedHistogram::ctor(&raw mut (*this).wasm_compile_huge_function_time_);
        TimedHistogram::ctor(&raw mut (*this).wasm_instantiate_wasm_module_time_);
        TimedHistogram::ctor(&raw mut (*this).wasm_instantiate_asm_module_time_);
        TimedHistogram::ctor(&raw mut (*this).wasm_lazy_compile_time_);
        TimedHistogram::ctor(&raw mut (*this).compile_script_with_produce_cache_);
        TimedHistogram::ctor(&raw mut (*this).compile_script_with_isolate_cache_hit_);
        TimedHistogram::ctor(&raw mut (*this).compile_script_with_consume_cache_);
        TimedHistogram::ctor(&raw mut (*this).compile_script_consume_failed_);
        TimedHistogram::ctor(&raw mut (*this).compile_script_no_cache_other_);
        TimedHistogram::ctor(&raw mut (*this).compile_script_no_cache_because_inline_script_);
        TimedHistogram::ctor(&raw mut (*this).compile_script_no_cache_because_script_too_small_);
        TimedHistogram::ctor(&raw mut (*this).compile_script_no_cache_because_cache_too_cold_);
        TimedHistogram::ctor(&raw mut (*this).compile_script_streaming_finalization_);
        TimedHistogram::ctor(&raw mut (*this).compile_script_on_background_);
        TimedHistogram::ctor(&raw mut (*this).compile_script_on_background_module_);
        TimedHistogram::ctor(&raw mut (*this).compile_script_on_background_classic_);
        TimedHistogram::ctor(&raw mut (*this).compile_function_on_background_);
        TimedHistogram::ctor(&raw mut (*this).deserialize_script_on_background_);
        TimedHistogram::ctor(&raw mut (*this).deserialize_script_on_background_module_);
        TimedHistogram::ctor(&raw mut (*this).deserialize_script_on_background_classic_);
        AggregatableHistogramTimer::ctor(&raw mut (*this).compile_lazy_);
        PercentageHistogram::ctor(&raw mut (*this).external_fragmentation_total_);
        LegacyMemoryHistogram::ctor(&raw mut (*this).heap_sample_total_committed_);
        LegacyMemoryHistogram::ctor(&raw mut (*this).heap_sample_total_used_);
        (*this).global_handles_ = StatsCounter::new();
        (*this).alive_after_last_gc_ = StatsCounter::new();
        (*this).compilation_cache_hits_ = StatsCounter::new();
        (*this).compilation_cache_misses_ = StatsCounter::new();
        (*this).compilation_cache_partial_hits_ = StatsCounter::new();
        (*this).deopts_ = StatsCounter::new();
        (*this).utility_deopts_ = StatsCounter::new();
        (*this).objs_since_last_young_ = StatsCounter::new();
        (*this).objs_since_last_full_ = StatsCounter::new();
        (*this).gc_compactor_caused_by_request_ = StatsCounter::new();
        (*this).gc_compactor_caused_by_promoted_data_ = StatsCounter::new();
        (*this).gc_compactor_caused_by_oldspace_exhaustion_ = StatsCounter::new();
        (*this).enum_cache_hits_ = StatsCounter::new();
        (*this).enum_cache_misses_ = StatsCounter::new();
        (*this).maps_created_ = StatsCounter::new();
        (*this).megamorphic_stub_cache_updates_ = StatsCounter::new();
        (*this).regexp_entry_runtime_ = StatsCounter::new();
        (*this).stack_interrupts_ = StatsCounter::new();
        (*this).new_space_bytes_available_ = StatsCounter::new();
        (*this).new_space_bytes_committed_ = StatsCounter::new();
        (*this).new_space_bytes_used_ = StatsCounter::new();
        (*this).old_space_bytes_available_ = StatsCounter::new();
        (*this).old_space_bytes_committed_ = StatsCounter::new();
        (*this).old_space_bytes_used_ = StatsCounter::new();
        (*this).code_space_bytes_available_ = StatsCounter::new();
        (*this).code_space_bytes_committed_ = StatsCounter::new();
        (*this).code_space_bytes_used_ = StatsCounter::new();
        (*this).map_space_bytes_available_ = StatsCounter::new();
        (*this).map_space_bytes_committed_ = StatsCounter::new();
        (*this).map_space_bytes_used_ = StatsCounter::new();
        (*this).lo_space_bytes_available_ = StatsCounter::new();
        (*this).lo_space_bytes_committed_ = StatsCounter::new();
        (*this).lo_space_bytes_used_ = StatsCounter::new();
        (*this).wasm_generated_code_size_ = StatsCounter::new();
        (*this).wasm_reloc_size_ = StatsCounter::new();
        (*this).wasm_deopt_data_size_ = StatsCounter::new();
        (*this).wasm_lazily_compiled_functions_ = StatsCounter::new();
        (*this).wasm_compiled_export_wrapper_ = StatsCounter::new();
        (*this).write_barriers_ = StatsCounter::new();
        (*this).regexp_entry_native_ = StatsCounter::new();
        (*this).megamorphic_stub_cache_probes_ = StatsCounter::new();
        (*this).megamorphic_stub_cache_misses_ = StatsCounter::new();
        (*this).number_string_cache_smi_probes_ = StatsCounter::new();
        (*this).number_string_cache_smi_misses_ = StatsCounter::new();
        (*this).number_string_cache_double_probes_ = StatsCounter::new();
        (*this).number_string_cache_double_misses_ = StatsCounter::new();
        (*this).isolate_ = isolate;
        StatsTable::ctor(&raw mut (*this).stats_table_, this);
        let mut init = CountersInitializer::new(this);
        CountersVisitor::Start(&raw mut init.base);
    }
}

impl StatsCounterResetter {
    pub unsafe fn VisitStatsCounter(this: *mut Self, counter: *mut StatsCounter, caption: *const i8) {
        StatsCounter::Reset(counter);
    }
}

impl Counters {
    /// Register an application-defined function for recording
    /// subsequent counter statistics. Note: Must be called on the main
    /// thread.
    pub unsafe fn ResetCounterFunction(this: *mut Self, f: Option<unsafe fn(*const i8) -> *mut i32>) {
        StatsTable::SetCounterFunction(&raw mut (*this).stats_table_, f);
        let mut resetter = StatsCounterResetter::new(this);
        CountersVisitor::Start(&raw mut resetter.base);
    }
}

impl HistogramResetter {
    pub unsafe fn VisitHistogram(this: *mut Self, histogram: *mut Histogram, caption: *const i8) {
        Histogram::Reset(histogram);
    }
}

impl Counters {
    /// Register an application-defined function to create histograms for
    /// recording subsequent histogram samples. Note: Must be called on
    /// the main thread.
    pub unsafe fn ResetCreateHistogramFunction(
        this: *mut Self,
        f: Option<unsafe fn(*const i8, i32, i32, usize) -> *mut rt::c_void>,
    ) {
        StatsTable::SetCreateHistogramFunction(&raw mut (*this).stats_table_, f);
        let mut resetter = HistogramResetter::new(this);
        CountersVisitor::Start(&raw mut resetter.base);
    }
}

impl CountersVisitor {
    pub unsafe fn Start(this: *mut Self) {
        ((**(this as *const *const CountersVisitor_vtable)).VisitStatsCounters)(this);
        ((**(this as *const *const CountersVisitor_vtable)).VisitHistograms)(this);
    }

    pub unsafe fn VisitHistograms(this: *mut Self) {
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).code_cache_reject_reason_,
            c"V8.CodeCacheRejectReason".as_ptr(),
            1,
            9,
            9,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).incremental_marking_reason_,
            c"V8.GCIncrementalMarkingReason".as_ptr(),
            0,
            kGarbageCollectionReasonMaxValue,
            kGarbageCollectionReasonMaxValue + 1,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).incremental_marking_sum_,
            c"V8.GCIncrementalMarkingSum".as_ptr(),
            0,
            10000,
            101,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).mark_compact_reason_,
            c"V8.GCMarkCompactReason".as_ptr(),
            0,
            kGarbageCollectionReasonMaxValue,
            kGarbageCollectionReasonMaxValue + 1,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_clear_,
            c"V8.GCFinalizeMC.Clear".as_ptr(),
            0,
            10000,
            101,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_epilogue_,
            c"V8.GCFinalizeMC.Epilogue".as_ptr(),
            0,
            10000,
            101,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_evacuate_,
            c"V8.GCFinalizeMC.Evacuate".as_ptr(),
            0,
            10000,
            101,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_finish_,
            c"V8.GCFinalizeMC.Finish".as_ptr(),
            0,
            10000,
            101,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_mark_,
            c"V8.GCFinalizeMC.Mark".as_ptr(),
            0,
            10000,
            101,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_prologue_,
            c"V8.GCFinalizeMC.Prologue".as_ptr(),
            0,
            10000,
            101,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_sweep_,
            c"V8.GCFinalizeMC.Sweep".as_ptr(),
            0,
            10000,
            101,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).gc_scavenger_scavenge_main_,
            c"V8.GCScavenger.ScavengeMain".as_ptr(),
            0,
            10000,
            101,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).gc_scavenger_scavenge_roots_,
            c"V8.GCScavenger.ScavengeRoots".as_ptr(),
            0,
            10000,
            101,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_functions_per_asm_module_,
            c"V8.WasmFunctionsPerModule.asm".as_ptr(),
            1,
            1000000,
            51,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_functions_per_wasm_module_,
            c"V8.WasmFunctionsPerModule.wasm".as_ptr(),
            1,
            1000000,
            51,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).array_buffer_big_allocations_,
            c"V8.ArrayBufferLargeAllocations".as_ptr(),
            0,
            4096,
            13,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).array_buffer_new_size_failures_,
            c"V8.ArrayBufferNewSizeFailures".as_ptr(),
            0,
            4096,
            13,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_wasm_huge_function_size_bytes_,
            c"V8.WasmHugeFunctionSizeBytes.wasm".as_ptr(),
            100 * KB,
            GB,
            51,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_wasm_module_size_bytes_,
            c"V8.WasmModuleSizeBytes.wasm".as_ptr(),
            1,
            GB,
            51,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_compile_huge_function_peak_memory_bytes_,
            c"V8.WasmCompileHugeFunctionPeakMemoryBytes".as_ptr(),
            1,
            GB,
            51,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).asm_module_size_bytes_,
            c"V8.AsmModuleSizeBytes".as_ptr(),
            1,
            GB,
            51,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).compile_script_cache_behaviour_,
            c"V8.CompileScript.CacheBehaviour".as_ptr(),
            0,
            22,
            23,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_memory_allocation_result_,
            c"V8.WasmMemoryAllocationResult".as_ptr(),
            0,
            3,
            4,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_module_code_size_mb_,
            c"V8.WasmModuleCodeSizeMiB".as_ptr(),
            0,
            1024,
            64,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_module_code_size_kb_,
            c"V8.WasmModuleCodeSizeKiB".as_ptr(),
            0,
            1024 * 100,
            101,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_module_metadata_size_kb_,
            c"V8.WasmModuleMetadataSizeKiB".as_ptr(),
            0,
            1024 * 100,
            101,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_engine_metadata_size_kb_,
            c"V8.WasmEngineMetadataSizeKiB".as_ptr(),
            0,
            1024 * 100,
            101,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_module_freed_code_size_percent_,
            c"V8.WasmModuleCodeSizePercentFreed".as_ptr(),
            0,
            100,
            32,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_module_num_triggered_code_gcs_,
            c"V8.WasmModuleNumberOfCodeGCsTriggered".as_ptr(),
            1,
            128,
            20,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_module_num_code_spaces_,
            c"V8.WasmModuleNumberOfCodeSpaces".as_ptr(),
            1,
            128,
            20,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_deopts_executed_,
            c"V8.WasmDeoptsExecutedCount".as_ptr(),
            0,
            10000,
            51,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_deopts_per_function_,
            c"V8.WasmDeoptsPerFunction".as_ptr(),
            0,
            500,
            21,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_revec_conversion_percent_,
            c"V8.WasmRevecConversionPercent".as_ptr(),
            0,
            101,
            32,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_modules_per_isolate_,
            c"V8.WasmModulesPerIsolate".as_ptr(),
            1,
            1024,
            30,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_modules_per_engine_,
            c"V8.WasmModulesPerEngine".as_ptr(),
            1,
            1024,
            30,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).liftoff_bailout_reasons_,
            c"V8.LiftoffBailoutReasons".as_ptr(),
            0,
            20,
            21,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_memory_protection_keys_support_,
            c"V8.WasmMemoryProtectionKeysSupport".as_ptr(),
            0,
            1,
            2,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_avx2_support_,
            c"V8.WasmAvx2Support".as_ptr(),
            0,
            1,
            2,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).turbofan_ticks_,
            c"V8.TurboFan1KTicks".as_ptr(),
            0,
            100000,
            200,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).regexp_backtracks_,
            c"V8.RegExpBacktracks".as_ptr(),
            1,
            100000000,
            50,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_cache_count_,
            c"V8.WasmCacheCount".as_ptr(),
            0,
            100,
            101,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).external_pointers_count_,
            c"V8.SandboxedExternalPointersCount".as_ptr(),
            0,
            kMaxExternalPointers as i32,
            101,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).trusted_pointers_count_,
            c"V8.SandboxedTrustedPointersCount".as_ptr(),
            0,
            kMaxTrustedPointers as i32,
            101,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).cppheap_pointers_count_,
            c"V8.SandboxedCppHeapPointersCount".as_ptr(),
            0,
            kMaxCppHeapPointers as i32,
            101,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).js_dispatch_table_entries_count_,
            c"V8.JSDispatchTableEntriesCount".as_ptr(),
            0,
            kMaxJSDispatchEntries as i32,
            101,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).external_pointer_table_compaction_outcome_,
            c"V8.ExternalPointerTableCompactionOutcome".as_ptr(),
            0,
            2,
            3,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).wasm_compilation_method_,
            c"V8.WasmCompilationMethod".as_ptr(),
            0,
            4,
            5,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).esm_modules_per_page_,
            c"V8.ESMModulesPerPage".as_ptr(),
            1,
            1024,
            30,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit)(
            this,
            &raw mut (*Self::counters(this)).esm_import_graph_depth_,
            c"V8.ESMImportGraphDepth".as_ptr(),
            1,
            128,
            20,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_5)(
            this,
            &raw mut (*Self::counters(this)).external_fragmentation_total_,
            c"V8.MemoryExternalFragmentationTotal".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_6)(
            this,
            &raw mut (*Self::counters(this)).heap_sample_total_committed_,
            c"V8.MemoryHeapSampleTotalCommitted".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_6)(
            this,
            &raw mut (*Self::counters(this)).heap_sample_total_used_,
            c"V8.MemoryHeapSampleTotalUsed".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).gc_incremental_marking_,
            c"V8.GCIncrementalMarking".as_ptr(),
            10000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).gc_incremental_marking_start_,
            c"V8.GCIncrementalMarkingStart".as_ptr(),
            10000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).gc_minor_incremental_marking_start_,
            c"V8.GCMinorIncrementalMarkingStart".as_ptr(),
            10000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).gc_low_memory_notification_,
            c"V8.GCLowMemoryNotification".as_ptr(),
            10000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).collect_source_positions_,
            c"V8.CollectSourcePositions".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_,
            c"V8.CompileMicroSeconds".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_eval_,
            c"V8.CompileEvalMicroSeconds".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_serialize_,
            c"V8.CompileSerializeMicroSeconds".as_ptr(),
            100000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_deserialize_,
            c"V8.CompileDeserializeMicroSeconds".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_deserialize_module_,
            c"V8.CompileDeserializeMicroSeconds.Module".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_deserialize_classic_,
            c"V8.CompileDeserializeMicroSeconds.Classic".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_deserialize_main_thread_,
            c"V8.CompileDeserializeMicroSeconds.MainThread".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_deserialize_main_thread_module_,
            c"V8.CompileDeserializeMicroSeconds.MainThread.Module".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_deserialize_main_thread_classic_,
            c"V8.CompileDeserializeMicroSeconds.MainThread.Classic".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).snapshot_decompress_,
            c"V8.SnapshotDecompressMicroSeconds".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).snapshot_deserialize_rospace_,
            c"V8.SnapshotDeserializeRoSpaceMicroSeconds".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).snapshot_deserialize_isolate_,
            c"V8.SnapshotDeserializeIsolateMicroSeconds".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).snapshot_deserialize_context_,
            c"V8.SnapshotDeserializeContextMicroSeconds".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_script_,
            c"V8.CompileScriptMicroSeconds".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_script_module_,
            c"V8.CompileScriptMicroSeconds.Module".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_script_classic_,
            c"V8.CompileScriptMicroSeconds.Classic".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_script_main_thread_,
            c"V8.CompileScriptMicroSeconds.MainThread".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_script_main_thread_module_,
            c"V8.CompileScriptMicroSeconds.MainThread.Module".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).compile_script_main_thread_classic_,
            c"V8.CompileScriptMicroSeconds.MainThread.Classic".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_3)(
            this,
            &raw mut (*Self::counters(this)).execute_,
            c"V8.ExecuteMicroSeconds".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_incremental_regular_,
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.Regular".as_ptr(),
            10000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_incremental_regular_foreground_,
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.Regular.Foreground".as_ptr(),
            10000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_incremental_regular_background_,
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.Regular.Background".as_ptr(),
            10000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_incremental_memory_reducing_,
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.ReduceMemory".as_ptr(),
            10000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_incremental_memory_reducing_foreground_,
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.ReduceMemory.Foreground".as_ptr(),
            10000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_incremental_memory_reducing_background_,
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.ReduceMemory.Background".as_ptr(),
            10000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_incremental_memory_measure_,
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.MeasureMemory".as_ptr(),
            10000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_incremental_memory_measure_foreground_,
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.MeasureMemory .Foreground".as_ptr(),
            10000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_incremental_memory_measure_background_,
            c"V8.GC.Event.MainThread.Full.Finalize.Incremental.MeasureMemory .Background".as_ptr(),
            10000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_non_incremental_regular_,
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.Regular".as_ptr(),
            10000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_non_incremental_regular_foreground_,
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.Regular.Foreground".as_ptr(),
            10000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_non_incremental_regular_background_,
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.Regular.Background".as_ptr(),
            10000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_non_incremental_memory_reducing_,
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.ReduceMemory".as_ptr(),
            10000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_non_incremental_memory_reducing_foreground_,
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.ReduceMemory .Foreground".as_ptr(),
            10000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_non_incremental_memory_reducing_background_,
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.ReduceMemory .Background".as_ptr(),
            10000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_non_incremental_memory_measure_,
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.MeasureMemory".as_ptr(),
            10000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_non_incremental_memory_measure_foreground_,
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.MeasureMemory .Foreground".as_ptr(),
            10000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_finalize_non_incremental_memory_measure_background_,
            c"V8.GC.Event.MainThread.Full.Finalize.NonIncremental.MeasureMemory .Background".as_ptr(),
            10000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).measure_memory_delay_ms_,
            c"V8.MeasureMemoryDelayMilliseconds".as_ptr(),
            100000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_time_to_global_safepoint_,
            c"V8.GC.TimeToGlobalSafepoint".as_ptr(),
            10000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_time_to_safepoint_,
            c"V8.GC.TimeToSafepoint".as_ptr(),
            10000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).gc_time_to_collection_on_background_,
            c"V8.GC.TimeToCollectionOnBackground".as_ptr(),
            10000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).maglev_optimize_prepare_,
            c"V8.MaglevOptimizePrepare".as_ptr(),
            100000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).maglev_optimize_execute_,
            c"V8.MaglevOptimizeExecute".as_ptr(),
            100000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).maglev_optimize_finalize_,
            c"V8.MaglevOptimizeFinalize".as_ptr(),
            100000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).maglev_optimize_total_time_,
            c"V8.MaglevOptimizeTotalTime".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_optimize_prepare_,
            c"V8.TurboFanOptimizePrepare".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_optimize_execute_,
            c"V8.TurboFanOptimizeExecute".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_optimize_finalize_,
            c"V8.TurboFanOptimizeFinalize".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_optimize_total_foreground_,
            c"V8.TurboFanOptimizeTotalForeground".as_ptr(),
            10000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_optimize_total_background_,
            c"V8.TurboFanOptimizeTotalBackground".as_ptr(),
            10000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_optimize_total_time_,
            c"V8.TurboFanOptimizeTotalTime".as_ptr(),
            10000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_optimize_non_concurrent_total_time_,
            c"V8.TurboFanOptimizeNonConcurrentTotalTime".as_ptr(),
            10000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_optimize_concurrent_total_time_,
            c"V8.TurboFanOptimizeConcurrentTotalTime".as_ptr(),
            10000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_osr_prepare_,
            c"V8.TurboFanOptimizeForOnStackReplacementPrepare".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_osr_execute_,
            c"V8.TurboFanOptimizeForOnStackReplacementExecute".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_osr_finalize_,
            c"V8.TurboFanOptimizeForOnStackReplacementFinalize".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).turbofan_osr_total_time_,
            c"V8.TurboFanOptimizeForOnStackReplacementTotalTime".as_ptr(),
            10000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).wasm_compile_asm_module_time_,
            c"V8.WasmCompileModuleMicroSeconds.asm".as_ptr(),
            10000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).wasm_compile_wasm_module_time_,
            c"V8.WasmCompileModuleMicroSeconds.wasm".as_ptr(),
            10000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).wasm_async_compile_wasm_module_time_,
            c"V8.WasmCompileModuleAsyncMicroSeconds".as_ptr(),
            100000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).wasm_streaming_compile_wasm_module_time_,
            c"V8.WasmCompileModuleStreamingMicroSeconds".as_ptr(),
            100000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).wasm_streaming_finish_wasm_module_time_,
            c"V8.WasmFinishModuleStreamingMicroSeconds".as_ptr(),
            100000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).wasm_compile_asm_function_time_,
            c"V8.WasmCompileFunctionMicroSeconds.asm".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).wasm_compile_wasm_function_time_,
            c"V8.WasmCompileFunctionMicroSeconds.wasm".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).wasm_compile_huge_function_time_,
            c"V8.WasmCompileHugeFunctionMilliSeconds".as_ptr(),
            100000,
            timed_histogram_resolution::MILLISECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).wasm_instantiate_wasm_module_time_,
            c"V8.WasmInstantiateModuleMicroSeconds.wasm".as_ptr(),
            10000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).wasm_instantiate_asm_module_time_,
            c"V8.WasmInstantiateModuleMicroSeconds.asm".as_ptr(),
            10000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).wasm_lazy_compile_time_,
            c"V8.WasmLazyCompileTimeMicroSeconds".as_ptr(),
            100000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_with_produce_cache_,
            c"V8.CompileScriptMicroSeconds.ProduceCache".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_with_isolate_cache_hit_,
            c"V8.CompileScriptMicroSeconds.IsolateCacheHit".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_with_consume_cache_,
            c"V8.CompileScriptMicroSeconds.ConsumeCache".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_consume_failed_,
            c"V8.CompileScriptMicroSeconds.ConsumeCache.Failed".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_no_cache_other_,
            c"V8.CompileScriptMicroSeconds.NoCache.Other".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_no_cache_because_inline_script_,
            c"V8.CompileScriptMicroSeconds.NoCache.InlineScript".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_no_cache_because_script_too_small_,
            c"V8.CompileScriptMicroSeconds.NoCache.ScriptTooSmall".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_no_cache_because_cache_too_cold_,
            c"V8.CompileScriptMicroSeconds.NoCache.CacheTooCold".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_streaming_finalization_,
            c"V8.CompileScriptMicroSeconds.StreamingFinalization".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_on_background_,
            c"V8.CompileScriptMicroSeconds.BackgroundThread".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_on_background_module_,
            c"V8.CompileScriptMicroSeconds.BackgroundThread.Module".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_script_on_background_classic_,
            c"V8.CompileScriptMicroSeconds.BackgroundThread.Classic".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).compile_function_on_background_,
            c"V8.CompileFunctionMicroSeconds.BackgroundThread".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).deserialize_script_on_background_,
            c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).deserialize_script_on_background_module_,
            c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Module".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_2)(
            this,
            &raw mut (*Self::counters(this)).deserialize_script_on_background_classic_,
            c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Classic".as_ptr(),
            1000000,
            timed_histogram_resolution::MICROSECOND,
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_4)(
            this,
            &raw mut (*Self::counters(this)).compile_lazy_,
            c"V8.CompileLazyMicroSeconds".as_ptr(),
        );
    }

    pub unsafe fn VisitStatsCounters(this: *mut Self) {
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).global_handles_,
            c"c:V8.GlobalHandles".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).alive_after_last_gc_,
            c"c:V8.AliveAfterLastGC".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).compilation_cache_hits_,
            c"c:V8.CompilationCacheHits".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).compilation_cache_misses_,
            c"c:V8.CompilationCacheMisses".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).compilation_cache_partial_hits_,
            c"c:V8.CompilationCachePartialHits".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).deopts_,
            c"c:V8.Deopts".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).utility_deopts_,
            c"c:V8.UtilityDeopts".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).objs_since_last_young_,
            c"c:V8.ObjsSinceLastYoung".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).objs_since_last_full_,
            c"c:V8.ObjsSinceLastFull".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).gc_compactor_caused_by_request_,
            c"c:V8.GCCompactorCausedByRequest".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).gc_compactor_caused_by_promoted_data_,
            c"c:V8.GCCompactorCausedByPromotedData".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).gc_compactor_caused_by_oldspace_exhaustion_,
            c"c:V8.GCCompactorCausedByOldspaceExhaustion".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).enum_cache_hits_,
            c"c:V8.EnumCacheHits".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).enum_cache_misses_,
            c"c:V8.EnumCacheMisses".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).maps_created_,
            c"c:V8.MapsCreated".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).megamorphic_stub_cache_updates_,
            c"c:V8.MegamorphicStubCacheUpdates".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).regexp_entry_runtime_,
            c"c:V8.RegExpEntryRuntime".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).stack_interrupts_,
            c"c:V8.StackInterrupts".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).new_space_bytes_available_,
            c"c:V8.MemoryNewSpaceBytesAvailable".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).new_space_bytes_committed_,
            c"c:V8.MemoryNewSpaceBytesCommitted".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).new_space_bytes_used_,
            c"c:V8.MemoryNewSpaceBytesUsed".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).old_space_bytes_available_,
            c"c:V8.MemoryOldSpaceBytesAvailable".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).old_space_bytes_committed_,
            c"c:V8.MemoryOldSpaceBytesCommitted".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).old_space_bytes_used_,
            c"c:V8.MemoryOldSpaceBytesUsed".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).code_space_bytes_available_,
            c"c:V8.MemoryCodeSpaceBytesAvailable".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).code_space_bytes_committed_,
            c"c:V8.MemoryCodeSpaceBytesCommitted".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).code_space_bytes_used_,
            c"c:V8.MemoryCodeSpaceBytesUsed".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).map_space_bytes_available_,
            c"c:V8.MemoryMapSpaceBytesAvailable".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).map_space_bytes_committed_,
            c"c:V8.MemoryMapSpaceBytesCommitted".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).map_space_bytes_used_,
            c"c:V8.MemoryMapSpaceBytesUsed".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).lo_space_bytes_available_,
            c"c:V8.MemoryLoSpaceBytesAvailable".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).lo_space_bytes_committed_,
            c"c:V8.MemoryLoSpaceBytesCommitted".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).lo_space_bytes_used_,
            c"c:V8.MemoryLoSpaceBytesUsed".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).wasm_generated_code_size_,
            c"c:V8.WasmGeneratedCodeBytes".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).wasm_reloc_size_,
            c"c:V8.WasmRelocBytes".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).wasm_deopt_data_size_,
            c"c:V8.WasmDeoptDataBytes".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).wasm_lazily_compiled_functions_,
            c"c:V8.WasmLazilyCompiledFunctions".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).wasm_compiled_export_wrapper_,
            c"c:V8.WasmCompiledExportWrappers".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).write_barriers_,
            c"c:V8.WriteBarriers".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).regexp_entry_native_,
            c"c:V8.RegExpEntryNative".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).megamorphic_stub_cache_probes_,
            c"c:V8.MegamorphicStubCacheProbes".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).megamorphic_stub_cache_misses_,
            c"c:V8.MegamorphicStubCacheMisses".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).number_string_cache_smi_probes_,
            c"c:V8.NumberStringCacheSmiProbes".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).number_string_cache_smi_misses_,
            c"c:V8.NumberStringCacheSmiMisses".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).number_string_cache_double_probes_,
            c"c:V8.NumberStringCacheDoubleProbes".as_ptr(),
        );
        ((**(this as *const *const CountersVisitor_vtable)).Visit_7)(
            this,
            &raw mut (*Self::counters(this)).number_string_cache_double_misses_,
            c"c:V8.NumberStringCacheDoubleMisses".as_ptr(),
        );
    }

    pub unsafe fn Visit_Histogram_ptr(
        this: *mut Self,
        histogram: *mut Histogram,
        caption: *const i8,
        min: i32,
        max: i32,
        num_buckets: i32,
    ) {
        ((**(this as *const *const CountersVisitor_vtable)).VisitHistogram)(this, histogram, caption);
    }

    pub unsafe fn Visit_TimedHistogram_ptr(
        this: *mut Self,
        histogram: *mut TimedHistogram,
        caption: *const i8,
        max: i32,
        res: TimedHistogramResolution,
    ) {
        ((**(this as *const *const CountersVisitor_vtable)).VisitHistogram)(this, histogram as *mut Histogram, caption);
    }

    pub unsafe fn Visit_NestedTimedHistogram_ptr(
        this: *mut Self,
        histogram: *mut NestedTimedHistogram,
        caption: *const i8,
        max: i32,
        res: TimedHistogramResolution,
    ) {
        ((**(this as *const *const CountersVisitor_vtable)).VisitHistogram)(
            this,
            &raw mut (*histogram).base.base,
            caption,
        );
    }

    pub unsafe fn Visit_AggregatableHistogramTimer_ptr(
        this: *mut Self,
        histogram: *mut AggregatableHistogramTimer,
        caption: *const i8,
    ) {
        ((**(this as *const *const CountersVisitor_vtable)).VisitHistogram)(this, histogram as *mut Histogram, caption);
    }

    pub unsafe fn Visit_PercentageHistogram_ptr(
        this: *mut Self,
        histogram: *mut PercentageHistogram,
        caption: *const i8,
    ) {
        ((**(this as *const *const CountersVisitor_vtable)).VisitHistogram)(this, histogram as *mut Histogram, caption);
    }

    pub unsafe fn Visit_LegacyMemoryHistogram_ptr(
        this: *mut Self,
        histogram: *mut LegacyMemoryHistogram,
        caption: *const i8,
    ) {
        ((**(this as *const *const CountersVisitor_vtable)).VisitHistogram)(this, histogram as *mut Histogram, caption);
    }

    pub unsafe fn Visit(this: *mut Self, counter: *mut StatsCounter, caption: *const i8) {
        ((**(this as *const *const CountersVisitor_vtable)).VisitStatsCounter)(this, counter, caption);
    }
}

impl DelayedCounterUpdates {
    #[inline(never)]
    pub unsafe fn PublishImpl(this: *mut Self, isolate: *mut Isolate) {
        let mut updates = vector_aa30::new();
        let _updates = rt::guard(&raw mut updates);
        {
            let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            vector_aa30::swap(&raw mut updates, &raw mut (*this).outstanding_updates_);
            <__Cr___atomic_base_65f19<bool>>::store(&raw mut (*this).has_updates_.base, false, memory_order_relaxed);
        }
        for update in rt::each(vector_aa30::begin(&raw mut updates).__i_, vector_aa30::end(&raw mut updates).__i_) {
            let histogram_update = get_if_HistogramUpdate_710e(update);
            if !histogram_update.is_null() {
                let this_1 = Isolate::counters(isolate);
                let histogram: *mut Histogram =
                    (*histogram_update).fn_.get::<unsafe fn(*mut Counters) -> *mut Histogram, _>(this_1)(
                        (*histogram_update).fn_.adjust(this_1),
                    );
                Histogram::AddSample(histogram, (*histogram_update).sample);
            } else {
                let timed_histogram_update = get_if_530d(update);
                if !timed_histogram_update.is_null() {
                    let this_2 = Isolate::counters(isolate);
                    let histogram: *mut TimedHistogram = (*timed_histogram_update).fn_.get::<unsafe fn(
                        *mut Counters,
                    )
                        -> *mut TimedHistogram, _>(
                        this_2
                    )(
                        (*timed_histogram_update).fn_.adjust(this_2)
                    );
                    TimedHistogram::AddTimedSample(histogram, (*timed_histogram_update).sample);
                } else {
                    let stats_counter_update = *get_d4c6(update);
                    let this_3 = Isolate::counters(isolate);
                    let stats_counter: *mut StatsCounter =
                        stats_counter_update.fn_.get::<unsafe fn(*mut Counters) -> *mut StatsCounter, _>(this_3)(
                            stats_counter_update.fn_.adjust(this_3),
                        );
                    StatsCounter::Increment(stats_counter, stats_counter_update.increment);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsTable {
    pub lookup_function_: Option<unsafe fn(*const i8) -> *mut i32>,
    pub create_histogram_function_: Option<unsafe fn(*const i8, i32, i32, usize) -> *mut rt::c_void>,
    pub add_histogram_sample_function_: Option<unsafe fn(*mut rt::c_void, i32)>,
}

impl StatsTable {
    /// Register an application-defined function to create histograms for
    /// recording subsequent histogram samples.
    #[inline]
    pub unsafe fn SetCreateHistogramFunction(
        this: *mut Self,
        f: Option<unsafe fn(*const i8, i32, i32, usize) -> *mut rt::c_void>,
    ) {
        (*this).create_histogram_function_ = f;
    }

    /// Register an application-defined function to add a sample
    /// to a histogram created with CreateHistogram function.
    #[inline]
    pub unsafe fn SetAddHistogramSampleFunction(this: *mut Self, f: Option<unsafe fn(*mut rt::c_void, i32)>) {
        (*this).add_histogram_sample_function_ = f;
    }

    /// Lookup the location of a counter by name.  If the lookup
    /// is successful, returns a non-nullptr pointer for writing the
    /// value of the counter.  Each thread calling this function
    /// may receive a different location to store it's counter.
    /// The return value must not be cached and reused across
    /// threads, although a single thread is free to cache it.
    #[inline]
    pub unsafe fn FindLocation(this: *mut Self, name: *const i8) -> *mut i32 {
        if !(*this).lookup_function_.is_some() {
            return std::ptr::null_mut::<i32>();
        }
        rt::known((*this).lookup_function_)(name)
    }

    /// Create a histogram by name. If the create is successful,
    /// returns a non-nullptr pointer for use with AddHistogramSample
    /// function. min and max define the expected minimum and maximum
    /// sample values. buckets is the maximum number of buckets
    /// that the samples will be grouped into.
    #[inline]
    pub unsafe fn CreateHistogram(
        this: *mut Self,
        name: *const i8,
        min: i32,
        max: i32,
        buckets: usize,
    ) -> *mut rt::c_void {
        if !(*this).create_histogram_function_.is_some() {
            return std::ptr::null_mut::<rt::c_void>();
        }
        rt::known((*this).create_histogram_function_)(name, min, max, buckets)
    }

    /// Add a sample to a histogram created with the CreateHistogram
    /// function.
    #[inline]
    pub unsafe fn AddHistogramSample(this: *mut Self, histogram: *mut rt::c_void, sample: i32) {
        if !(*this).add_histogram_sample_function_.is_some() {
            return;
        }
        rt::known((*this).add_histogram_sample_function_)(histogram, sample);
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
    pub counters_: *mut Counters,
    pub name_: *const i8,
    /// A pointer to an atomic, set atomically in {GetPtr}.
    pub ptr_: __Cr_atomic_d8969<*mut atomic_i32>,
}

impl StatsCounter {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            counters_: std::ptr::null_mut::<Counters>(),
            name_: std::ptr::null::<i8>(),
            ptr_: __Cr_atomic_d8969::<*mut atomic_i32>::new_T(std::ptr::null_mut::<atomic_i32>()),
        }
    }

    #[inline]
    pub unsafe fn Set(this: *mut Self, value: i32) {
        <__Cr___atomic_base_65f19<i32>>::store(&raw mut (*Self::GetPtr(this)).base.base, value, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn Get(this: *mut Self) -> i32 {
        <__Cr___atomic_base_65f19<i32>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*Self::GetPtr(this)).base.base,
            memory_order_seq_cst,
        )
    }

    #[inline]
    pub unsafe fn Increment(this: *mut Self, value: i32) {
        __Cr___atomic_base_b8bb1::<i32>::fetch_add(
            Self::GetPtr(this) as *mut __Cr___atomic_base_b8bb1<i32>,
            value,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn Decrement(this: *mut Self, value: i32) {
        __Cr___atomic_base_b8bb1::<i32>::fetch_sub(
            Self::GetPtr(this) as *mut __Cr___atomic_base_b8bb1<i32>,
            value,
            memory_order_relaxed,
        );
    }

    /// Get the internal pointer to the counter. This is used
    /// by the code generator to emit code that manipulates a
    /// given counter without calling the runtime system.
    #[inline]
    pub unsafe fn GetInternalPointer(this: *mut Self) -> *mut atomic_i32 { Self::GetPtr(this) }

    #[inline]
    pub unsafe fn Initialize(this: *mut Self, name: *const i8, counters: *mut Counters) {
        // Counter names always start with "c:V8.".
        (*this).counters_ = counters;
        (*this).name_ = name;
    }

    /// Reset the cached internal pointer.
    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        __atomic_base_atomic_i32_ptr_0::store(
            &raw mut (*this).ptr_.base,
            std::ptr::null_mut::<atomic_i32>(),
            memory_order_relaxed,
        );
    }

    /// Returns the cached address of this counter location.
    #[inline]
    pub unsafe fn GetPtr(this: *mut Self) -> *mut atomic_i32 {
        let ptr = __atomic_base_atomic_i32_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).ptr_.base,
            memory_order_acquire,
        );
        if !ptr.is_null() {
            return ptr;
        }
        Self::SetupPtrFromStatsTable(this)
    }
}

/// A Histogram represents a dynamically created histogram in the
/// StatsTable.  Note: This class is thread safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Histogram {
    pub name_: *const i8,
    pub min_: i32,
    pub max_: i32,
    pub num_buckets_: i32,
    pub histogram_: __Cr_atomic_d8969<*mut rt::c_void>,
    pub counters_: *mut Counters,
    pub mutex_: Mutex,
}

impl Histogram {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mutex::dtor(&raw mut (*this).mutex_); }

    /// Returns true if this histogram is enabled.
    #[inline]
    pub unsafe fn Enabled(this: *mut Self) -> bool {
        !<__Cr___atomic_base_65f19<*mut rt::c_void>>::to_void_ptr(&raw const (*this).histogram_.base).is_null()
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { (*this).name_ }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).histogram_ = __Cr_atomic_d8969::<*mut rt::c_void>::__Cr_new_4d469();
        Mutex::ctor(&raw mut (*this).mutex_);
    }

    #[inline]
    pub unsafe fn Initialize(
        this: *mut Self,
        name: *const i8,
        min: i32,
        max: i32,
        num_buckets: i32,
        counters: *mut Counters,
    ) {
        (*this).name_ = name;
        (*this).min_ = min;
        (*this).max_ = max;
        (*this).num_buckets_ = num_buckets;
        __Cr_atomic_d8969::<*mut rt::c_void>::op_assign(
            &raw mut (*this).histogram_,
            std::ptr::null_mut::<rt::c_void>(),
        );
        (*this).counters_ = counters;
    }

    #[inline]
    pub unsafe fn counters(this: *const Self) -> *mut Counters { (*this).counters_ }

    /// Reset the cached internal pointer to nullptr; the histogram will be
    /// created lazily, the first time it is needed.
    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        __Cr_atomic_d8969::<*mut rt::c_void>::op_assign(
            &raw mut (*this).histogram_,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    /// Lazily create the histogram, if it has not been created yet.
    #[inline]
    pub unsafe fn EnsureCreated(this: *mut Self, create_new: bool) {
        if create_new
            && <__Cr___atomic_base_65f19<*mut rt::c_void>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).histogram_.base,
                memory_order_acquire,
            )
            .is_null()
        {
            let _Guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            if <__Cr___atomic_base_65f19<*mut rt::c_void>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).histogram_.base,
                memory_order_relaxed,
            )
            .is_null()
            {
                <__Cr___atomic_base_65f19<*mut rt::c_void>>::store(
                    &raw mut (*this).histogram_.base,
                    Self::CreateHistogram(this),
                    memory_order_release,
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
    pub unsafe fn ctor(this: *mut Self) { Histogram::ctor(this as *mut Histogram); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Histogram::dtor(this as *mut Histogram); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LegacyMemoryHistogram {
    pub base: Histogram,
}

impl LegacyMemoryHistogram {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { Histogram::ctor(this as *mut Histogram); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Histogram::dtor(this as *mut Histogram); }
}

pub type TimedHistogramResolution = i32;
pub mod timed_histogram_resolution {
    pub const MILLISECOND: i32 = 0;
    pub const MICROSECOND: i32 = 1;
}

/// A thread safe histogram timer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimedHistogram {
    pub base: Histogram,
    pub resolution_: TimedHistogramResolution,
}

impl TimedHistogram {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Histogram::dtor(this as *mut Histogram); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) { Histogram::ctor(this as *mut Histogram); }

    #[inline]
    pub unsafe fn Initialize(
        this: *mut Self,
        name: *const i8,
        min: i32,
        max: i32,
        resolution: TimedHistogramResolution,
        num_buckets: i32,
        counters: *mut Counters,
    ) {
        Histogram::Initialize(this as *mut Histogram, name, min, max, num_buckets, counters);
        (*this).resolution_ = resolution;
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
    pub current_: *mut NestedTimedHistogramScope,
}

impl rt::Destroy for NestedTimedHistogram {
    #[inline(always)]
    unsafe fn destroy(this: *mut NestedTimedHistogram) { NestedTimedHistogram::dtor(this) }
}

impl NestedTimedHistogram {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TimedHistogram::dtor(this as *mut TimedHistogram); }

    /// Note: public for testing purposes only.
    #[inline]
    pub unsafe fn ctor_i8_ptr(
        this: *mut Self,
        name: *const i8,
        min: i32,
        max: i32,
        resolution: TimedHistogramResolution,
        num_buckets: i32,
        counters: *mut Counters,
    ) {
        *this = rt::zeroed!(Self);
        Self::ctor(this);
        TimedHistogram::Initialize(this as *mut TimedHistogram, name, min, max, resolution, num_buckets, counters);
    }

    #[inline]
    pub unsafe fn Enter(this: *mut Self, next: *mut NestedTimedHistogramScope) -> *mut NestedTimedHistogramScope {
        let previous = (*this).current_;
        (*this).current_ = next;
        previous
    }

    #[inline]
    pub unsafe fn Leave(this: *mut Self, previous: *mut NestedTimedHistogramScope) { (*this).current_ = previous; }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TimedHistogram::ctor(this as *mut TimedHistogram);
        (*this).current_ = std::ptr::null_mut::<NestedTimedHistogramScope>();
    }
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
    pub time_: TimeDelta,
}

impl AggregatableHistogramTimer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Histogram::dtor(this as *mut Histogram); }

    /// Start/stop the "outer" scope.
    #[inline]
    pub unsafe fn Start(this: *mut Self) { (*this).time_ = TimeDelta::new(); }

    #[inline]
    pub unsafe fn Stop(this: *mut Self) {
        if !(*this).time_.op_eq(TimeDelta::new()) {
            // Only add non-zero samples, since zero samples represent situations
            // where there were no aggregated samples added.
            Histogram::AddSample(this as *mut Histogram, TimeDelta::InMicroseconds(&raw const (*this).time_) as i32);
        }
    }

    /// Add a time value ("inner" scope).
    #[inline]
    pub unsafe fn Add(this: *mut Self, other: TimeDelta) { TimeDelta::op_add_assign(&raw mut (*this).time_, other); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Histogram::ctor(this as *mut Histogram);
        (*this).time_ = TimeDelta::new();
    }
}

/// A helper class for use with AggregatableHistogramTimer. This is the
/// // outer-most timer scope used with an AggregatableHistogramTimer. It will
/// // aggregate the information from the inner AggregatedHistogramTimerScope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatingHistogramTimerScope {
    pub histogram_: *mut AggregatableHistogramTimer,
}

impl rt::Destroy for AggregatingHistogramTimerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregatingHistogramTimerScope) { AggregatingHistogramTimerScope::dtor(this) }
}

impl AggregatingHistogramTimerScope {
    #[inline]
    pub unsafe fn new(histogram: *mut AggregatableHistogramTimer) -> Self {
        let this = Self { histogram_: histogram };
        AggregatableHistogramTimer::Start(this.histogram_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AggregatableHistogramTimer::Stop((*this).histogram_); }
}

/// A helper class for use with AggregatableHistogramTimer, the "inner" scope
/// // which defines the events to be timed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedHistogramTimerScope {
    pub timer_: ElapsedTimer,
    pub histogram_: *mut AggregatableHistogramTimer,
}

impl rt::Destroy for AggregatedHistogramTimerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregatedHistogramTimerScope) { AggregatedHistogramTimerScope::dtor(this) }
}

impl AggregatedHistogramTimerScope {
    #[inline]
    pub unsafe fn new(histogram: *mut AggregatableHistogramTimer) -> Self {
        let mut this = Self { timer_: ElapsedTimer::new(), histogram_: histogram };
        ElapsedTimer::Start(&raw mut this.timer_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AggregatableHistogramTimer::Add((*this).histogram_, ElapsedTimer::Elapsed(&raw const (*this).timer_));
    }
}

/// This file contains all the v8 counters that are in use.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Counters {
    pub base: enable_shared_from_this<Counters>,
    pub code_cache_reject_reason_: Histogram,
    pub incremental_marking_reason_: Histogram,
    pub incremental_marking_sum_: Histogram,
    pub mark_compact_reason_: Histogram,
    pub gc_finalize_clear_: Histogram,
    pub gc_finalize_epilogue_: Histogram,
    pub gc_finalize_evacuate_: Histogram,
    pub gc_finalize_finish_: Histogram,
    pub gc_finalize_mark_: Histogram,
    pub gc_finalize_prologue_: Histogram,
    pub gc_finalize_sweep_: Histogram,
    pub gc_scavenger_scavenge_main_: Histogram,
    pub gc_scavenger_scavenge_roots_: Histogram,
    pub wasm_functions_per_asm_module_: Histogram,
    pub wasm_functions_per_wasm_module_: Histogram,
    pub array_buffer_big_allocations_: Histogram,
    pub array_buffer_new_size_failures_: Histogram,
    pub wasm_wasm_huge_function_size_bytes_: Histogram,
    pub wasm_wasm_module_size_bytes_: Histogram,
    pub wasm_compile_huge_function_peak_memory_bytes_: Histogram,
    pub asm_module_size_bytes_: Histogram,
    pub compile_script_cache_behaviour_: Histogram,
    pub wasm_memory_allocation_result_: Histogram,
    pub wasm_module_code_size_mb_: Histogram,
    pub wasm_module_code_size_kb_: Histogram,
    pub wasm_module_metadata_size_kb_: Histogram,
    pub wasm_engine_metadata_size_kb_: Histogram,
    pub wasm_module_freed_code_size_percent_: Histogram,
    pub wasm_module_num_triggered_code_gcs_: Histogram,
    pub wasm_module_num_code_spaces_: Histogram,
    pub wasm_deopts_executed_: Histogram,
    pub wasm_deopts_per_function_: Histogram,
    pub wasm_revec_conversion_percent_: Histogram,
    pub wasm_modules_per_isolate_: Histogram,
    pub wasm_modules_per_engine_: Histogram,
    pub liftoff_bailout_reasons_: Histogram,
    pub wasm_memory_protection_keys_support_: Histogram,
    pub wasm_avx2_support_: Histogram,
    pub turbofan_ticks_: Histogram,
    pub regexp_backtracks_: Histogram,
    pub wasm_cache_count_: Histogram,
    pub external_pointers_count_: Histogram,
    pub trusted_pointers_count_: Histogram,
    pub cppheap_pointers_count_: Histogram,
    pub js_dispatch_table_entries_count_: Histogram,
    pub external_pointer_table_compaction_outcome_: Histogram,
    pub wasm_compilation_method_: Histogram,
    pub esm_modules_per_page_: Histogram,
    pub esm_import_graph_depth_: Histogram,
    pub gc_incremental_marking_: NestedTimedHistogram,
    pub gc_incremental_marking_start_: NestedTimedHistogram,
    pub gc_minor_incremental_marking_start_: NestedTimedHistogram,
    pub gc_low_memory_notification_: NestedTimedHistogram,
    pub collect_source_positions_: NestedTimedHistogram,
    pub compile_: NestedTimedHistogram,
    pub compile_eval_: NestedTimedHistogram,
    pub compile_serialize_: NestedTimedHistogram,
    pub compile_deserialize_: NestedTimedHistogram,
    pub compile_deserialize_module_: NestedTimedHistogram,
    pub compile_deserialize_classic_: NestedTimedHistogram,
    pub compile_deserialize_main_thread_: NestedTimedHistogram,
    pub compile_deserialize_main_thread_module_: NestedTimedHistogram,
    pub compile_deserialize_main_thread_classic_: NestedTimedHistogram,
    pub snapshot_decompress_: NestedTimedHistogram,
    pub snapshot_deserialize_rospace_: NestedTimedHistogram,
    pub snapshot_deserialize_isolate_: NestedTimedHistogram,
    pub snapshot_deserialize_context_: NestedTimedHistogram,
    pub compile_script_: NestedTimedHistogram,
    pub compile_script_module_: NestedTimedHistogram,
    pub compile_script_classic_: NestedTimedHistogram,
    pub compile_script_main_thread_: NestedTimedHistogram,
    pub compile_script_main_thread_module_: NestedTimedHistogram,
    pub compile_script_main_thread_classic_: NestedTimedHistogram,
    pub execute_: NestedTimedHistogram,
    pub gc_finalize_incremental_regular_: TimedHistogram,
    pub gc_finalize_incremental_regular_foreground_: TimedHistogram,
    pub gc_finalize_incremental_regular_background_: TimedHistogram,
    pub gc_finalize_incremental_memory_reducing_: TimedHistogram,
    pub gc_finalize_incremental_memory_reducing_foreground_: TimedHistogram,
    pub gc_finalize_incremental_memory_reducing_background_: TimedHistogram,
    pub gc_finalize_incremental_memory_measure_: TimedHistogram,
    pub gc_finalize_incremental_memory_measure_foreground_: TimedHistogram,
    pub gc_finalize_incremental_memory_measure_background_: TimedHistogram,
    pub gc_finalize_non_incremental_regular_: TimedHistogram,
    pub gc_finalize_non_incremental_regular_foreground_: TimedHistogram,
    pub gc_finalize_non_incremental_regular_background_: TimedHistogram,
    pub gc_finalize_non_incremental_memory_reducing_: TimedHistogram,
    pub gc_finalize_non_incremental_memory_reducing_foreground_: TimedHistogram,
    pub gc_finalize_non_incremental_memory_reducing_background_: TimedHistogram,
    pub gc_finalize_non_incremental_memory_measure_: TimedHistogram,
    pub gc_finalize_non_incremental_memory_measure_foreground_: TimedHistogram,
    pub gc_finalize_non_incremental_memory_measure_background_: TimedHistogram,
    pub measure_memory_delay_ms_: TimedHistogram,
    pub gc_time_to_global_safepoint_: TimedHistogram,
    pub gc_time_to_safepoint_: TimedHistogram,
    pub gc_time_to_collection_on_background_: TimedHistogram,
    pub maglev_optimize_prepare_: TimedHistogram,
    pub maglev_optimize_execute_: TimedHistogram,
    pub maglev_optimize_finalize_: TimedHistogram,
    pub maglev_optimize_total_time_: TimedHistogram,
    pub turbofan_optimize_prepare_: TimedHistogram,
    pub turbofan_optimize_execute_: TimedHistogram,
    pub turbofan_optimize_finalize_: TimedHistogram,
    pub turbofan_optimize_total_foreground_: TimedHistogram,
    pub turbofan_optimize_total_background_: TimedHistogram,
    pub turbofan_optimize_total_time_: TimedHistogram,
    pub turbofan_optimize_non_concurrent_total_time_: TimedHistogram,
    pub turbofan_optimize_concurrent_total_time_: TimedHistogram,
    pub turbofan_osr_prepare_: TimedHistogram,
    pub turbofan_osr_execute_: TimedHistogram,
    pub turbofan_osr_finalize_: TimedHistogram,
    pub turbofan_osr_total_time_: TimedHistogram,
    pub wasm_compile_asm_module_time_: TimedHistogram,
    pub wasm_compile_wasm_module_time_: TimedHistogram,
    pub wasm_async_compile_wasm_module_time_: TimedHistogram,
    pub wasm_streaming_compile_wasm_module_time_: TimedHistogram,
    pub wasm_streaming_finish_wasm_module_time_: TimedHistogram,
    pub wasm_compile_asm_function_time_: TimedHistogram,
    pub wasm_compile_wasm_function_time_: TimedHistogram,
    pub wasm_compile_huge_function_time_: TimedHistogram,
    pub wasm_instantiate_wasm_module_time_: TimedHistogram,
    pub wasm_instantiate_asm_module_time_: TimedHistogram,
    pub wasm_lazy_compile_time_: TimedHistogram,
    pub compile_script_with_produce_cache_: TimedHistogram,
    pub compile_script_with_isolate_cache_hit_: TimedHistogram,
    pub compile_script_with_consume_cache_: TimedHistogram,
    pub compile_script_consume_failed_: TimedHistogram,
    pub compile_script_no_cache_other_: TimedHistogram,
    pub compile_script_no_cache_because_inline_script_: TimedHistogram,
    pub compile_script_no_cache_because_script_too_small_: TimedHistogram,
    pub compile_script_no_cache_because_cache_too_cold_: TimedHistogram,
    pub compile_script_streaming_finalization_: TimedHistogram,
    pub compile_script_on_background_: TimedHistogram,
    pub compile_script_on_background_module_: TimedHistogram,
    pub compile_script_on_background_classic_: TimedHistogram,
    pub compile_function_on_background_: TimedHistogram,
    pub deserialize_script_on_background_: TimedHistogram,
    pub deserialize_script_on_background_module_: TimedHistogram,
    pub deserialize_script_on_background_classic_: TimedHistogram,
    pub compile_lazy_: AggregatableHistogramTimer,
    pub external_fragmentation_total_: PercentageHistogram,
    pub heap_sample_total_committed_: LegacyMemoryHistogram,
    pub heap_sample_total_used_: LegacyMemoryHistogram,
    pub global_handles_: StatsCounter,
    pub alive_after_last_gc_: StatsCounter,
    pub compilation_cache_hits_: StatsCounter,
    pub compilation_cache_misses_: StatsCounter,
    pub compilation_cache_partial_hits_: StatsCounter,
    pub deopts_: StatsCounter,
    pub utility_deopts_: StatsCounter,
    pub objs_since_last_young_: StatsCounter,
    pub objs_since_last_full_: StatsCounter,
    pub gc_compactor_caused_by_request_: StatsCounter,
    pub gc_compactor_caused_by_promoted_data_: StatsCounter,
    pub gc_compactor_caused_by_oldspace_exhaustion_: StatsCounter,
    pub enum_cache_hits_: StatsCounter,
    pub enum_cache_misses_: StatsCounter,
    pub maps_created_: StatsCounter,
    pub megamorphic_stub_cache_updates_: StatsCounter,
    pub regexp_entry_runtime_: StatsCounter,
    pub stack_interrupts_: StatsCounter,
    pub new_space_bytes_available_: StatsCounter,
    pub new_space_bytes_committed_: StatsCounter,
    pub new_space_bytes_used_: StatsCounter,
    pub old_space_bytes_available_: StatsCounter,
    pub old_space_bytes_committed_: StatsCounter,
    pub old_space_bytes_used_: StatsCounter,
    pub code_space_bytes_available_: StatsCounter,
    pub code_space_bytes_committed_: StatsCounter,
    pub code_space_bytes_used_: StatsCounter,
    pub map_space_bytes_available_: StatsCounter,
    pub map_space_bytes_committed_: StatsCounter,
    pub map_space_bytes_used_: StatsCounter,
    pub lo_space_bytes_available_: StatsCounter,
    pub lo_space_bytes_committed_: StatsCounter,
    pub lo_space_bytes_used_: StatsCounter,
    pub wasm_generated_code_size_: StatsCounter,
    pub wasm_reloc_size_: StatsCounter,
    pub wasm_deopt_data_size_: StatsCounter,
    pub wasm_lazily_compiled_functions_: StatsCounter,
    pub wasm_compiled_export_wrapper_: StatsCounter,
    pub write_barriers_: StatsCounter,
    pub regexp_entry_native_: StatsCounter,
    pub megamorphic_stub_cache_probes_: StatsCounter,
    pub megamorphic_stub_cache_misses_: StatsCounter,
    pub number_string_cache_smi_probes_: StatsCounter,
    pub number_string_cache_smi_misses_: StatsCounter,
    pub number_string_cache_double_probes_: StatsCounter,
    pub number_string_cache_double_misses_: StatsCounter,
    pub isolate_: *mut Isolate,
    pub stats_table_: StatsTable,
}

impl Counters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LegacyMemoryHistogram::dtor(&raw mut (*this).heap_sample_total_used_);
        LegacyMemoryHistogram::dtor(&raw mut (*this).heap_sample_total_committed_);
        PercentageHistogram::dtor(&raw mut (*this).external_fragmentation_total_);
        AggregatableHistogramTimer::dtor(&raw mut (*this).compile_lazy_);
        TimedHistogram::dtor(&raw mut (*this).deserialize_script_on_background_classic_);
        TimedHistogram::dtor(&raw mut (*this).deserialize_script_on_background_module_);
        TimedHistogram::dtor(&raw mut (*this).deserialize_script_on_background_);
        TimedHistogram::dtor(&raw mut (*this).compile_function_on_background_);
        TimedHistogram::dtor(&raw mut (*this).compile_script_on_background_classic_);
        TimedHistogram::dtor(&raw mut (*this).compile_script_on_background_module_);
        TimedHistogram::dtor(&raw mut (*this).compile_script_on_background_);
        TimedHistogram::dtor(&raw mut (*this).compile_script_streaming_finalization_);
        TimedHistogram::dtor(&raw mut (*this).compile_script_no_cache_because_cache_too_cold_);
        TimedHistogram::dtor(&raw mut (*this).compile_script_no_cache_because_script_too_small_);
        TimedHistogram::dtor(&raw mut (*this).compile_script_no_cache_because_inline_script_);
        TimedHistogram::dtor(&raw mut (*this).compile_script_no_cache_other_);
        TimedHistogram::dtor(&raw mut (*this).compile_script_consume_failed_);
        TimedHistogram::dtor(&raw mut (*this).compile_script_with_consume_cache_);
        TimedHistogram::dtor(&raw mut (*this).compile_script_with_isolate_cache_hit_);
        TimedHistogram::dtor(&raw mut (*this).compile_script_with_produce_cache_);
        TimedHistogram::dtor(&raw mut (*this).wasm_lazy_compile_time_);
        TimedHistogram::dtor(&raw mut (*this).wasm_instantiate_asm_module_time_);
        TimedHistogram::dtor(&raw mut (*this).wasm_instantiate_wasm_module_time_);
        TimedHistogram::dtor(&raw mut (*this).wasm_compile_huge_function_time_);
        TimedHistogram::dtor(&raw mut (*this).wasm_compile_wasm_function_time_);
        TimedHistogram::dtor(&raw mut (*this).wasm_compile_asm_function_time_);
        TimedHistogram::dtor(&raw mut (*this).wasm_streaming_finish_wasm_module_time_);
        TimedHistogram::dtor(&raw mut (*this).wasm_streaming_compile_wasm_module_time_);
        TimedHistogram::dtor(&raw mut (*this).wasm_async_compile_wasm_module_time_);
        TimedHistogram::dtor(&raw mut (*this).wasm_compile_wasm_module_time_);
        TimedHistogram::dtor(&raw mut (*this).wasm_compile_asm_module_time_);
        TimedHistogram::dtor(&raw mut (*this).turbofan_osr_total_time_);
        TimedHistogram::dtor(&raw mut (*this).turbofan_osr_finalize_);
        TimedHistogram::dtor(&raw mut (*this).turbofan_osr_execute_);
        TimedHistogram::dtor(&raw mut (*this).turbofan_osr_prepare_);
        TimedHistogram::dtor(&raw mut (*this).turbofan_optimize_concurrent_total_time_);
        TimedHistogram::dtor(&raw mut (*this).turbofan_optimize_non_concurrent_total_time_);
        TimedHistogram::dtor(&raw mut (*this).turbofan_optimize_total_time_);
        TimedHistogram::dtor(&raw mut (*this).turbofan_optimize_total_background_);
        TimedHistogram::dtor(&raw mut (*this).turbofan_optimize_total_foreground_);
        TimedHistogram::dtor(&raw mut (*this).turbofan_optimize_finalize_);
        TimedHistogram::dtor(&raw mut (*this).turbofan_optimize_execute_);
        TimedHistogram::dtor(&raw mut (*this).turbofan_optimize_prepare_);
        TimedHistogram::dtor(&raw mut (*this).maglev_optimize_total_time_);
        TimedHistogram::dtor(&raw mut (*this).maglev_optimize_finalize_);
        TimedHistogram::dtor(&raw mut (*this).maglev_optimize_execute_);
        TimedHistogram::dtor(&raw mut (*this).maglev_optimize_prepare_);
        TimedHistogram::dtor(&raw mut (*this).gc_time_to_collection_on_background_);
        TimedHistogram::dtor(&raw mut (*this).gc_time_to_safepoint_);
        TimedHistogram::dtor(&raw mut (*this).gc_time_to_global_safepoint_);
        TimedHistogram::dtor(&raw mut (*this).measure_memory_delay_ms_);
        TimedHistogram::dtor(&raw mut (*this).gc_finalize_non_incremental_memory_measure_background_);
        TimedHistogram::dtor(&raw mut (*this).gc_finalize_non_incremental_memory_measure_foreground_);
        TimedHistogram::dtor(&raw mut (*this).gc_finalize_non_incremental_memory_measure_);
        TimedHistogram::dtor(&raw mut (*this).gc_finalize_non_incremental_memory_reducing_background_);
        TimedHistogram::dtor(&raw mut (*this).gc_finalize_non_incremental_memory_reducing_foreground_);
        TimedHistogram::dtor(&raw mut (*this).gc_finalize_non_incremental_memory_reducing_);
        TimedHistogram::dtor(&raw mut (*this).gc_finalize_non_incremental_regular_background_);
        TimedHistogram::dtor(&raw mut (*this).gc_finalize_non_incremental_regular_foreground_);
        TimedHistogram::dtor(&raw mut (*this).gc_finalize_non_incremental_regular_);
        TimedHistogram::dtor(&raw mut (*this).gc_finalize_incremental_memory_measure_background_);
        TimedHistogram::dtor(&raw mut (*this).gc_finalize_incremental_memory_measure_foreground_);
        TimedHistogram::dtor(&raw mut (*this).gc_finalize_incremental_memory_measure_);
        TimedHistogram::dtor(&raw mut (*this).gc_finalize_incremental_memory_reducing_background_);
        TimedHistogram::dtor(&raw mut (*this).gc_finalize_incremental_memory_reducing_foreground_);
        TimedHistogram::dtor(&raw mut (*this).gc_finalize_incremental_memory_reducing_);
        TimedHistogram::dtor(&raw mut (*this).gc_finalize_incremental_regular_background_);
        TimedHistogram::dtor(&raw mut (*this).gc_finalize_incremental_regular_foreground_);
        TimedHistogram::dtor(&raw mut (*this).gc_finalize_incremental_regular_);
        NestedTimedHistogram::dtor(&raw mut (*this).execute_);
        NestedTimedHistogram::dtor(&raw mut (*this).compile_script_main_thread_classic_);
        NestedTimedHistogram::dtor(&raw mut (*this).compile_script_main_thread_module_);
        NestedTimedHistogram::dtor(&raw mut (*this).compile_script_main_thread_);
        NestedTimedHistogram::dtor(&raw mut (*this).compile_script_classic_);
        NestedTimedHistogram::dtor(&raw mut (*this).compile_script_module_);
        NestedTimedHistogram::dtor(&raw mut (*this).compile_script_);
        NestedTimedHistogram::dtor(&raw mut (*this).snapshot_deserialize_context_);
        NestedTimedHistogram::dtor(&raw mut (*this).snapshot_deserialize_isolate_);
        NestedTimedHistogram::dtor(&raw mut (*this).snapshot_deserialize_rospace_);
        NestedTimedHistogram::dtor(&raw mut (*this).snapshot_decompress_);
        NestedTimedHistogram::dtor(&raw mut (*this).compile_deserialize_main_thread_classic_);
        NestedTimedHistogram::dtor(&raw mut (*this).compile_deserialize_main_thread_module_);
        NestedTimedHistogram::dtor(&raw mut (*this).compile_deserialize_main_thread_);
        NestedTimedHistogram::dtor(&raw mut (*this).compile_deserialize_classic_);
        NestedTimedHistogram::dtor(&raw mut (*this).compile_deserialize_module_);
        NestedTimedHistogram::dtor(&raw mut (*this).compile_deserialize_);
        NestedTimedHistogram::dtor(&raw mut (*this).compile_serialize_);
        NestedTimedHistogram::dtor(&raw mut (*this).compile_eval_);
        NestedTimedHistogram::dtor(&raw mut (*this).compile_);
        NestedTimedHistogram::dtor(&raw mut (*this).collect_source_positions_);
        NestedTimedHistogram::dtor(&raw mut (*this).gc_low_memory_notification_);
        NestedTimedHistogram::dtor(&raw mut (*this).gc_minor_incremental_marking_start_);
        NestedTimedHistogram::dtor(&raw mut (*this).gc_incremental_marking_start_);
        NestedTimedHistogram::dtor(&raw mut (*this).gc_incremental_marking_);
        Histogram::dtor(&raw mut (*this).esm_import_graph_depth_);
        Histogram::dtor(&raw mut (*this).esm_modules_per_page_);
        Histogram::dtor(&raw mut (*this).wasm_compilation_method_);
        Histogram::dtor(&raw mut (*this).external_pointer_table_compaction_outcome_);
        Histogram::dtor(&raw mut (*this).js_dispatch_table_entries_count_);
        Histogram::dtor(&raw mut (*this).cppheap_pointers_count_);
        Histogram::dtor(&raw mut (*this).trusted_pointers_count_);
        Histogram::dtor(&raw mut (*this).external_pointers_count_);
        Histogram::dtor(&raw mut (*this).wasm_cache_count_);
        Histogram::dtor(&raw mut (*this).regexp_backtracks_);
        Histogram::dtor(&raw mut (*this).turbofan_ticks_);
        Histogram::dtor(&raw mut (*this).wasm_avx2_support_);
        Histogram::dtor(&raw mut (*this).wasm_memory_protection_keys_support_);
        Histogram::dtor(&raw mut (*this).liftoff_bailout_reasons_);
        Histogram::dtor(&raw mut (*this).wasm_modules_per_engine_);
        Histogram::dtor(&raw mut (*this).wasm_modules_per_isolate_);
        Histogram::dtor(&raw mut (*this).wasm_revec_conversion_percent_);
        Histogram::dtor(&raw mut (*this).wasm_deopts_per_function_);
        Histogram::dtor(&raw mut (*this).wasm_deopts_executed_);
        Histogram::dtor(&raw mut (*this).wasm_module_num_code_spaces_);
        Histogram::dtor(&raw mut (*this).wasm_module_num_triggered_code_gcs_);
        Histogram::dtor(&raw mut (*this).wasm_module_freed_code_size_percent_);
        Histogram::dtor(&raw mut (*this).wasm_engine_metadata_size_kb_);
        Histogram::dtor(&raw mut (*this).wasm_module_metadata_size_kb_);
        Histogram::dtor(&raw mut (*this).wasm_module_code_size_kb_);
        Histogram::dtor(&raw mut (*this).wasm_module_code_size_mb_);
        Histogram::dtor(&raw mut (*this).wasm_memory_allocation_result_);
        Histogram::dtor(&raw mut (*this).compile_script_cache_behaviour_);
        Histogram::dtor(&raw mut (*this).asm_module_size_bytes_);
        Histogram::dtor(&raw mut (*this).wasm_compile_huge_function_peak_memory_bytes_);
        Histogram::dtor(&raw mut (*this).wasm_wasm_module_size_bytes_);
        Histogram::dtor(&raw mut (*this).wasm_wasm_huge_function_size_bytes_);
        Histogram::dtor(&raw mut (*this).array_buffer_new_size_failures_);
        Histogram::dtor(&raw mut (*this).array_buffer_big_allocations_);
        Histogram::dtor(&raw mut (*this).wasm_functions_per_wasm_module_);
        Histogram::dtor(&raw mut (*this).wasm_functions_per_asm_module_);
        Histogram::dtor(&raw mut (*this).gc_scavenger_scavenge_roots_);
        Histogram::dtor(&raw mut (*this).gc_scavenger_scavenge_main_);
        Histogram::dtor(&raw mut (*this).gc_finalize_sweep_);
        Histogram::dtor(&raw mut (*this).gc_finalize_prologue_);
        Histogram::dtor(&raw mut (*this).gc_finalize_mark_);
        Histogram::dtor(&raw mut (*this).gc_finalize_finish_);
        Histogram::dtor(&raw mut (*this).gc_finalize_evacuate_);
        Histogram::dtor(&raw mut (*this).gc_finalize_epilogue_);
        Histogram::dtor(&raw mut (*this).gc_finalize_clear_);
        Histogram::dtor(&raw mut (*this).mark_compact_reason_);
        Histogram::dtor(&raw mut (*this).incremental_marking_sum_);
        Histogram::dtor(&raw mut (*this).incremental_marking_reason_);
        Histogram::dtor(&raw mut (*this).code_cache_reject_reason_);
        enable_shared_from_this::<Self>::dtor(this as *mut enable_shared_from_this<Self>);
    }

    /// Register an application-defined function to add a sample
    /// to a histogram. Will be used in all subsequent sample additions.
    /// Note: Must be called on the main thread.
    #[inline]
    pub unsafe fn SetAddHistogramSampleFunction(this: *mut Self, f: Option<unsafe fn(*mut rt::c_void, i32)>) {
        StatsTable::SetAddHistogramSampleFunction(&raw mut (*this).stats_table_, f);
    }

    #[inline]
    pub unsafe fn array_buffer_big_allocations(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).array_buffer_big_allocations_, true);
        &raw mut (*this).array_buffer_big_allocations_
    }

    #[inline]
    pub unsafe fn array_buffer_new_size_failures(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).array_buffer_new_size_failures_, true);
        &raw mut (*this).array_buffer_new_size_failures_
    }

    #[inline]
    pub unsafe fn code_cache_reject_reason(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).code_cache_reject_reason_, true);
        &raw mut (*this).code_cache_reject_reason_
    }

    #[inline]
    pub unsafe fn compile_script_cache_behaviour(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_script_cache_behaviour_, true);
        &raw mut (*this).compile_script_cache_behaviour_
    }

    #[inline]
    pub unsafe fn cppheap_pointers_count(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).cppheap_pointers_count_, true);
        &raw mut (*this).cppheap_pointers_count_
    }

    #[inline]
    pub unsafe fn esm_import_graph_depth(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).esm_import_graph_depth_, true);
        &raw mut (*this).esm_import_graph_depth_
    }

    #[inline]
    pub unsafe fn esm_modules_per_page(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).esm_modules_per_page_, true);
        &raw mut (*this).esm_modules_per_page_
    }

    #[inline]
    pub unsafe fn external_pointer_table_compaction_outcome(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).external_pointer_table_compaction_outcome_, true);
        &raw mut (*this).external_pointer_table_compaction_outcome_
    }

    #[inline]
    pub unsafe fn external_pointers_count(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).external_pointers_count_, true);
        &raw mut (*this).external_pointers_count_
    }

    #[inline]
    pub unsafe fn gc_finalize_clear(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_clear_, true);
        &raw mut (*this).gc_finalize_clear_
    }

    #[inline]
    pub unsafe fn gc_finalize_epilogue(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_epilogue_, true);
        &raw mut (*this).gc_finalize_epilogue_
    }

    #[inline]
    pub unsafe fn gc_finalize_evacuate(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_evacuate_, true);
        &raw mut (*this).gc_finalize_evacuate_
    }

    #[inline]
    pub unsafe fn gc_finalize_finish(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_finish_, true);
        &raw mut (*this).gc_finalize_finish_
    }

    #[inline]
    pub unsafe fn gc_finalize_mark(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_mark_, true);
        &raw mut (*this).gc_finalize_mark_
    }

    #[inline]
    pub unsafe fn gc_finalize_prologue(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_prologue_, true);
        &raw mut (*this).gc_finalize_prologue_
    }

    #[inline]
    pub unsafe fn gc_finalize_sweep(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_sweep_, true);
        &raw mut (*this).gc_finalize_sweep_
    }

    #[inline]
    pub unsafe fn gc_scavenger_scavenge_main(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_scavenger_scavenge_main_, true);
        &raw mut (*this).gc_scavenger_scavenge_main_
    }

    #[inline]
    pub unsafe fn gc_scavenger_scavenge_roots(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_scavenger_scavenge_roots_, true);
        &raw mut (*this).gc_scavenger_scavenge_roots_
    }

    #[inline]
    pub unsafe fn incremental_marking_reason(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).incremental_marking_reason_, true);
        &raw mut (*this).incremental_marking_reason_
    }

    #[inline]
    pub unsafe fn incremental_marking_sum(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).incremental_marking_sum_, true);
        &raw mut (*this).incremental_marking_sum_
    }

    #[inline]
    pub unsafe fn js_dispatch_table_entries_count(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).js_dispatch_table_entries_count_, true);
        &raw mut (*this).js_dispatch_table_entries_count_
    }

    #[inline]
    pub unsafe fn liftoff_bailout_reasons(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).liftoff_bailout_reasons_, true);
        &raw mut (*this).liftoff_bailout_reasons_
    }

    #[inline]
    pub unsafe fn mark_compact_reason(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).mark_compact_reason_, true);
        &raw mut (*this).mark_compact_reason_
    }

    #[inline]
    pub unsafe fn regexp_backtracks(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).regexp_backtracks_, true);
        &raw mut (*this).regexp_backtracks_
    }

    #[inline]
    pub unsafe fn trusted_pointers_count(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).trusted_pointers_count_, true);
        &raw mut (*this).trusted_pointers_count_
    }

    #[inline]
    pub unsafe fn turbofan_ticks(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).turbofan_ticks_, true);
        &raw mut (*this).turbofan_ticks_
    }

    #[inline]
    pub unsafe fn wasm_avx2_support(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_avx2_support_, true);
        &raw mut (*this).wasm_avx2_support_
    }

    #[inline]
    pub unsafe fn wasm_cache_count(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_cache_count_, true);
        &raw mut (*this).wasm_cache_count_
    }

    #[inline]
    pub unsafe fn wasm_compilation_method(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_compilation_method_, true);
        &raw mut (*this).wasm_compilation_method_
    }

    #[inline]
    pub unsafe fn wasm_compile_huge_function_peak_memory_bytes(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_compile_huge_function_peak_memory_bytes_, true);
        &raw mut (*this).wasm_compile_huge_function_peak_memory_bytes_
    }

    #[inline]
    pub unsafe fn wasm_deopts_executed(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_deopts_executed_, true);
        &raw mut (*this).wasm_deopts_executed_
    }

    #[inline]
    pub unsafe fn wasm_deopts_per_function(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_deopts_per_function_, true);
        &raw mut (*this).wasm_deopts_per_function_
    }

    #[inline]
    pub unsafe fn wasm_engine_metadata_size_kb(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_engine_metadata_size_kb_, true);
        &raw mut (*this).wasm_engine_metadata_size_kb_
    }

    #[inline]
    pub unsafe fn wasm_functions_per_wasm_module(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_functions_per_wasm_module_, true);
        &raw mut (*this).wasm_functions_per_wasm_module_
    }

    #[inline]
    pub unsafe fn wasm_memory_allocation_result(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_memory_allocation_result_, true);
        &raw mut (*this).wasm_memory_allocation_result_
    }

    #[inline]
    pub unsafe fn wasm_memory_protection_keys_support(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_memory_protection_keys_support_, true);
        &raw mut (*this).wasm_memory_protection_keys_support_
    }

    #[inline]
    pub unsafe fn wasm_module_code_size_kb(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_module_code_size_kb_, true);
        &raw mut (*this).wasm_module_code_size_kb_
    }

    #[inline]
    pub unsafe fn wasm_module_code_size_mb(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_module_code_size_mb_, true);
        &raw mut (*this).wasm_module_code_size_mb_
    }

    #[inline]
    pub unsafe fn wasm_module_freed_code_size_percent(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_module_freed_code_size_percent_, true);
        &raw mut (*this).wasm_module_freed_code_size_percent_
    }

    #[inline]
    pub unsafe fn wasm_module_metadata_size_kb(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_module_metadata_size_kb_, true);
        &raw mut (*this).wasm_module_metadata_size_kb_
    }

    #[inline]
    pub unsafe fn wasm_module_num_code_spaces(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_module_num_code_spaces_, true);
        &raw mut (*this).wasm_module_num_code_spaces_
    }

    #[inline]
    pub unsafe fn wasm_module_num_triggered_code_gcs(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_module_num_triggered_code_gcs_, true);
        &raw mut (*this).wasm_module_num_triggered_code_gcs_
    }

    #[inline]
    pub unsafe fn wasm_modules_per_engine(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_modules_per_engine_, true);
        &raw mut (*this).wasm_modules_per_engine_
    }

    #[inline]
    pub unsafe fn wasm_modules_per_isolate(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_modules_per_isolate_, true);
        &raw mut (*this).wasm_modules_per_isolate_
    }

    #[inline]
    pub unsafe fn wasm_revec_conversion_percent(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_revec_conversion_percent_, true);
        &raw mut (*this).wasm_revec_conversion_percent_
    }

    #[inline]
    pub unsafe fn wasm_wasm_huge_function_size_bytes(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_wasm_huge_function_size_bytes_, true);
        &raw mut (*this).wasm_wasm_huge_function_size_bytes_
    }

    #[inline]
    pub unsafe fn wasm_wasm_module_size_bytes(this: *mut Self) -> *mut Histogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_wasm_module_size_bytes_, true);
        &raw mut (*this).wasm_wasm_module_size_bytes_
    }

    #[inline]
    pub unsafe fn collect_source_positions(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).collect_source_positions_.base.base, true);
        &raw mut (*this).collect_source_positions_
    }

    #[inline]
    pub unsafe fn compile(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_.base.base, true);
        &raw mut (*this).compile_
    }

    #[inline]
    pub unsafe fn compile_deserialize(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_deserialize_.base.base, true);
        &raw mut (*this).compile_deserialize_
    }

    #[inline]
    pub unsafe fn compile_deserialize_classic(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_deserialize_classic_.base.base, true);
        &raw mut (*this).compile_deserialize_classic_
    }

    #[inline]
    pub unsafe fn compile_deserialize_main_thread(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_deserialize_main_thread_.base.base, true);
        &raw mut (*this).compile_deserialize_main_thread_
    }

    #[inline]
    pub unsafe fn compile_deserialize_main_thread_classic(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_deserialize_main_thread_classic_.base.base, true);
        &raw mut (*this).compile_deserialize_main_thread_classic_
    }

    #[inline]
    pub unsafe fn compile_deserialize_main_thread_module(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_deserialize_main_thread_module_.base.base, true);
        &raw mut (*this).compile_deserialize_main_thread_module_
    }

    #[inline]
    pub unsafe fn compile_deserialize_module(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_deserialize_module_.base.base, true);
        &raw mut (*this).compile_deserialize_module_
    }

    #[inline]
    pub unsafe fn compile_eval(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_eval_.base.base, true);
        &raw mut (*this).compile_eval_
    }

    #[inline]
    pub unsafe fn compile_script(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_script_.base.base, true);
        &raw mut (*this).compile_script_
    }

    #[inline]
    pub unsafe fn compile_script_classic(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_script_classic_.base.base, true);
        &raw mut (*this).compile_script_classic_
    }

    #[inline]
    pub unsafe fn compile_script_main_thread(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_script_main_thread_.base.base, true);
        &raw mut (*this).compile_script_main_thread_
    }

    #[inline]
    pub unsafe fn compile_script_main_thread_classic(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_script_main_thread_classic_.base.base, true);
        &raw mut (*this).compile_script_main_thread_classic_
    }

    #[inline]
    pub unsafe fn compile_script_main_thread_module(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_script_main_thread_module_.base.base, true);
        &raw mut (*this).compile_script_main_thread_module_
    }

    #[inline]
    pub unsafe fn compile_script_module(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_script_module_.base.base, true);
        &raw mut (*this).compile_script_module_
    }

    #[inline]
    pub unsafe fn compile_serialize(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_serialize_.base.base, true);
        &raw mut (*this).compile_serialize_
    }

    #[inline]
    pub unsafe fn gc_incremental_marking(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_incremental_marking_.base.base, true);
        &raw mut (*this).gc_incremental_marking_
    }

    #[inline]
    pub unsafe fn gc_incremental_marking_start(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_incremental_marking_start_.base.base, true);
        &raw mut (*this).gc_incremental_marking_start_
    }

    #[inline]
    pub unsafe fn gc_low_memory_notification(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_low_memory_notification_.base.base, true);
        &raw mut (*this).gc_low_memory_notification_
    }

    #[inline]
    pub unsafe fn gc_minor_incremental_marking_start(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_minor_incremental_marking_start_.base.base, true);
        &raw mut (*this).gc_minor_incremental_marking_start_
    }

    #[inline]
    pub unsafe fn snapshot_deserialize_context(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).snapshot_deserialize_context_.base.base, true);
        &raw mut (*this).snapshot_deserialize_context_
    }

    #[inline]
    pub unsafe fn snapshot_deserialize_isolate(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).snapshot_deserialize_isolate_.base.base, true);
        &raw mut (*this).snapshot_deserialize_isolate_
    }

    #[inline]
    pub unsafe fn snapshot_deserialize_rospace(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).snapshot_deserialize_rospace_.base.base, true);
        &raw mut (*this).snapshot_deserialize_rospace_
    }

    #[inline]
    pub unsafe fn execute(this: *mut Self) -> *mut NestedTimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).execute_.base.base, (*v8_flags.p()).slow_histograms.to_bool());
        &raw mut (*this).execute_
    }

    #[inline]
    pub unsafe fn compile_function_on_background(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_function_on_background_.base, true);
        &raw mut (*this).compile_function_on_background_
    }

    #[inline]
    pub unsafe fn compile_script_consume_failed(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_script_consume_failed_.base, true);
        &raw mut (*this).compile_script_consume_failed_
    }

    #[inline]
    pub unsafe fn compile_script_no_cache_because_cache_too_cold(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_script_no_cache_because_cache_too_cold_.base, true);
        &raw mut (*this).compile_script_no_cache_because_cache_too_cold_
    }

    #[inline]
    pub unsafe fn compile_script_no_cache_because_inline_script(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_script_no_cache_because_inline_script_.base, true);
        &raw mut (*this).compile_script_no_cache_because_inline_script_
    }

    #[inline]
    pub unsafe fn compile_script_no_cache_because_script_too_small(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_script_no_cache_because_script_too_small_.base, true);
        &raw mut (*this).compile_script_no_cache_because_script_too_small_
    }

    #[inline]
    pub unsafe fn compile_script_no_cache_other(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_script_no_cache_other_.base, true);
        &raw mut (*this).compile_script_no_cache_other_
    }

    #[inline]
    pub unsafe fn compile_script_on_background(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_script_on_background_.base, true);
        &raw mut (*this).compile_script_on_background_
    }

    #[inline]
    pub unsafe fn compile_script_on_background_classic(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_script_on_background_classic_.base, true);
        &raw mut (*this).compile_script_on_background_classic_
    }

    #[inline]
    pub unsafe fn compile_script_on_background_module(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_script_on_background_module_.base, true);
        &raw mut (*this).compile_script_on_background_module_
    }

    #[inline]
    pub unsafe fn compile_script_streaming_finalization(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_script_streaming_finalization_.base, true);
        &raw mut (*this).compile_script_streaming_finalization_
    }

    #[inline]
    pub unsafe fn compile_script_with_consume_cache(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_script_with_consume_cache_.base, true);
        &raw mut (*this).compile_script_with_consume_cache_
    }

    #[inline]
    pub unsafe fn compile_script_with_isolate_cache_hit(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_script_with_isolate_cache_hit_.base, true);
        &raw mut (*this).compile_script_with_isolate_cache_hit_
    }

    #[inline]
    pub unsafe fn compile_script_with_produce_cache(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).compile_script_with_produce_cache_.base, true);
        &raw mut (*this).compile_script_with_produce_cache_
    }

    #[inline]
    pub unsafe fn deserialize_script_on_background(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).deserialize_script_on_background_.base, true);
        &raw mut (*this).deserialize_script_on_background_
    }

    #[inline]
    pub unsafe fn deserialize_script_on_background_classic(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).deserialize_script_on_background_classic_.base, true);
        &raw mut (*this).deserialize_script_on_background_classic_
    }

    #[inline]
    pub unsafe fn deserialize_script_on_background_module(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).deserialize_script_on_background_module_.base, true);
        &raw mut (*this).deserialize_script_on_background_module_
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_memory_measure(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_incremental_memory_measure_.base, true);
        &raw mut (*this).gc_finalize_incremental_memory_measure_
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_memory_measure_background(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_incremental_memory_measure_background_.base, true);
        &raw mut (*this).gc_finalize_incremental_memory_measure_background_
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_memory_measure_foreground(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_incremental_memory_measure_foreground_.base, true);
        &raw mut (*this).gc_finalize_incremental_memory_measure_foreground_
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_memory_reducing(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_incremental_memory_reducing_.base, true);
        &raw mut (*this).gc_finalize_incremental_memory_reducing_
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_memory_reducing_background(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_incremental_memory_reducing_background_.base, true);
        &raw mut (*this).gc_finalize_incremental_memory_reducing_background_
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_memory_reducing_foreground(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_incremental_memory_reducing_foreground_.base, true);
        &raw mut (*this).gc_finalize_incremental_memory_reducing_foreground_
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_regular(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_incremental_regular_.base, true);
        &raw mut (*this).gc_finalize_incremental_regular_
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_regular_background(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_incremental_regular_background_.base, true);
        &raw mut (*this).gc_finalize_incremental_regular_background_
    }

    #[inline]
    pub unsafe fn gc_finalize_incremental_regular_foreground(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_incremental_regular_foreground_.base, true);
        &raw mut (*this).gc_finalize_incremental_regular_foreground_
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_memory_measure(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_non_incremental_memory_measure_.base, true);
        &raw mut (*this).gc_finalize_non_incremental_memory_measure_
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_memory_measure_background(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_non_incremental_memory_measure_background_.base, true);
        &raw mut (*this).gc_finalize_non_incremental_memory_measure_background_
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_memory_measure_foreground(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_non_incremental_memory_measure_foreground_.base, true);
        &raw mut (*this).gc_finalize_non_incremental_memory_measure_foreground_
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_memory_reducing(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_non_incremental_memory_reducing_.base, true);
        &raw mut (*this).gc_finalize_non_incremental_memory_reducing_
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_memory_reducing_background(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_non_incremental_memory_reducing_background_.base, true);
        &raw mut (*this).gc_finalize_non_incremental_memory_reducing_background_
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_memory_reducing_foreground(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_non_incremental_memory_reducing_foreground_.base, true);
        &raw mut (*this).gc_finalize_non_incremental_memory_reducing_foreground_
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_regular(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_non_incremental_regular_.base, true);
        &raw mut (*this).gc_finalize_non_incremental_regular_
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_regular_background(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_non_incremental_regular_background_.base, true);
        &raw mut (*this).gc_finalize_non_incremental_regular_background_
    }

    #[inline]
    pub unsafe fn gc_finalize_non_incremental_regular_foreground(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_finalize_non_incremental_regular_foreground_.base, true);
        &raw mut (*this).gc_finalize_non_incremental_regular_foreground_
    }

    #[inline]
    pub unsafe fn gc_time_to_collection_on_background(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_time_to_collection_on_background_.base, true);
        &raw mut (*this).gc_time_to_collection_on_background_
    }

    #[inline]
    pub unsafe fn gc_time_to_global_safepoint(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_time_to_global_safepoint_.base, true);
        &raw mut (*this).gc_time_to_global_safepoint_
    }

    #[inline]
    pub unsafe fn gc_time_to_safepoint(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).gc_time_to_safepoint_.base, true);
        &raw mut (*this).gc_time_to_safepoint_
    }

    #[inline]
    pub unsafe fn maglev_optimize_execute(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).maglev_optimize_execute_.base, true);
        &raw mut (*this).maglev_optimize_execute_
    }

    #[inline]
    pub unsafe fn maglev_optimize_finalize(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).maglev_optimize_finalize_.base, true);
        &raw mut (*this).maglev_optimize_finalize_
    }

    #[inline]
    pub unsafe fn maglev_optimize_prepare(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).maglev_optimize_prepare_.base, true);
        &raw mut (*this).maglev_optimize_prepare_
    }

    #[inline]
    pub unsafe fn maglev_optimize_total_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).maglev_optimize_total_time_.base, true);
        &raw mut (*this).maglev_optimize_total_time_
    }

    #[inline]
    pub unsafe fn measure_memory_delay_ms(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).measure_memory_delay_ms_.base, true);
        &raw mut (*this).measure_memory_delay_ms_
    }

    #[inline]
    pub unsafe fn turbofan_optimize_concurrent_total_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).turbofan_optimize_concurrent_total_time_.base, true);
        &raw mut (*this).turbofan_optimize_concurrent_total_time_
    }

    #[inline]
    pub unsafe fn turbofan_optimize_execute(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).turbofan_optimize_execute_.base, true);
        &raw mut (*this).turbofan_optimize_execute_
    }

    #[inline]
    pub unsafe fn turbofan_optimize_finalize(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).turbofan_optimize_finalize_.base, true);
        &raw mut (*this).turbofan_optimize_finalize_
    }

    #[inline]
    pub unsafe fn turbofan_optimize_non_concurrent_total_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).turbofan_optimize_non_concurrent_total_time_.base, true);
        &raw mut (*this).turbofan_optimize_non_concurrent_total_time_
    }

    #[inline]
    pub unsafe fn turbofan_optimize_prepare(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).turbofan_optimize_prepare_.base, true);
        &raw mut (*this).turbofan_optimize_prepare_
    }

    #[inline]
    pub unsafe fn turbofan_optimize_total_background(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).turbofan_optimize_total_background_.base, true);
        &raw mut (*this).turbofan_optimize_total_background_
    }

    #[inline]
    pub unsafe fn turbofan_optimize_total_foreground(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).turbofan_optimize_total_foreground_.base, true);
        &raw mut (*this).turbofan_optimize_total_foreground_
    }

    #[inline]
    pub unsafe fn turbofan_optimize_total_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).turbofan_optimize_total_time_.base, true);
        &raw mut (*this).turbofan_optimize_total_time_
    }

    #[inline]
    pub unsafe fn turbofan_osr_execute(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).turbofan_osr_execute_.base, true);
        &raw mut (*this).turbofan_osr_execute_
    }

    #[inline]
    pub unsafe fn turbofan_osr_finalize(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).turbofan_osr_finalize_.base, true);
        &raw mut (*this).turbofan_osr_finalize_
    }

    #[inline]
    pub unsafe fn turbofan_osr_prepare(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).turbofan_osr_prepare_.base, true);
        &raw mut (*this).turbofan_osr_prepare_
    }

    #[inline]
    pub unsafe fn turbofan_osr_total_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).turbofan_osr_total_time_.base, true);
        &raw mut (*this).turbofan_osr_total_time_
    }

    #[inline]
    pub unsafe fn wasm_async_compile_wasm_module_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_async_compile_wasm_module_time_.base, true);
        &raw mut (*this).wasm_async_compile_wasm_module_time_
    }

    #[inline]
    pub unsafe fn wasm_compile_huge_function_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_compile_huge_function_time_.base, true);
        &raw mut (*this).wasm_compile_huge_function_time_
    }

    #[inline]
    pub unsafe fn wasm_compile_wasm_function_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_compile_wasm_function_time_.base, true);
        &raw mut (*this).wasm_compile_wasm_function_time_
    }

    #[inline]
    pub unsafe fn wasm_compile_wasm_module_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_compile_wasm_module_time_.base, true);
        &raw mut (*this).wasm_compile_wasm_module_time_
    }

    #[inline]
    pub unsafe fn wasm_instantiate_wasm_module_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_instantiate_wasm_module_time_.base, true);
        &raw mut (*this).wasm_instantiate_wasm_module_time_
    }

    #[inline]
    pub unsafe fn wasm_lazy_compile_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_lazy_compile_time_.base, true);
        &raw mut (*this).wasm_lazy_compile_time_
    }

    #[inline]
    pub unsafe fn wasm_streaming_compile_wasm_module_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_streaming_compile_wasm_module_time_.base, true);
        &raw mut (*this).wasm_streaming_compile_wasm_module_time_
    }

    #[inline]
    pub unsafe fn wasm_streaming_finish_wasm_module_time(this: *mut Self) -> *mut TimedHistogram {
        Histogram::EnsureCreated(&raw mut (*this).wasm_streaming_finish_wasm_module_time_.base, true);
        &raw mut (*this).wasm_streaming_finish_wasm_module_time_
    }

    #[inline]
    pub unsafe fn compile_lazy(this: *mut Self) -> *mut AggregatableHistogramTimer {
        Histogram::EnsureCreated(&raw mut (*this).compile_lazy_.base, true);
        &raw mut (*this).compile_lazy_
    }

    #[inline]
    pub unsafe fn external_fragmentation_total(this: *mut Self) -> *mut PercentageHistogram {
        Histogram::EnsureCreated(&raw mut (*this).external_fragmentation_total_.base, true);
        &raw mut (*this).external_fragmentation_total_
    }

    #[inline]
    pub unsafe fn heap_sample_total_committed(this: *mut Self) -> *mut LegacyMemoryHistogram {
        Histogram::EnsureCreated(&raw mut (*this).heap_sample_total_committed_.base, true);
        &raw mut (*this).heap_sample_total_committed_
    }

    #[inline]
    pub unsafe fn heap_sample_total_used(this: *mut Self) -> *mut LegacyMemoryHistogram {
        Histogram::EnsureCreated(&raw mut (*this).heap_sample_total_used_.base, true);
        &raw mut (*this).heap_sample_total_used_
    }

    #[inline]
    pub unsafe fn alive_after_last_gc(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).alive_after_last_gc_ }

    #[inline]
    pub unsafe fn code_space_bytes_available(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).code_space_bytes_available_
    }

    #[inline]
    pub unsafe fn code_space_bytes_committed(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).code_space_bytes_committed_
    }

    #[inline]
    pub unsafe fn code_space_bytes_used(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).code_space_bytes_used_
    }

    #[inline]
    pub unsafe fn compilation_cache_hits(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).compilation_cache_hits_
    }

    #[inline]
    pub unsafe fn compilation_cache_misses(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).compilation_cache_misses_
    }

    #[inline]
    pub unsafe fn compilation_cache_partial_hits(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).compilation_cache_partial_hits_
    }

    #[inline]
    pub unsafe fn deopts(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).deopts_ }

    #[inline]
    pub unsafe fn enum_cache_hits(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).enum_cache_hits_ }

    #[inline]
    pub unsafe fn enum_cache_misses(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).enum_cache_misses_ }

    #[inline]
    pub unsafe fn gc_compactor_caused_by_oldspace_exhaustion(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).gc_compactor_caused_by_oldspace_exhaustion_
    }

    #[inline]
    pub unsafe fn gc_compactor_caused_by_promoted_data(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).gc_compactor_caused_by_promoted_data_
    }

    #[inline]
    pub unsafe fn gc_compactor_caused_by_request(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).gc_compactor_caused_by_request_
    }

    #[inline]
    pub unsafe fn global_handles(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).global_handles_ }

    #[inline]
    pub unsafe fn lo_space_bytes_available(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).lo_space_bytes_available_
    }

    #[inline]
    pub unsafe fn lo_space_bytes_committed(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).lo_space_bytes_committed_
    }

    #[inline]
    pub unsafe fn lo_space_bytes_used(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).lo_space_bytes_used_ }

    #[inline]
    pub unsafe fn map_space_bytes_available(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).map_space_bytes_available_
    }

    #[inline]
    pub unsafe fn map_space_bytes_committed(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).map_space_bytes_committed_
    }

    #[inline]
    pub unsafe fn map_space_bytes_used(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).map_space_bytes_used_ }

    #[inline]
    pub unsafe fn maps_created(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).maps_created_ }

    #[inline]
    pub unsafe fn megamorphic_stub_cache_updates(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).megamorphic_stub_cache_updates_
    }

    #[inline]
    pub unsafe fn new_space_bytes_available(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).new_space_bytes_available_
    }

    #[inline]
    pub unsafe fn new_space_bytes_committed(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).new_space_bytes_committed_
    }

    #[inline]
    pub unsafe fn new_space_bytes_used(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).new_space_bytes_used_ }

    #[inline]
    pub unsafe fn objs_since_last_full(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).objs_since_last_full_ }

    #[inline]
    pub unsafe fn objs_since_last_young(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).objs_since_last_young_
    }

    #[inline]
    pub unsafe fn old_space_bytes_available(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).old_space_bytes_available_
    }

    #[inline]
    pub unsafe fn old_space_bytes_committed(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).old_space_bytes_committed_
    }

    #[inline]
    pub unsafe fn old_space_bytes_used(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).old_space_bytes_used_ }

    #[inline]
    pub unsafe fn regexp_entry_runtime(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).regexp_entry_runtime_ }

    #[inline]
    pub unsafe fn stack_interrupts(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).stack_interrupts_ }

    #[inline]
    pub unsafe fn utility_deopts(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).utility_deopts_ }

    #[inline]
    pub unsafe fn wasm_compiled_export_wrapper(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).wasm_compiled_export_wrapper_
    }

    #[inline]
    pub unsafe fn wasm_deopt_data_size(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).wasm_deopt_data_size_ }

    #[inline]
    pub unsafe fn wasm_generated_code_size(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).wasm_generated_code_size_
    }

    #[inline]
    pub unsafe fn wasm_lazily_compiled_functions(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).wasm_lazily_compiled_functions_
    }

    #[inline]
    pub unsafe fn wasm_reloc_size(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).wasm_reloc_size_ }

    #[inline]
    pub unsafe fn megamorphic_stub_cache_misses(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).megamorphic_stub_cache_misses_
    }

    #[inline]
    pub unsafe fn megamorphic_stub_cache_probes(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).megamorphic_stub_cache_probes_
    }

    #[inline]
    pub unsafe fn number_string_cache_double_misses(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).number_string_cache_double_misses_
    }

    #[inline]
    pub unsafe fn number_string_cache_double_probes(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).number_string_cache_double_probes_
    }

    #[inline]
    pub unsafe fn number_string_cache_smi_misses(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).number_string_cache_smi_misses_
    }

    #[inline]
    pub unsafe fn number_string_cache_smi_probes(this: *mut Self) -> *mut StatsCounter {
        &raw mut (*this).number_string_cache_smi_probes_
    }

    #[inline]
    pub unsafe fn regexp_entry_native(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).regexp_entry_native_ }

    #[inline]
    pub unsafe fn write_barriers(this: *mut Self) -> *mut StatsCounter { &raw mut (*this).write_barriers_ }

    #[inline]
    pub unsafe fn runtime_call_stats(this: *mut Self) -> *mut RuntimeCallStats {
        std::ptr::null_mut::<RuntimeCallStats>()
    }

    #[inline]
    pub unsafe fn worker_thread_runtime_call_stats(this: *mut Self) -> *mut WorkerThreadRuntimeCallStats {
        std::ptr::null_mut::<WorkerThreadRuntimeCallStats>()
    }

    #[inline]
    pub unsafe fn FindLocation(this: *mut Self, name: *const i8) -> *mut i32 {
        StatsTable::FindLocation(&raw mut (*this).stats_table_, name)
    }

    #[inline]
    pub unsafe fn CreateHistogram(
        this: *mut Self,
        name: *const i8,
        min: i32,
        max: i32,
        buckets: usize,
    ) -> *mut rt::c_void {
        StatsTable::CreateHistogram(&raw mut (*this).stats_table_, name, min, max, buckets)
    }

    #[inline]
    pub unsafe fn AddHistogramSample(this: *mut Self, histogram: *mut rt::c_void, sample: i32) {
        StatsTable::AddHistogramSample(&raw mut (*this).stats_table_, histogram, sample);
    }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountersVisitor_vtable {
    pub VisitHistograms: unsafe fn(*mut CountersVisitor),
    pub VisitStatsCounters: unsafe fn(*mut CountersVisitor),
    pub VisitHistogram: unsafe fn(*mut CountersVisitor, *mut Histogram, *const i8),
    pub VisitStatsCounter: unsafe fn(*mut CountersVisitor, *mut StatsCounter, *const i8),
    pub Visit: unsafe fn(*mut CountersVisitor, *mut Histogram, *const i8, i32, i32, i32),
    pub Visit_2: unsafe fn(*mut CountersVisitor, *mut TimedHistogram, *const i8, i32, TimedHistogramResolution),
    pub Visit_3: unsafe fn(*mut CountersVisitor, *mut NestedTimedHistogram, *const i8, i32, TimedHistogramResolution),
    pub Visit_4: unsafe fn(*mut CountersVisitor, *mut AggregatableHistogramTimer, *const i8),
    pub Visit_5: unsafe fn(*mut CountersVisitor, *mut PercentageHistogram, *const i8),
    pub Visit_6: unsafe fn(*mut CountersVisitor, *mut LegacyMemoryHistogram, *const i8),
    pub Visit_7: unsafe fn(*mut CountersVisitor, *mut StatsCounter, *const i8),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountersVisitor {
    pub vptr: *const rt::Table,
    pub counters_: *mut Counters,
}

pub static CountersVisitor_VTABLE: rt::Const<(rt::VTable<CountersVisitor_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CountersVisitor_vtable {
        VisitHistograms: CountersVisitor::VisitHistograms,
        VisitStatsCounters: CountersVisitor::VisitStatsCounters,
        VisitHistogram: CountersVisitor::VisitHistogram,
        VisitStatsCounter: CountersVisitor::VisitStatsCounter,
        Visit: CountersVisitor::Visit_Histogram_ptr,
        Visit_2: CountersVisitor::Visit_TimedHistogram_ptr,
        Visit_3: CountersVisitor::Visit_NestedTimedHistogram_ptr,
        Visit_4: CountersVisitor::Visit_AggregatableHistogramTimer_ptr,
        Visit_5: CountersVisitor::Visit_PercentageHistogram_ptr,
        Visit_6: CountersVisitor::Visit_LegacyMemoryHistogram_ptr,
        Visit_7: CountersVisitor::Visit,
    },
},));

impl CountersVisitor {
    #[inline]
    pub unsafe fn new(counters: *mut Counters) -> Self {
        Self { vptr: &raw const CountersVisitor_VTABLE.0.0.slots as *const rt::Table, counters_: counters }
    }

    #[inline]
    pub unsafe fn counters(this: *mut Self) -> *mut Counters { (*this).counters_ }

    #[inline]
    pub unsafe fn VisitHistogram(this: *mut Self, histogram: *mut Histogram, caption: *const i8) {}

    #[inline]
    pub unsafe fn VisitStatsCounter(this: *mut Self, counter: *mut StatsCounter, caption: *const i8) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountersInitializer_vtable {
    pub VisitHistograms: unsafe fn(*mut CountersInitializer),
    pub VisitStatsCounters: unsafe fn(*mut CountersInitializer),
    pub VisitHistogram: unsafe fn(*mut CountersInitializer, *mut Histogram, *const i8),
    pub VisitStatsCounter: unsafe fn(*mut CountersInitializer, *mut StatsCounter, *const i8),
    pub Visit: unsafe fn(*mut CountersInitializer, *mut Histogram, *const i8, i32, i32, i32),
    pub Visit_2: unsafe fn(*mut CountersInitializer, *mut TimedHistogram, *const i8, i32, TimedHistogramResolution),
    pub Visit_3:
        unsafe fn(*mut CountersInitializer, *mut NestedTimedHistogram, *const i8, i32, TimedHistogramResolution),
    pub Visit_4: unsafe fn(*mut CountersInitializer, *mut AggregatableHistogramTimer, *const i8),
    pub Visit_5: unsafe fn(*mut CountersInitializer, *mut PercentageHistogram, *const i8),
    pub Visit_6: unsafe fn(*mut CountersInitializer, *mut LegacyMemoryHistogram, *const i8),
    pub Visit_7: unsafe fn(*mut CountersInitializer, *mut StatsCounter, *const i8),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountersInitializer {
    pub base: CountersVisitor,
}

pub static CountersInitializer_VTABLE: rt::Const<(rt::VTable<CountersInitializer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CountersInitializer_vtable {
            VisitHistograms: |p0| unsafe { CountersVisitor::VisitHistograms(p0 as *mut CountersVisitor) },
            VisitStatsCounters: |p0| unsafe { CountersVisitor::VisitStatsCounters(p0 as *mut CountersVisitor) },
            VisitHistogram: |p0, p1, p2| unsafe { CountersVisitor::VisitHistogram(p0 as *mut CountersVisitor, p1, p2) },
            VisitStatsCounter: |p0, p1, p2| unsafe {
                CountersVisitor::VisitStatsCounter(p0 as *mut CountersVisitor, p1, p2)
            },
            Visit: CountersInitializer::Visit_Histogram_ptr,
            Visit_2: CountersInitializer::Visit_TimedHistogram_ptr,
            Visit_3: CountersInitializer::Visit_NestedTimedHistogram_ptr,
            Visit_4: CountersInitializer::Visit_AggregatableHistogramTimer_ptr,
            Visit_5: CountersInitializer::Visit_PercentageHistogram_ptr,
            Visit_6: CountersInitializer::Visit_LegacyMemoryHistogram_ptr,
            Visit_7: CountersInitializer::Visit,
        },
    },));

impl CountersInitializer {
    #[inline]
    pub unsafe fn new(p1: *mut Counters) -> Self {
        let mut this = Self { base: CountersVisitor::new(p1) };
        this.base.vptr = &raw const CountersInitializer_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCounterResetter_vtable {
    pub VisitHistograms: unsafe fn(*mut StatsCounterResetter),
    pub VisitStatsCounters: unsafe fn(*mut StatsCounterResetter),
    pub VisitHistogram: unsafe fn(*mut StatsCounterResetter, *mut Histogram, *const i8),
    pub VisitStatsCounter: unsafe fn(*mut StatsCounterResetter, *mut StatsCounter, *const i8),
    pub Visit: unsafe fn(*mut StatsCounterResetter, *mut Histogram, *const i8, i32, i32, i32),
    pub Visit_2: unsafe fn(*mut StatsCounterResetter, *mut TimedHistogram, *const i8, i32, TimedHistogramResolution),
    pub Visit_3:
        unsafe fn(*mut StatsCounterResetter, *mut NestedTimedHistogram, *const i8, i32, TimedHistogramResolution),
    pub Visit_4: unsafe fn(*mut StatsCounterResetter, *mut AggregatableHistogramTimer, *const i8),
    pub Visit_5: unsafe fn(*mut StatsCounterResetter, *mut PercentageHistogram, *const i8),
    pub Visit_6: unsafe fn(*mut StatsCounterResetter, *mut LegacyMemoryHistogram, *const i8),
    pub Visit_7: unsafe fn(*mut StatsCounterResetter, *mut StatsCounter, *const i8),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCounterResetter {
    pub base: CountersVisitor,
}

pub static StatsCounterResetter_VTABLE: rt::Const<(rt::VTable<StatsCounterResetter_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StatsCounterResetter_vtable {
            VisitHistograms: StatsCounterResetter::VisitHistograms,
            VisitStatsCounters: |p0| unsafe { CountersVisitor::VisitStatsCounters(p0 as *mut CountersVisitor) },
            VisitHistogram: |p0, p1, p2| unsafe { CountersVisitor::VisitHistogram(p0 as *mut CountersVisitor, p1, p2) },
            VisitStatsCounter: StatsCounterResetter::VisitStatsCounter,
            Visit: |p0, p1, p2, p3, p4, p5| unsafe {
                CountersVisitor::Visit_Histogram_ptr(p0 as *mut CountersVisitor, p1, p2, p3, p4, p5)
            },
            Visit_2: |p0, p1, p2, p3, p4| unsafe {
                CountersVisitor::Visit_TimedHistogram_ptr(p0 as *mut CountersVisitor, p1, p2, p3, p4)
            },
            Visit_3: |p0, p1, p2, p3, p4| unsafe {
                CountersVisitor::Visit_NestedTimedHistogram_ptr(p0 as *mut CountersVisitor, p1, p2, p3, p4)
            },
            Visit_4: |p0, p1, p2| unsafe {
                CountersVisitor::Visit_AggregatableHistogramTimer_ptr(p0 as *mut CountersVisitor, p1, p2)
            },
            Visit_5: |p0, p1, p2| unsafe {
                CountersVisitor::Visit_PercentageHistogram_ptr(p0 as *mut CountersVisitor, p1, p2)
            },
            Visit_6: |p0, p1, p2| unsafe {
                CountersVisitor::Visit_LegacyMemoryHistogram_ptr(p0 as *mut CountersVisitor, p1, p2)
            },
            Visit_7: |p0, p1, p2| unsafe { CountersVisitor::Visit(p0 as *mut CountersVisitor, p1, p2) },
        },
    },));

impl StatsCounterResetter {
    #[inline]
    pub unsafe fn new(p1: *mut Counters) -> Self {
        let mut this = Self { base: CountersVisitor::new(p1) };
        this.base.vptr = &raw const StatsCounterResetter_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitHistograms(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HistogramResetter_vtable {
    pub VisitHistograms: unsafe fn(*mut HistogramResetter),
    pub VisitStatsCounters: unsafe fn(*mut HistogramResetter),
    pub VisitHistogram: unsafe fn(*mut HistogramResetter, *mut Histogram, *const i8),
    pub VisitStatsCounter: unsafe fn(*mut HistogramResetter, *mut StatsCounter, *const i8),
    pub Visit: unsafe fn(*mut HistogramResetter, *mut Histogram, *const i8, i32, i32, i32),
    pub Visit_2: unsafe fn(*mut HistogramResetter, *mut TimedHistogram, *const i8, i32, TimedHistogramResolution),
    pub Visit_3: unsafe fn(*mut HistogramResetter, *mut NestedTimedHistogram, *const i8, i32, TimedHistogramResolution),
    pub Visit_4: unsafe fn(*mut HistogramResetter, *mut AggregatableHistogramTimer, *const i8),
    pub Visit_5: unsafe fn(*mut HistogramResetter, *mut PercentageHistogram, *const i8),
    pub Visit_6: unsafe fn(*mut HistogramResetter, *mut LegacyMemoryHistogram, *const i8),
    pub Visit_7: unsafe fn(*mut HistogramResetter, *mut StatsCounter, *const i8),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HistogramResetter {
    pub base: CountersVisitor,
}

pub static HistogramResetter_VTABLE: rt::Const<(rt::VTable<HistogramResetter_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HistogramResetter_vtable {
            VisitHistograms: |p0| unsafe { CountersVisitor::VisitHistograms(p0 as *mut CountersVisitor) },
            VisitStatsCounters: HistogramResetter::VisitStatsCounters,
            VisitHistogram: HistogramResetter::VisitHistogram,
            VisitStatsCounter: |p0, p1, p2| unsafe {
                CountersVisitor::VisitStatsCounter(p0 as *mut CountersVisitor, p1, p2)
            },
            Visit: |p0, p1, p2, p3, p4, p5| unsafe {
                CountersVisitor::Visit_Histogram_ptr(p0 as *mut CountersVisitor, p1, p2, p3, p4, p5)
            },
            Visit_2: |p0, p1, p2, p3, p4| unsafe {
                CountersVisitor::Visit_TimedHistogram_ptr(p0 as *mut CountersVisitor, p1, p2, p3, p4)
            },
            Visit_3: |p0, p1, p2, p3, p4| unsafe {
                CountersVisitor::Visit_NestedTimedHistogram_ptr(p0 as *mut CountersVisitor, p1, p2, p3, p4)
            },
            Visit_4: |p0, p1, p2| unsafe {
                CountersVisitor::Visit_AggregatableHistogramTimer_ptr(p0 as *mut CountersVisitor, p1, p2)
            },
            Visit_5: |p0, p1, p2| unsafe {
                CountersVisitor::Visit_PercentageHistogram_ptr(p0 as *mut CountersVisitor, p1, p2)
            },
            Visit_6: |p0, p1, p2| unsafe {
                CountersVisitor::Visit_LegacyMemoryHistogram_ptr(p0 as *mut CountersVisitor, p1, p2)
            },
            Visit_7: |p0, p1, p2| unsafe { CountersVisitor::Visit(p0 as *mut CountersVisitor, p1, p2) },
        },
    },));

impl HistogramResetter {
    #[inline]
    pub unsafe fn new(p1: *mut Counters) -> Self {
        let mut this = Self { base: CountersVisitor::new(p1) };
        this.base.vptr = &raw const HistogramResetter_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitStatsCounters(this: *mut Self) {}
}

/// Stores histogram samples and other counter updates and allows to publish them
/// later in a given Isolate.
/// This is useful for data which is collected in background work and/or when no
/// isolate is available (yet). To easily support adding data from background
/// threads, this class is synchronized automatically via an internal mutex.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedCounterUpdates {
    /// `has_updates_` enables the fast path in `Publish` for the common case that
    /// no counter updates are outstanding.
    pub has_updates_: __Cr_atomic_d82f7<bool>,
    pub mutex_: Mutex,
    pub outstanding_updates_: vector_aa30,
}

impl rt::Destroy for DelayedCounterUpdates {
    #[inline(always)]
    unsafe fn destroy(this: *mut DelayedCounterUpdates) { DelayedCounterUpdates::dtor(this) }
}

impl DelayedCounterUpdates {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).has_updates_ = <__Cr_atomic_d82f7<bool>>::__Cr_new_19f88();
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).outstanding_updates_ = vector_aa30::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_aa30::__Cr_dtor_6810b(&raw mut (*this).outstanding_updates_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }

    /// `Publish` will add any outstanding samples to the given isolate.
    #[inline]
    pub unsafe fn Publish(this: *mut Self, isolate: *mut Isolate) {
        if !<__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).has_updates_.base,
            memory_order_relaxed,
        ) {
            return;
        }
        Self::PublishImpl(this, isolate);
    }

    #[inline]
    pub unsafe fn AddSample(this: *mut Self, fn_: rt::MemberFn, sample: i32) {
        let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        vector_aa30::__Cr_push_back_T_6da8b(
            &raw mut (*this).outstanding_updates_,
            &mut variant_HistogramUpdate_4b84::new_HistogramUpdate_7bac(&mut DelayedCounterUpdates_HistogramUpdate {
                fn_,
                sample,
            }),
        );
        <__Cr___atomic_base_65f19<bool>>::store(&raw mut (*this).has_updates_.base, true, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn AddTimedSample(this: *mut Self, fn_: rt::MemberFn, sample: TimeDelta) {
        let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        vector_aa30::__Cr_push_back_T_6da8b(
            &raw mut (*this).outstanding_updates_,
            &mut variant_HistogramUpdate_4b84::new_8fd1(&mut DelayedCounterUpdates_TimedHistogramUpdate {
                fn_,
                sample,
            }),
        );
        <__Cr___atomic_base_65f19<bool>>::store(&raw mut (*this).has_updates_.base, true, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn AddIncrement(this: *mut Self, fn_: rt::MemberFn, increment: i32) {
        let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        vector_aa30::__Cr_push_back_T_6da8b(
            &raw mut (*this).outstanding_updates_,
            &mut variant_HistogramUpdate_4b84::new_ae41(&mut DelayedCounterUpdates_StatsCounterUpdate {
                fn_,
                increment,
            }),
        );
        <__Cr___atomic_base_65f19<bool>>::store(&raw mut (*this).has_updates_.base, true, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn AddAll(this: *mut Self, other: *mut Self) {
        // No need to take `other`'s mutex, as it's an r-value ref, so unshared.
        if vector_aa30::empty(&raw const (*other).outstanding_updates_) {
            return;
        }
        let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if vector_aa30::empty(&raw const (*this).outstanding_updates_) {
            vector_aa30::swap(&raw mut (*this).outstanding_updates_, &raw mut (*other).outstanding_updates_);
        } else {
            vector_aa30::insert_e09a(
                &raw mut (*this).outstanding_updates_,
                __wrap_iter::<*const variant_HistogramUpdate_4b84>::new_T_56(vector_aa30::end(
                    &raw mut (*this).outstanding_updates_,
                )),
                vector_aa30::begin(&raw mut (*other).outstanding_updates_),
                vector_aa30::end(&raw mut (*other).outstanding_updates_),
            );
            vector_aa30::__Cr_clear_b473f(&raw mut (*other).outstanding_updates_);
        }
        <__Cr___atomic_base_65f19<bool>>::store(&raw mut (*this).has_updates_.base, true, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex_));
        size_of::<*const Self>().wrapping_add(
            vector_aa30::capacity(&raw const (*this).outstanding_updates_)
                .wrapping_mul(size_of::<variant_HistogramUpdate_4b84>()),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedCounterUpdates_HistogramUpdate {
    pub fn_: rt::MemberFn,
    pub sample: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedCounterUpdates_TimedHistogramUpdate {
    pub fn_: rt::MemberFn,
    pub sample: TimeDelta,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedCounterUpdates_StatsCounterUpdate {
    pub fn_: rt::MemberFn,
    pub increment: i32,
}
