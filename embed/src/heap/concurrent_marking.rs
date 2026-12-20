// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/concurrent-marking.cc, src/heap/concurrent-marking.h
// What libv8.so has in another form than src/heap/concurrent_marking.rs, or alone.

use super::*;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable, PlatformVtable};
use crate::src::base::lazy_instance::Construct;

rt::forward!(TaskState as Construct: construct(this: *mut Self) = Self::construct);

impl JobTaskMajor {
    /// v8::JobTask overrides.
    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*(*this).concurrent_marking).heap)));
        if ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate) {
            // TRACE_GC is not needed here because the caller opens the right scope.
            ConcurrentMarking::run_major(
                (*this).concurrent_marking,
                delegate,
                (*this).code_flush_mode,
                (*this).mark_compact_epoch,
                (*this).should_keep_ages_unchanged,
            );
        } else {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*(*this).concurrent_marking).heap),
                ScopeId::MC_BACKGROUND_MARKING,
                ThreadKind::Background,
            ));
            ConcurrentMarking::run_major(
                (*this).concurrent_marking,
                delegate,
                (*this).code_flush_mode,
                (*this).mark_compact_epoch,
                (*this).should_keep_ages_unchanged,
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

unsafe extern "C" fn job_task_major_vtable_destroy(p0: *mut JobTaskMajor) { JobTaskMajor::destroy(p0) }

unsafe extern "C" fn job_task_major_vtable_delete(p0: *mut JobTaskMajor) {
    JobTaskMajor::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn job_task_major_vtable_run(p0: *mut JobTaskMajor, p1: *mut JobDelegate) {
    JobTaskMajor::run(p0, p1)
}

unsafe extern "C" fn job_task_major_vtable_get_max_concurrency(p0: *const JobTaskMajor, p1: usize) -> usize {
    JobTaskMajor::get_max_concurrency(p0, p1)
}

pub static JOB_TASK_MAJOR_VTABLE: rt::Const<(rt::VTable<JobTaskMajorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*(*this).concurrent_marking).heap)));
        if ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate) {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*(*this).concurrent_marking).heap),
                ScopeId::MINOR_MS_MARK_PARALLEL,
                ThreadKind::Main,
            ));
            // TRACE_GC is not needed here because the caller opens the right scope.
            ConcurrentMarking::run_minor((*this).concurrent_marking, delegate);
        } else {
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer((*(*this).concurrent_marking).heap),
                ScopeId::MINOR_MS_BACKGROUND_MARKING,
                ThreadKind::Background,
            ));
            ConcurrentMarking::run_minor((*this).concurrent_marking, delegate);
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

unsafe extern "C" fn job_task_minor_vtable_destroy(p0: *mut JobTaskMinor) { JobTaskMinor::destroy(p0) }

unsafe extern "C" fn job_task_minor_vtable_delete(p0: *mut JobTaskMinor) {
    JobTaskMinor::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn job_task_minor_vtable_run(p0: *mut JobTaskMinor, p1: *mut JobDelegate) {
    JobTaskMinor::run(p0, p1)
}

unsafe extern "C" fn job_task_minor_vtable_get_max_concurrency(p0: *const JobTaskMinor, p1: usize) -> usize {
    JobTaskMinor::get_max_concurrency(p0, p1)
}

pub static JOB_TASK_MINOR_VTABLE: rt::Const<(rt::VTable<JobTaskMinorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JobTaskMinorVtable {
        destroy: job_task_minor_vtable_destroy,
        delete: job_task_minor_vtable_delete,
        run: job_task_minor_vtable_run,
        get_max_concurrency: job_task_minor_vtable_get_max_concurrency,
    },
},));

impl ConcurrentMarking {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, weak_objects: *mut WeakObjects) {
        (*this).job_handle = unique_ptr::<JobHandle, default_delete<JobHandle>>::new();
        (*this).heap = heap;
        (*this).garbage_collector = optional::<GarbageCollector>::new_garbage_collector();
        (*this).weak_objects = weak_objects;
        (*this).task_state = VectorTaskState::new();
        (*this).total_marked_bytes = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
        (*this).another_ephemeron_iteration = AtomicBool::from_d(false);
        (*this).current_job_trace_id = optional::<usize>::new_2();
        (*this).minor_marking_state = unique_ptr::<MinorMarkingState, default_delete<MinorMarkingState>>::new();
        (*this).estimate_concurrency = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
        let max_tasks: u32 = if V8_FLAGS.concurrent_marking_max_worker_num.to_u32() == 0 {
            let object = V8::get_current_platform();
            let num_threads: i32 = ((**(object as *const *const PlatformVtable)).number_of_worker_threads)(object);
            num_threads as u32
        } else {
            V8_FLAGS.concurrent_marking_max_worker_num.to_u32()
        };
        VectorTaskState::reserve(&raw mut (*this).task_state, max_tasks.wrapping_add(1) as usize);
        let mut i: u32 = 0;
        while i <= max_tasks {
            VectorTaskState::emplace_back_10::<*mut unique_ptr<TaskState, default_delete<TaskState>>>(
                &raw mut (*this).task_state,
                &mut rt::scoped(make_unique_2::<TaskState>()).0,
            );
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<MinorMarkingState, default_delete<MinorMarkingState>>::destroy_3(
            &raw mut (*this).minor_marking_state,
        );
        VectorTaskState::destroy_5(&raw mut (*this).task_state);
        unique_ptr::<JobHandle, default_delete<JobHandle>>::destroy_job_handle(&raw mut (*this).job_handle);
    }
}

impl ConcurrentMarking {
    pub unsafe fn run_major(
        this: *mut Self,
        delegate: *mut JobDelegate,
        code_flush_mode: EnumSet<CodeFlushMode>,
        mark_compact_epoch: u32,
        should_keep_ages_unchanged: bool,
    ) {
        let bytes_until_interrupt_check = (64 * KB) as usize;
        let objects_until_interrupt_check: i32 = 1000;
        let is_joining_thread: bool = ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate);
        synchronization_point!(
            (if is_joining_thread {
                string_view::of(c"ConcurrentMarkerMajorMainThread")
            } else {
                string_view::of(c"ConcurrentMarkerMajorBgThread")
            })
        );
        let task_id: u8 = ((**(delegate as *const *const JobDelegateVtable)).get_task_id)(delegate).wrapping_add(1);
        let task_state = (*VectorTaskState::index_mut(&raw mut (*this).task_state, task_id as usize)).get();
        let cpp_heap = CppHeap::from(Heap::cpp_heap((*this).heap));
        rt::object!(
            local_marking_worklists = MarkingWorklistsLocal::construct(
                (*this).marking_worklists,
                CppHeap::create_cpp_marking_state(cpp_heap)
            )
        );
        rt::object!(local_weak_objects = WeakObjectsLocal::construct((*this).weak_objects));
        rt::local!(
            visitor = ConcurrentMarkingVisitor::construct(
                local_marking_worklists,
                local_weak_objects,
                (*this).heap,
                mark_compact_epoch,
                code_flush_mode,
                should_keep_ages_unchanged,
                GCTracer::code_flushing_increase(Heap::tracer((*this).heap)),
                &raw mut (*task_state).memory_chunk_live_bytes_map,
                &raw mut (*task_state).memory_chunk_typed_slots_map
            )
        );
        let mut native_context_inferrer = rt::room!(NativeContextInferrer);
        let native_context_stats = &raw mut (*task_state).native_context_stats;
        let mut time_ms = 0.0f64;
        let mut marked_bytes: usize = 0;
        let isolate = Heap::isolate((*this).heap);
        if V8_FLAGS.trace_concurrent_marking.to_bool() {
            Isolate::print_with_timestamp(
                isolate,
                c"Starting major concurrent marking task %d\n".as_ptr(),
                rt::va!(task_id as i32),
            );
        }
        let mut another_ephemeron_iteration = false;
        let young_pending_allocations = Heap::young_pending_allocations((*this).heap);
        let mut young_pending_snapshot = YoungPendingAllocationsSnapshot::new();
        {
            let _scope = rt::scoped(TimedScope::new(&raw mut time_ms));
            let mut ephemeron = Ephemeron::new();
            while WorklistLocal::<Ephemeron, 64>::pop(
                &raw mut (*local_weak_objects).current_ephemerons_local,
                &raw mut ephemeron,
            ) {
                if ConcurrentMarkingVisitor::process_ephemeron(visitor, ephemeron.key, ephemeron.value) {
                    another_ephemeron_iteration = true;
                }
            }
            let cage_base = PtrComprCageBase::from_isolate(isolate);
            let is_per_context_mode = MarkingWorklistsLocal::is_per_context_mode(local_marking_worklists);
            let mut done = false;
            while !done {
                let mut current_marked_bytes: usize = 0;
                let mut objects_processed: i32 = 0;
                while current_marked_bytes < bytes_until_interrupt_check
                    && objects_processed < objects_until_interrupt_check
                {
                    let mut object = TaggedHeapObject::new();
                    if !MarkingWorklistsLocal::pop(local_marking_worklists, &raw mut object) {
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
                    YoungPendingAllocations::update_snapshot_if_outdated(
                        young_pending_allocations,
                        &raw mut young_pending_snapshot,
                    );
                    let addr = object.address();
                    if YoungPendingAllocationsSnapshot::contains(&raw const young_pending_snapshot, addr) {
                        MarkingWorklistsLocal::push_on_hold(local_marking_worklists, object);
                    } else {
                        let map = HeapObject::map_with_tag(object.arrow(), ACQUIRE_LOAD);
                        // The marking worklist should never contain filler objects.
                        check!(!is_free_space_or_filler_map(map), c"!IsFreeSpaceOrFillerMap(map)");
                        if is_per_context_mode {
                            let mut context: usize = 0;
                            if NativeContextInferrer::infer(
                                &raw mut native_context_inferrer,
                                cage_base,
                                map,
                                object,
                                &raw mut context,
                            ) {
                                MarkingWorklistsLocal::switch_to_context(local_marking_worklists, context);
                            }
                        }
                        let visited_size =
                            HeapVisitor::<ConcurrentMarkingVisitor>::visit_map_concurrent_marking_visitor(
                                visitor as *mut HeapVisitor<ConcurrentMarkingVisitor>,
                                map,
                                object,
                            );
                        ConcurrentMarkingVisitor::increment_live_bytes_cached(
                            visitor,
                            sbx_cast_ptr::<BasePage, MutablePage, CastTraitsMutablePage>(
                                BasePage::from_heap_object_isolate(Heap::isolate((*this).heap), object),
                            ),
                            visited_size as isize,
                        );
                        if is_per_context_mode {
                            NativeContextStats::increment_size(
                                native_context_stats,
                                MarkingWorklistsLocal::context(local_marking_worklists),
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
                AsAtomicWord::relaxed_store::<usize, AsAtomicImplCastHelper<isize, usize>>(
                    &raw mut (*task_state).marked_bytes,
                    marked_bytes,
                );
                if ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
                    break;
                }
            }
            check!(
                WorklistLocal::<Ephemeron, 64>::is_local_empty(
                    &raw const (*local_weak_objects).current_ephemerons_local
                ),
                c"local_weak_objects.current_ephemerons_local.IsLocalEmpty()"
            );
            MarkingWorklistsLocal::publish(local_marking_worklists);
            WeakObjectsLocal::publish(local_weak_objects);
            AsAtomicWord::relaxed_store::<usize, AsAtomicImplCastHelper<isize, usize>>(
                &raw mut (*task_state).marked_bytes,
                0,
            );
            AtomicBaseTrue::<usize>::add_assign(&raw mut (*this).total_marked_bytes.base, marked_bytes);
            if another_ephemeron_iteration {
                Self::set_another_ephemeron_iteration(this, true);
            }
        }
        if V8_FLAGS.trace_concurrent_marking.to_bool() {
            Isolate::print_with_timestamp(
                Heap::isolate((*this).heap),
                c"Major task %d concurrently marked %dKB in %.2fms\n".as_ptr(),
                rt::va!(task_id as i32, (marked_bytes / KB as usize) as i32, time_ms),
            );
        }
    }

    #[inline(always)]
    pub unsafe fn run_minor_impl(this: *mut Self, delegate: *mut JobDelegate) -> usize {
        let is_joining_thread: bool = ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate);
        let mut marked_bytes: usize = 0;
        let mut current_marked_bytes: usize = 0;
        let mut objects_processed: i32 = 0;
        let young_pending_allocations = Heap::young_pending_allocations((*this).heap);
        let mut young_pending_snapshot = YoungPendingAllocationsSnapshot::new();
        rt::object!(visitor = YoungGenerationMarkingVisitor::<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>::construct_from_concurrent((*this).heap));
        let mut remembered_sets = YoungGenerationRememberedSetsMarkingWorklistLocal::new(
            MinorMarkSweepCollector::remembered_sets_marking_handler(Heap::minor_mark_sweep_collector((*this).heap)),
        );
        let marking_worklists_local = YoungGenerationMarkingVisitor::<
            { YoungGenerationMarkingVisitationMode::Concurrent as i32 },
        >::marking_worklists_local(visitor);
        let isolate = Heap::isolate((*this).heap);
        MinorMarkingState::marker_started((*this).minor_marking_state.arrow());
        loop {
            {
                if ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate) {
                    MarkingWorklistsLocal::merge_on_hold(marking_worklists_local);
                }
                let mut heap_object = TaggedHeapObject::new();
                let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                    Heap::tracer((*this).heap),
                    ScopeId::MINOR_MS_BACKGROUND_MARKING_CLOSURE,
                    ThreadKind::Background,
                ));
                while MarkingWorklistsLocal::pop(marking_worklists_local, &raw mut heap_object) {
                    synchronization_point_test_only!(
                        (if is_joining_thread {
                            string_view::of(c"ConcurrentMarkerMinorPerItemMainThread")
                        } else {
                            string_view::of(c"ConcurrentMarkerMinorPerItemBgThread")
                        })
                    );
                    YoungPendingAllocations::update_snapshot_if_outdated(
                        young_pending_allocations,
                        &raw mut young_pending_snapshot,
                    );
                    if YoungPendingAllocationsSnapshot::contains(
                        &raw const young_pending_snapshot,
                        HeapObject::address(heap_object.arrow()),
                    ) {
                        MarkingWorklistsLocal::push_on_hold(YoungGenerationMarkingVisitor::<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>::marking_worklists_local(visitor), heap_object);
                    } else {
                        let map = HeapObject::map(heap_object.arrow());
                        let visited_size = HeapVisitor::<
                            YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>,
                        >::visit_map_young_generation_marking_visitor_concurrent(
                            visitor
                                as *mut HeapVisitor<
                                    YoungGenerationMarkingVisitor<
                                        { YoungGenerationMarkingVisitationMode::Concurrent as i32 },
                                    >,
                                >,
                            map,
                            heap_object,
                        );
                        if visited_size != 0 {
                            current_marked_bytes = current_marked_bytes.wrapping_add(visited_size);
                            YoungGenerationMarkingVisitor::<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>::increment_live_bytes_cached::<{ YoungGenerationMarkingVisitor::<{ YoungGenerationMarkingVisitationMode::Concurrent as i32 }>::ENTRIES_MASK_CONCURRENT }>(visitor, MutablePage::from_heap_object(isolate, heap_object), visited_size as isize);
                        }
                    }
                    if current_marked_bytes >= BYTES_UNTIL_INTERRUPT_CHECK || {
                        objects_processed = objects_processed.wrapping_add(1);
                        objects_processed
                    } >= OBJECTS_UNTIL_INTERRUPT_CHECK
                    {
                        marked_bytes = marked_bytes.wrapping_add(current_marked_bytes);
                        if ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
                            MinorMarkingState::marker_done((*this).minor_marking_state.arrow());
                            return marked_bytes;
                        }
                        objects_processed = 0;
                        current_marked_bytes = 0;
                    }
                }
            }
            if !YoungGenerationRememberedSetsMarkingWorklistLocal::process_next_item::<
                { YoungGenerationMarkingVisitationMode::Concurrent as i32 },
            >(&raw mut remembered_sets, visitor)
            {
                break;
            }
        }
        if MinorMarkingState::marker_done((*this).minor_marking_state.arrow()) {
            // This is the last active marker and it ran out of work. Request GC
            // finalization.
            MinorMarkSweepCollector::request_gc(Heap::minor_mark_sweep_collector((*this).heap));
        }
        marked_bytes.wrapping_add(current_marked_bytes)
    }

    #[inline(always)]
    pub unsafe fn run_minor_impl_parallel(this: *mut Self, delegate: *mut JobDelegate) -> usize {
        let is_joining_thread: bool = ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate);
        let mut marked_bytes: usize = 0;
        let mut current_marked_bytes: usize = 0;
        let mut objects_processed: i32 = 0;
        let young_pending_allocations = Heap::young_pending_allocations((*this).heap);
        let mut young_pending_snapshot = YoungPendingAllocationsSnapshot::new();
        rt::object!(visitor = YoungGenerationMarkingVisitor::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::construct_from_parallel((*this).heap));
        let mut remembered_sets = YoungGenerationRememberedSetsMarkingWorklistLocal::new(
            MinorMarkSweepCollector::remembered_sets_marking_handler(Heap::minor_mark_sweep_collector((*this).heap)),
        );
        let marking_worklists_local = YoungGenerationMarkingVisitor::<
            { YoungGenerationMarkingVisitationMode::Parallel as i32 },
        >::marking_worklists_local(visitor);
        let isolate = Heap::isolate((*this).heap);
        MinorMarkingState::marker_started((*this).minor_marking_state.arrow());
        loop {
            {
                if ((**(delegate as *const *const JobDelegateVtable)).is_joining_thread)(delegate) {
                    MarkingWorklistsLocal::merge_on_hold(marking_worklists_local);
                }
                let mut heap_object = TaggedHeapObject::new();
                let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                    Heap::tracer((*this).heap),
                    ScopeId::MINOR_MS_BACKGROUND_MARKING_CLOSURE,
                    ThreadKind::Background,
                ));
                while MarkingWorklistsLocal::pop(marking_worklists_local, &raw mut heap_object) {
                    synchronization_point_test_only!(
                        (if is_joining_thread {
                            string_view::of(c"ConcurrentMarkerMinorPerItemMainThread")
                        } else {
                            string_view::of(c"ConcurrentMarkerMinorPerItemBgThread")
                        })
                    );
                    YoungPendingAllocations::update_snapshot_if_outdated(
                        young_pending_allocations,
                        &raw mut young_pending_snapshot,
                    );
                    if YoungPendingAllocationsSnapshot::contains(
                        &raw const young_pending_snapshot,
                        HeapObject::address(heap_object.arrow()),
                    ) {
                        MarkingWorklistsLocal::push_on_hold(YoungGenerationMarkingVisitor::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::marking_worklists_local(visitor), heap_object);
                    } else {
                        let map = HeapObject::map(heap_object.arrow());
                        let visited_size = HeapVisitor::<
                            YoungGenerationMarkingVisitor<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>,
                        >::visit_map_young_generation_marking_visitor_parallel(
                            visitor
                                as *mut HeapVisitor<
                                    YoungGenerationMarkingVisitor<
                                        { YoungGenerationMarkingVisitationMode::Parallel as i32 },
                                    >,
                                >,
                            map,
                            heap_object,
                        );
                        if visited_size != 0 {
                            current_marked_bytes = current_marked_bytes.wrapping_add(visited_size);
                            YoungGenerationMarkingVisitor::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::increment_live_bytes_cached::<{ YoungGenerationMarkingVisitor::<{ YoungGenerationMarkingVisitationMode::Parallel as i32 }>::ENTRIES_MASK_PARALLEL }>(visitor, MutablePage::from_heap_object(isolate, heap_object), visited_size as isize);
                        }
                    }
                    if current_marked_bytes >= BYTES_UNTIL_INTERRUPT_CHECK || {
                        objects_processed = objects_processed.wrapping_add(1);
                        objects_processed
                    } >= OBJECTS_UNTIL_INTERRUPT_CHECK
                    {
                        marked_bytes = marked_bytes.wrapping_add(current_marked_bytes);
                        if ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
                            MinorMarkingState::marker_done((*this).minor_marking_state.arrow());
                            return marked_bytes;
                        }
                        objects_processed = 0;
                        current_marked_bytes = 0;
                    }
                }
            }
            if !YoungGenerationRememberedSetsMarkingWorklistLocal::process_next_item::<
                { YoungGenerationMarkingVisitationMode::Parallel as i32 },
            >(&raw mut remembered_sets, visitor)
            {
                break;
            }
        }
        if MinorMarkingState::marker_done((*this).minor_marking_state.arrow()) {
            // This is the last active marker and it ran out of work. Request GC
            // finalization.
            MinorMarkSweepCollector::request_gc(Heap::minor_mark_sweep_collector((*this).heap));
        }
        marked_bytes.wrapping_add(current_marked_bytes)
    }
}

impl ConcurrentMarking {
    pub unsafe fn run_minor(this: *mut Self, delegate: *mut JobDelegate) {
        let task_id: u8 = ((**(delegate as *const *const JobDelegateVtable)).get_task_id)(delegate).wrapping_add(1);
        let mut time_ms = 0.0f64;
        let isolate = Heap::isolate((*this).heap);
        if V8_FLAGS.trace_concurrent_marking.to_bool() {
            Isolate::print_with_timestamp(
                isolate,
                c"Starting minor concurrent marking task %d\n".as_ptr(),
                rt::va!(task_id as i32),
            );
        }
        let marked_bytes: usize = {
            let _scope = rt::scoped(TimedScope::new(&raw mut time_ms));
            if MinorMarkSweepCollector::is_in_atomic_pause(Heap::minor_mark_sweep_collector((*this).heap)) {
                // This gets a lower bound for estimated concurrency as we may have marked
                // most of the graph concurrently already and may not be using parallism
                // as much.
                AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).estimate_concurrency.base, 1, MEMORY_ORDER_RELAXED);
                Self::run_minor_impl_parallel(this, delegate)
            } else {
                Self::run_minor_impl(this, delegate)
            }
        };
        if V8_FLAGS.trace_concurrent_marking.to_bool() {
            Isolate::print_with_timestamp(
                Heap::isolate((*this).heap),
                c"Minor task %d concurrently marked %dKB in %.2fms\n".as_ptr(),
                rt::va!(task_id as i32, (marked_bytes / KB as usize) as i32, time_ms),
            );
        }
    }

    /// Schedules asynchronous job to perform concurrent marking at |priority|.
    /// Objects in the heap should not be moved while these are active (can be
    /// stopped safely via stop() or PauseScope).
    pub unsafe fn try_schedule_job(this: *mut Self, garbage_collector: GarbageCollector, mut priority: TaskPriority) {
        if matches!(garbage_collector, GarbageCollector::MARK_COMPACTOR)
            && !MarkCompactCollector::use_background_threads_in_cycle(Heap::mark_compact_collector((*this).heap))
        {
            return;
        }
        if matches!(garbage_collector, GarbageCollector::MINOR_MARK_SWEEPER)
            && !MinorMarkSweepCollector::use_background_threads_in_cycle(Heap::minor_mark_sweep_collector((*this).heap))
        {
            return;
        }
        if V8_FLAGS.concurrent_marking_high_priority_threads.to_bool() {
            priority = TaskPriority::UserBlocking;
        }
        (*this).garbage_collector = optional::<GarbageCollector>::from_v_ref(garbage_collector);
        if matches!(garbage_collector, GarbageCollector::MARK_COMPACTOR) {
            MarkingWorklistsLocal::publish(MarkCompactCollector::local_marking_worklists(
                Heap::mark_compact_collector((*this).heap),
            ));
            (*this).marking_worklists =
                MarkCompactCollector::marking_worklists(Heap::mark_compact_collector((*this).heap));
            rt::scoped!(unique_ptr<JobTaskMajor, default_delete<JobTaskMajor>>, job = make_unique::<JobTaskMajor, unique_ptr<JobTaskMajor, default_delete<JobTaskMajor>>>(JobTaskMajor::new(this, MarkCompactCollector::epoch(Heap::mark_compact_collector((*this).heap)), MarkCompactCollector::code_flush_mode(Heap::mark_compact_collector((*this).heap)), Heap::should_current_gc_keep_ages_unchanged((*this).heap))));
            optional::<usize>::emplace(&raw mut (*this).current_job_trace_id, &mut JobTaskMajor::trace_id(job.arrow()));
            unique_ptr::<JobHandle, default_delete<JobHandle>>::assign_move_job_handle(
                &raw mut (*this).job_handle,
                &mut rt::scoped(Platform::post_job(
                    V8::get_current_platform(),
                    priority,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<
                        unique_ptr<JobTaskMajor, default_delete<JobTaskMajor>>,
                        JobTaskMajor,
                    >(&raw mut job),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_96_VALUE.p() }),
                ))
                .0,
            );
        } else {
            unique_ptr::<MinorMarkingState, default_delete<MinorMarkingState>>::assign_move_unique_ptr_2(
                &raw mut (*this).minor_marking_state,
                &mut rt::scoped(make_unique::<
                    MinorMarkingState,
                    unique_ptr<MinorMarkingState, default_delete<MinorMarkingState>>,
                >(MinorMarkingState::new()))
                .0,
            );
            MarkingWorklistsLocal::publish(MinorMarkSweepCollector::local_marking_worklists(
                Heap::minor_mark_sweep_collector((*this).heap),
            ));
            (*this).marking_worklists =
                MinorMarkSweepCollector::marking_worklists(Heap::minor_mark_sweep_collector((*this).heap));
            rt::scoped!(unique_ptr<JobTaskMinor, default_delete<JobTaskMinor>>, job = make_unique::<JobTaskMinor, unique_ptr<JobTaskMinor, default_delete<JobTaskMinor>>>(JobTaskMinor::new(this)));
            optional::<usize>::emplace(&raw mut (*this).current_job_trace_id, &mut JobTaskMinor::trace_id(job.arrow()));
            unique_ptr::<JobHandle, default_delete<JobHandle>>::assign_move_job_handle(
                &raw mut (*this).job_handle,
                &mut rt::scoped(Platform::post_job(
                    V8::get_current_platform(),
                    priority,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<
                        unique_ptr<JobTaskMinor, default_delete<JobTaskMinor>>,
                        JobTaskMinor,
                    >(&raw mut job),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_455_VALUE.p() }),
                ))
                .0,
            );
        }
    }

    /// Schedules asynchronous job to perform concurrent marking at |priority| if
    /// not already running, otherwise adjusts the number of workers running job
    /// and the priority if different from the default UserVisible.
    pub unsafe fn reschedule_job_if_needed(
        this: *mut Self,
        garbage_collector: GarbageCollector,
        priority: TaskPriority,
    ) {
        if matches!(garbage_collector, GarbageCollector::MARK_COMPACTOR)
            && !MarkCompactCollector::use_background_threads_in_cycle(Heap::mark_compact_collector((*this).heap))
        {
            return;
        }
        if matches!(garbage_collector, GarbageCollector::MINOR_MARK_SWEEPER)
            && !MinorMarkSweepCollector::use_background_threads_in_cycle(Heap::minor_mark_sweep_collector((*this).heap))
        {
            return;
        }
        if Heap::is_tearing_down((*this).heap) {
            return;
        }
        if Self::is_stopped(this) {
            // This DCHECK is for the case that concurrent marking was paused.
            Self::try_schedule_job(this, garbage_collector, priority);
        } else {
            if matches!(garbage_collector, GarbageCollector::MARK_COMPACTOR) {
                MarkingWorklistsLocal::publish(MarkCompactCollector::local_marking_worklists(
                    Heap::mark_compact_collector((*this).heap),
                ));
            } else {
                MarkingWorklistsLocal::publish(MinorMarkSweepCollector::local_marking_worklists(
                    Heap::minor_mark_sweep_collector((*this).heap),
                ));
            }
            if !Self::is_work_left(this) {
                return;
            }
            if !matches!(priority, TaskPriority::UserVisible) {
                let object = (*this).job_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).update_priority)(object, priority as u8);
            }
            let object = (*this).job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).notify_concurrency_increase)(object);
        }
    }

    /// Waits for scheduled job to complete.
    pub unsafe fn join(this: *mut Self) {
        if !(*this).job_handle.to_bool()
            || !{
                let object = (*this).job_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).is_valid)(object)
            }
        {
            return;
        }
        let object = (*this).job_handle.arrow();
        ((**(object as *const *const JobHandleVtable)).join)(object);
        OptionalDestructBaseTrue::<usize>::reset(&raw mut (*this).current_job_trace_id.base.base.base.base.base.base);
        OptionalDestructBaseTrue::<GarbageCollector>::reset(
            &raw mut (*this).garbage_collector.base.base.base.base.base.base,
        );
        unique_ptr::<MinorMarkingState, default_delete<MinorMarkingState>>::reset_ptr_2(
            &raw mut (*this).minor_marking_state,
            std::ptr::null_mut::<MinorMarkingState>(),
        );
    }

    /// Joins scheduled job for testing.
    pub unsafe fn join_job_for_testing(this: *mut Self) {
        if !(*this).job_handle.to_bool()
            || !{
                let object = (*this).job_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).is_valid)(object)
            }
        {
            return;
        }
        let object = (*this).job_handle.arrow();
        ((**(object as *const *const JobHandleVtable)).join)(object);
    }

    /// Preempts ongoing job ASAP. Returns true if concurrent marking was in
    /// progress, false otherwise.
    pub unsafe fn pause(this: *mut Self) -> bool {
        if !(*this).job_handle.to_bool()
            || !{
                let object = (*this).job_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).is_valid)(object)
            }
        {
            return false;
        }
        let object = (*this).job_handle.arrow();
        ((**(object as *const *const JobHandleVtable)).cancel)(object);
        true
    }

    /// Checks if all threads are stopped.
    pub unsafe fn is_stopped(this: *mut Self) -> bool {
        if !V8_FLAGS.concurrent_marking.to_bool() && !V8_FLAGS.parallel_marking.to_bool() {
            return true;
        }
        !(*this).job_handle.to_bool()
            || !{
                let object = (*this).job_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).is_valid)(object)
            }
    }
}
