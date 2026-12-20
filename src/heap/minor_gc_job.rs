// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/minor-gc-job.cc, src/heap/minor-gc-job.h

use crate::include::v8_platform::{TaskPriority, TaskRunner, TaskRunner_vtable, Task_vtable, task_priority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Task_abff1, unique_ptr_AllocationObserver};
use crate::lib::source_location::{__Cr_source_location___impl_value_35a79, source_location};
use crate::src::common::globals::{NEW_SPACE, garbage_collection_reason};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_Task_0;
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::heap::allocation_observer::AllocationObserver;
use crate::src::heap::base_space::{BaseSpace, BaseSpace_vtable};
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::local_heap::{LocalHeap, SetCurrentLocalHeapScope};
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::new_spaces::{NewSpace, NewSpace_vtable};
use crate::src::heap::paged_spaces::{PagedSpaceBase, StickySpace};
use crate::src::tasks::cancelable_task::{Cancelable, CancelableTask, CancelableTaskManager};
use rt::offset_of;

pub unsafe fn YoungGenerationTaskTriggerSize(heap: *mut Heap) -> usize {
    let young_capacity: usize = if FlagValues::sticky_mark_bits.to_bool() {
        // TODO(333906585): Adjust parameters.
        PagedSpaceBase::Capacity(Heap::sticky_space(heap) as *const PagedSpaceBase)
            .wrapping_sub(StickySpace::old_objects_size(Heap::sticky_space(heap)))
    } else {
        let this_1 = Heap::new_space(heap) as *const NewSpace;
        ((**(this_1 as *const *const NewSpace_vtable)).TotalCapacity)(this_1)
    };
    young_capacity.wrapping_mul((*v8_flags.p()).minor_gc_task_trigger.to_u32() as usize) / 100
}

pub unsafe fn YoungGenerationSize(heap: *mut Heap) -> usize {
    if FlagValues::sticky_mark_bits.to_bool() {
        StickySpace::young_objects_size(Heap::sticky_space(heap))
    } else {
        let this_1 = Heap::new_space(heap) as *const BaseSpace;
        ((**(this_1 as *const *const BaseSpace_vtable)).Size)(this_1)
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
    pub heap_: *mut Heap,
    pub job_: *mut MinorGCJob,
    pub was_added_to_space_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleMinorGCTaskObserver_vtable {
    pub destroy: unsafe fn(*mut ScheduleMinorGCTaskObserver),
    pub delete: unsafe fn(*mut ScheduleMinorGCTaskObserver),
    pub Step: unsafe fn(*mut ScheduleMinorGCTaskObserver, i32, usize, usize),
    pub GetNextStepSize: unsafe fn(*mut ScheduleMinorGCTaskObserver) -> isize,
}

pub static ScheduleMinorGCTaskObserver_VTABLE: rt::Const<(rt::VTable<ScheduleMinorGCTaskObserver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ScheduleMinorGCTaskObserver_vtable {
            destroy: ScheduleMinorGCTaskObserver::dtor,
            delete: |p0| unsafe {
                ScheduleMinorGCTaskObserver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Step: ScheduleMinorGCTaskObserver::Step,
            GetNextStepSize: ScheduleMinorGCTaskObserver::GetNextStepSize,
        },
    },));

impl ScheduleMinorGCTaskObserver {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, job: *mut MinorGCJob, heap: *mut Heap) {
        *(this as *mut AllocationObserver) = AllocationObserver::new(AllocationObserver::kNotUsingFixedStepSize);
        (*this).base.vptr = &raw const ScheduleMinorGCTaskObserver_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).job_ = job;
        (*this).was_added_to_space_ = false;
        // Register GC callback for all atomic pause types.
        LocalHeap::AddGCEpilogueCallback(
            Heap::main_thread_local_heap((*this).heap_),
            Some(Self::GCEpilogueCallback),
            this as *mut rt::c_void,
            GCCallbacksInSafepoint::kLocal,
        );
        Self::AddToNewSpace(this);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::RemoveFromNewSpace(this);
        LocalHeap::RemoveGCEpilogueCallback(
            Heap::main_thread_local_heap((*this).heap_),
            Some(Self::GCEpilogueCallback),
            this as *mut rt::c_void,
        );
        AllocationObserver::dtor(this as *mut AllocationObserver);
    }

    #[inline]
    pub unsafe fn GetNextStepSize(this: *mut Self) -> isize {
        let new_space_threshold = YoungGenerationTaskTriggerSize((*this).heap_);
        let new_space_size = YoungGenerationSize((*this).heap_);
        if new_space_size < new_space_threshold {
            return new_space_threshold.wrapping_sub(new_space_size) as isize;
        }
        // Force a step on next allocation.
        1
    }

    #[inline]
    pub unsafe fn Step(this: *mut Self, p1: i32, p2: usize, p3: usize) {
        MinorGCJob::TryScheduleTask((*this).job_);
        // Remove this observer. It will be re-added after a GC.
        MainAllocator::RemoveAllocationObserver(
            HeapAllocator::new_space_allocator(Heap::allocator((*this).heap_)),
            this as *mut AllocationObserver,
        );
        (*this).was_added_to_space_ = false;
    }

    #[inline]
    pub unsafe fn GCEpilogueCallback(data: *mut rt::c_void) {
        let observer = data as *mut Self;
        Self::RemoveFromNewSpace(observer);
        Self::AddToNewSpace(observer);
    }

    #[inline]
    pub unsafe fn AddToNewSpace(this: *mut Self) {
        MainAllocator::AddAllocationObserver(
            HeapAllocator::new_space_allocator(Heap::allocator((*this).heap_)),
            this as *mut AllocationObserver,
        );
        (*this).was_added_to_space_ = true;
    }

    #[inline]
    pub unsafe fn RemoveFromNewSpace(this: *mut Self) {
        if !(*this).was_added_to_space_ {
            return;
        }
        MainAllocator::RemoveAllocationObserver(
            HeapAllocator::new_space_allocator(Heap::allocator((*this).heap_)),
            this as *mut AllocationObserver,
        );
        (*this).was_added_to_space_ = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCJob_Task {
    pub base: CancelableTask,
    pub isolate_: *mut Isolate,
    pub job_: *mut MinorGCJob,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCJob_Task_vtable {
    pub destroy: unsafe fn(*mut MinorGCJob_Task),
    pub delete: unsafe fn(*mut MinorGCJob_Task),
    pub Run: unsafe fn(*mut MinorGCJob_Task),
    pub RunInternal: unsafe fn(*mut MinorGCJob_Task),
}

pub static MinorGCJob_Task_VTABLE: rt::Const<(rt::VTable<MinorGCJob_Task_vtable>, rt::VTable<Task_vtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: MinorGCJob_Task_vtable {
                destroy: MinorGCJob_Task::dtor,
                delete: |p0| unsafe {
                    MinorGCJob_Task::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
                RunInternal: MinorGCJob_Task::RunInternal,
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(MinorGCJob_Task, base.base_Task) as isize),
            type_info: std::ptr::null(),
            slots: Task_vtable {
                destroy: |p0| unsafe {
                    MinorGCJob_Task::dtor(
                        (p0 as *mut u8).sub(offset_of!(MinorGCJob_Task, base.base_Task)) as *mut MinorGCJob_Task
                    )
                },
                delete: |p0| unsafe {
                    MinorGCJob_Task::dtor(
                        (p0 as *mut u8).sub(offset_of!(MinorGCJob_Task, base.base_Task)) as *mut MinorGCJob_Task
                    );
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(MinorGCJob_Task, base.base_Task)) as *mut rt::c_void
                    );
                },
                Run: |p0| unsafe {
                    CancelableTask::Run(
                        (p0 as *mut u8).sub(offset_of!(CancelableTask, base_Task)) as *mut CancelableTask
                    )
                },
            },
        },
    ));

impl MinorGCJob_Task {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTask::dtor(this as *mut CancelableTask); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, job: *mut MinorGCJob) {
        CancelableTask::ctor(this as *mut CancelableTask, isolate);
        (*this).base.base_Cancelable.vptr = &raw const MinorGCJob_Task_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const MinorGCJob_Task_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).job_ = job;
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }
}

impl MinorGCJob {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        (*this).heap_ = heap;
        (*this).current_task_id_ = CancelableTaskManager::kInvalidTaskId;
        let p_1 = rt::operator_new(size_of::<ScheduleMinorGCTaskObserver>()) as *mut ScheduleMinorGCTaskObserver;
        ScheduleMinorGCTaskObserver::ctor(p_1, this, heap);
        (*this).minor_gc_task_observer_ = unique_ptr_AllocationObserver::new_165(p_1 as *mut AllocationObserver);
    }

    /// Tries to schedule a new minor GC task.
    pub unsafe fn TryScheduleTask(this: *mut Self) {
        if !(*v8_flags.p()).minor_gc_task.to_bool() || Self::IsScheduled(this) || Heap::IsTearingDown((*this).heap_) {
            return;
        }
        let priority: TaskPriority = if (*v8_flags.p()).minor_gc_task_with_lower_priority.to_bool() {
            task_priority::kUserVisible
        } else {
            task_priority::kUserBlocking
        };
        let mut taskrunner = Heap::GetForegroundTaskRunner((*this).heap_, priority);
        let _taskrunner = rt::guard(&raw mut taskrunner);
        let this_1 = taskrunner.op_arrow() as *const TaskRunner;
        if ((**(this_1 as *const *const TaskRunner_vtable)).NonNestableTasksEnabled)(this_1) {
            let mut task = make_unique_Task_0(Heap::isolate((*this).heap_), this);
            let _task = rt::guard(&raw mut task);
            (*this).current_task_id_ = Cancelable::id(&raw mut (*task.op_arrow()).base.base_Cancelable);
            TaskRunner::PostNonNestableTask(
                taskrunner.op_arrow(),
                __Cr_unique_ptr_Task_abff1::new_Task_71bf(&raw mut task),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_35a79.p() }),
            );
        }
    }

    /// Cancels any previously scheduled minor GC tasks that have not yet run.
    pub unsafe fn CancelTaskIfScheduled(this: *mut Self) {
        if !Self::IsScheduled(this) {
            return;
        }
        // The task may have ran and bailed out already if major incremental marking
        // was running, in which `TryAbort` will return `kTaskRemoved`.
        CancelableTaskManager::TryAbort(
            Isolate::cancelable_task_manager(Heap::isolate((*this).heap_)),
            (*this).current_task_id_,
        );
        (*this).current_task_id_ = CancelableTaskManager::kInvalidTaskId;
    }
}

impl MinorGCJob_Task {
    /// CancelableTask overrides.
    pub unsafe fn RunInternal(this: *mut Self) {
        let _state = rt::scoped(VMState::<1>::new(Self::isolate(this)));
        (*(*this).job_).current_task_id_ = CancelableTaskManager::kInvalidTaskId;
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Self::isolate(this)));
        let _local_heap_scope = rt::scoped(SetCurrentLocalHeapScope::new(Self::isolate(this)));
        let heap = Isolate::heap(Self::isolate(this));
        if IncrementalMarking::IsMajorMarking(Heap::incremental_marking(heap)) {
            // Don't trigger a minor GC while major incremental marking is active.
            return;
        }
        Heap::CollectGarbageWithRetry(
            heap,
            Heap::main_thread_local_heap(heap),
            NEW_SPACE,
            garbage_collection_reason::kAllocationFailure,
        );
    }
}

/// The job allows for running young generation garbage collection via platform
/// foreground tasks.
///
/// The job automatically adds an observer to schedule a task when
/// `--minor_gc_task_trigger` in percent of the regular limit is reached. The job
/// itself never checks the schedule.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCJob {
    pub heap_: *mut Heap,
    pub current_task_id_: usize,
    pub minor_gc_task_observer_: unique_ptr_AllocationObserver,
}

impl MinorGCJob {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_AllocationObserver::__Cr_dtor_2dc9b(&raw mut (*this).minor_gc_task_observer_);
    }

    #[inline]
    pub unsafe fn IsScheduled(this: *const Self) -> bool {
        (*this).current_task_id_ != CancelableTaskManager::kInvalidTaskId
    }
}
