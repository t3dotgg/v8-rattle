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
    pub unsafe fn construct(this: *mut Self, job: *mut MinorGCJob, heap: *mut Heap) {
        *(this as *mut AllocationObserver) = AllocationObserver::new(AllocationObserver::NOT_USING_FIXED_STEP_SIZE);
        (*this).base.vptr = rt::table!(SCHEDULE_MINOR_GC_TASK_OBSERVER_VTABLE);
        (*this).heap = heap;
        (*this).job = job;
        (*this).was_added_to_space = false;
        // Register GC callback for all atomic pause types.
        LocalHeap::add_gc_epilogue_callback(
            Heap::main_thread_local_heap((*this).heap),
            Some(Self::gc_epilogue_callback_c),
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
            Some(Self::gc_epilogue_callback_c),
            this as *mut rt::c_void,
        );
        AllocationObserver::destroy(this as *mut AllocationObserver);
    }

    pub unsafe extern "C" fn gc_epilogue_callback_c(p0: *mut rt::c_void) { Self::gc_epilogue_callback(p0) }
}

unsafe extern "C" fn minor_gc_job_task_vtable_destroy(p0: *mut Task) {
    MinorGCJobTask::destroy((p0 as *mut u8).sub(offset_of!(MinorGCJobTask, base.base_task)) as *mut MinorGCJobTask)
}

unsafe extern "C" fn minor_gc_job_task_vtable_delete(p0: *mut Task) {
    MinorGCJobTask::destroy((p0 as *mut u8).sub(offset_of!(MinorGCJobTask, base.base_task)) as *mut MinorGCJobTask);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(MinorGCJobTask, base.base_task)) as *mut rt::c_void);
}

unsafe extern "C" fn minor_gc_job_task_vtable_run(p0: *mut Task) {
    CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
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
                destroy: minor_gc_job_task_vtable_destroy,
                delete: minor_gc_job_task_vtable_delete,
                run: minor_gc_job_task_vtable_run,
            },
        },
    ));

impl MinorGCJob {
    /// Tries to schedule a new minor GC task.
    pub unsafe fn try_schedule_task(this: *mut Self) {
        if !V8_FLAGS.minor_gc_task.to_bool() || Self::is_scheduled(this) || Heap::is_tearing_down((*this).heap) {
            return;
        }
        let priority: TaskPriority = if V8_FLAGS.minor_gc_task_with_lower_priority.to_bool() {
            TaskPriority::UserVisible
        } else {
            TaskPriority::UserBlocking
        };
        rt::scoped!(shared_ptr<TaskRunner>, taskrunner = Heap::get_foreground_task_runner((*this).heap, priority));
        let object = taskrunner.arrow() as *const TaskRunner;
        if ((**(object as *const *const TaskRunnerVtable)).non_nestable_tasks_enabled)(object) {
            rt::scoped!(unique_ptr<MinorGCJobTask, default_delete<MinorGCJobTask>>, task = make_unique_minor_gc_job_task(Heap::isolate((*this).heap), this));
            (*this).current_task_id = Cancelable::id(&raw mut (*task.arrow()).base.base_cancelable);
            TaskRunner::post_non_nestable_task(
                taskrunner.arrow(),
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_minor_gc_job_task(&raw mut task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_637_VALUE.p() }),
            );
        }
    }
}
