// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/concurrent-marking.cc, src/heap/concurrent-marking.h
// What libv8.so has in another form than src/heap/concurrent_marking.rs, or alone.

use super::*;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable, PlatformVtable};

impl JobTaskMajor {
    /// v8::JobTask overrides.
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.concurrent_marking.heap.isolate()));
        if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).is_joining_thread)(delegate.raw()) {
            // TRACE_GC is not needed here because the caller opens the right scope.
            self.concurrent_marking.run_major(
                delegate,
                self.code_flush_mode,
                self.mark_compact_epoch,
                self.should_keep_ages_unchanged,
            );
        } else {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.concurrent_marking.heap.tracer(),
                ScopeId::MC_BACKGROUND_MARKING,
                ThreadKind::Background,
            ));
            self.concurrent_marking.run_major(
                delegate,
                self.code_flush_mode,
                self.mark_compact_epoch,
                self.should_keep_ages_unchanged,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobTaskMajorVtable {
    pub destroy: unsafe extern "C" fn(*mut JobTaskMajor),
    pub delete: unsafe extern "C" fn(*mut JobTaskMajor),
    pub run: unsafe extern "C" fn(*mut JobTaskMajor, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const JobTaskMajor, usize) -> usize,
}

unsafe extern "C" fn job_task_major_vtable_destroy(p0: *mut JobTaskMajor) { (*p0).destroy() }

unsafe extern "C" fn job_task_major_vtable_delete(p0: *mut JobTaskMajor) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn job_task_major_vtable_run(p0: *mut JobTaskMajor, p1: *mut JobDelegate) { (*p0).run(Ptr::new(p1)) }

unsafe extern "C" fn job_task_major_vtable_get_max_concurrency(p0: *const JobTaskMajor, p1: usize) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static JOB_TASK_MAJOR_VTABLE: rt::Const<(rt::VTable<JobTaskMajorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JobTaskMajorVtable {
        destroy: job_task_major_vtable_destroy,
        delete: job_task_major_vtable_delete,
        run: job_task_major_vtable_run,
        get_max_concurrency: job_task_major_vtable_get_max_concurrency,
    },
},));

impl JobTaskMinor {
    /// v8::JobTask overrides.
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.concurrent_marking.heap.isolate()));
        if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).is_joining_thread)(delegate.raw()) {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.concurrent_marking.heap.tracer(),
                ScopeId::MINOR_MS_MARK_PARALLEL,
                ThreadKind::Main,
            ));
            // TRACE_GC is not needed here because the caller opens the right scope.
            self.concurrent_marking.run_minor(delegate);
        } else {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.concurrent_marking.heap.tracer(),
                ScopeId::MINOR_MS_BACKGROUND_MARKING,
                ThreadKind::Background,
            ));
            self.concurrent_marking.run_minor(delegate);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobTaskMinorVtable {
    pub destroy: unsafe extern "C" fn(*mut JobTaskMinor),
    pub delete: unsafe extern "C" fn(*mut JobTaskMinor),
    pub run: unsafe extern "C" fn(*mut JobTaskMinor, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const JobTaskMinor, usize) -> usize,
}

unsafe extern "C" fn job_task_minor_vtable_destroy(p0: *mut JobTaskMinor) { (*p0).destroy() }

unsafe extern "C" fn job_task_minor_vtable_delete(p0: *mut JobTaskMinor) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn job_task_minor_vtable_run(p0: *mut JobTaskMinor, p1: *mut JobDelegate) { (*p0).run(Ptr::new(p1)) }

unsafe extern "C" fn job_task_minor_vtable_get_max_concurrency(p0: *const JobTaskMinor, p1: usize) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static JOB_TASK_MINOR_VTABLE: rt::Const<(rt::VTable<JobTaskMinorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JobTaskMinorVtable {
        destroy: job_task_minor_vtable_destroy,
        delete: job_task_minor_vtable_delete,
        run: job_task_minor_vtable_run,
        get_max_concurrency: job_task_minor_vtable_get_max_concurrency,
    },
},));

impl ConcurrentMarking {
    pub unsafe fn construct(&self, heap: Ptr<Heap>, weak_objects: Ptr<WeakObjects>) {
        self.m().job_handle = unique_ptr::<JobHandle, default_delete<JobHandle>>::new();
        self.m().heap = heap;
        self.m().garbage_collector = optional_2::<GarbageCollector>::new();
        self.m().weak_objects = weak_objects;
        self.m().task_state = VectorTaskState::new();
        self.m().total_marked_bytes = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().another_ephemeron_iteration = AtomicBool::from_value(false);
        self.m().current_job_trace_id = optional_2::<usize>::new();
        self.m().minor_marking_state = unique_ptr::<MinorMarkingState, default_delete<MinorMarkingState>>::new();
        self.m().estimate_concurrency = atomic::<usize, __atomic_base<usize>>::from_value(0);
        let max_tasks: u32 = if V8_FLAGS.concurrent_marking_max_worker_num.to_value() == 0 {
            let object = V8::get_current_platform();
            let num_threads: i32 = ((*object.cast::<Ptr<PlatformVtable>>()).number_of_worker_threads)(object.raw());
            num_threads as u32
        } else {
            V8_FLAGS.concurrent_marking_max_worker_num.to_value()
        };
        self.task_state.reserve(max_tasks.wrapping_add(1) as usize);
        let mut i: u32 = 0;
        while i <= max_tasks {
            self.task_state.emplace_back_with_arg::<unique_ptr<TaskState, default_delete<TaskState>>, Ptr<unique_ptr<TaskState, default_delete<TaskState>>>>(Ptr::to(&mut rt::scoped(make_unique_task_state()).0));
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn run_major(
        &self,
        delegate: Ptr<JobDelegate>,
        code_flush_mode: EnumSet<CodeFlushMode>,
        mark_compact_epoch: u32,
        should_keep_ages_unchanged: bool,
    ) {
        let bytes_until_interrupt_check = (64 * KB) as usize;
        let objects_until_interrupt_check: i32 = 1000;
        let is_joining_thread: bool = ((*delegate.cast::<Ptr<JobDelegateVtable>>()).is_joining_thread)(delegate.raw());
        synchronization_point!(
            (if is_joining_thread {
                string_view::of(c"ConcurrentMarkerMajorMainThread")
            } else {
                string_view::of(c"ConcurrentMarkerMajorBgThread")
            })
        );
        let task_id: u8 = ((*delegate.cast::<Ptr<JobDelegateVtable>>()).get_task_id)(delegate.raw()).wrapping_add(1);
        let task_state = self.task_state.index_mut(task_id as usize).get();
        let cpp_heap = CppHeap::from(self.heap.cpp_heap());
        rt::object!(
            local_marking_worklists =
                MarkingWorklistsLocal::construct(self.marking_worklists, cpp_heap.create_cpp_marking_state())
        );
        rt::object!(local_weak_objects = WeakObjectsLocal::construct(self.weak_objects));
        rt::local!(
            visitor = ConcurrentMarkingVisitor::construct(
                local_marking_worklists,
                local_weak_objects,
                self.heap,
                mark_compact_epoch,
                code_flush_mode,
                should_keep_ages_unchanged,
                self.heap.tracer().code_flushing_increase(),
                task_state.memory_chunk_live_bytes_map.p(),
                task_state.memory_chunk_typed_slots_map.p()
            )
        );
        let native_context_inferrer = rt::room!(NativeContextInferrer);
        let native_context_stats = task_state.native_context_stats.p();
        let mut time_ms = 0.0f64;
        let mut marked_bytes: usize = 0;
        let isolate = self.heap.isolate();
        if V8_FLAGS.trace_concurrent_marking.to_value() {
            isolate.print_with_timestamp(c"Starting major concurrent marking task %d\n".p(), rt::va!(task_id as i32));
        }
        let mut another_ephemeron_iteration = false;
        let young_pending_allocations = self.heap.young_pending_allocations();
        let mut young_pending_snapshot = YoungPendingAllocationsSnapshot::new();
        {
            let _scope = rt::scoped(TimedScope::new(time_ms.p()));
            let mut ephemeron = Ephemeron::new();
            while local_weak_objects.current_ephemerons_local.pop(ephemeron.p()) {
                if visitor.process_ephemeron(ephemeron.key, ephemeron.value) {
                    another_ephemeron_iteration = true;
                }
            }
            let cage_base = PtrComprCageBase::from_isolate(isolate);
            let is_per_context_mode = local_marking_worklists.is_per_context_mode();
            let mut done = false;
            while !done {
                let mut current_marked_bytes: usize = 0;
                let mut objects_processed: i32 = 0;
                while current_marked_bytes < bytes_until_interrupt_check
                    && objects_processed < objects_until_interrupt_check
                {
                    let mut object = TaggedHeapObject::new();
                    if !local_marking_worklists.pop(object.p()) {
                        done = true;
                        break;
                    }
                    synchronization_point_test_only!(
                        (if is_joining_thread {
                            string_view::of(c"ConcurrentMarkerMajorPerItemMainThread")
                        } else {
                            string_view::of(c"ConcurrentMarkerMajorPerItemBgThread")
                        })
                    );
                    objects_processed += 1;
                    young_pending_allocations.update_snapshot_if_outdated(young_pending_snapshot.p());
                    let addr = object.address();
                    if young_pending_snapshot.contains(addr) {
                        local_marking_worklists.push_on_hold(object);
                    } else {
                        let map = object.map_with_tag(ACQUIRE_LOAD);
                        // The marking worklist should never contain filler objects.
                        check!(!is_free_space_or_filler_map(map), c"!IsFreeSpaceOrFillerMap(map)");
                        if is_per_context_mode {
                            let mut context: usize = 0;
                            if native_context_inferrer.infer(cage_base, map, object, context.p()) {
                                local_marking_worklists.switch_to_context(context);
                            }
                        }
                        let visited_size = visitor.visit_map_concurrent_marking_visitor(map, object);
                        visitor.increment_live_bytes_cached(
                            sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(BasePage::from_heap_object_isolate(
                                self.heap.isolate(),
                                object,
                            )),
                            visited_size as isize,
                        );
                        if is_per_context_mode {
                            native_context_stats.increment_size(
                                local_marking_worklists.context(),
                                map,
                                object,
                                visited_size,
                            );
                        }
                        current_marked_bytes = current_marked_bytes.wrapping_add(visited_size);
                    }
                }
                if objects_processed > 0 {
                    another_ephemeron_iteration = true;
                }
                marked_bytes = marked_bytes.wrapping_add(current_marked_bytes);
                AsAtomicWord::relaxed_store::<_, AsAtomicImplCastHelper<isize, usize>>(
                    task_state.marked_bytes.p(),
                    marked_bytes,
                );
                if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw()) {
                    break;
                }
            }
            check!(
                local_weak_objects.current_ephemerons_local.is_local_empty(),
                c"local_weak_objects.current_ephemerons_local.IsLocalEmpty()"
            );
            local_marking_worklists.publish();
            local_weak_objects.publish();
            AsAtomicWord::relaxed_store::<_, AsAtomicImplCastHelper<isize, usize>>(task_state.marked_bytes.p(), 0);
            self.total_marked_bytes.add_assign(marked_bytes);
            if another_ephemeron_iteration {
                self.set_another_ephemeron_iteration(true);
            }
        }
        if V8_FLAGS.trace_concurrent_marking.to_value() {
            self.heap.isolate().print_with_timestamp(
                c"Major task %d concurrently marked %dKB in %.2fms\n".p(),
                rt::va!(task_id as i32, (marked_bytes / KB as usize) as i32, time_ms),
            );
        }
    }

    #[inline(always)]
    pub unsafe fn run_minor_impl(&self, delegate: Ptr<JobDelegate>) -> usize {
        let is_joining_thread: bool = ((*delegate.cast::<Ptr<JobDelegateVtable>>()).is_joining_thread)(delegate.raw());
        let mut marked_bytes: usize = 0;
        let mut current_marked_bytes: usize = 0;
        let mut objects_processed: i32 = 0;
        let young_pending_allocations = self.heap.young_pending_allocations();
        let mut young_pending_snapshot = YoungPendingAllocationsSnapshot::new();
        rt::object!(visitor = YoungGenerationMarkingVisitor::<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>::construct_from_concurrent(self.heap));
        let remembered_sets = YoungGenerationRememberedSetsMarkingWorklistLocal::new(
            self.heap.minor_mark_sweep_collector().remembered_sets_marking_handler(),
        );
        let marking_worklists_local = visitor.marking_worklists_local();
        let isolate = self.heap.isolate();
        self.minor_marking_state.marker_started();
        loop {
            {
                if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).is_joining_thread)(delegate.raw()) {
                    marking_worklists_local.merge_on_hold();
                }
                let mut heap_object = TaggedHeapObject::new();
                let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                    self.heap.tracer(),
                    ScopeId::MINOR_MS_BACKGROUND_MARKING_CLOSURE,
                    ThreadKind::Background,
                ));
                while marking_worklists_local.pop(heap_object.p()) {
                    synchronization_point_test_only!(
                        (if is_joining_thread {
                            string_view::of(c"ConcurrentMarkerMinorPerItemMainThread")
                        } else {
                            string_view::of(c"ConcurrentMarkerMinorPerItemBgThread")
                        })
                    );
                    young_pending_allocations.update_snapshot_if_outdated(young_pending_snapshot.p());
                    if young_pending_snapshot.contains(heap_object.arrow().address()) {
                        visitor.marking_worklists_local().push_on_hold(heap_object);
                    } else {
                        let map = heap_object.map();
                        let visited_size =
                            visitor.visit_map_young_generation_marking_visitor_concurrent(map, heap_object);
                        if visited_size != 0 {
                            current_marked_bytes = current_marked_bytes.wrapping_add(visited_size);
                            visitor.increment_live_bytes_cached::<{
                                YoungGenerationMarkingVisitor::<
                                    { YoungGenerationMarkingVisitationMode::Concurrent as i32 },
                                >::ENTRIES_MASK_CONCURRENT
                            }>(
                                MutablePage::from_heap_object(isolate, heap_object), visited_size as isize
                            );
                        }
                    }
                    if current_marked_bytes >= BYTES_UNTIL_INTERRUPT_CHECK || {
                        objects_processed = objects_processed.wrapping_add(1);
                        objects_processed
                    } >= OBJECTS_UNTIL_INTERRUPT_CHECK
                    {
                        marked_bytes = marked_bytes.wrapping_add(current_marked_bytes);
                        if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw()) {
                            self.minor_marking_state.marker_done();
                            return marked_bytes;
                        }
                        objects_processed = 0;
                        current_marked_bytes = 0;
                    }
                }
            }
            if !remembered_sets.process_next_item(visitor) {
                break;
            }
        }
        if self.minor_marking_state.marker_done() {
            // This is the last active marker and it ran out of work. Request GC
            // finalization.
            self.heap.minor_mark_sweep_collector().request_gc();
        }
        marked_bytes.wrapping_add(current_marked_bytes)
    }

    #[inline(always)]
    pub unsafe fn run_minor_impl_parallel(&self, delegate: Ptr<JobDelegate>) -> usize {
        let is_joining_thread: bool = ((*delegate.cast::<Ptr<JobDelegateVtable>>()).is_joining_thread)(delegate.raw());
        let mut marked_bytes: usize = 0;
        let mut current_marked_bytes: usize = 0;
        let mut objects_processed: i32 = 0;
        let young_pending_allocations = self.heap.young_pending_allocations();
        let mut young_pending_snapshot = YoungPendingAllocationsSnapshot::new();
        rt::object!(visitor = YoungGenerationMarkingVisitor::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::construct_from_parallel(self.heap));
        let remembered_sets = YoungGenerationRememberedSetsMarkingWorklistLocal::new(
            self.heap.minor_mark_sweep_collector().remembered_sets_marking_handler(),
        );
        let marking_worklists_local = visitor.marking_worklists_local();
        let isolate = self.heap.isolate();
        self.minor_marking_state.marker_started();
        loop {
            {
                if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).is_joining_thread)(delegate.raw()) {
                    marking_worklists_local.merge_on_hold();
                }
                let mut heap_object = TaggedHeapObject::new();
                let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                    self.heap.tracer(),
                    ScopeId::MINOR_MS_BACKGROUND_MARKING_CLOSURE,
                    ThreadKind::Background,
                ));
                while marking_worklists_local.pop(heap_object.p()) {
                    synchronization_point_test_only!(
                        (if is_joining_thread {
                            string_view::of(c"ConcurrentMarkerMinorPerItemMainThread")
                        } else {
                            string_view::of(c"ConcurrentMarkerMinorPerItemBgThread")
                        })
                    );
                    young_pending_allocations.update_snapshot_if_outdated(young_pending_snapshot.p());
                    if young_pending_snapshot.contains(heap_object.arrow().address()) {
                        visitor.marking_worklists_local().push_on_hold(heap_object);
                    } else {
                        let map = heap_object.map();
                        let visited_size =
                            visitor.visit_map_young_generation_marking_visitor_parallel(map, heap_object);
                        if visited_size != 0 {
                            current_marked_bytes = current_marked_bytes.wrapping_add(visited_size);
                            visitor.increment_live_bytes_cached::<{ YoungGenerationMarkingVisitor::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::ENTRIES_MASK_PARALLEL }>(MutablePage::from_heap_object(isolate, heap_object), visited_size as isize);
                        }
                    }
                    if current_marked_bytes >= BYTES_UNTIL_INTERRUPT_CHECK || {
                        objects_processed = objects_processed.wrapping_add(1);
                        objects_processed
                    } >= OBJECTS_UNTIL_INTERRUPT_CHECK
                    {
                        marked_bytes = marked_bytes.wrapping_add(current_marked_bytes);
                        if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw()) {
                            self.minor_marking_state.marker_done();
                            return marked_bytes;
                        }
                        objects_processed = 0;
                        current_marked_bytes = 0;
                    }
                }
            }
            if !remembered_sets.process_next_item(visitor) {
                break;
            }
        }
        if self.minor_marking_state.marker_done() {
            // This is the last active marker and it ran out of work. Request GC
            // finalization.
            self.heap.minor_mark_sweep_collector().request_gc();
        }
        marked_bytes.wrapping_add(current_marked_bytes)
    }
}

impl ConcurrentMarking {
    pub unsafe fn run_minor(&self, delegate: Ptr<JobDelegate>) {
        let task_id: u8 = ((*delegate.cast::<Ptr<JobDelegateVtable>>()).get_task_id)(delegate.raw()).wrapping_add(1);
        let mut time_ms = 0.0f64;
        let isolate = self.heap.isolate();
        if V8_FLAGS.trace_concurrent_marking.to_value() {
            isolate.print_with_timestamp(c"Starting minor concurrent marking task %d\n".p(), rt::va!(task_id as i32));
        }
        let marked_bytes: usize = {
            let _scope = rt::scoped(TimedScope::new(time_ms.p()));
            if self.heap.minor_mark_sweep_collector().is_in_atomic_pause() {
                // This gets a lower bound for estimated concurrency as we may have marked
                // most of the graph concurrently already and may not be using parallism
                // as much.
                self.estimate_concurrency.fetch_add(1, MEMORY_ORDER_RELAXED);
                self.run_minor_impl_parallel(delegate)
            } else {
                self.run_minor_impl(delegate)
            }
        };
        if V8_FLAGS.trace_concurrent_marking.to_value() {
            self.heap.isolate().print_with_timestamp(
                c"Minor task %d concurrently marked %dKB in %.2fms\n".p(),
                rt::va!(task_id as i32, (marked_bytes / KB as usize) as i32, time_ms),
            );
        }
    }

    /// Schedules asynchronous job to perform concurrent marking at |priority| if
    /// not already running, otherwise adjusts the number of workers running job
    /// and the priority if different from the default UserVisible.
    pub unsafe fn reschedule_job_if_needed(&self, garbage_collector: GarbageCollector, priority: TaskPriority) {
        if matches!(garbage_collector, GarbageCollector::MARK_COMPACTOR)
            && !self.heap.mark_compact_collector().use_background_threads_in_cycle()
        {
            return;
        }
        if matches!(garbage_collector, GarbageCollector::MINOR_MARK_SWEEPER)
            && !self.heap.minor_mark_sweep_collector().use_background_threads_in_cycle()
        {
            return;
        }
        if self.heap.is_tearing_down() {
            return;
        }
        if self.is_stopped() {
            // This DCHECK is for the case that concurrent marking was paused.
            self.try_schedule_job(garbage_collector, priority);
        } else {
            if matches!(garbage_collector, GarbageCollector::MARK_COMPACTOR) {
                self.heap.mark_compact_collector().local_marking_worklists().publish();
            } else {
                self.heap.minor_mark_sweep_collector().local_marking_worklists().publish();
            }
            if !self.is_work_left() {
                return;
            }
            if !matches!(priority, TaskPriority::UserVisible) {
                let object = self.job_handle.arrow();
                ((*object.cast::<Ptr<JobHandleVtable>>()).update_priority)(object.raw(), priority as u8);
            }
            let object = self.job_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).notify_concurrency_increase)(object.raw());
        }
    }

    /// Waits for scheduled job to complete.
    pub unsafe fn join(&self) {
        if !self.job_handle.to_bool()
            || !{
                let object = self.job_handle.arrow();
                ((*object.cast::<Ptr<JobHandleVtable>>()).is_valid)(object.raw())
            }
        {
            return;
        }
        let object = self.job_handle.arrow();
        ((*object.cast::<Ptr<JobHandleVtable>>()).join)(object.raw());
        self.current_job_trace_id.reset();
        self.garbage_collector.reset();
        self.minor_marking_state.reset_ptr(Ptr::null());
    }

    /// Joins scheduled job for testing.
    pub unsafe fn join_job_for_testing(&self) {
        if !self.job_handle.to_bool()
            || !{
                let object = self.job_handle.arrow();
                ((*object.cast::<Ptr<JobHandleVtable>>()).is_valid)(object.raw())
            }
        {
            return;
        }
        let object = self.job_handle.arrow();
        ((*object.cast::<Ptr<JobHandleVtable>>()).join)(object.raw());
    }

    /// Preempts ongoing job ASAP. Returns true if concurrent marking was in
    /// progress, false otherwise.
    pub unsafe fn pause(&self) -> bool {
        if !self.job_handle.to_bool()
            || !{
                let object = self.job_handle.arrow();
                ((*object.cast::<Ptr<JobHandleVtable>>()).is_valid)(object.raw())
            }
        {
            return false;
        }
        let object = self.job_handle.arrow();
        ((*object.cast::<Ptr<JobHandleVtable>>()).cancel)(object.raw());
        true
    }

    /// Checks if all threads are stopped.
    pub unsafe fn is_stopped(&self) -> bool {
        if !V8_FLAGS.concurrent_marking.to_value() && !V8_FLAGS.parallel_marking.to_value() {
            return true;
        }
        !self.job_handle.to_bool()
            || !{
                let object = self.job_handle.arrow();
                ((*object.cast::<Ptr<JobHandleVtable>>()).is_valid)(object.raw())
            }
    }
}
