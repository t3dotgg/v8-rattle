// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/minor-gc-job.cc, src/heap/minor-gc-job.h
// What libv8.so has in another form than src/heap/minor_gc_job.rs, or alone.

use super::*;
use crate::include::v8_platform::TaskRunnerVtable;

impl ScheduleMinorGCTaskObserver {
    #[inline]
    pub unsafe fn construct(&self, job: Ptr<MinorGCJob>, heap: Ptr<Heap>) {
        *self.p().cast::<AllocationObserver>().m() =
            AllocationObserver::new(AllocationObserver::NOT_USING_FIXED_STEP_SIZE);
        self.m().vptr = Ptr::new(rt::table!(SCHEDULE_MINOR_GC_TASK_OBSERVER_VTABLE));
        self.m().heap = heap;
        self.m().job = job;
        self.m().was_added_to_space = false;
        // Register GC callback for all atomic pause types.
        self.heap.main_thread_local_heap().add_gc_epilogue_callback(
            Some(Self::gc_epilogue_callback_c),
            self.p().cast(),
            GCCallbacksInSafepoint::LOCAL,
        );
        self.add_to_new_space();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.remove_from_new_space();
        self.heap
            .main_thread_local_heap()
            .remove_gc_epilogue_callback(Some(Self::gc_epilogue_callback_c), self.p().cast());
        AllocationObserver::destroy(self);
    }

    pub unsafe extern "C" fn gc_epilogue_callback_c(p0: *mut rt::c_void) { Self::gc_epilogue_callback(Ptr::new(p0)) }
}

unsafe extern "C" fn minor_gc_job_task_vtable_destroy(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(MinorGCJobTask, base.base_task)).cast::<MinorGCJobTask>().destroy()
}

unsafe extern "C" fn minor_gc_job_task_vtable_delete(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(MinorGCJobTask, base.base_task)).cast::<MinorGCJobTask>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(offset_of!(MinorGCJobTask, base.base_task)).cast::<rt::c_void>());
}

unsafe extern "C" fn minor_gc_job_task_vtable_run(p0: *mut Task) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
}

pub static MINOR_GC_JOB_TASK_VTABLE: rt::Const<(rt::VTable<MinorGCJobTaskVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: MinorGCJobTaskVtable {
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
            offset_to_top: -(offset_of!(MinorGCJobTask, base.base_task) as isize),
            type_info: ptr::null(),
            slots: TaskVtable {
                destroy: minor_gc_job_task_vtable_destroy,
                delete: minor_gc_job_task_vtable_delete,
                run: minor_gc_job_task_vtable_run,
            },
        },
    ));

impl MinorGCJob {
    /// Tries to schedule a new minor GC task.
    pub unsafe fn try_schedule_task(&self) {
        if !V8_FLAGS.minor_gc_task.to_value() || self.is_scheduled() || self.heap.is_tearing_down() {
            return;
        }
        let priority: TaskPriority = if V8_FLAGS.minor_gc_task_with_lower_priority.to_value() {
            TaskPriority::UserVisible
        } else {
            TaskPriority::UserBlocking
        };
        rt::scoped!(shared_ptr<TaskRunner>, taskrunner = self.heap.get_foreground_task_runner(priority));
        let object = taskrunner.arrow();
        if ((*object.cast::<Ptr<TaskRunnerVtable>>()).non_nestable_tasks_enabled)(object.raw()) {
            rt::scoped!(unique_ptr<MinorGCJobTask, default_delete<MinorGCJobTask>>, task = make_unique_minor_gc_job_task(self.heap.isolate(), self.p()));
            self.m().current_task_id = task.id();
            taskrunner.post_non_nestable_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_minor_gc_job_task(task.p()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_348_VALUE.p() }),
            );
        }
    }
}
