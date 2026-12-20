// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/incremental-marking-job.cc, src/heap/incremental-marking-job.h
// What libv8.so has in another form than src/heap/incremental_marking_job.rs, or alone.

use super::*;
use crate::include::v8_platform::TaskRunnerVtable;
use crate::lib::memory::ConstructWithHeap_2;

unsafe extern "C" fn incremental_marking_job_task_vtable_destroy(p0: *mut Task) {
    IncrementalMarkingJobTask::destroy(
        (p0 as *mut u8).sub(offset_of!(IncrementalMarkingJobTask, base.base_task)) as *mut IncrementalMarkingJobTask
    )
}

unsafe extern "C" fn incremental_marking_job_task_vtable_delete(p0: *mut Task) {
    IncrementalMarkingJobTask::destroy(
        (p0 as *mut u8).sub(offset_of!(IncrementalMarkingJobTask, base.base_task)) as *mut IncrementalMarkingJobTask
    );
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(IncrementalMarkingJobTask, base.base_task)) as *mut rt::c_void);
}

unsafe extern "C" fn incremental_marking_job_task_vtable_run(p0: *mut Task) {
    CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
}

pub static INCREMENTAL_MARKING_JOB_TASK_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingJobTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IncrementalMarkingJobTaskVtable {
            destroy: IncrementalMarkingJobTask::destroy,
            delete: |p0| unsafe {
                IncrementalMarkingJobTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: IncrementalMarkingJobTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(IncrementalMarkingJobTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: incremental_marking_job_task_vtable_destroy,
            delete: incremental_marking_job_task_vtable_delete,
            run: incremental_marking_job_task_vtable_run,
        },
    },
));

rt::forward!(IncrementalMarkingJob as ConstructWithHeap_2<Heap>: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

impl IncrementalMarkingJob {
    /// Schedules a task. Safe to be called from any thread.
    pub unsafe fn schedule_task(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if (*this).pending_task || Heap::is_tearing_down((*this).heap) {
            return;
        }
        let object = (*this).user_visible_task_runner.arrow() as *const TaskRunner;
        let non_nestable_tasks_enabled: bool =
            ((**(object as *const *const TaskRunnerVtable)).non_nestable_tasks_enabled)(object);
        rt::scoped!(unique_ptr<IncrementalMarkingJobTask, default_delete<IncrementalMarkingJobTask>>, task = make_unique_incremental_marking_job_task(Heap::isolate((*this).heap), this, if non_nestable_tasks_enabled { EmbedderStackState::NoHeapPointers } else { EmbedderStackState::MayContainHeapPointers }));
        if non_nestable_tasks_enabled {
            TaskRunner::post_non_nestable_task(
                (*this).user_visible_task_runner.arrow(),
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_incremental_marking_job_task(&raw mut task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_9_VALUE.p() }),
            );
        } else {
            TaskRunner::post_task(
                (*this).user_visible_task_runner.arrow(),
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_incremental_marking_job_task(&raw mut task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_791_VALUE.p() }),
            );
        }
        (*this).pending_task = true;
        (*this).scheduled_time = TimeTicks::now();
        if V8_FLAGS.trace_incremental_marking.to_bool() {
            Isolate::print_with_timestamp(
                Heap::isolate((*this).heap),
                c"[IncrementalMarking] Job: Schedule\n".as_ptr(),
                rt::va!(),
            );
        }
    }
}
