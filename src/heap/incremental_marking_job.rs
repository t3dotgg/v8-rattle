// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/incremental-marking-job.cc, src/heap/incremental-marking-job.h

use crate::include::cppgc::common::{EmbedderStackState, embedder_stack_state};
use crate::include::v8_callbacks::kGCCallbackScheduleIdleGarbageCollection;
use crate::include::v8_platform::{TaskRunner, TaskRunner_vtable, Task_vtable, task_priority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_Task_abff1;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::pair;
use crate::lib::source_location::{
    __Cr_source_location___impl_value_9087a, __Cr_source_location___impl_value_c8b06, source_location,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::common::globals::{garbage_collection_reason, garbage_collector};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_Task_0_IncrementalMarkingJob_ptr;
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::gc_tracer::GCTracer;
use crate::src::heap::heap::{
    EmbedderStackStateScope, Heap, Heap_IncrementalMarkingLimit, embedder_stack_state_origin,
    heap_incremental_marking_limit,
};
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::local_heap::SetCurrentLocalHeapScope;
use crate::src::tasks::cancelable_task::CancelableTask;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingJob_Task {
    pub base: CancelableTask,
    pub isolate_: *mut Isolate,
    pub job_: *mut IncrementalMarkingJob,
    pub stack_state_: EmbedderStackState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingJob_Task_vtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingJob_Task),
    pub delete: unsafe fn(*mut IncrementalMarkingJob_Task),
    pub Run: unsafe fn(*mut IncrementalMarkingJob_Task),
    pub RunInternal: unsafe fn(*mut IncrementalMarkingJob_Task),
}

pub static IncrementalMarkingJob_Task_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingJob_Task_vtable>,
    rt::VTable<Task_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IncrementalMarkingJob_Task_vtable {
            destroy: IncrementalMarkingJob_Task::dtor,
            delete: |p0| unsafe {
                IncrementalMarkingJob_Task::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
            RunInternal: IncrementalMarkingJob_Task::RunInternal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(IncrementalMarkingJob_Task, base.base_Task) as isize),
        type_info: std::ptr::null(),
        slots: Task_vtable {
            destroy: |p0| unsafe {
                IncrementalMarkingJob_Task::dtor(
                    (p0 as *mut u8).sub(offset_of!(IncrementalMarkingJob_Task, base.base_Task))
                        as *mut IncrementalMarkingJob_Task,
                )
            },
            delete: |p0| unsafe {
                IncrementalMarkingJob_Task::dtor(
                    (p0 as *mut u8).sub(offset_of!(IncrementalMarkingJob_Task, base.base_Task))
                        as *mut IncrementalMarkingJob_Task,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(IncrementalMarkingJob_Task, base.base_Task)) as *mut rt::c_void
                );
            },
            Run: |p0| unsafe {
                CancelableTask::Run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_Task)) as *mut CancelableTask)
            },
        },
    },
));

impl IncrementalMarkingJob_Task {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTask::dtor(this as *mut CancelableTask); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        job: *mut IncrementalMarkingJob,
        stack_state: EmbedderStackState,
    ) {
        CancelableTask::ctor(this as *mut CancelableTask, isolate);
        (*this).base.base_Cancelable.vptr = &raw const IncrementalMarkingJob_Task_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const IncrementalMarkingJob_Task_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).job_ = job;
        (*this).stack_state_ = stack_state;
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }
}

impl IncrementalMarkingJob {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        (*this).heap_ = heap;
        (*this).user_visible_task_runner_ = Heap::GetForegroundTaskRunner(heap, task_priority::kUserVisible);
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).scheduled_time_ = TimeTicks::new();
        (*this).pending_task_ = false;
        rt::check!((*v8_flags.p()).incremental_marking_task.to_bool(), V8_Fatal, c"v8_flags.incremental_marking_task");
    }

    /// Schedules a task. Safe to be called from any thread.
    pub unsafe fn ScheduleTask(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if (*this).pending_task_ || Heap::IsTearingDown((*this).heap_) {
            return;
        }
        let this_1 = (*this).user_visible_task_runner_.op_arrow() as *const TaskRunner;
        let non_nestable_tasks_enabled: bool =
            ((**(this_1 as *const *const TaskRunner_vtable)).NonNestableTasksEnabled)(this_1);
        let mut task = make_unique_Task_0_IncrementalMarkingJob_ptr(
            Heap::isolate((*this).heap_),
            this,
            if non_nestable_tasks_enabled {
                embedder_stack_state::kNoHeapPointers
            } else {
                embedder_stack_state::kMayContainHeapPointers
            },
        );
        let _task = rt::guard(&raw mut task);
        if non_nestable_tasks_enabled {
            TaskRunner::PostNonNestableTask(
                (*this).user_visible_task_runner_.op_arrow(),
                __Cr_unique_ptr_Task_abff1::new_Task_e1bf(&raw mut task),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c8b06.p() }),
            );
        } else {
            TaskRunner::PostTask(
                (*this).user_visible_task_runner_.op_arrow(),
                __Cr_unique_ptr_Task_abff1::new_Task_e1bf(&raw mut task),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9087a.p() }),
            );
        }
        (*this).pending_task_ = true;
        (*this).scheduled_time_ = TimeTicks::Now();
        if (*v8_flags.p()).trace_incremental_marking.to_bool() {
            Isolate::PrintWithTimestamp(
                Heap::isolate((*this).heap_),
                c"[IncrementalMarking] Job: Schedule\n".as_ptr(),
                rt::va!(),
            );
        }
    }
}

impl IncrementalMarkingJob_Task {
    /// CancelableTask overrides.
    pub unsafe fn RunInternal(this: *mut Self) {
        let _state = rt::scoped(VMState::<1>::new(Self::isolate(this)));
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Self::isolate(this)));
        let _thread_local_scope = rt::scoped(SetCurrentLocalHeapScope::new(Self::isolate(this)));
        StackGuard::ClearStartIncrementalMarking(Isolate::stack_guard(Self::isolate(this)));
        let heap = Isolate::heap(Self::isolate(this));
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(*this).job_).mutex_));
            GCTracer::RecordTimeToIncrementalMarkingTask(
                Heap::tracer(heap),
                TimeTicks::Now().base.op_sub_TimeTicks((*(*this).job_).scheduled_time_),
            );
            (*(*this).job_).scheduled_time_ = TimeTicks::new();
        }
        rt::local!(scope, EmbedderStackStateScope);
        EmbedderStackStateScope::ctor(
            scope,
            heap,
            embedder_stack_state_origin::kImplicitThroughTask,
            (*this).stack_state_,
        );
        let _scope = rt::guard(scope);
        let incremental_marking = Heap::incremental_marking(heap);
        if IncrementalMarking::IsStopped(incremental_marking) {
            let pair { first: limit, second: reason } = Heap::IncrementalMarkingLimitReached(heap);
            if limit != heap_incremental_marking_limit::kNoLimit {
                Heap::StartIncrementalMarking(
                    heap,
                    Heap::GCFlagsForIncrementalMarking(heap),
                    garbage_collection_reason::kTask,
                    kGCCallbackScheduleIdleGarbageCollection,
                    garbage_collector::MARK_COMPACTOR,
                    reason,
                );
            } else if (*v8_flags.p()).minor_ms.to_bool() && (*v8_flags.p()).concurrent_minor_ms_marking.to_bool() {
                Heap::StartMinorMSConcurrentMarkingIfNeeded(heap);
            }
        }
        // Clear this flag after StartIncrementalMarking() call to avoid scheduling a
        // new task when starting incremental marking from a task.
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(*this).job_).mutex_));
            if (*v8_flags.p()).trace_incremental_marking.to_bool() {
                Isolate::PrintWithTimestamp(
                    Heap::isolate((*(*this).job_).heap_),
                    c"[IncrementalMarking] Job: Run\n".as_ptr(),
                    rt::va!(),
                );
            }
            (*(*this).job_).pending_task_ = false;
        }
        if IncrementalMarking::IsMajorMarking(incremental_marking) {
            IncrementalMarking::AdvanceAndFinalizeIfComplete(Heap::incremental_marking(heap));
            if IncrementalMarking::IsMajorMarking(incremental_marking) {
                if (*v8_flags.p()).trace_incremental_marking.to_bool() {
                    Isolate::PrintWithTimestamp(
                        Self::isolate(this),
                        c"[IncrementalMarking] Using regular task based on flags\n".as_ptr(),
                        rt::va!(),
                    );
                }
                IncrementalMarkingJob::ScheduleTask((*this).job_);
            }
        }
    }
}

impl IncrementalMarkingJob {
    pub unsafe fn CurrentTimeToTask(this: *const Self) -> __Cr_optional_15d95<TimeDelta> {
        let mut current_time_to_task = __Cr_optional_15d95::<TimeDelta>::__Cr_new_0c043();
        if (*this).pending_task_ {
            let now = TimeTicks::Now();
            __Cr_optional_15d95::<TimeDelta>::__Cr_emplace_T_467_7cb11(
                &raw mut current_time_to_task,
                &mut now.base.op_sub_TimeTicks((*this).scheduled_time_),
            );
        }
        current_time_to_task
    }

    /// Returns a weighted average of time to task. For delayed tasks the time to
    /// task is only recorded after the initial delay. In case a task is currently
    /// running, it is added to the average.
    pub unsafe fn AverageTimeToTask(this: *const Self) -> __Cr_optional_15d95<TimeDelta> {
        GCTracer::AverageTimeToIncrementalMarkingTask(Heap::tracer((*this).heap_))
    }
}

/// The incremental marking job uses platform tasks to perform incremental
/// marking actions (start, step, finalize). The job posts regular foreground
/// tasks or delayed foreground tasks if marking progress allows.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingJob {
    pub heap_: *mut Heap,
    pub user_visible_task_runner_: shared_ptr<TaskRunner>,
    pub mutex_: Mutex,
    pub scheduled_time_: TimeTicks,
    pub pending_task_: bool,
}

impl IncrementalMarkingJob {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).mutex_);
        <shared_ptr<TaskRunner>>::dtor(&raw mut (*this).user_visible_task_runner_);
    }
}
