// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/incremental-marking-job.cc, src/heap/incremental-marking-job.h
// What libv8.so has in another form than src/heap/incremental_marking_job.rs, or alone.

use super::*;
use crate::include::v8_platform::TaskRunnerVtable;

unsafe extern "C" fn incremental_marking_job_task_vtable_destroy(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(IncrementalMarkingJobTask, base.base_task))
        .cast::<IncrementalMarkingJobTask>()
        .destroy()
}

unsafe extern "C" fn incremental_marking_job_task_vtable_delete(p0: *mut Task) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(IncrementalMarkingJobTask, base.base_task))
        .cast::<IncrementalMarkingJobTask>()
        .destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(IncrementalMarkingJobTask, base.base_task)).cast::<rt::c_void>(),
    );
}

unsafe extern "C" fn incremental_marking_job_task_vtable_run(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
}

pub static INCREMENTAL_MARKING_JOB_TASK_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingJobTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IncrementalMarkingJobTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
            run_internal: |p0| unsafe { (*p0).run_internal() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(IncrementalMarkingJobTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: incremental_marking_job_task_vtable_destroy,
            delete: incremental_marking_job_task_vtable_delete,
            run: incremental_marking_job_task_vtable_run,
        },
    },
));

impl IncrementalMarkingJob {
    /// Schedules a task. Safe to be called from any thread.
    pub unsafe fn schedule_task(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.pending_task || self.heap.is_tearing_down() {
            return;
        }
        let object = self.user_visible_task_runner.arrow();
        let non_nestable_tasks_enabled: bool =
            ((*object.cast::<Ptr<TaskRunnerVtable>>()).non_nestable_tasks_enabled)(object.raw());
        rt::scoped!(unique_ptr<IncrementalMarkingJobTask, default_delete<IncrementalMarkingJobTask>>, task = make_unique_incremental_marking_job_task(self.heap.isolate(), self.p(), if non_nestable_tasks_enabled { EmbedderStackState::NoHeapPointers } else { EmbedderStackState::MayContainHeapPointers }));
        if non_nestable_tasks_enabled {
            self.user_visible_task_runner.post_non_nestable_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_incremental_marking_job_task(task.p()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_43_VALUE.p() }),
            );
        } else {
            self.user_visible_task_runner.post_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_incremental_marking_job_task(task.p()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_658_VALUE.p() }),
            );
        }
        self.m().pending_task = true;
        self.m().scheduled_time = TimeTicks::now();
        if V8_FLAGS.trace_incremental_marking.to_value() {
            self.heap.isolate().print_with_timestamp(c"[IncrementalMarking] Job: Schedule\n".p(), rt::va!());
        }
    }
}
