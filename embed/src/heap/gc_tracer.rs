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
    pub unsafe fn new(tracer: Ptr<GCTracer>, scope: ScopeId, delegate: Ptr<JobDelegate>) -> Self {
        Self::with_thread_kind(
            tracer,
            scope,
            if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).is_joining_thread)(delegate.raw()) {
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
    pub unsafe fn output(&self, format: Ptr<i8>, va_: rt::Varargs) {
        if V8_FLAGS.trace_gc.to_value() {
            let mut arguments = rt::room!([__va_list_tag; 1]);
            rt::va_start_of_any(arguments.p().cast::<rt::VaList>(), va_);
            OS::v_print(format, arguments.p().cast());
        }
        let buffer_size: i32 = 256;
        rt::local!(raw_buffer, [i8; 256]);
        let buffer = Vector::<i8>::with_data(raw_buffer.cast(), buffer_size as usize);
        let mut arguments2 = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(arguments2.p().cast::<rt::VaList>(), va_);
        vsnprintf(span::from_value(buffer), format, arguments2.p().cast());
        self.heap.add_to_ring_buffer(buffer.begin());
    }
}

pub unsafe fn flush_batched_events<EventType: Copy>(
    batched_events: Ptr<GarbageCollectionBatchedEvents<EventType>>,
    isolate: Ptr<Isolate>,
) where
    Recorder: AddMainThreadEvent<EventType, GarbageCollectionBatchedEvents<EventType>>,
{
    <Recorder as AddMainThreadEvent<EventType, GarbageCollectionBatchedEvents<EventType>>>::add_main_thread_event(
        &isolate.metrics_recorder(),
        batched_events,
        get_context_id(isolate),
    );
    batched_events.assign_move(Ptr::to(
        &mut rt::scoped(GarbageCollectionBatchedEvents::<EventType> {
            events: vector::<EventType, allocator<EventType>>::new(),
        })
        .0,
    ));
}

pub trait AddMainThreadEvent<T, T_2>: Sized {
    unsafe fn add_main_thread_event(&self, event: Ptr<T_2>, id: RecorderContextId);
}

impl GCTracer {
    pub unsafe fn report_full_cycle_to_recorder(&self) {
        let cpp_heap = CppHeap::from(self.heap.cpp_heap());
        let recorder = self.heap.isolate().metrics_recorder();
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
        let cppgc_event = optional_cppgc_event.value_gc_cycle();
        copy_time_metrics_gc_cycle_phases(event.total_cpp.p(), cppgc_event.total.p());
        copy_time_metrics_gc_cycle_phases(event.main_thread_cpp.p(), cppgc_event.main_thread.p());
        copy_time_metrics_gc_cycle_phases(event.main_thread_atomic_cpp.p(), cppgc_event.main_thread_atomic.p());
        copy_time_metrics(event.main_thread_incremental_cpp.p(), cppgc_event.main_thread_incremental.p());
        copy_size_metrics(event.objects_cpp.p(), cppgc_event.objects.p());
        copy_size_metrics(event.memory_cpp.p(), cppgc_event.memory.p());
        event.m().collection_rate_cpp_in_percent = cppgc_event.collection_rate_in_percent;
        event.m().efficiency_cpp_in_bytes_per_us = cppgc_event.efficiency_in_bytes_per_us;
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
        recorder.add_main_thread_event_garbage_collection_full_cycle(event, get_context_id(self.heap.isolate()));
    }
}

impl GCTracer {
    pub unsafe fn report_young_cycle_to_recorder(&self) {
        let recorder = self.heap.isolate().metrics_recorder();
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
                let cppgc_event = optional_cppgc_event.value_gc_cycle();
                copy_time_metrics_gc_cycle_phases(event.total_cpp.p(), cppgc_event.total.p());
                copy_size_metrics(event.objects_cpp.p(), cppgc_event.objects.p());
                copy_size_metrics(event.memory_cpp.p(), cppgc_event.memory.p());
                event.m().collection_rate_cpp_in_percent = cppgc_event.collection_rate_in_percent;
                event.m().efficiency_cpp_in_bytes_per_us = cppgc_event.efficiency_in_bytes_per_us;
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
        recorder.add_main_thread_event_garbage_collection_young_cycle(event, get_context_id(self.heap.isolate()));
    }
}
