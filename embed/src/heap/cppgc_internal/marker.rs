// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marker.cc, src/heap/cppgc-internal/marker.h
// What libv8.so has in another form than src/heap/cppgc_internal/marker.rs, or alone.

use super::*;
use crate::include::cppgc::platform::PlatformVtable;
use crate::include::v8_platform::{JobHandleVtable, TaskRunnerVtable};

pub trait DrainWorklistWithPredicate<const N: u32, T, U, const DEADLINE_CHECK_INTERVAL: usize>: Sized {
    unsafe fn drain_worklist_with_predicate(
        should_yield: impl Fn() -> bool + Copy,
        create_stats_scope: impl Fn(Ptr<InternalScope<{ TraceCategory::Disabled as u32 }, N, T>>) + Copy,
        worklist_local: Self,
        process_worklist_item: impl Fn(Ptr<U>) + Copy,
    ) -> bool;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut IncrementalMarkingTask),
    pub delete: unsafe extern "C" fn(*mut IncrementalMarkingTask),
    pub run: unsafe extern "C" fn(*mut IncrementalMarkingTask),
}

unsafe extern "C" fn incremental_marking_task_vtable_destroy(p0: *mut IncrementalMarkingTask) { (*p0).destroy() }

unsafe extern "C" fn incremental_marking_task_vtable_delete(p0: *mut IncrementalMarkingTask) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn incremental_marking_task_vtable_run(p0: *mut IncrementalMarkingTask) { (*p0).run() }

pub static INCREMENTAL_MARKING_TASK_VTABLE: rt::Const<(rt::VTable<IncrementalMarkingTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IncrementalMarkingTaskVtable {
            destroy: incremental_marking_task_vtable_destroy,
            delete: incremental_marking_task_vtable_delete,
            run: incremental_marking_task_vtable_run,
        },
    },));

impl IncrementalMarkingTask {
    pub unsafe fn post(runner: Ptr<TaskRunner>, marker: Ptr<MarkerBase>) -> SingleThreadedHandle {
        // Incremental GC is possible only via the GCInvoker, so getting here
        // guarantees that either non-nestable tasks or conservative stack
        // scanning are supported. This is required so that the incremental
        // task can safely finalize GC if needed.
        let non_nestable_tasks_enabled: bool =
            ((*runner.cast::<Ptr<TaskRunnerVtable>>()).non_nestable_tasks_enabled)(runner.raw());
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, task = make_unique_incremental_marking_task(marker, if non_nestable_tasks_enabled { EmbedderStackState::NoHeapPointers } else { EmbedderStackState::MayContainHeapPointers }));
        let mut handle = SingleThreadedHandle::new_copy(task.handle);
        let _handle = rt::guard(handle.p());
        if non_nestable_tasks_enabled {
            runner.post_non_nestable_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task.p()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_192_VALUE.p() }),
            );
        } else {
            runner.post_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task.p()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_774_VALUE.p() }),
            );
        }
        core::mem::forget(_handle);
        handle
    }
}

impl MarkerBase {
    pub unsafe fn construct(&self, heap: Ptr<HeapBase>, platform: Ptr<Platform>, config: MarkingConfig) {
        self.m().vptr = Ptr::new(rt::table!(MARKER_BASE_VTABLE));
        self.m().heap = heap;
        self.m().config = config;
        self.m().platform = platform;
        self.m().foreground_task_runner = rt::same_bytes(
            ((*self.platform.cast::<Ptr<PlatformVtable>>()).get_foreground_task_runner)(self.platform.raw())
        );
        self.m().incremental_marking_handle = SingleThreadedHandle::new();
        self.incremental_marking_allocation_observer.construct(self.p());
        self.marking_worklists.construct();
        self.mutator_marking_state.construct(heap, self.marking_worklists.p(), heap.compactor().compaction_worklists());
        self.m().last_bytes_marked = 0;
        self.m().is_marking = false;
        self.m().main_marking_disabled_for_testing = false;
        self.m().visited_cross_thread_persistents_in_atomic_pause = false;
        self.m().processed_cross_thread_weakness = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackJobTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut WeakCallbackJobTask),
    pub delete: unsafe extern "C" fn(*mut WeakCallbackJobTask),
    pub run: unsafe extern "C" fn(*mut WeakCallbackJobTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const WeakCallbackJobTask, usize) -> usize,
}

unsafe extern "C" fn weak_callback_job_task_vtable_destroy(p0: *mut WeakCallbackJobTask) { (*p0).destroy() }

unsafe extern "C" fn weak_callback_job_task_vtable_delete(p0: *mut WeakCallbackJobTask) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn weak_callback_job_task_vtable_run(p0: *mut WeakCallbackJobTask, p1: *mut JobDelegate) {
    (*p0).run(Ptr::new(p1))
}

unsafe extern "C" fn weak_callback_job_task_vtable_get_max_concurrency(
    p0: *const WeakCallbackJobTask,
    p1: usize,
) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static WEAK_CALLBACK_JOB_TASK_VTABLE: rt::Const<(rt::VTable<WeakCallbackJobTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WeakCallbackJobTaskVtable {
            destroy: weak_callback_job_task_vtable_destroy,
            delete: weak_callback_job_task_vtable_delete,
            run: weak_callback_job_task_vtable_run,
            get_max_concurrency: weak_callback_job_task_vtable_get_max_concurrency,
        },
    },));

impl MarkerBase {
    pub unsafe fn process_weakness(&self) {
        self.process_cross_thread_weakness_if_needed();
        // Weakness callbacks are forbidden from allocating objects.
        rt::object!(disallow_gc_scope = DisallowGarbageCollectionScope::construct(self.heap.base_heap_handle.p()));
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(self.heap().stats_collector(), StatsCollectorScopeId::AtomicWeak));
        rt::local!(root_marking_visitor = RootMarkingVisitor::construct(self.mutator_marking_state.p()));
        // Launch the parallel job before anything else to provide the maximum time
        // slice for processing.
        let mut broker = LivenessBrokerFactory::create();
        rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, job_handle = unique_ptr::<JobHandle, default_delete<JobHandle>>::from_ptrrtcvoid(Ptr::null()));
        if matches!(self.heap().marking_support(), HeapMarkingType::IncrementalAndConcurrent) {
            job_handle.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(rt::same_bytes::<_, unique_ptr<JobHandle, default_delete<JobHandle>>>(((*self
                    .platform
                    .cast::<Ptr<PlatformVtable>>())
                .post_job)(
                    self.platform.raw(),
                    TaskPriority::UserBlocking as u8,
                    rt::same_bytes(unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(Ptr::to(
                        &mut rt::scoped(make_unique::<
                            _,
                            unique_ptr<WeakCallbackJobTask, default_delete<WeakCallbackJobTask>>,
                        >(WeakCallbackJobTask::new(
                            self.p(),
                            self.marking_worklists.parallel_weak_callback_worklist(),
                            broker.p(),
                        )))
                        .0,
                    ))),
                )))
                .0,
            ));
        }
        // Process same-thread roots.
        self.heap().get_weak_persistent_region().iterate(root_marking_visitor.base.base.p());
        // Call weak callbacks on objects that may now be pointing to dead objects.

        if self.heap().generational_gc_supported() {
            let remembered_set = self.heap().remembered_set();
            if matches!(self.config.collection_type, CollectionType::Minor) {
                // Custom callbacks assume that untraced pointers point to not yet freed
                // objects. They must make sure that upon callback completion no
                // UntracedMember points to a freed object. This may not hold true if a
                // custom callback for an old object operates with a reference to a young
                // object that was freed on a minor collection cycle. To maintain the
                // invariant that UntracedMembers always point to valid objects, execute
                // custom callbacks for old objects on each minor collection cycle.
                remembered_set.execute_custom_callbacks(broker);
            } else {
                // For major GCs, just release all the remembered weak callbacks.
                remembered_set.release_custom_callbacks();
            }
        }
        {
            // First, process weak container callbacks.
            let _inner_stats_scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                self.heap().stats_collector(),
                StatsCollectorScopeId::WeakContainerCallbacksProcessing,
            ));
            let mut item = rt::room!(WeakCallbackItem);
            let collections_local = self.mutator_marking_state.weak_container_callback_worklist();
            while collections_local.pop(item.p()) {
                rt::known(item.callback)(broker.p().raw(), item.parameter.raw());
            }
        }
        {
            // Then, process custom weak callbacks.
            let _inner_stats_scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                self.heap().stats_collector(),
                StatsCollectorScopeId::CustomCallbacksProcessing,
            ));
            let mut item = rt::room!(WeakCallbackItem);
            let custom_callbacks = self.mutator_marking_state.weak_custom_callback_worklist();
            while custom_callbacks.pop(item.p()) {
                rt::known(item.callback)(broker.p().raw(), item.parameter.raw());
                if self.heap().generational_gc_supported() {
                    self.heap().remembered_set().add_weak_callback(item);
                }
            }
        }
        if job_handle.to_bool() {
            let object = job_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).join)(object.raw());
        } else {
            let mut item = rt::room!(WeakCallbackItem);
            let local = self.mutator_marking_state.parallel_weak_callback_worklist();
            while local.pop(item.p()) {
                rt::known(item.callback)(broker.p().raw(), item.parameter.raw());
            }
        }
        // Weak callbacks should not add any new objects for marking.
    }
}
