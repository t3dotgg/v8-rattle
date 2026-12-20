// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-platform.h
// What libv8.so has in another form than include/v8_platform.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskVtable {
    pub destroy: unsafe extern "C" fn(*mut Task),
    pub delete: unsafe extern "C" fn(*mut Task),
    pub run: unsafe extern "C" fn(*mut Task),
}

unsafe extern "C" fn task_vtable_destroy(p0: *mut Task) { Task::destroy(p0) }

unsafe extern "C" fn task_vtable_delete(p0: *mut Task) {
    Task::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn task_vtable_run(p0: *mut Task) { rt::pure_virtual() }

pub static TASK_VTABLE: rt::Const<(rt::VTable<TaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TaskVtable { destroy: task_vtable_destroy, delete: task_vtable_delete, run: task_vtable_run },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdleTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut IdleTask),
    pub delete: unsafe extern "C" fn(*mut IdleTask),
    pub run: unsafe extern "C" fn(*mut IdleTask, f64),
}

unsafe extern "C" fn idle_task_vtable_destroy(p0: *mut IdleTask) { IdleTask::destroy(p0) }

unsafe extern "C" fn idle_task_vtable_delete(p0: *mut IdleTask) {
    IdleTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn idle_task_vtable_run(p0: *mut IdleTask, p1: f64) { rt::pure_virtual() }

pub static IDLE_TASK_VTABLE: rt::Const<(rt::VTable<IdleTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdleTaskVtable {
        destroy: idle_task_vtable_destroy,
        delete: idle_task_vtable_delete,
        run: idle_task_vtable_run,
    },
},));

impl TaskRunner {
    /// Schedules a task to be invoked by this TaskRunner. The TaskRunner
    /// implementation takes ownership of |task|.
    ///
    /// Embedders should override post_task_impl instead of this.
    #[inline]
    pub unsafe fn post_task(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        ((**(this as *const *const TaskRunnerVtable)).post_task_impl)(
            this,
            rt::same_bytes(unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task)),
            &raw const location,
        );
    }

    /// Schedules a task to be invoked by this TaskRunner. The TaskRunner
    /// implementation takes ownership of |task|. The |task| cannot be nested
    /// within other task executions.
    ///
    /// Tasks which shouldn't be interleaved with JS execution must be posted with
    /// |post_non_nestable_task| or |post_non_nestable_delayed_task|. This is because the
    /// embedder may process tasks in a callback which is called during JS
    /// execution.
    ///
    /// In particular, tasks which execute JS must be non-nestable, since JS
    /// execution is not allowed to nest.
    ///
    /// Requires that |TaskRunner::non_nestable_tasks_enabled()| is true.
    ///
    /// Embedders should override post_non_nestable_task_impl instead of this.
    #[inline]
    pub unsafe fn post_non_nestable_task(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        ((**(this as *const *const TaskRunnerVtable)).post_non_nestable_task_impl)(
            this,
            rt::same_bytes(unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task)),
            &raw const location,
        );
    }

    /// Schedules a task to be invoked by this TaskRunner. The task is scheduled
    /// after the given number of seconds |delay_in_seconds|. The TaskRunner
    /// implementation takes ownership of |task|.
    ///
    /// Embedders should override post_delayed_task_impl instead of this.
    #[inline]
    pub unsafe fn post_delayed_task(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        ((**(this as *const *const TaskRunnerVtable)).post_delayed_task_impl)(
            this,
            rt::same_bytes(unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task)),
            delay_in_seconds,
            &raw const location,
        );
    }

    /// Schedules a task to be invoked by this TaskRunner. The task is scheduled
    /// after the given number of seconds |delay_in_seconds|. The TaskRunner
    /// implementation takes ownership of |task|. The |task| cannot be nested
    /// within other task executions.
    ///
    /// Tasks which shouldn't be interleaved with JS execution must be posted with
    /// |post_non_nestable_task| or |post_non_nestable_delayed_task|. This is because the
    /// embedder may process tasks in a callback which is called during JS
    /// execution.
    ///
    /// In particular, tasks which execute JS must be non-nestable, since JS
    /// execution is not allowed to nest.
    ///
    /// Requires that |TaskRunner::non_nestable_delayed_tasks_enabled()| is true.
    ///
    /// Embedders should override post_non_nestable_delayed_task_impl instead of this.
    #[inline]
    pub unsafe fn post_non_nestable_delayed_task(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        ((**(this as *const *const TaskRunnerVtable)).post_non_nestable_delayed_task_impl)(
            this,
            rt::same_bytes(unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task)),
            delay_in_seconds,
            &raw const location,
        );
    }

    /// Schedules an idle task to be invoked by this TaskRunner. The task is
    /// scheduled when the embedder is idle. Requires that
    /// |TaskRunner::idle_tasks_enabled()| is true. Idle tasks may be reordered
    /// relative to other task types and may be starved for an arbitrarily long
    /// time if no idle time is available. The TaskRunner implementation takes
    /// ownership of |task|.
    ///
    /// Embedders should override post_idle_task_impl instead of this.
    #[inline]
    pub unsafe fn post_idle_task(
        this: *mut Self,
        mut task: unique_ptr<IdleTask, default_delete<IdleTask>>,
        location: SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        ((**(this as *const *const TaskRunnerVtable)).post_idle_task_impl)(
            this,
            rt::same_bytes(unique_ptr::<IdleTask, default_delete<IdleTask>>::new_move(&raw mut task)),
            &raw const location,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskRunnerVtable {
    pub idle_tasks_enabled: unsafe extern "C" fn(*mut TaskRunner) -> bool,
    pub non_nestable_tasks_enabled: unsafe extern "C" fn(*const TaskRunner) -> bool,
    pub non_nestable_delayed_tasks_enabled: unsafe extern "C" fn(*const TaskRunner) -> bool,
    pub destroy: unsafe extern "C" fn(*mut TaskRunner),
    pub delete: unsafe extern "C" fn(*mut TaskRunner),
    pub post_task_impl: unsafe extern "C" fn(*mut TaskRunner, usize, *const SourceLocation),
    pub post_non_nestable_task_impl: unsafe extern "C" fn(*mut TaskRunner, usize, *const SourceLocation),
    pub post_delayed_task_impl: unsafe extern "C" fn(*mut TaskRunner, usize, f64, *const SourceLocation),
    pub post_non_nestable_delayed_task_impl: unsafe extern "C" fn(*mut TaskRunner, usize, f64, *const SourceLocation),
    pub post_idle_task_impl: unsafe extern "C" fn(*mut TaskRunner, usize, *const SourceLocation),
}

unsafe extern "C" fn task_runner_vtable_idle_tasks_enabled(p0: *mut TaskRunner) -> bool { rt::pure_virtual() }

unsafe extern "C" fn task_runner_vtable_non_nestable_tasks_enabled(p0: *const TaskRunner) -> bool {
    TaskRunner::non_nestable_tasks_enabled(p0)
}

unsafe extern "C" fn task_runner_vtable_non_nestable_delayed_tasks_enabled(p0: *const TaskRunner) -> bool {
    TaskRunner::non_nestable_delayed_tasks_enabled(p0)
}

unsafe extern "C" fn task_runner_vtable_destroy(p0: *mut TaskRunner) { TaskRunner::destroy(p0) }

unsafe extern "C" fn task_runner_vtable_delete(p0: *mut TaskRunner) {
    TaskRunner::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn task_runner_vtable_post_task_impl(p0: *mut TaskRunner, p1: usize, p2: *const SourceLocation) {
    rt::pure_virtual()
}

unsafe extern "C" fn task_runner_vtable_post_non_nestable_task_impl(
    p0: *mut TaskRunner,
    p1: usize,
    p2: *const SourceLocation,
) {
    TaskRunner::post_non_nestable_task_impl(p0, rt::same_bytes(p1), p2)
}

unsafe extern "C" fn task_runner_vtable_post_delayed_task_impl(
    p0: *mut TaskRunner,
    p1: usize,
    p2: f64,
    p3: *const SourceLocation,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn task_runner_vtable_post_non_nestable_delayed_task_impl(
    p0: *mut TaskRunner,
    p1: usize,
    p2: f64,
    p3: *const SourceLocation,
) {
    TaskRunner::post_non_nestable_delayed_task_impl(p0, rt::same_bytes(p1), p2, p3)
}

unsafe extern "C" fn task_runner_vtable_post_idle_task_impl(p0: *mut TaskRunner, p1: usize, p2: *const SourceLocation) {
    TaskRunner::post_idle_task_impl(p0, rt::same_bytes(p1), p2)
}

pub static TASK_RUNNER_VTABLE: rt::Const<(rt::VTable<TaskRunnerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TaskRunnerVtable {
        idle_tasks_enabled: task_runner_vtable_idle_tasks_enabled,
        non_nestable_tasks_enabled: task_runner_vtable_non_nestable_tasks_enabled,
        non_nestable_delayed_tasks_enabled: task_runner_vtable_non_nestable_delayed_tasks_enabled,
        destroy: task_runner_vtable_destroy,
        delete: task_runner_vtable_delete,
        post_task_impl: task_runner_vtable_post_task_impl,
        post_non_nestable_task_impl: task_runner_vtable_post_non_nestable_task_impl,
        post_delayed_task_impl: task_runner_vtable_post_delayed_task_impl,
        post_non_nestable_delayed_task_impl: task_runner_vtable_post_non_nestable_delayed_task_impl,
        post_idle_task_impl: task_runner_vtable_post_idle_task_impl,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobDelegateVtable {
    pub should_yield: unsafe extern "C" fn(*mut JobDelegate) -> bool,
    pub notify_concurrency_increase: unsafe extern "C" fn(*mut JobDelegate),
    pub get_task_id: unsafe extern "C" fn(*mut JobDelegate) -> u8,
    pub is_joining_thread: unsafe extern "C" fn(*const JobDelegate) -> bool,
}

unsafe extern "C" fn job_delegate_vtable_should_yield(p0: *mut JobDelegate) -> bool { rt::pure_virtual() }

unsafe extern "C" fn job_delegate_vtable_notify_concurrency_increase(p0: *mut JobDelegate) { rt::pure_virtual() }

unsafe extern "C" fn job_delegate_vtable_get_task_id(p0: *mut JobDelegate) -> u8 { rt::pure_virtual() }

unsafe extern "C" fn job_delegate_vtable_is_joining_thread(p0: *const JobDelegate) -> bool { rt::pure_virtual() }

pub static JOB_DELEGATE_VTABLE: rt::Const<(rt::VTable<JobDelegateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JobDelegateVtable {
        should_yield: job_delegate_vtable_should_yield,
        notify_concurrency_increase: job_delegate_vtable_notify_concurrency_increase,
        get_task_id: job_delegate_vtable_get_task_id,
        is_joining_thread: job_delegate_vtable_is_joining_thread,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobHandleVtable {
    pub destroy: unsafe extern "C" fn(*mut JobHandle),
    pub delete: unsafe extern "C" fn(*mut JobHandle),
    pub notify_concurrency_increase: unsafe extern "C" fn(*mut JobHandle),
    pub join: unsafe extern "C" fn(*mut JobHandle),
    pub cancel: unsafe extern "C" fn(*mut JobHandle),
    pub cancel_and_detach: unsafe extern "C" fn(*mut JobHandle),
    pub is_active: unsafe extern "C" fn(*mut JobHandle) -> bool,
    pub is_valid: unsafe extern "C" fn(*mut JobHandle) -> bool,
    pub update_priority_enabled: unsafe extern "C" fn(*const JobHandle) -> bool,
    pub update_priority: unsafe extern "C" fn(*mut JobHandle, u8),
}

unsafe extern "C" fn job_handle_vtable_destroy(p0: *mut JobHandle) { JobHandle::destroy(p0) }

unsafe extern "C" fn job_handle_vtable_delete(p0: *mut JobHandle) {
    JobHandle::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn job_handle_vtable_notify_concurrency_increase(p0: *mut JobHandle) { rt::pure_virtual() }

unsafe extern "C" fn job_handle_vtable_join(p0: *mut JobHandle) { rt::pure_virtual() }

unsafe extern "C" fn job_handle_vtable_cancel(p0: *mut JobHandle) { rt::pure_virtual() }

unsafe extern "C" fn job_handle_vtable_cancel_and_detach(p0: *mut JobHandle) { rt::pure_virtual() }

unsafe extern "C" fn job_handle_vtable_is_active(p0: *mut JobHandle) -> bool { rt::pure_virtual() }

unsafe extern "C" fn job_handle_vtable_is_valid(p0: *mut JobHandle) -> bool { rt::pure_virtual() }

unsafe extern "C" fn job_handle_vtable_update_priority_enabled(p0: *const JobHandle) -> bool {
    JobHandle::update_priority_enabled(p0)
}

unsafe extern "C" fn job_handle_vtable_update_priority(p0: *mut JobHandle, p1: u8) {
    JobHandle::update_priority(p0, TaskPriority::from_raw(p1))
}

pub static JOB_HANDLE_VTABLE: rt::Const<(rt::VTable<JobHandleVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JobHandleVtable {
        destroy: job_handle_vtable_destroy,
        delete: job_handle_vtable_delete,
        notify_concurrency_increase: job_handle_vtable_notify_concurrency_increase,
        join: job_handle_vtable_join,
        cancel: job_handle_vtable_cancel,
        cancel_and_detach: job_handle_vtable_cancel_and_detach,
        is_active: job_handle_vtable_is_active,
        is_valid: job_handle_vtable_is_valid,
        update_priority_enabled: job_handle_vtable_update_priority_enabled,
        update_priority: job_handle_vtable_update_priority,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut JobTask),
    pub delete: unsafe extern "C" fn(*mut JobTask),
    pub run: unsafe extern "C" fn(*mut JobTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const JobTask, usize) -> usize,
}

unsafe extern "C" fn job_task_vtable_destroy(p0: *mut JobTask) { JobTask::destroy(p0) }

unsafe extern "C" fn job_task_vtable_delete(p0: *mut JobTask) {
    JobTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn job_task_vtable_run(p0: *mut JobTask, p1: *mut JobDelegate) { rt::pure_virtual() }

unsafe extern "C" fn job_task_vtable_get_max_concurrency(p0: *const JobTask, p1: usize) -> usize { rt::pure_virtual() }

pub static JOB_TASK_VTABLE: rt::Const<(rt::VTable<JobTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JobTaskVtable {
        destroy: job_task_vtable_destroy,
        delete: job_task_vtable_delete,
        run: job_task_vtable_run,
        get_max_concurrency: job_task_vtable_get_max_concurrency,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedBoostablePriorityVtable {
    pub destroy: unsafe extern "C" fn(*mut ScopedBoostablePriority),
    pub delete: unsafe extern "C" fn(*mut ScopedBoostablePriority),
    pub boost_priority: unsafe extern "C" fn(*mut ScopedBoostablePriority) -> bool,
    pub reset: unsafe extern "C" fn(*mut ScopedBoostablePriority),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedBlockingCallVtable {
    pub destroy: unsafe extern "C" fn(*mut ScopedBlockingCall),
    pub delete: unsafe extern "C" fn(*mut ScopedBlockingCall),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertableToTraceFormatVtable {
    pub destroy: unsafe extern "C" fn(*mut ConvertableToTraceFormat),
    pub delete: unsafe extern "C" fn(*mut ConvertableToTraceFormat),
    pub append_as_trace_format: unsafe extern "C" fn(*const ConvertableToTraceFormat, *mut string),
}

unsafe extern "C" fn convertable_to_trace_format_vtable_destroy(p0: *mut ConvertableToTraceFormat) {
    ConvertableToTraceFormat::destroy(p0)
}

unsafe extern "C" fn convertable_to_trace_format_vtable_delete(p0: *mut ConvertableToTraceFormat) {
    ConvertableToTraceFormat::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn convertable_to_trace_format_vtable_append_as_trace_format(
    p0: *const ConvertableToTraceFormat,
    p1: *mut string,
) {
    rt::pure_virtual()
}

pub static CONVERTABLE_TO_TRACE_FORMAT_VTABLE: rt::Const<(rt::VTable<ConvertableToTraceFormatVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConvertableToTraceFormatVtable {
            destroy: convertable_to_trace_format_vtable_destroy,
            delete: convertable_to_trace_format_vtable_delete,
            append_as_trace_format: convertable_to_trace_format_vtable_append_as_trace_format,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceStateObserverVtable {
    pub destroy: unsafe extern "C" fn(*mut TraceStateObserver),
    pub delete: unsafe extern "C" fn(*mut TraceStateObserver),
    pub on_trace_enabled: unsafe extern "C" fn(*mut TraceStateObserver),
    pub on_trace_disabled: unsafe extern "C" fn(*mut TraceStateObserver),
}

unsafe extern "C" fn trace_state_observer_vtable_destroy(p0: *mut TraceStateObserver) {
    TraceStateObserver::destroy(p0)
}

unsafe extern "C" fn trace_state_observer_vtable_delete(p0: *mut TraceStateObserver) {
    TraceStateObserver::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn trace_state_observer_vtable_on_trace_enabled(p0: *mut TraceStateObserver) { rt::pure_virtual() }

unsafe extern "C" fn trace_state_observer_vtable_on_trace_disabled(p0: *mut TraceStateObserver) { rt::pure_virtual() }

pub static TRACE_STATE_OBSERVER_VTABLE: rt::Const<(rt::VTable<TraceStateObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TraceStateObserverVtable {
            destroy: trace_state_observer_vtable_destroy,
            delete: trace_state_observer_vtable_delete,
            on_trace_enabled: trace_state_observer_vtable_on_trace_enabled,
            on_trace_disabled: trace_state_observer_vtable_on_trace_disabled,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingControllerVtable {
    pub destroy: unsafe extern "C" fn(*mut TracingController),
    pub delete: unsafe extern "C" fn(*mut TracingController),
    pub get_category_group_enabled: unsafe extern "C" fn(*mut TracingController, *const i8) -> *const u8,
    pub add_trace_event: unsafe extern "C" fn(
        *mut TracingController,
        i8,
        *const u8,
        *const i8,
        *const i8,
        usize,
        usize,
        i32,
        *mut *const i8,
        *const u8,
        *const usize,
        *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        u32,
    ) -> usize,
    pub add_trace_event_with_timestamp: unsafe extern "C" fn(
        *mut TracingController,
        i8,
        *const u8,
        *const i8,
        *const i8,
        usize,
        usize,
        i32,
        *mut *const i8,
        *const u8,
        *const usize,
        *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        u32,
        isize,
    ) -> usize,
    pub update_trace_event_duration: unsafe extern "C" fn(*mut TracingController, *const u8, *const i8, usize),
    pub add_trace_state_observer: unsafe extern "C" fn(*mut TracingController, *mut TraceStateObserver),
    pub remove_trace_state_observer: unsafe extern "C" fn(*mut TracingController, *mut TraceStateObserver),
}

unsafe extern "C" fn tracing_controller_vtable_destroy(p0: *mut TracingController) { TracingController::destroy(p0) }

unsafe extern "C" fn tracing_controller_vtable_delete(p0: *mut TracingController) {
    TracingController::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn tracing_controller_vtable_get_category_group_enabled(
    p0: *mut TracingController,
    p1: *const i8,
) -> *const u8 {
    TracingController::get_category_group_enabled(p0, p1)
}

unsafe extern "C" fn tracing_controller_vtable_add_trace_event(
    p0: *mut TracingController,
    p1: i8,
    p2: *const u8,
    p3: *const i8,
    p4: *const i8,
    p5: usize,
    p6: usize,
    p7: i32,
    p8: *mut *const i8,
    p9: *const u8,
    p10: *const usize,
    p11: *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
    p12: u32,
) -> usize {
    TracingController::add_trace_event(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12)
}

unsafe extern "C" fn tracing_controller_vtable_add_trace_event_with_timestamp(
    p0: *mut TracingController,
    p1: i8,
    p2: *const u8,
    p3: *const i8,
    p4: *const i8,
    p5: usize,
    p6: usize,
    p7: i32,
    p8: *mut *const i8,
    p9: *const u8,
    p10: *const usize,
    p11: *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
    p12: u32,
    p13: isize,
) -> usize {
    TracingController::add_trace_event_with_timestamp(p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13)
}

unsafe extern "C" fn tracing_controller_vtable_update_trace_event_duration(
    p0: *mut TracingController,
    p1: *const u8,
    p2: *const i8,
    p3: usize,
) {
    TracingController::update_trace_event_duration(p0, p1, p2, p3)
}

unsafe extern "C" fn tracing_controller_vtable_add_trace_state_observer(
    p0: *mut TracingController,
    p1: *mut TraceStateObserver,
) {
    TracingController::add_trace_state_observer(p0, p1)
}

unsafe extern "C" fn tracing_controller_vtable_remove_trace_state_observer(
    p0: *mut TracingController,
    p1: *mut TraceStateObserver,
) {
    TracingController::remove_trace_state_observer(p0, p1)
}

pub static TRACING_CONTROLLER_VTABLE: rt::Const<(rt::VTable<TracingControllerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracingControllerVtable {
            destroy: tracing_controller_vtable_destroy,
            delete: tracing_controller_vtable_delete,
            get_category_group_enabled: tracing_controller_vtable_get_category_group_enabled,
            add_trace_event: tracing_controller_vtable_add_trace_event,
            add_trace_event_with_timestamp: tracing_controller_vtable_add_trace_event_with_timestamp,
            update_trace_event_duration: tracing_controller_vtable_update_trace_event_duration,
            add_trace_state_observer: tracing_controller_vtable_add_trace_state_observer,
            remove_trace_state_observer: tracing_controller_vtable_remove_trace_state_observer,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocatorSharedMemoryMappingVtable {
    pub destroy: unsafe extern "C" fn(*mut PageAllocatorSharedMemoryMapping),
    pub delete: unsafe extern "C" fn(*mut PageAllocatorSharedMemoryMapping),
    pub get_memory: unsafe extern "C" fn(*const PageAllocatorSharedMemoryMapping) -> *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocatorSharedMemoryVtable {
    pub destroy: unsafe extern "C" fn(*mut PageAllocatorSharedMemory),
    pub delete: unsafe extern "C" fn(*mut PageAllocatorSharedMemory),
    pub remap_to: unsafe extern "C" fn(*const PageAllocatorSharedMemory, *mut rt::c_void) -> usize,
    pub get_memory: unsafe extern "C" fn(*const PageAllocatorSharedMemory) -> *mut rt::c_void,
    pub get_size: unsafe extern "C" fn(*const PageAllocatorSharedMemory) -> usize,
}

impl PageAllocator {
    /// Allocates memory in range with the given alignment and permission. In
    /// addition to allocate_pages it allows to pass in allocation hints. The
    /// underlying implementation may not make use of hints.
    #[inline]
    pub unsafe fn allocate_pages_usize(
        this: *mut Self,
        length: usize,
        alignment: usize,
        permissions: PageAllocatorPermission,
        hint: PageAllocatorAllocationHint,
    ) -> *mut rt::c_void {
        ((**(this as *const *const PageAllocatorVtable)).allocate_pages)(
            this,
            hint.address(),
            length,
            alignment,
            permissions as u32,
        )
    }
}

unsafe extern "C" fn page_allocator_shared_memory_mapping_vtable_destroy(p0: *mut PageAllocatorSharedMemoryMapping) {
    PageAllocatorSharedMemoryMapping::destroy(p0)
}

unsafe extern "C" fn page_allocator_shared_memory_mapping_vtable_delete(p0: *mut PageAllocatorSharedMemoryMapping) {
    PageAllocatorSharedMemoryMapping::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn page_allocator_shared_memory_mapping_vtable_get_memory(
    p0: *const PageAllocatorSharedMemoryMapping,
) -> *mut rt::c_void {
    rt::pure_virtual()
}

pub static PAGE_ALLOCATOR_SHARED_MEMORY_MAPPING_VTABLE: rt::Const<(
    rt::VTable<PageAllocatorSharedMemoryMappingVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageAllocatorSharedMemoryMappingVtable {
        destroy: page_allocator_shared_memory_mapping_vtable_destroy,
        delete: page_allocator_shared_memory_mapping_vtable_delete,
        get_memory: page_allocator_shared_memory_mapping_vtable_get_memory,
    },
},));

unsafe extern "C" fn page_allocator_shared_memory_vtable_destroy(p0: *mut PageAllocatorSharedMemory) {
    PageAllocatorSharedMemory::destroy(p0)
}

unsafe extern "C" fn page_allocator_shared_memory_vtable_delete(p0: *mut PageAllocatorSharedMemory) {
    PageAllocatorSharedMemory::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn page_allocator_shared_memory_vtable_remap_to(
    p0: *const PageAllocatorSharedMemory,
    p1: *mut rt::c_void,
) -> usize {
    rt::pure_virtual()
}

unsafe extern "C" fn page_allocator_shared_memory_vtable_get_memory(
    p0: *const PageAllocatorSharedMemory,
) -> *mut rt::c_void {
    rt::pure_virtual()
}

unsafe extern "C" fn page_allocator_shared_memory_vtable_get_size(p0: *const PageAllocatorSharedMemory) -> usize {
    rt::pure_virtual()
}

pub static PAGE_ALLOCATOR_SHARED_MEMORY_VTABLE: rt::Const<(rt::VTable<PageAllocatorSharedMemoryVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PageAllocatorSharedMemoryVtable {
            destroy: page_allocator_shared_memory_vtable_destroy,
            delete: page_allocator_shared_memory_vtable_delete,
            remap_to: page_allocator_shared_memory_vtable_remap_to,
            get_memory: page_allocator_shared_memory_vtable_get_memory,
            get_size: page_allocator_shared_memory_vtable_get_size,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocatorVtable {
    pub destroy: unsafe extern "C" fn(*mut PageAllocator),
    pub delete: unsafe extern "C" fn(*mut PageAllocator),
    pub allocate_page_size: unsafe extern "C" fn(*mut PageAllocator) -> usize,
    pub commit_page_size: unsafe extern "C" fn(*mut PageAllocator) -> usize,
    pub set_random_mmap_seed: unsafe extern "C" fn(*mut PageAllocator, isize),
    pub get_random_mmap_addr: unsafe extern "C" fn(*mut PageAllocator) -> *mut rt::c_void,
    pub allocate_pages: unsafe extern "C" fn(*mut PageAllocator, *mut rt::c_void, usize, usize, u32) -> *mut rt::c_void,
    pub allocate_pages_2:
        unsafe extern "C" fn(*mut PageAllocator, usize, usize, u32, PageAllocatorAllocationHint) -> *mut rt::c_void,
    pub resize_allocation_at: unsafe extern "C" fn(*mut PageAllocator, *mut rt::c_void, usize, usize, u32) -> bool,
    pub free_pages: unsafe extern "C" fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub release_pages: unsafe extern "C" fn(*mut PageAllocator, *mut rt::c_void, usize, usize) -> bool,
    pub set_permissions: unsafe extern "C" fn(*mut PageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub recommit_pages: unsafe extern "C" fn(*mut PageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub discard_system_pages: unsafe extern "C" fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub decommit_pages: unsafe extern "C" fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub seal_pages: unsafe extern "C" fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub reserve_for_shared_memory_mapping: unsafe extern "C" fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub allocate_shared_pages: unsafe extern "C" fn(*mut PageAllocator, usize, *const rt::c_void) -> usize,
    pub can_allocate_shared_pages: unsafe extern "C" fn(*mut PageAllocator) -> bool,
}

unsafe extern "C" fn page_allocator_vtable_destroy(p0: *mut PageAllocator) { PageAllocator::destroy(p0) }

unsafe extern "C" fn page_allocator_vtable_delete(p0: *mut PageAllocator) {
    PageAllocator::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn page_allocator_vtable_allocate_page_size(p0: *mut PageAllocator) -> usize { rt::pure_virtual() }

unsafe extern "C" fn page_allocator_vtable_commit_page_size(p0: *mut PageAllocator) -> usize { rt::pure_virtual() }

unsafe extern "C" fn page_allocator_vtable_set_random_mmap_seed(p0: *mut PageAllocator, p1: isize) {
    rt::pure_virtual()
}

unsafe extern "C" fn page_allocator_vtable_get_random_mmap_addr(p0: *mut PageAllocator) -> *mut rt::c_void {
    rt::pure_virtual()
}

unsafe extern "C" fn page_allocator_vtable_allocate_pages(
    p0: *mut PageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
    p4: u32,
) -> *mut rt::c_void {
    rt::pure_virtual()
}

unsafe extern "C" fn page_allocator_vtable_allocate_pages_2(
    p0: *mut PageAllocator,
    p1: usize,
    p2: usize,
    p3: u32,
    p4: PageAllocatorAllocationHint,
) -> *mut rt::c_void {
    PageAllocator::allocate_pages_usize(p0, p1, p2, PageAllocatorPermission::from_raw(p3), p4)
}

unsafe extern "C" fn page_allocator_vtable_resize_allocation_at(
    p0: *mut PageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
    p4: u32,
) -> bool {
    PageAllocator::resize_allocation_at(p0, p1, p2, p3, PageAllocatorPermission::from_raw(p4))
}

unsafe extern "C" fn page_allocator_vtable_free_pages(p0: *mut PageAllocator, p1: *mut rt::c_void, p2: usize) -> bool {
    rt::pure_virtual()
}

unsafe extern "C" fn page_allocator_vtable_release_pages(
    p0: *mut PageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: usize,
) -> bool {
    rt::pure_virtual()
}

unsafe extern "C" fn page_allocator_vtable_set_permissions(
    p0: *mut PageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: u32,
) -> bool {
    rt::pure_virtual()
}

unsafe extern "C" fn page_allocator_vtable_recommit_pages(
    p0: *mut PageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
    p3: u32,
) -> bool {
    PageAllocator::recommit_pages(p0, p1, p2, PageAllocatorPermission::from_raw(p3))
}

unsafe extern "C" fn page_allocator_vtable_discard_system_pages(
    p0: *mut PageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    PageAllocator::discard_system_pages(p0, p1, p2)
}

unsafe extern "C" fn page_allocator_vtable_decommit_pages(
    p0: *mut PageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    rt::pure_virtual()
}

unsafe extern "C" fn page_allocator_vtable_seal_pages(p0: *mut PageAllocator, p1: *mut rt::c_void, p2: usize) -> bool {
    PageAllocator::seal_pages(p0, p1, p2)
}

unsafe extern "C" fn page_allocator_vtable_reserve_for_shared_memory_mapping(
    p0: *mut PageAllocator,
    p1: *mut rt::c_void,
    p2: usize,
) -> bool {
    PageAllocator::reserve_for_shared_memory_mapping(p0, p1, p2)
}

unsafe extern "C" fn page_allocator_vtable_allocate_shared_pages(
    p0: *mut PageAllocator,
    p1: usize,
    p2: *const rt::c_void,
) -> usize {
    rt::same_bytes(PageAllocator::allocate_shared_pages(p0, p1, p2))
}

unsafe extern "C" fn page_allocator_vtable_can_allocate_shared_pages(p0: *mut PageAllocator) -> bool {
    PageAllocator::can_allocate_shared_pages(p0)
}

pub static PAGE_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<PageAllocatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageAllocatorVtable {
        destroy: page_allocator_vtable_destroy,
        delete: page_allocator_vtable_delete,
        allocate_page_size: page_allocator_vtable_allocate_page_size,
        commit_page_size: page_allocator_vtable_commit_page_size,
        set_random_mmap_seed: page_allocator_vtable_set_random_mmap_seed,
        get_random_mmap_addr: page_allocator_vtable_get_random_mmap_addr,
        allocate_pages: page_allocator_vtable_allocate_pages,
        allocate_pages_2: page_allocator_vtable_allocate_pages_2,
        resize_allocation_at: page_allocator_vtable_resize_allocation_at,
        free_pages: page_allocator_vtable_free_pages,
        release_pages: page_allocator_vtable_release_pages,
        set_permissions: page_allocator_vtable_set_permissions,
        recommit_pages: page_allocator_vtable_recommit_pages,
        discard_system_pages: page_allocator_vtable_discard_system_pages,
        decommit_pages: page_allocator_vtable_decommit_pages,
        seal_pages: page_allocator_vtable_seal_pages,
        reserve_for_shared_memory_mapping: page_allocator_vtable_reserve_for_shared_memory_mapping,
        allocate_shared_pages: page_allocator_vtable_allocate_shared_pages,
        can_allocate_shared_pages: page_allocator_vtable_can_allocate_shared_pages,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocatorVtable {
    pub destroy: unsafe extern "C" fn(*mut Allocator),
    pub delete: unsafe extern "C" fn(*mut Allocator),
    pub allocate: unsafe extern "C" fn(*mut Allocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized: unsafe extern "C" fn(*mut Allocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized_or_crash: unsafe extern "C" fn(*mut Allocator, usize) -> *mut rt::c_void,
    pub free: unsafe extern "C" fn(*mut Allocator, *mut rt::c_void),
}

unsafe extern "C" fn allocator_vtable_destroy(p0: *mut Allocator) { Allocator::destroy(p0) }

unsafe extern "C" fn allocator_vtable_delete(p0: *mut Allocator) {
    Allocator::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn allocator_vtable_allocate(p0: *mut Allocator, p1: usize) -> *mut rt::c_void { rt::pure_virtual() }

unsafe extern "C" fn allocator_vtable_allocate_uninitialized(p0: *mut Allocator, p1: usize) -> *mut rt::c_void {
    rt::pure_virtual()
}

unsafe extern "C" fn allocator_vtable_allocate_uninitialized_or_crash(
    p0: *mut Allocator,
    p1: usize,
) -> *mut rt::c_void {
    rt::pure_virtual()
}

unsafe extern "C" fn allocator_vtable_free(p0: *mut Allocator, p1: *mut rt::c_void) { rt::pure_virtual() }

pub static ALLOCATOR_VTABLE: rt::Const<(rt::VTable<AllocatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AllocatorVtable {
        destroy: allocator_vtable_destroy,
        delete: allocator_vtable_delete,
        allocate: allocator_vtable_allocate,
        allocate_uninitialized: allocator_vtable_allocate_uninitialized,
        allocate_uninitialized_or_crash: allocator_vtable_allocate_uninitialized_or_crash,
        free: allocator_vtable_free,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolatedAllocatorVtable {
    pub destroy: unsafe extern "C" fn(*mut ThreadIsolatedAllocator),
    pub delete: unsafe extern "C" fn(*mut ThreadIsolatedAllocator),
    pub allocate: unsafe extern "C" fn(*mut ThreadIsolatedAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe extern "C" fn(*mut ThreadIsolatedAllocator, *mut rt::c_void),
    pub type_: unsafe extern "C" fn(*const ThreadIsolatedAllocator) -> i32,
    pub pkey: unsafe extern "C" fn(*const ThreadIsolatedAllocator) -> i32,
}

unsafe extern "C" fn thread_isolated_allocator_vtable_destroy(p0: *mut ThreadIsolatedAllocator) {
    ThreadIsolatedAllocator::destroy(p0)
}

unsafe extern "C" fn thread_isolated_allocator_vtable_delete(p0: *mut ThreadIsolatedAllocator) {
    ThreadIsolatedAllocator::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn thread_isolated_allocator_vtable_allocate(
    p0: *mut ThreadIsolatedAllocator,
    p1: usize,
) -> *mut rt::c_void {
    rt::pure_virtual()
}

unsafe extern "C" fn thread_isolated_allocator_vtable_free(p0: *mut ThreadIsolatedAllocator, p1: *mut rt::c_void) {
    rt::pure_virtual()
}

unsafe extern "C" fn thread_isolated_allocator_vtable_type_(p0: *const ThreadIsolatedAllocator) -> i32 {
    rt::pure_virtual()
}

unsafe extern "C" fn thread_isolated_allocator_vtable_pkey(p0: *const ThreadIsolatedAllocator) -> i32 {
    ThreadIsolatedAllocator::pkey(p0)
}

pub static THREAD_ISOLATED_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<ThreadIsolatedAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadIsolatedAllocatorVtable {
            destroy: thread_isolated_allocator_vtable_destroy,
            delete: thread_isolated_allocator_vtable_delete,
            allocate: thread_isolated_allocator_vtable_allocate,
            free: thread_isolated_allocator_vtable_free,
            type_: thread_isolated_allocator_vtable_type_,
            pkey: thread_isolated_allocator_vtable_pkey,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceVtable {
    pub destroy: unsafe extern "C" fn(*mut VirtualAddressSpace),
    pub delete: unsafe extern "C" fn(*mut VirtualAddressSpace),
    pub set_random_seed: unsafe extern "C" fn(*mut VirtualAddressSpace, isize),
    pub random_page_address: unsafe extern "C" fn(*mut VirtualAddressSpace) -> usize,
    pub allocate_pages: unsafe extern "C" fn(*mut VirtualAddressSpace, usize, usize, usize, i32) -> usize,
    pub free_pages: unsafe extern "C" fn(*mut VirtualAddressSpace, usize, usize),
    pub set_page_permissions: unsafe extern "C" fn(*mut VirtualAddressSpace, usize, usize, i32) -> bool,
    pub allocate_guard_region: unsafe extern "C" fn(*mut VirtualAddressSpace, usize, usize) -> bool,
    pub free_guard_region: unsafe extern "C" fn(*mut VirtualAddressSpace, usize, usize),
    pub allocate_shared_pages: unsafe extern "C" fn(*mut VirtualAddressSpace, usize, usize, i32, u32, usize) -> usize,
    pub free_shared_pages: unsafe extern "C" fn(*mut VirtualAddressSpace, usize, usize),
    pub active_memory_protection_key: unsafe extern "C" fn(*mut VirtualAddressSpace) -> usize,
    pub can_allocate_subspaces: unsafe extern "C" fn(*mut VirtualAddressSpace) -> bool,
    pub allocate_subspace:
        unsafe extern "C" fn(*mut VirtualAddressSpace, usize, usize, usize, i32, usize, usize) -> usize,
    pub recommit_pages: unsafe extern "C" fn(*mut VirtualAddressSpace, usize, usize, i32) -> bool,
    pub discard_system_pages: unsafe extern "C" fn(*mut VirtualAddressSpace, usize, usize) -> bool,
    pub decommit_pages: unsafe extern "C" fn(*mut VirtualAddressSpace, usize, usize) -> bool,
    pub set_name: unsafe extern "C" fn(*mut VirtualAddressSpace, *const string) -> bool,
}

unsafe extern "C" fn virtual_address_space_vtable_destroy(p0: *mut VirtualAddressSpace) {
    VirtualAddressSpace::destroy(p0)
}

unsafe extern "C" fn virtual_address_space_vtable_delete(p0: *mut VirtualAddressSpace) {
    VirtualAddressSpace::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn virtual_address_space_vtable_set_random_seed(p0: *mut VirtualAddressSpace, p1: isize) {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_vtable_random_page_address(p0: *mut VirtualAddressSpace) -> usize {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_vtable_allocate_pages(
    p0: *mut VirtualAddressSpace,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: i32,
) -> usize {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_vtable_free_pages(p0: *mut VirtualAddressSpace, p1: usize, p2: usize) {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_vtable_set_page_permissions(
    p0: *mut VirtualAddressSpace,
    p1: usize,
    p2: usize,
    p3: i32,
) -> bool {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_vtable_allocate_guard_region(
    p0: *mut VirtualAddressSpace,
    p1: usize,
    p2: usize,
) -> bool {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_vtable_free_guard_region(
    p0: *mut VirtualAddressSpace,
    p1: usize,
    p2: usize,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_vtable_allocate_shared_pages(
    p0: *mut VirtualAddressSpace,
    p1: usize,
    p2: usize,
    p3: i32,
    p4: u32,
    p5: usize,
) -> usize {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_vtable_free_shared_pages(
    p0: *mut VirtualAddressSpace,
    p1: usize,
    p2: usize,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_vtable_active_memory_protection_key(p0: *mut VirtualAddressSpace) -> usize {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_vtable_can_allocate_subspaces(p0: *mut VirtualAddressSpace) -> bool {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_vtable_allocate_subspace(
    p0: *mut VirtualAddressSpace,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: i32,
    p5: usize,
    p6: usize,
) -> usize {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_vtable_recommit_pages(
    p0: *mut VirtualAddressSpace,
    p1: usize,
    p2: usize,
    p3: i32,
) -> bool {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_vtable_discard_system_pages(
    p0: *mut VirtualAddressSpace,
    p1: usize,
    p2: usize,
) -> bool {
    VirtualAddressSpace::discard_system_pages(p0, p1, p2)
}

unsafe extern "C" fn virtual_address_space_vtable_decommit_pages(
    p0: *mut VirtualAddressSpace,
    p1: usize,
    p2: usize,
) -> bool {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_vtable_set_name(p0: *mut VirtualAddressSpace, p1: *const string) -> bool {
    VirtualAddressSpace::set_name(p0, p1)
}

pub static VIRTUAL_ADDRESS_SPACE_VTABLE: rt::Const<(rt::VTable<VirtualAddressSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VirtualAddressSpaceVtable {
            destroy: virtual_address_space_vtable_destroy,
            delete: virtual_address_space_vtable_delete,
            set_random_seed: virtual_address_space_vtable_set_random_seed,
            random_page_address: virtual_address_space_vtable_random_page_address,
            allocate_pages: virtual_address_space_vtable_allocate_pages,
            free_pages: virtual_address_space_vtable_free_pages,
            set_page_permissions: virtual_address_space_vtable_set_page_permissions,
            allocate_guard_region: virtual_address_space_vtable_allocate_guard_region,
            free_guard_region: virtual_address_space_vtable_free_guard_region,
            allocate_shared_pages: virtual_address_space_vtable_allocate_shared_pages,
            free_shared_pages: virtual_address_space_vtable_free_shared_pages,
            active_memory_protection_key: virtual_address_space_vtable_active_memory_protection_key,
            can_allocate_subspaces: virtual_address_space_vtable_can_allocate_subspaces,
            allocate_subspace: virtual_address_space_vtable_allocate_subspace,
            recommit_pages: virtual_address_space_vtable_recommit_pages,
            discard_system_pages: virtual_address_space_vtable_discard_system_pages,
            decommit_pages: virtual_address_space_vtable_decommit_pages,
            set_name: virtual_address_space_vtable_set_name,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HighAllocationThroughputObserverVtable {
    pub enter_section: unsafe extern "C" fn(*mut HighAllocationThroughputObserver),
    pub leave_section: unsafe extern "C" fn(*mut HighAllocationThroughputObserver),
}

unsafe extern "C" fn high_allocation_throughput_observer_vtable_enter_section(
    p0: *mut HighAllocationThroughputObserver,
) {
    HighAllocationThroughputObserver::enter_section(p0)
}

unsafe extern "C" fn high_allocation_throughput_observer_vtable_leave_section(
    p0: *mut HighAllocationThroughputObserver,
) {
    HighAllocationThroughputObserver::leave_section(p0)
}

pub static HIGH_ALLOCATION_THROUGHPUT_OBSERVER_VTABLE: rt::Const<
    (rt::VTable<HighAllocationThroughputObserverVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HighAllocationThroughputObserverVtable {
        enter_section: high_allocation_throughput_observer_vtable_enter_section,
        leave_section: high_allocation_throughput_observer_vtable_leave_section,
    },
},));

impl Platform {
    /// Returns a TaskRunner which can be used to post a task on the foreground.
    /// The TaskRunner's non_nestable_tasks_enabled() must be true. This function
    /// should only be called from a foreground thread.
    #[inline]
    pub unsafe fn get_foreground_task_runner(this: *mut Self, isolate: *mut Isolate) -> shared_ptr<TaskRunner> {
        ((**(this as *const *const PlatformVtable)).get_foreground_task_runner)(
            this,
            isolate,
            TaskPriority::UserBlocking as u8,
        )
    }

    /// Schedules a task to be invoked on a worker thread.
    /// Embedders should override post_task_on_worker_thread_impl() instead of
    /// post_task_on_worker_thread().
    #[inline]
    pub unsafe fn post_task_on_worker_thread(
        this: *mut Self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        ((**(this as *const *const PlatformVtable)).post_task_on_worker_thread_impl)(
            this,
            priority as u8,
            rt::same_bytes(unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task)),
            &raw const location,
        );
    }

    /// Schedules a task to be invoked on a worker thread after |delay_in_seconds|
    /// expires.
    /// Embedders should override post_delayed_task_on_worker_thread_impl() instead of
    /// post_delayed_task_on_worker_thread().
    #[inline]
    pub unsafe fn post_delayed_task_on_worker_thread(
        this: *mut Self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        ((**(this as *const *const PlatformVtable)).post_delayed_task_on_worker_thread_impl)(
            this,
            priority as u8,
            rt::same_bytes(unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task)),
            delay_in_seconds,
            &raw const location,
        );
    }

    /// Posts |job_task| to run in parallel. Returns a JobHandle associated with
    /// the Job, which can be joined or canceled.
    /// This avoids degenerate cases:
    /// - Calling call_on_worker_thread() for each work item, causing significant
    ///  overhead.
    /// - Fixed number of call_on_worker_thread() calls that split the work and might
    ///  run for a long time. This is problematic when many components post
    ///  "num cores" tasks and all expect to use all the cores. In these cases,
    ///  the scheduler lacks context to be fair to multiple same-priority requests
    ///  and/or ability to request lower priority work to yield when high priority
    ///  work comes in.
    /// A canonical implementation of |job_task| looks like:
    /// class MyJobTask : public JobTask {
    /// public:
    ///  MyJobTask(...) : worker_queue(...) {}
    ///  // JobTask:
    ///  void Run(JobDelegate* delegate) override {
    ///    while (!delegate->should_yield()) {
    ///      // Smallest unit of work.
    ///      auto work_item = worker_queue.TakeWorkItem(); // Thread safe.
    ///      if (!work_item) return;
    ///      ProcessWork(work_item);
    ///    }
    ///  }
    ///
    ///  size_t get_max_concurrency() const override {
    ///    return worker_queue.GetSize(); // Thread safe.
    ///  }
    /// };
    /// auto handle = post_job(TaskPriority::UserVisible,
    ///                      std::make_unique<MyJobTask>(...));
    /// handle->join();
    ///
    /// post_job() and methods of the returned JobHandle/JobDelegate, must never be
    /// called while holding a lock that could be acquired by JobTask::Run or
    /// JobTask::get_max_concurrency -- that could result in a deadlock. This is
    /// because [1] JobTask::get_max_concurrency may be invoked while holding
    /// internal lock (A), hence JobTask::get_max_concurrency can only use a lock (B)
    /// if that lock is *never* held while calling back into JobHandle from any
    /// thread (A=>B/B=>A deadlock) and [2] JobTask::Run or
    /// JobTask::get_max_concurrency may be invoked synchronously from JobHandle
    /// (B=>JobHandle::foo=>B deadlock).
    /// Embedders should override create_job_impl() instead of post_job().
    #[inline]
    pub unsafe fn post_job(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
        location: SourceLocation,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(&raw mut job_task);
        let mut handle = Self::create_job(
            this,
            priority,
            unique_ptr::<JobTask, default_delete<JobTask>>::new_move(&raw mut job_task),
            location,
        );
        let _handle = rt::guard(&raw mut handle);
        let object = handle.arrow();
        ((**(object as *const *const JobHandleVtable)).notify_concurrency_increase)(object);
        core::mem::forget(_handle);
        handle
    }

    /// Creates and returns a JobHandle associated with a Job. Unlike post_job(),
    /// this doesn't immediately schedules |worker_task| to run; the Job is then
    /// scheduled by calling either notify_concurrency_increase() or join().
    ///
    /// A sufficient create_job() implementation that uses the default Job provided
    /// in libplatform looks like:
    /// std::unique_ptr<JobHandle> create_job(
    ///     TaskPriority priority, std::unique_ptr<JobTask> job_task) override {
    ///   return v8::platform::new_default_job_handle(
    ///       this, priority, std::move(job_task), number_of_worker_threads());
    /// }
    ///
    /// Embedders should override create_job_impl() instead of create_job().
    #[inline]
    pub unsafe fn create_job(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
        location: SourceLocation,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(&raw mut job_task);
        rt::same_bytes(((**(this as *const *const PlatformVtable)).create_job_impl)(
            this,
            priority as u8,
            rt::same_bytes(unique_ptr::<JobTask, default_delete<JobTask>>::new_move(&raw mut job_task)),
            &raw const location,
        ))
    }

    /// Current wall-clock time in milliseconds since epoch. Use
    /// CurrentClockTimeMillisHighResolution() when higher precision is
    /// required.
    #[inline]
    pub unsafe fn current_clock_time_milliseconds(this: *mut Self) -> isize {
        rt::f64_to_isize(rt::math::floor(((**(this as *const *const PlatformVtable)).current_clock_time_millis)(this)))
    }

    /// Same as current_clock_time_milliseconds(), but with more precision.
    #[inline]
    pub unsafe fn current_clock_time_milliseconds_high_resolution(this: *mut Self) -> f64 {
        ((**(this as *const *const PlatformVtable)).current_clock_time_millis)(this)
    }

    /// Returns a function pointer that print a stack trace of the current stack
    /// on invocation. Disables printing of the stack trace if nullptr.
    #[inline]
    pub unsafe fn get_stack_trace_printer(this: *mut Self) -> Option<unsafe extern "C" fn()> { None }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformVtable {
    pub destroy: unsafe extern "C" fn(*mut Platform),
    pub delete: unsafe extern "C" fn(*mut Platform),
    pub get_page_allocator: unsafe extern "C" fn(*mut Platform) -> *mut PageAllocator,
    pub get_thread_isolated_allocator: unsafe extern "C" fn(*mut Platform) -> *mut ThreadIsolatedAllocator,
    pub get_zero_segment_size: unsafe extern "C" fn(*mut Platform) -> usize,
    pub on_critical_memory_pressure: unsafe extern "C" fn(*mut Platform),
    pub number_of_worker_threads: unsafe extern "C" fn(*mut Platform) -> i32,
    pub get_foreground_task_runner: unsafe extern "C" fn(*mut Platform, *mut Isolate, u8) -> shared_ptr<TaskRunner>,
    pub idle_tasks_enabled: unsafe extern "C" fn(*mut Platform, *mut Isolate) -> bool,
    pub create_boostable_priority_scope: unsafe extern "C" fn(*mut Platform) -> usize,
    pub create_blocking_scope: unsafe extern "C" fn(*mut Platform, i32) -> usize,
    pub monotonically_increasing_time: unsafe extern "C" fn(*mut Platform) -> f64,
    pub current_clock_time_milliseconds: unsafe extern "C" fn(*mut Platform) -> isize,
    pub current_clock_time_millis: unsafe extern "C" fn(*mut Platform) -> f64,
    pub current_clock_time_milliseconds_high_resolution: unsafe extern "C" fn(*mut Platform) -> f64,
    pub get_stack_trace_printer: unsafe extern "C" fn(*mut Platform) -> Option<unsafe extern "C" fn()>,
    pub get_tracing_controller: unsafe extern "C" fn(*mut Platform) -> *mut TracingController,
    pub dump_without_crashing: unsafe extern "C" fn(*mut Platform),
    pub get_high_allocation_throughput_observer:
        unsafe extern "C" fn(*mut Platform) -> *mut HighAllocationThroughputObserver,
    pub create_job_impl: unsafe extern "C" fn(*mut Platform, u8, usize, *const SourceLocation) -> usize,
    pub post_task_on_worker_thread_impl: unsafe extern "C" fn(*mut Platform, u8, usize, *const SourceLocation),
    pub post_delayed_task_on_worker_thread_impl:
        unsafe extern "C" fn(*mut Platform, u8, usize, f64, *const SourceLocation),
}

unsafe extern "C" fn platform_vtable_destroy(p0: *mut Platform) { Platform::destroy(p0) }

unsafe extern "C" fn platform_vtable_delete(p0: *mut Platform) {
    Platform::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn platform_vtable_get_page_allocator(p0: *mut Platform) -> *mut PageAllocator {
    Platform::get_page_allocator(p0)
}

unsafe extern "C" fn platform_vtable_get_thread_isolated_allocator(p0: *mut Platform) -> *mut ThreadIsolatedAllocator {
    Platform::get_thread_isolated_allocator(p0)
}

unsafe extern "C" fn platform_vtable_get_zero_segment_size(p0: *mut Platform) -> usize {
    Platform::get_zero_segment_size(p0)
}

unsafe extern "C" fn platform_vtable_on_critical_memory_pressure(p0: *mut Platform) {
    Platform::on_critical_memory_pressure(p0)
}

unsafe extern "C" fn platform_vtable_number_of_worker_threads(p0: *mut Platform) -> i32 { rt::pure_virtual() }

unsafe extern "C" fn platform_vtable_get_foreground_task_runner(
    p0: *mut Platform,
    p1: *mut Isolate,
    p2: u8,
) -> shared_ptr<TaskRunner> {
    rt::pure_virtual()
}

unsafe extern "C" fn platform_vtable_idle_tasks_enabled(p0: *mut Platform, p1: *mut Isolate) -> bool {
    Platform::idle_tasks_enabled(p0, p1)
}

unsafe extern "C" fn platform_vtable_create_boostable_priority_scope(p0: *mut Platform) -> usize {
    rt::same_bytes(Platform::create_boostable_priority_scope(p0))
}

unsafe extern "C" fn platform_vtable_create_blocking_scope(p0: *mut Platform, p1: i32) -> usize {
    rt::same_bytes(Platform::create_blocking_scope(p0, BlockingType::from_raw(p1)))
}

unsafe extern "C" fn platform_vtable_monotonically_increasing_time(p0: *mut Platform) -> f64 { rt::pure_virtual() }

unsafe extern "C" fn platform_vtable_current_clock_time_milliseconds(p0: *mut Platform) -> isize {
    Platform::current_clock_time_milliseconds(p0)
}

unsafe extern "C" fn platform_vtable_current_clock_time_millis(p0: *mut Platform) -> f64 { rt::pure_virtual() }

unsafe extern "C" fn platform_vtable_current_clock_time_milliseconds_high_resolution(p0: *mut Platform) -> f64 {
    Platform::current_clock_time_milliseconds_high_resolution(p0)
}

unsafe extern "C" fn platform_vtable_get_stack_trace_printer(p0: *mut Platform) -> Option<unsafe extern "C" fn()> {
    Platform::get_stack_trace_printer(p0)
}

unsafe extern "C" fn platform_vtable_get_tracing_controller(p0: *mut Platform) -> *mut TracingController {
    rt::pure_virtual()
}

unsafe extern "C" fn platform_vtable_dump_without_crashing(p0: *mut Platform) { Platform::dump_without_crashing(p0) }

unsafe extern "C" fn platform_vtable_get_high_allocation_throughput_observer(
    p0: *mut Platform,
) -> *mut HighAllocationThroughputObserver {
    Platform::get_high_allocation_throughput_observer(p0)
}

unsafe extern "C" fn platform_vtable_create_job_impl(
    p0: *mut Platform,
    p1: u8,
    p2: usize,
    p3: *const SourceLocation,
) -> usize {
    rt::pure_virtual()
}

unsafe extern "C" fn platform_vtable_post_task_on_worker_thread_impl(
    p0: *mut Platform,
    p1: u8,
    p2: usize,
    p3: *const SourceLocation,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn platform_vtable_post_delayed_task_on_worker_thread_impl(
    p0: *mut Platform,
    p1: u8,
    p2: usize,
    p3: f64,
    p4: *const SourceLocation,
) {
    rt::pure_virtual()
}

pub static PLATFORM_VTABLE: rt::Const<(rt::VTable<PlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PlatformVtable {
        destroy: platform_vtable_destroy,
        delete: platform_vtable_delete,
        get_page_allocator: platform_vtable_get_page_allocator,
        get_thread_isolated_allocator: platform_vtable_get_thread_isolated_allocator,
        get_zero_segment_size: platform_vtable_get_zero_segment_size,
        on_critical_memory_pressure: platform_vtable_on_critical_memory_pressure,
        number_of_worker_threads: platform_vtable_number_of_worker_threads,
        get_foreground_task_runner: platform_vtable_get_foreground_task_runner,
        idle_tasks_enabled: platform_vtable_idle_tasks_enabled,
        create_boostable_priority_scope: platform_vtable_create_boostable_priority_scope,
        create_blocking_scope: platform_vtable_create_blocking_scope,
        monotonically_increasing_time: platform_vtable_monotonically_increasing_time,
        current_clock_time_milliseconds: platform_vtable_current_clock_time_milliseconds,
        current_clock_time_millis: platform_vtable_current_clock_time_millis,
        current_clock_time_milliseconds_high_resolution:
            platform_vtable_current_clock_time_milliseconds_high_resolution,
        get_stack_trace_printer: platform_vtable_get_stack_trace_printer,
        get_tracing_controller: platform_vtable_get_tracing_controller,
        dump_without_crashing: platform_vtable_dump_without_crashing,
        get_high_allocation_throughput_observer: platform_vtable_get_high_allocation_throughput_observer,
        create_job_impl: platform_vtable_create_job_impl,
        post_task_on_worker_thread_impl: platform_vtable_post_task_on_worker_thread_impl,
        post_delayed_task_on_worker_thread_impl: platform_vtable_post_delayed_task_on_worker_thread_impl,
    },
},));
