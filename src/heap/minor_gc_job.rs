// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/minor-gc-job.cc, src/heap/minor-gc-job.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::include::v8_platform::{TaskPriority, TaskRunner, TaskRunnerVtable, TaskVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_unwinder::StateTag;
use crate::lib::memory::{UniquePtrAllocationObserver, UniquePtrMinorGCJobTask, UniquePtrTask, shared_ptr};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_635_VALUE, source_location};
use crate::src::common::globals::{AllocationSpace, GarbageCollectionReason};
use crate::src::copies::lib::memory::make_unique_minor_gc_job_task;
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::allocation_observer::AllocationObserver;
use crate::src::heap::base_space::{BaseSpace, BaseSpaceVtable};
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::local_heap::{LocalHeap, SetCurrentLocalHeapScope};
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::new_spaces::{NewSpace, NewSpaceVtable};
use crate::src::heap::paged_spaces::{PagedSpaceBase, StickySpace};
use crate::src::tasks::cancelable_task::{Cancelable, CancelableTask, CancelableTaskManager};
use rt::offset_of;

/// The job allows for running young generation garbage collection via platform
/// foreground tasks.
///
/// The job automatically adds an observer to schedule a task when
/// `--minor_gc_task_trigger` in percent of the regular limit is reached. The job
/// itself never checks the schedule.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCJob {
    pub heap: *mut Heap,
    pub current_task_id: usize,
    pub minor_gc_task_observer: UniquePtrAllocationObserver,
}

impl MinorGCJob {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrAllocationObserver::destroy::<(), (), ()>(&raw mut (*this).minor_gc_task_observer);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for MinorGCJob {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MinorGCJob::destroy(this) }
}

impl MinorGCJob {
    #[inline]
    pub unsafe fn is_scheduled(this: *const Self) -> bool {
        (*this).current_task_id != CancelableTaskManager::INVALID_TASK_ID
    }
}

pub unsafe fn young_generation_task_trigger_size(heap: *mut Heap) -> usize {
    let young_capacity: usize = if FlagValues::STICKY_MARK_BITS.to_bool() {
        // TODO(333906585): Adjust parameters.
        PagedSpaceBase::capacity(Heap::sticky_space(heap) as *const PagedSpaceBase)
            .wrapping_sub(StickySpace::old_objects_size(Heap::sticky_space(heap)))
    } else {
        let object = Heap::new_space(heap) as *const NewSpace;
        ((**(object as *const *const NewSpaceVtable)).total_capacity)(object)
    };
    young_capacity.wrapping_mul((*V8_FLAGS.p()).minor_gc_task_trigger.to_u32() as usize) / 100
}

pub unsafe fn young_generation_size(heap: *mut Heap) -> usize {
    if FlagValues::STICKY_MARK_BITS.to_bool() {
        StickySpace::young_objects_size(Heap::sticky_space(heap))
    } else {
        let object = Heap::new_space(heap) as *const BaseSpace;
        ((**(object as *const *const BaseSpaceVtable)).size)(object)
    }
}

/// Task observer that is registered on creation and automatically unregistered
/// on first step when a task is scheduled. The idea here is to not interrupt the
/// mutator with slow-path allocations for small allocation observer steps but
/// rather only interrupt a single time.
///
/// A task should be scheduled when young generation size reaches the task
/// trigger, but may also occur before the trigger is reached. For example,
/// this method is called from the allocation observer for new space. The
/// observer step size is detemine based on the current task trigger. However,
/// due to refining allocated bytes after sweeping (allocated bytes after
/// sweeping may be less than live bytes during marking), new space size may
/// decrease while the observer step size remains the same.
///
/// The job only checks the schedule on step and relies on the minor GC
/// cancelling the job in case it is run.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleMinorGCTaskObserver {
    pub base: AllocationObserver,
    pub heap: *mut Heap,
    pub job: *mut MinorGCJob,
    pub was_added_to_space: bool,
}

impl ScheduleMinorGCTaskObserver {
    #[inline]
    pub unsafe fn construct(this: *mut Self, job: *mut MinorGCJob, heap: *mut Heap) {
        *(this as *mut AllocationObserver) = AllocationObserver::new(AllocationObserver::NOT_USING_FIXED_STEP_SIZE);
        (*this).base.vptr = &raw const SCHEDULE_MINOR_GC_TASK_OBSERVER_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).job = job;
        (*this).was_added_to_space = false;
        // Register GC callback for all atomic pause types.
        LocalHeap::add_gc_epilogue_callback(
            Heap::main_thread_local_heap((*this).heap),
            Some(Self::gc_epilogue_callback),
            this as *mut rt::c_void,
            GCCallbacksInSafepoint::LOCAL,
        );
        Self::add_to_new_space(this);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::remove_from_new_space(this);
        LocalHeap::remove_gc_epilogue_callback(
            Heap::main_thread_local_heap((*this).heap),
            Some(Self::gc_epilogue_callback),
            this as *mut rt::c_void,
        );
        AllocationObserver::destroy(this as *mut AllocationObserver);
    }

    #[inline]
    pub unsafe fn get_next_step_size(this: *mut Self) -> isize {
        let new_space_threshold = young_generation_task_trigger_size((*this).heap);
        let new_space_size = young_generation_size((*this).heap);
        if new_space_size < new_space_threshold {
            return new_space_threshold.wrapping_sub(new_space_size) as isize;
        }
        // Force a step on next allocation.
        1
    }

    #[inline]
    pub unsafe fn step(this: *mut Self, p1: i32, p2: usize, p3: usize) {
        MinorGCJob::try_schedule_task((*this).job);
        // Remove this observer. It will be re-added after a GC.
        MainAllocator::remove_allocation_observer(
            HeapAllocator::new_space_allocator(Heap::allocator((*this).heap)),
            this as *mut AllocationObserver,
        );
        (*this).was_added_to_space = false;
    }

    #[inline]
    pub unsafe fn gc_epilogue_callback(data: *mut rt::c_void) {
        let observer = data as *mut Self;
        Self::remove_from_new_space(observer);
        Self::add_to_new_space(observer);
    }

    #[inline]
    pub unsafe fn add_to_new_space(this: *mut Self) {
        MainAllocator::add_allocation_observer(
            HeapAllocator::new_space_allocator(Heap::allocator((*this).heap)),
            this as *mut AllocationObserver,
        );
        (*this).was_added_to_space = true;
    }

    #[inline]
    pub unsafe fn remove_from_new_space(this: *mut Self) {
        if !(*this).was_added_to_space {
            return;
        }
        MainAllocator::remove_allocation_observer(
            HeapAllocator::new_space_allocator(Heap::allocator((*this).heap)),
            this as *mut AllocationObserver,
        );
        (*this).was_added_to_space = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleMinorGCTaskObserverVtable {
    pub destroy: unsafe fn(*mut ScheduleMinorGCTaskObserver),
    pub delete: unsafe fn(*mut ScheduleMinorGCTaskObserver),
    pub step: unsafe fn(*mut ScheduleMinorGCTaskObserver, i32, usize, usize),
    pub get_next_step_size: unsafe fn(*mut ScheduleMinorGCTaskObserver) -> isize,
}

pub static SCHEDULE_MINOR_GC_TASK_OBSERVER_VTABLE: rt::Const<(rt::VTable<ScheduleMinorGCTaskObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ScheduleMinorGCTaskObserverVtable {
            destroy: ScheduleMinorGCTaskObserver::destroy,
            delete: |p0| unsafe {
                ScheduleMinorGCTaskObserver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            step: ScheduleMinorGCTaskObserver::step,
            get_next_step_size: ScheduleMinorGCTaskObserver::get_next_step_size,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCJobTask {
    pub base: CancelableTask,
    pub isolate: *mut Isolate,
    pub job: *mut MinorGCJob,
}

impl MinorGCJobTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CancelableTask::destroy(this as *mut CancelableTask); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, job: *mut MinorGCJob) {
        CancelableTask::construct(this as *mut CancelableTask, isolate);
        (*this).base.base_cancelable.vptr = &raw const MINOR_GC_JOB_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_task.vptr = &raw const MINOR_GC_JOB_TASK_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).job = job;
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCJobTaskVtable {
    pub destroy: unsafe fn(*mut MinorGCJobTask),
    pub delete: unsafe fn(*mut MinorGCJobTask),
    pub run: unsafe fn(*mut MinorGCJobTask),
    pub run_internal: unsafe fn(*mut MinorGCJobTask),
}

pub static MINOR_GC_JOB_TASK_VTABLE: rt::Const<(rt::VTable<MinorGCJobTaskVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: MinorGCJobTaskVtable {
                destroy: MinorGCJobTask::destroy,
                delete: |p0| unsafe {
                    MinorGCJobTask::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
                run_internal: MinorGCJobTask::run_internal,
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(MinorGCJobTask, base.base_task) as isize),
            type_info: std::ptr::null(),
            slots: TaskVtable {
                destroy: |p0| unsafe {
                    MinorGCJobTask::destroy(
                        (p0 as *mut u8).sub(offset_of!(MinorGCJobTask, base.base_task)) as *mut MinorGCJobTask
                    )
                },
                delete: |p0| unsafe {
                    MinorGCJobTask::destroy(
                        (p0 as *mut u8).sub(offset_of!(MinorGCJobTask, base.base_task)) as *mut MinorGCJobTask
                    );
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(MinorGCJobTask, base.base_task)) as *mut rt::c_void
                    );
                },
                run: |p0| unsafe {
                    CancelableTask::run(
                        (p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask
                    )
                },
            },
        },
    ));

impl MinorGCJob {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        (*this).heap = heap;
        (*this).current_task_id = CancelableTaskManager::INVALID_TASK_ID;
        let p = rt::operator_new(size_of::<ScheduleMinorGCTaskObserver>()) as *mut ScheduleMinorGCTaskObserver;
        ScheduleMinorGCTaskObserver::construct(p, this, heap);
        (*this).minor_gc_task_observer = UniquePtrAllocationObserver::with_p(p as *mut AllocationObserver);
    }

    /// Tries to schedule a new minor GC task.
    pub unsafe fn try_schedule_task(this: *mut Self) {
        if !(*V8_FLAGS.p()).minor_gc_task.to_bool() || Self::is_scheduled(this) || Heap::is_tearing_down((*this).heap) {
            return;
        }
        let priority: TaskPriority = if (*V8_FLAGS.p()).minor_gc_task_with_lower_priority.to_bool() {
            TaskPriority::UserVisible
        } else {
            TaskPriority::UserBlocking
        };
        rt::scoped!(shared_ptr<TaskRunner>, taskrunner = Heap::get_foreground_task_runner((*this).heap, priority));
        let object = taskrunner.arrow() as *const TaskRunner;
        if ((**(object as *const *const TaskRunnerVtable)).non_nestable_tasks_enabled)(object) {
            rt::scoped!(
                UniquePtrMinorGCJobTask,
                task = make_unique_minor_gc_job_task(Heap::isolate((*this).heap), this)
            );
            (*this).current_task_id = Cancelable::id(&raw mut (*task.arrow()).base.base_cancelable);
            TaskRunner::post_non_nestable_task(
                taskrunner.arrow(),
                UniquePtrTask::from_unique_ptr_minor_gc_job_task(&raw mut task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_635_VALUE.p() }),
            );
        }
    }

    /// Cancels any previously scheduled minor GC tasks that have not yet run.
    pub unsafe fn cancel_task_if_scheduled(this: *mut Self) {
        if !Self::is_scheduled(this) {
            return;
        }
        // The task may have ran and bailed out already if major incremental marking
        // was running, in which `try_abort` will return `TaskRemoved`.
        CancelableTaskManager::try_abort(
            Isolate::cancelable_task_manager(Heap::isolate((*this).heap)),
            (*this).current_task_id,
        );
        (*this).current_task_id = CancelableTaskManager::INVALID_TASK_ID;
    }
}

impl MinorGCJobTask {
    /// CancelableTask overrides.
    pub unsafe fn run_internal(this: *mut Self) {
        let _state = rt::scoped(VMState::<{ StateTag::GC as u16 }>::new(Self::isolate(this)));
        (*(*this).job).current_task_id = CancelableTaskManager::INVALID_TASK_ID;
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Self::isolate(this)));
        let _local_heap_scope = rt::scoped(SetCurrentLocalHeapScope::new(Self::isolate(this)));
        let heap = Isolate::heap(Self::isolate(this));
        if IncrementalMarking::is_major_marking(Heap::incremental_marking(heap)) {
            // Don't trigger a minor GC while major incremental marking is active.
            return;
        }
        Heap::collect_garbage_with_retry(
            heap,
            Heap::main_thread_local_heap(heap),
            AllocationSpace::NEW_SPACE,
            GarbageCollectionReason::AllocationFailure,
        );
    }
}
