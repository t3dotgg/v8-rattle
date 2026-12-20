// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marker.cc, src/heap/cppgc-internal/marker.h
// What libv8.so has in another form than src/heap/cppgc_internal/marker.rs, or alone.

use super::*;
use crate::include::cppgc::platform::PlatformVtable;
use crate::include::v8_platform::{JobHandleVtable, TaskRunnerVtable};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut IncrementalMarkingTask),
    pub delete: unsafe extern "C" fn(*mut IncrementalMarkingTask),
    pub run: unsafe extern "C" fn(*mut IncrementalMarkingTask),
}

unsafe extern "C" fn incremental_marking_task_vtable_destroy(p0: *mut IncrementalMarkingTask) {
    IncrementalMarkingTask::destroy(p0)
}

unsafe extern "C" fn incremental_marking_task_vtable_delete(p0: *mut IncrementalMarkingTask) {
    IncrementalMarkingTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn incremental_marking_task_vtable_run(p0: *mut IncrementalMarkingTask) {
    IncrementalMarkingTask::run(p0)
}

pub static INCREMENTAL_MARKING_TASK_VTABLE: rt::Const<(rt::VTable<IncrementalMarkingTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IncrementalMarkingTaskVtable {
            destroy: incremental_marking_task_vtable_destroy,
            delete: incremental_marking_task_vtable_delete,
            run: incremental_marking_task_vtable_run,
        },
    },));

impl IncrementalMarkingTask {
    pub unsafe fn post(runner: *mut TaskRunner, marker: *mut MarkerBase) -> SingleThreadedHandle {
        // Incremental GC is possible only via the GCInvoker, so getting here
        // guarantees that either non-nestable tasks or conservative stack
        // scanning are supported. This is required so that the incremental
        // task can safely finalize GC if needed.
        let non_nestable_tasks_enabled: bool =
            ((**(runner as *const *const TaskRunnerVtable)).non_nestable_tasks_enabled)(runner);
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, task = make_unique_incremental_marking_task(marker, if non_nestable_tasks_enabled { EmbedderStackState::NoHeapPointers } else { EmbedderStackState::MayContainHeapPointers }));
        let mut handle = SingleThreadedHandle::new_copy((*task.arrow()).handle);
        let _handle = rt::guard(&raw mut handle);
        if non_nestable_tasks_enabled {
            TaskRunner::post_non_nestable_task(
                runner,
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr::<unique_ptr<Self, default_delete<Self>>, Self>(
                    &raw mut task,
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_655_VALUE.p() }),
            );
        } else {
            TaskRunner::post_task(
                runner,
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr::<unique_ptr<Self, default_delete<Self>>, Self>(
                    &raw mut task,
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_522_VALUE.p() }),
            );
        }
        core::mem::forget(_handle);
        handle
    }
}

impl MarkerBase {
    pub unsafe fn construct(this: *mut Self, heap: *mut HeapBase, platform: *mut Platform, config: MarkingConfig) {
        (*this).vptr = rt::table!(MARKER_BASE_VTABLE);
        (*this).heap = heap;
        (*this).config = config;
        (*this).platform = platform;
        (*this).foreground_task_runner =
            ((**((*this).platform as *const *const PlatformVtable)).get_foreground_task_runner)((*this).platform);
        (*this).incremental_marking_handle = SingleThreadedHandle::new();
        IncrementalMarkingAllocationObserver::construct(&raw mut (*this).incremental_marking_allocation_observer, this);
        MarkingWorklists::construct(&raw mut (*this).marking_worklists);
        MutatorMarkingState::construct(
            &raw mut (*this).mutator_marking_state,
            heap,
            &raw mut (*this).marking_worklists,
            Compactor::compaction_worklists(HeapBase::compactor(heap)),
        );
        (*this).last_bytes_marked = 0;
        (*this).is_marking = false;
        (*this).main_marking_disabled_for_testing = false;
        (*this).visited_cross_thread_persistents_in_atomic_pause = false;
        (*this).processed_cross_thread_weakness = false;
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

unsafe extern "C" fn weak_callback_job_task_vtable_destroy(p0: *mut WeakCallbackJobTask) {
    WeakCallbackJobTask::destroy(p0)
}

unsafe extern "C" fn weak_callback_job_task_vtable_delete(p0: *mut WeakCallbackJobTask) {
    WeakCallbackJobTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn weak_callback_job_task_vtable_run(p0: *mut WeakCallbackJobTask, p1: *mut JobDelegate) {
    WeakCallbackJobTask::run(p0, p1)
}

unsafe extern "C" fn weak_callback_job_task_vtable_get_max_concurrency(
    p0: *const WeakCallbackJobTask,
    p1: usize,
) -> usize {
    WeakCallbackJobTask::get_max_concurrency(p0, p1)
}

pub static WEAK_CALLBACK_JOB_TASK_VTABLE: rt::Const<(rt::VTable<WeakCallbackJobTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakCallbackJobTaskVtable {
            destroy: weak_callback_job_task_vtable_destroy,
            delete: weak_callback_job_task_vtable_delete,
            run: weak_callback_job_task_vtable_run,
            get_max_concurrency: weak_callback_job_task_vtable_get_max_concurrency,
        },
    },));

impl MarkerBase {
    pub unsafe fn process_weakness(this: *mut Self) {
        Self::process_cross_thread_weakness_if_needed(this);
        // Weakness callbacks are forbidden from allocating objects.
        rt::object!(
            disallow_gc_scope = DisallowGarbageCollectionScope::construct(&raw mut (*(*this).heap).base_heap_handle)
        );
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            HeapBase::stats_collector(Self::heap(this)), StatsCollectorScopeId::AtomicWeak
        ));
        rt::local!(root_marking_visitor = RootMarkingVisitor::construct(&raw mut (*this).mutator_marking_state));
        // Launch the parallel job before anything else to provide the maximum time
        // slice for processing.
        let mut broker = LivenessBrokerFactory::create();
        rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, job_handle = unique_ptr::<JobHandle, default_delete<JobHandle>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()));
        if matches!(HeapBase::marking_support(Self::heap(this)), HeapMarkingType::IncrementalAndConcurrent) {
            unique_ptr::<JobHandle, default_delete<JobHandle>>::assign_move_job_handle(
                &raw mut job_handle,
                &mut rt::scoped(rt::same_bytes::<_, unique_ptr<JobHandle, default_delete<JobHandle>>>(((**((*this)
                    .platform
                    as *const *const PlatformVtable))
                    .post_job)(
                    (*this).platform,
                    TaskPriority::UserBlocking as u8,
                    rt::same_bytes(unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<
                        unique_ptr<WeakCallbackJobTask, default_delete<WeakCallbackJobTask>>,
                        WeakCallbackJobTask,
                    >(
                        &mut rt::scoped(make_unique::<
                            WeakCallbackJobTask,
                            unique_ptr<WeakCallbackJobTask, default_delete<WeakCallbackJobTask>>,
                        >(WeakCallbackJobTask::new(
                            this,
                            MarkingWorklists::parallel_weak_callback_worklist(&raw mut (*this).marking_worklists),
                            &raw mut broker,
                        )))
                        .0,
                    )),
                )))
                .0,
            );
        }
        // Process same-thread roots.
        PersistentRegionBase::iterate(
            HeapBase::get_weak_persistent_region(Self::heap(this)) as *mut PersistentRegionBase,
            &raw mut (*root_marking_visitor).base.base,
        );
        // Call weak callbacks on objects that may now be pointing to dead objects.

        if HeapBase::generational_gc_supported(Self::heap(this)) {
            let remembered_set = HeapBase::remembered_set(Self::heap(this));
            if matches!((*this).config.collection_type, CollectionType::Minor) {
                // Custom callbacks assume that untraced pointers point to not yet freed
                // objects. They must make sure that upon callback completion no
                // UntracedMember points to a freed object. This may not hold true if a
                // custom callback for an old object operates with a reference to a young
                // object that was freed on a minor collection cycle. To maintain the
                // invariant that UntracedMembers always point to valid objects, execute
                // custom callbacks for old objects on each minor collection cycle.
                OldToNewRememberedSet::execute_custom_callbacks(remembered_set, broker);
            } else {
                // For major GCs, just release all the remembered weak callbacks.
                OldToNewRememberedSet::release_custom_callbacks(remembered_set);
            }
        }
        {
            // First, process weak container callbacks.
            let _inner_stats_scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                HeapBase::stats_collector(Self::heap(this)),
                StatsCollectorScopeId::WeakContainerCallbacksProcessing,
            ));
            let mut item = rt::room!(WeakCallbackItem);
            let collections_local =
                BasicMarkingState::weak_container_callback_worklist(&raw mut (*this).mutator_marking_state.base);
            while WorklistLocal::<WeakCallbackItem, 64>::pop(collections_local, &raw mut item) {
                rt::known(item.callback)(&raw const broker, item.parameter);
            }
        }
        {
            // Then, process custom weak callbacks.
            let _inner_stats_scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                HeapBase::stats_collector(Self::heap(this)),
                StatsCollectorScopeId::CustomCallbacksProcessing,
            ));
            let mut item = rt::room!(WeakCallbackItem);
            let custom_callbacks =
                BasicMarkingState::weak_custom_callback_worklist(&raw mut (*this).mutator_marking_state.base);
            while WorklistLocal::<WeakCallbackItem, 16>::pop(custom_callbacks, &raw mut item) {
                rt::known(item.callback)(&raw const broker, item.parameter);
                if HeapBase::generational_gc_supported(Self::heap(this)) {
                    OldToNewRememberedSet::add_weak_callback(HeapBase::remembered_set(Self::heap(this)), item);
                }
            }
        }
        if job_handle.to_bool() {
            let object = job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).join)(object);
        } else {
            let mut item = rt::room!(WeakCallbackItem);
            let local = BasicMarkingState::parallel_weak_callback_worklist(&raw mut (*this).mutator_marking_state.base);
            while WorklistLocal::<WeakCallbackItem, 64>::pop(local, &raw mut item) {
                rt::known(item.callback)(&raw const broker, item.parameter);
            }
        }
        // Weak callbacks should not add any new objects for marking.
    }
}
