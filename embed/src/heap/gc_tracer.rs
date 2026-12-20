// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/gc-tracer-inl.h, src/heap/gc-tracer.cc, src/heap/gc-tracer.h
// What libv8.so has in another form than src/heap/gc_tracer.rs, or alone.

use super::*;
use crate::include::v8_platform::JobDelegateVtable;
use crate::src::logging::metrics::Recorder;

impl GCTracerScope {
    #[inline(always)]
    pub unsafe fn new(tracer: *mut GCTracer, scope: ScopeId, delegate: *mut JobDelegate) -> Self {
        Self::with_thread_kind(
            tracer,
            scope,
            if ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate) {
                ThreadKind::Main
            } else {
                ThreadKind::Background
            },
        )
    }
}

impl GCTracer {
    /// Prints a line and also adds it to the heap's ring buffer so that
    /// it can be included in later crash dumps.
    pub unsafe fn output(this: *const Self, format: *const i8, va_: rt::Varargs) {
        if V8_FLAGS.trace_gc.to_bool() {
            let mut arguments = rt::room!([__va_list_tag; 1]);
            rt::va_start_of_any(&raw mut arguments as *mut rt::VaList, va_);
            OS::v_print(format, &raw mut arguments as *mut __va_list_tag);
        }
        let buffer_size: i32 = 256;
        rt::local!(raw_buffer, [i8; 256]);
        let buffer = Vector::<i8>::with_data(raw_buffer as *mut i8, buffer_size as usize);
        let mut arguments2 = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(&raw mut arguments2 as *mut rt::VaList, va_);
        vsn_print_f(<span<i8>>::from_r(buffer), format, &raw mut arguments2 as *mut __va_list_tag);
        Heap::add_to_ring_buffer((*this).heap, buffer.begin());
    }
}

pub unsafe fn flush_batched_events<EventType: Copy>(
    batched_events: *mut GarbageCollectionBatchedEvents<EventType>,
    isolate: *mut Isolate,
) where
    Recorder: AddMainThreadEvent<EventType, GarbageCollectionBatchedEvents<EventType>>,
{
    <Recorder as AddMainThreadEvent<EventType, GarbageCollectionBatchedEvents<EventType>>>::add_main_thread_event(
        (*Isolate::metrics_recorder(isolate)).arrow(),
        batched_events,
        get_context_id(isolate),
    );
    GarbageCollectionBatchedEvents::<EventType>::assign_move(
        batched_events,
        &mut rt::scoped(GarbageCollectionBatchedEvents::<EventType> {
            events: vector::<EventType, allocator<EventType>>::new(),
        })
        .0,
    );
}

pub trait AddMainThreadEvent<T, T_2>: Sized {
    unsafe fn add_main_thread_event(this: *mut Recorder, event: *const T_2, id: RecorderContextId);
}

impl GCTracer {
    pub unsafe fn report_full_cycle_to_recorder(this: *mut Self) {
        let cpp_heap = CppHeap::from(Heap::cpp_heap((*this).heap));
        let recorder = Isolate::metrics_recorder(Heap::isolate((*this).heap));
        if !Recorder::has_embedder_recorder((*recorder).arrow()) {
            GarbageCollectionFullMainThreadBatchedIncrementalMark::assign_move(
                &raw mut (*this).incremental_mark_batched_events,
                &mut rt::scoped(GarbageCollectionFullMainThreadBatchedIncrementalMark {
                    events: vector::<
                        GarbageCollectionFullMainThreadIncrementalMark,
                        allocator<GarbageCollectionFullMainThreadIncrementalMark>,
                    >::new(),
                })
                .0,
            );
            GarbageCollectionFullMainThreadBatchedIncrementalSweep::assign_move(
                &raw mut (*this).incremental_sweep_batched_events,
                &mut rt::scoped(GarbageCollectionFullMainThreadBatchedIncrementalSweep {
                    events: vector::<
                        GarbageCollectionFullMainThreadIncrementalSweep,
                        allocator<GarbageCollectionFullMainThreadIncrementalSweep>,
                    >::new(),
                })
                .0,
            );
            MetricRecorderAdapter::clear_cached_events(CppHeap::get_metric_recorder(cpp_heap));
            return;
        }
        if !vector::<
            GarbageCollectionFullMainThreadIncrementalMark,
            allocator<GarbageCollectionFullMainThreadIncrementalMark>,
        >::empty(&raw const (*this).incremental_mark_batched_events.events)
        {
            flush_batched_events::<GarbageCollectionFullMainThreadIncrementalMark>(
                &raw mut (*this).incremental_mark_batched_events,
                Heap::isolate((*this).heap),
            );
        }
        if !vector::<
            GarbageCollectionFullMainThreadIncrementalSweep,
            allocator<GarbageCollectionFullMainThreadIncrementalSweep>,
        >::empty(&raw const (*this).incremental_sweep_batched_events.events)
        {
            flush_batched_events::<GarbageCollectionFullMainThreadIncrementalSweep>(
                &raw mut (*this).incremental_sweep_batched_events,
                Heap::isolate((*this).heap),
            );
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
        let cppgc_event = optional::<GCCycle>::value_gc_cycle(&raw const optional_cppgc_event);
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
        (*event).collection_rate_cpp_in_percent = (*cppgc_event).collection_rate_in_percent;
        (*event).efficiency_cpp_in_bytes_per_us = (*cppgc_event).efficiency_in_bytes_per_us;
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
        Recorder::add_main_thread_event_garbage_collection_full_cycle(
            (*recorder).arrow(),
            event,
            get_context_id(Heap::isolate((*this).heap)),
        );
    }

    pub unsafe fn report_incremental_marking_step_to_recorder(this: *mut Self, v8_duration: f64) {
        let recorder = Isolate::metrics_recorder(Heap::isolate((*this).heap));
        if !Recorder::has_embedder_recorder((*recorder).arrow()) {
            return;
        }
        vector::<
            GarbageCollectionFullMainThreadIncrementalMark,
            allocator<GarbageCollectionFullMainThreadIncrementalMark>,
        >::emplace_back_2(&raw mut (*this).incremental_mark_batched_events.events);
        let cppgc_event = MetricRecorderAdapter::extract_last_incremental_mark_event(CppHeap::get_metric_recorder(
            CppHeap::from(Heap::cpp_heap((*this).heap)),
        ));
        if cppgc_event.base.base.base.base.base.has_value() {
            (*vector::<
                GarbageCollectionFullMainThreadIncrementalMark,
                allocator<GarbageCollectionFullMainThreadIncrementalMark>,
            >::back_mut(&raw mut (*this).incremental_mark_batched_events.events))
            .cpp_wall_clock_duration_in_us =
                (*optional::<MainThreadIncrementalMark>::value(&raw const cppgc_event)).duration_us;
        }
        (*vector::<
            GarbageCollectionFullMainThreadIncrementalMark,
            allocator<GarbageCollectionFullMainThreadIncrementalMark>,
        >::back_mut(&raw mut (*this).incremental_mark_batched_events.events))
        .wall_clock_duration_in_us = rt::f64_to_isize(v8_duration * TimeConstants::MICROSECONDS_PER_MILLISECOND as f64);
        if vector::<
            GarbageCollectionFullMainThreadIncrementalMark,
            allocator<GarbageCollectionFullMainThreadIncrementalMark>,
        >::size(&raw const (*this).incremental_mark_batched_events.events)
            == MAX_BATCHED_EVENTS as usize
        {
            flush_batched_events::<GarbageCollectionFullMainThreadIncrementalMark>(
                &raw mut (*this).incremental_mark_batched_events,
                Heap::isolate((*this).heap),
            );
        }
    }
}

impl GCTracer {
    pub unsafe fn report_incremental_sweeping_step_to_recorder(this: *mut Self, v8_duration: f64) {
        let recorder = Isolate::metrics_recorder(Heap::isolate((*this).heap));
        if !Recorder::has_embedder_recorder((*recorder).arrow()) {
            return;
        }
        vector::<
            GarbageCollectionFullMainThreadIncrementalSweep,
            allocator<GarbageCollectionFullMainThreadIncrementalSweep>,
        >::emplace_back_2(&raw mut (*this).incremental_sweep_batched_events.events);
        (*vector::<
            GarbageCollectionFullMainThreadIncrementalSweep,
            allocator<GarbageCollectionFullMainThreadIncrementalSweep>,
        >::back_mut(&raw mut (*this).incremental_sweep_batched_events.events))
        .wall_clock_duration_in_us = rt::f64_to_isize(v8_duration * TimeConstants::MICROSECONDS_PER_MILLISECOND as f64);
        if vector::<
            GarbageCollectionFullMainThreadIncrementalSweep,
            allocator<GarbageCollectionFullMainThreadIncrementalSweep>,
        >::size(&raw const (*this).incremental_sweep_batched_events.events)
            == REPORT_INCREMENTAL_SWEEPING_STEP_TO_RECORDER_MAX_BATCHED_EVENTS as usize
        {
            flush_batched_events::<GarbageCollectionFullMainThreadIncrementalSweep>(
                &raw mut (*this).incremental_sweep_batched_events,
                Heap::isolate((*this).heap),
            );
        }
    }
}

impl GCTracer {
    pub unsafe fn report_young_cycle_to_recorder(this: *mut Self) {
        let recorder = Isolate::metrics_recorder(Heap::isolate((*this).heap));
        let cpp_heap = CppHeap::from(Heap::cpp_heap((*this).heap));
        if !Recorder::has_embedder_recorder((*recorder).arrow()) {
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
            if optional::<GCCycle>::to_bool_3(&raw const optional_cppgc_event) {
                let cppgc_event = optional::<GCCycle>::value_gc_cycle(&raw const optional_cppgc_event);
                copy_time_metrics_gc_cycle_phases(&raw mut (*event).total_cpp, &raw const (*cppgc_event).total);
                copy_size_metrics(&raw mut (*event).objects_cpp, &raw const (*cppgc_event).objects);
                copy_size_metrics(&raw mut (*event).memory_cpp, &raw const (*cppgc_event).memory);
                (*event).collection_rate_cpp_in_percent = (*cppgc_event).collection_rate_in_percent;
                (*event).efficiency_cpp_in_bytes_per_us = (*cppgc_event).efficiency_in_bytes_per_us;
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
        Recorder::add_main_thread_event_garbage_collection_young_cycle(
            (*recorder).arrow(),
            event,
            get_context_id(Heap::isolate((*this).heap)),
        );
    }
}
