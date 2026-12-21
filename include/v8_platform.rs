// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-platform.h

use crate::imports::abort;
use crate::include::v8_maybe::New;
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use crate::lib::string::string;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::include::v8_source_location::SourceLocation;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{PlatformSharedMemoryHandle, optional_2};

/// Valid priorities supported by the task scheduling infrastructure.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TaskPriority {
    /// Best effort tasks are not critical for performance of the application. The
    /// platform implementation should preempt such tasks if higher priority tasks
    /// arrive.
    BestEffort,
    /// User visible tasks are long running background tasks that will
    /// improve performance and memory usage of the application upon completion.
    /// Example: background compilation and garbage collection.
    UserVisible,
    /// User blocking tasks are highest priority tasks that block the execution
    /// thread (e.g. major garbage collection). They must be finished as soon as
    /// possible.
    UserBlocking,
}

impl TaskPriority {
    pub const MAX_PRIORITY: Self = Self::UserBlocking;
}

impl TaskPriority {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::UserBlocking as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// A Task represents a unit of work.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Task {
    pub vptr: Ptr<rt::Table>,
}

impl Task {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(TASK_VTABLE)) } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn run(&self) { ((*self.p().cast::<Ptr<TaskVtable>>()).run)(self.p().raw()) }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskVtable {
    pub destroy: unsafe fn(*mut Task),
    pub delete: unsafe fn(*mut Task),
    pub run: unsafe fn(*mut Task),
}

#[cfg(not(feature = "libv8.so"))]
pub static TASK_VTABLE: rt::Const<(rt::VTable<TaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| rt::pure_virtual(),
    },
},));

/// An IdleTask represents a unit of work to be performed in idle time.
/// The Run method is invoked with an argument that specifies the deadline in
/// seconds returned by monotonically_increasing_time().
/// The idle task is expected to complete by this deadline.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdleTask {
    pub vptr: Ptr<rt::Table>,
}

impl IdleTask {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(IDLE_TASK_VTABLE)) } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<IdleTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn run(&self, deadline_in_seconds: f64) {
        ((*self.p().cast::<Ptr<IdleTaskVtable>>()).run)(self.p().raw(), deadline_in_seconds)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdleTaskVtable {
    pub destroy: unsafe fn(*mut IdleTask),
    pub delete: unsafe fn(*mut IdleTask),
    pub run: unsafe fn(*mut IdleTask, f64),
}

#[cfg(not(feature = "libv8.so"))]
pub static IDLE_TASK_VTABLE: rt::Const<(rt::VTable<IdleTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IdleTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| rt::pure_virtual(),
    },
},));

/// A TaskRunner allows scheduling of tasks. The TaskRunner may still be used to
/// post tasks after the isolate gets destructed, but these tasks may not get
/// executed anymore. All tasks posted to a given TaskRunner will be invoked in
/// sequence. Tasks can be posted from any thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskRunner {
    pub vptr: Ptr<rt::Table>,
}

impl TaskRunner {
    #[cfg(not(feature = "libv8.so"))]
    /// Schedules a task to be invoked by this TaskRunner. The TaskRunner
    /// implementation takes ownership of |task|.
    ///
    /// Embedders should override post_task_impl instead of this.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn post_task(&self, mut task: unique_ptr<Task, default_delete<Task>>, location: SourceLocation) {
        let _task = rt::guard(task.p());
        self.post_task_impl(unique_ptr::new_move(task.p()), location.p());
    }

    #[cfg(not(feature = "libv8.so"))]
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
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn post_non_nestable_task(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: SourceLocation,
    ) {
        let _task = rt::guard(task.p());
        self.dyn_post_non_nestable_task_impl(unique_ptr::new_move(task.p()), location.p());
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Schedules a task to be invoked by this TaskRunner. The task is scheduled
    /// after the given number of seconds |delay_in_seconds|. The TaskRunner
    /// implementation takes ownership of |task|.
    ///
    /// Embedders should override post_delayed_task_impl instead of this.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn post_delayed_task(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: SourceLocation,
    ) {
        let _task = rt::guard(task.p());
        self.post_delayed_task_impl(unique_ptr::new_move(task.p()), delay_in_seconds, location.p());
    }

    #[cfg(not(feature = "libv8.so"))]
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
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn post_non_nestable_delayed_task(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: SourceLocation,
    ) {
        let _task = rt::guard(task.p());
        self.dyn_post_non_nestable_delayed_task_impl(unique_ptr::new_move(task.p()), delay_in_seconds, location.p());
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Schedules an idle task to be invoked by this TaskRunner. The task is
    /// scheduled when the embedder is idle. Requires that
    /// |TaskRunner::idle_tasks_enabled()| is true. Idle tasks may be reordered
    /// relative to other task types and may be starved for an arbitrarily long
    /// time if no idle time is available. The TaskRunner implementation takes
    /// ownership of |task|.
    ///
    /// Embedders should override post_idle_task_impl instead of this.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn post_idle_task(
        &self,
        mut task: unique_ptr<IdleTask, default_delete<IdleTask>>,
        location: SourceLocation,
    ) {
        let _task = rt::guard(task.p());
        self.dyn_post_idle_task_impl(unique_ptr::new_move(task.p()), location.p());
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns true if idle tasks are enabled for this TaskRunner.
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn idle_tasks_enabled(&self) -> bool {
        ((*self.p().cast::<Ptr<TaskRunnerVtable>>()).idle_tasks_enabled)(self.p().raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn dyn_non_nestable_tasks_enabled(&self) -> bool {
        ((*self.p().cast::<Ptr<TaskRunnerVtable>>()).non_nestable_tasks_enabled)(self.p().raw())
    }

    /// Returns true if non-nestable tasks are enabled for this TaskRunner.
    #[inline]
    pub unsafe fn non_nestable_tasks_enabled(&self) -> bool { false }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn dyn_non_nestable_delayed_tasks_enabled(&self) -> bool {
        ((*self.p().cast::<Ptr<TaskRunnerVtable>>()).non_nestable_delayed_tasks_enabled)(self.p().raw())
    }

    /// Returns true if non-nestable delayed tasks are enabled for this TaskRunner.
    #[inline]
    pub unsafe fn non_nestable_delayed_tasks_enabled(&self) -> bool { false }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(TASK_RUNNER_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    /// Implementation of above methods with an additional `location` argument.
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn post_task_impl(&self, task: unique_ptr<Task, default_delete<Task>>, location: Ptr<SourceLocation>) {
        ((*self.p().cast::<Ptr<TaskRunnerVtable>>()).post_task_impl)(
            self.p().raw(),
            rt::same_bytes(task),
            location.raw(),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn dyn_post_non_nestable_task_impl(
        &self,
        task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        ((*self.p().cast::<Ptr<TaskRunnerVtable>>()).post_non_nestable_task_impl)(
            self.p().raw(),
            rt::same_bytes(task),
            location.raw(),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn post_non_nestable_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        // This must be overridden if `non_nestable_tasks_enabled()`.
        abort()
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn post_delayed_task_impl(
        &self,
        task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        ((*self.p().cast::<Ptr<TaskRunnerVtable>>()).post_delayed_task_impl)(
            self.p().raw(),
            rt::same_bytes(task),
            delay_in_seconds,
            location.raw(),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn dyn_post_non_nestable_delayed_task_impl(
        &self,
        task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        ((*self.p().cast::<Ptr<TaskRunnerVtable>>()).post_non_nestable_delayed_task_impl)(
            self.p().raw(),
            rt::same_bytes(task),
            delay_in_seconds,
            location.raw(),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn post_non_nestable_delayed_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        // This must be overridden if `non_nestable_delayed_tasks_enabled()`.
        abort()
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn dyn_post_idle_task_impl(
        &self,
        task: unique_ptr<IdleTask, default_delete<IdleTask>>,
        location: Ptr<SourceLocation>,
    ) {
        ((*self.p().cast::<Ptr<TaskRunnerVtable>>()).post_idle_task_impl)(
            self.p().raw(),
            rt::same_bytes(task),
            location.raw(),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn post_idle_task_impl(
        &self,
        mut task: unique_ptr<IdleTask, default_delete<IdleTask>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        // This must be overridden if `idle_tasks_enabled()`.
        abort()
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskRunnerVtable {
    pub idle_tasks_enabled: unsafe fn(*mut TaskRunner) -> bool,
    pub non_nestable_tasks_enabled: unsafe fn(*const TaskRunner) -> bool,
    pub non_nestable_delayed_tasks_enabled: unsafe fn(*const TaskRunner) -> bool,
    pub destroy: unsafe fn(*mut TaskRunner),
    pub delete: unsafe fn(*mut TaskRunner),
    pub post_task_impl: unsafe fn(*mut TaskRunner, usize, *const SourceLocation),
    pub post_non_nestable_task_impl: unsafe fn(*mut TaskRunner, usize, *const SourceLocation),
    pub post_delayed_task_impl: unsafe fn(*mut TaskRunner, usize, f64, *const SourceLocation),
    pub post_non_nestable_delayed_task_impl: unsafe fn(*mut TaskRunner, usize, f64, *const SourceLocation),
    pub post_idle_task_impl: unsafe fn(*mut TaskRunner, usize, *const SourceLocation),
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub static TASK_RUNNER_VTABLE: rt::Const<(rt::VTable<TaskRunnerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TaskRunnerVtable {
        idle_tasks_enabled: |p0| rt::pure_virtual(),
        non_nestable_tasks_enabled: |p0| unsafe { (*p0).non_nestable_tasks_enabled() },
        non_nestable_delayed_tasks_enabled: |p0| unsafe { (*p0).non_nestable_delayed_tasks_enabled() },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        post_task_impl: |p0, p1, p2| rt::pure_virtual(),
        post_non_nestable_task_impl: |p0, p1, p2| unsafe {
            (*p0).post_non_nestable_task_impl(rt::same_bytes(p1), Ptr::new(p2))
        },
        post_delayed_task_impl: |p0, p1, p2, p3| rt::pure_virtual(),
        post_non_nestable_delayed_task_impl: |p0, p1, p2, p3| unsafe {
            (*p0).post_non_nestable_delayed_task_impl(rt::same_bytes(p1), p2, Ptr::new(p3))
        },
        post_idle_task_impl: |p0, p1, p2| unsafe { (*p0).post_idle_task_impl(rt::same_bytes(p1), Ptr::new(p2)) },
    },
},));

/// Delegate that's passed to Job's worker task, providing an entry point to
/// communicate with the scheduler.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobDelegate {
    pub vptr: Ptr<rt::Table>,
}

impl JobDelegate {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(JOB_DELEGATE_VTABLE)) } }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns true if this thread *must* return from the worker task on the
    /// current thread ASAP. Workers should periodically invoke should_yield (or
    /// YieldIfNeeded()) as often as is reasonable.
    /// After this method returned true, should_yield must not be called again.
    #[inline(always)]
    pub unsafe fn should_yield(&self) -> bool {
        ((*self.p().cast::<Ptr<JobDelegateVtable>>()).should_yield)(self.p().raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Notifies the scheduler that max concurrency was increased, and the number
    /// of worker should be adjusted accordingly. See Platform::post_job() for more
    /// details.
    #[inline(always)]
    pub unsafe fn notify_concurrency_increase(&self) {
        ((*self.p().cast::<Ptr<JobDelegateVtable>>()).notify_concurrency_increase)(self.p().raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns a task_id unique among threads currently running this job, such
    /// that get_task_id() < worker count. To achieve this, the same task_id may be
    /// reused by a different thread after a worker_task returns.
    #[inline(always)]
    pub unsafe fn get_task_id(&self) -> u8 {
        ((*self.p().cast::<Ptr<JobDelegateVtable>>()).get_task_id)(self.p().raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns true if the current task is called from the thread currently
    /// running JobHandle::join().
    #[inline(always)]
    pub unsafe fn is_joining_thread(&self) -> bool {
        ((*self.p().cast::<Ptr<JobDelegateVtable>>()).is_joining_thread)(self.p().raw())
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobDelegateVtable {
    pub should_yield: unsafe fn(*mut JobDelegate) -> bool,
    pub notify_concurrency_increase: unsafe fn(*mut JobDelegate),
    pub get_task_id: unsafe fn(*mut JobDelegate) -> u8,
    pub is_joining_thread: unsafe fn(*const JobDelegate) -> bool,
}

#[cfg(not(feature = "libv8.so"))]
pub static JOB_DELEGATE_VTABLE: rt::Const<(rt::VTable<JobDelegateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JobDelegateVtable {
        should_yield: |p0| rt::pure_virtual(),
        notify_concurrency_increase: |p0| rt::pure_virtual(),
        get_task_id: |p0| rt::pure_virtual(),
        is_joining_thread: |p0| rt::pure_virtual(),
    },
},));

/// Handle returned when posting a Job. Provides methods to control execution of
/// the posted Job.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobHandle {
    pub vptr: Ptr<rt::Table>,
}

impl JobHandle {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(JOB_HANDLE_VTABLE)) } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<JobHandleVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    /// Notifies the scheduler that max concurrency was increased, and the number
    /// of worker should be adjusted accordingly. See Platform::post_job() for more
    /// details.
    #[inline(always)]
    pub unsafe fn notify_concurrency_increase(&self) {
        ((*self.p().cast::<Ptr<JobHandleVtable>>()).notify_concurrency_increase)(self.p().raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Contributes to the job on this thread. Doesn't return until all tasks have
    /// completed and max concurrency becomes 0. When join() is called and max
    /// concurrency reaches 0, it should not increase again. This also promotes
    /// this Job's priority to be at least as high as the calling thread's
    /// priority.
    #[inline(always)]
    pub unsafe fn join(&self) { ((*self.p().cast::<Ptr<JobHandleVtable>>()).join)(self.p().raw()) }

    #[cfg(not(feature = "libv8.so"))]
    /// Forces all existing workers to yield ASAP. Waits until they have all
    /// returned from the Job's callback before returning.
    #[inline(always)]
    pub unsafe fn cancel(&self) { ((*self.p().cast::<Ptr<JobHandleVtable>>()).cancel)(self.p().raw()) }

    #[cfg(not(feature = "libv8.so"))]
    /// Forces all existing workers to yield ASAP but doesn’t wait for them.
    /// Warning, this is dangerous if the Job's callback is bound to or has access
    /// to state which may be deleted after this call.
    #[inline(always)]
    pub unsafe fn cancel_and_detach(&self) {
        ((*self.p().cast::<Ptr<JobHandleVtable>>()).cancel_and_detach)(self.p().raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns true if there's any work pending or any worker running.
    #[inline(always)]
    pub unsafe fn is_active(&self) -> bool { ((*self.p().cast::<Ptr<JobHandleVtable>>()).is_active)(self.p().raw()) }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns true if associated with a Job and other methods may be called.
    /// Returns false after join() or cancel() was called. This may return true
    /// even if no workers are running and IsCompleted() returns true
    #[inline(always)]
    pub unsafe fn is_valid(&self) -> bool { ((*self.p().cast::<Ptr<JobHandleVtable>>()).is_valid)(self.p().raw()) }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_update_priority_enabled(&self) -> bool {
        ((*self.p().cast::<Ptr<JobHandleVtable>>()).update_priority_enabled)(self.p().raw())
    }

    /// Returns true if job priority can be changed.
    #[inline]
    pub unsafe fn update_priority_enabled(&self) -> bool { false }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_update_priority(&self, new_priority: TaskPriority) {
        ((*self.p().cast::<Ptr<JobHandleVtable>>()).update_priority)(self.p().raw(), new_priority as u8)
    }

    /// Update this Job's priority.
    #[inline]
    pub unsafe fn update_priority(&self, new_priority: TaskPriority) {}
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobHandleVtable {
    pub destroy: unsafe fn(*mut JobHandle),
    pub delete: unsafe fn(*mut JobHandle),
    pub notify_concurrency_increase: unsafe fn(*mut JobHandle),
    pub join: unsafe fn(*mut JobHandle),
    pub cancel: unsafe fn(*mut JobHandle),
    pub cancel_and_detach: unsafe fn(*mut JobHandle),
    pub is_active: unsafe fn(*mut JobHandle) -> bool,
    pub is_valid: unsafe fn(*mut JobHandle) -> bool,
    pub update_priority_enabled: unsafe fn(*const JobHandle) -> bool,
    pub update_priority: unsafe fn(*mut JobHandle, u8),
}

#[cfg(not(feature = "libv8.so"))]
pub static JOB_HANDLE_VTABLE: rt::Const<(rt::VTable<JobHandleVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JobHandleVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        notify_concurrency_increase: |p0| rt::pure_virtual(),
        join: |p0| rt::pure_virtual(),
        cancel: |p0| rt::pure_virtual(),
        cancel_and_detach: |p0| rt::pure_virtual(),
        is_active: |p0| rt::pure_virtual(),
        is_valid: |p0| rt::pure_virtual(),
        update_priority_enabled: |p0| unsafe { (*p0).update_priority_enabled() },
        update_priority: |p0, p1| unsafe { (*p0).update_priority(TaskPriority::from_raw(p1)) },
    },
},));

/// A JobTask represents work to run in parallel from Platform::post_job().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobTask {
    pub vptr: Ptr<rt::Table>,
}

impl JobTask {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(JOB_TASK_VTABLE)) } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<JobTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        ((*self.p().cast::<Ptr<JobTaskVtable>>()).run)(self.p().raw(), delegate.raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Controls the maximum number of threads calling Run() concurrently, given
    /// the number of threads currently assigned to this job and executing Run().
    /// Run() is only invoked if the number of threads previously running Run() was
    /// less than the value returned. In general, this should return the latest
    /// number of incomplete work items (smallest unit of work) left to process,
    /// including items that are currently in progress. |worker_count| is the
    /// number of threads currently assigned to this job which some callers may
    /// need to determine their return value. Since get_max_concurrency() is a leaf
    /// function, it must not call back any JobHandle methods.
    #[inline(always)]
    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        ((*self.p().cast::<Ptr<JobTaskVtable>>()).get_max_concurrency)(self.p().raw(), worker_count)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobTaskVtable {
    pub destroy: unsafe fn(*mut JobTask),
    pub delete: unsafe fn(*mut JobTask),
    pub run: unsafe fn(*mut JobTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const JobTask, usize) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static JOB_TASK_VTABLE: rt::Const<(rt::VTable<JobTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JobTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| rt::pure_virtual(),
        get_max_concurrency: |p0, p1| rt::pure_virtual(),
    },
},));

/// Allows a thread to temporarily boost another thread's priority to match its
/// own priority. The priority is reset when the object is destroyed, which must
/// happens on the boosted thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedBoostablePriority {
    pub vptr: Ptr<rt::Table>,
}

#[cfg(not(feature = "libv8.so"))]
impl ScopedBoostablePriority {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ScopedBoostablePriorityVtable>>()).delete)(self.p().raw()) }

    /// Boosts the priority of the thread where this ScopedBoostablePriority was
    /// created. Can be called from any thread, but requires proper external
    /// synchronization with the constructor, destructor and any other call to
    /// BoostPriority/Reset(). If called multiple times, only the first call takes
    /// effect.
    #[inline(always)]
    pub unsafe fn boost_priority(&self) -> bool {
        ((*self.p().cast::<Ptr<ScopedBoostablePriorityVtable>>()).boost_priority)(self.p().raw())
    }

    /// Resets the priority of the thread where this ScopedBoostablePriority was
    /// created to its original priority.
    #[inline(always)]
    pub unsafe fn reset(&self) { ((*self.p().cast::<Ptr<ScopedBoostablePriorityVtable>>()).reset)(self.p().raw()) }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedBoostablePriorityVtable {
    pub destroy: unsafe fn(*mut ScopedBoostablePriority),
    pub delete: unsafe fn(*mut ScopedBoostablePriority),
    pub boost_priority: unsafe fn(*mut ScopedBoostablePriority) -> bool,
    pub reset: unsafe fn(*mut ScopedBoostablePriority),
}

// A "blocking call" refers to any call that causes the calling thread to wait
// off-CPU. It includes but is not limited to calls that wait on synchronous
// file I/O operations: read or write a file from disk, interact with a pipe or
// a socket, rename or delete a file, enumerate files in a directory, etc.
// Acquiring a low contention lock is not considered a blocking call.

/// BlockingType indicates the likelihood that a blocking call will actually
/// block.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BlockingType {
    /// The call might block (e.g. file I/O that might hit in memory cache).
    MayBlock,
    /// The call will definitely block (e.g. cache already checked and now pinging
    /// server synchronously).
    WillBlock,
}

impl BlockingType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::MayBlock as i32 || number > Self::WillBlock as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// This class is instantiated with create_blocking_scope() in every scope where a
/// blocking call is made and serves as a precise annotation of the scope that
/// may/will block. May be implemented by an embedder to adjust the thread count.
/// CPU usage should be minimal within that scope. ScopedBlockingCalls can be
/// nested.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedBlockingCall {
    pub vptr: Ptr<rt::Table>,
}

#[cfg(not(feature = "libv8.so"))]
impl ScopedBlockingCall {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ScopedBlockingCallVtable>>()).delete)(self.p().raw()) }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedBlockingCallVtable {
    pub destroy: unsafe fn(*mut ScopedBlockingCall),
    pub delete: unsafe fn(*mut ScopedBlockingCall),
}

/// The interface represents complex arguments to trace events.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertableToTraceFormat {
    pub vptr: Ptr<rt::Table>,
}

impl ConvertableToTraceFormat {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(CONVERTABLE_TO_TRACE_FORMAT_VTABLE)) } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ConvertableToTraceFormatVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    /// Append the class info to the provided |out| string. The appended
    /// data must be a valid JSON object. Strings must be properly quoted, and
    /// escaped. There is no processing applied to the content after it is
    /// appended.
    #[inline(always)]
    pub unsafe fn append_as_trace_format(&self, out: Ptr<string>) {
        ((*self.p().cast::<Ptr<ConvertableToTraceFormatVtable>>()).append_as_trace_format)(self.p().raw(), out.raw())
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertableToTraceFormatVtable {
    pub destroy: unsafe fn(*mut ConvertableToTraceFormat),
    pub delete: unsafe fn(*mut ConvertableToTraceFormat),
    pub append_as_trace_format: unsafe fn(*const ConvertableToTraceFormat, *mut string),
}

#[cfg(not(feature = "libv8.so"))]
pub static CONVERTABLE_TO_TRACE_FORMAT_VTABLE: rt::Const<(rt::VTable<ConvertableToTraceFormatVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConvertableToTraceFormatVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            append_as_trace_format: |p0, p1| rt::pure_virtual(),
        },
    },));

/// V8 Tracing controller.
///
/// Can be implemented by an embedder to record trace events from V8.
///
/// Will become obsolete in Perfetto build (v8_use_perfetto = true).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingController {
    pub vptr: Ptr<rt::Table>,
}

impl TracingController {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(TRACING_CONTROLLER_VTABLE)) } }
}

#[cfg(feature = "v8")]
rt::forward!(TracingController as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceStateObserver {
    pub vptr: Ptr<rt::Table>,
}

impl TraceStateObserver {
    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn on_trace_enabled(&self) {
        ((*self.p().cast::<Ptr<TraceStateObserverVtable>>()).on_trace_enabled)(self.p().raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn on_trace_disabled(&self) {
        ((*self.p().cast::<Ptr<TraceStateObserverVtable>>()).on_trace_disabled)(self.p().raw())
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceStateObserverVtable {
    pub destroy: unsafe fn(*mut TraceStateObserver),
    pub delete: unsafe fn(*mut TraceStateObserver),
    pub on_trace_enabled: unsafe fn(*mut TraceStateObserver),
    pub on_trace_disabled: unsafe fn(*mut TraceStateObserver),
}

impl TracingController {
    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TracingControllerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn dyn_get_category_group_enabled(&self, name: Ptr<i8>) -> Ptr<u8> {
        Ptr::new(((*self.p().cast::<Ptr<TracingControllerVtable>>()).get_category_group_enabled)(
            self.p().raw(),
            name.raw(),
        ))
    }

    // In Perfetto mode, trace events are written using Perfetto's Track Event
    // API directly without going through the embedder. However, it is still
    // possible to observe tracing being enabled and disabled.

    /// Called by TRACE_EVENT* macros, don't call this directly.
    /// The name parameter is a category group for example:
    /// TRACE_EVENT0("v8,parse", "V8.Parse")
    /// The pointer returned points to a value with zero or more of the bits
    /// defined in CategoryGroupEnabledFlags.
    #[inline]
    pub unsafe fn get_category_group_enabled(&self, name: Ptr<i8>) -> Ptr<u8> { GET_CATEGORY_GROUP_ENABLED_NO.p() }
}

pub static GET_CATEGORY_GROUP_ENABLED_NO: rt::Global<u8> = rt::Global::new(0);

impl TracingController {
    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn dyn_add_trace_event(
        &self,
        phase: i8,
        category_enabled_flag: Ptr<u8>,
        name: Ptr<i8>,
        scope: Ptr<i8>,
        id: usize,
        bind_id: usize,
        num_args: i32,
        arg_names: Ptr<Ptr<i8>>,
        arg_types: Ptr<u8>,
        arg_values: Ptr<usize>,
        arg_convertables: Ptr<unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>>,
        flags: u32,
    ) -> usize {
        ((*self.p().cast::<Ptr<TracingControllerVtable>>()).add_trace_event)(
            self.p().raw(),
            phase,
            category_enabled_flag.raw(),
            name.raw(),
            scope.raw(),
            id,
            bind_id,
            num_args,
            arg_names.raw(),
            arg_types.raw(),
            arg_values.raw(),
            arg_convertables.raw(),
            flags,
        )
    }

    /// Adds a trace event to the platform tracing system. These function calls are
    /// usually the result of a TRACE_* macro from trace-event-no-perfetto.h when
    /// tracing and the category of the particular trace are enabled. It is not
    /// advisable to call these functions on their own; they are really only meant
    /// to be used by the trace macros. The returned handle can be used by
    /// update_trace_event_duration to update the duration of COMPLETE events.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn add_trace_event(
        &self,
        phase: i8,
        category_enabled_flag: Ptr<u8>,
        name: Ptr<i8>,
        scope: Ptr<i8>,
        id: usize,
        bind_id: usize,
        num_args: i32,
        arg_names: Ptr<Ptr<i8>>,
        arg_types: Ptr<u8>,
        arg_values: Ptr<usize>,
        arg_convertables: Ptr<unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>>,
        flags: u32,
    ) -> usize {
        0
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn dyn_add_trace_event_with_timestamp(
        &self,
        phase: i8,
        category_enabled_flag: Ptr<u8>,
        name: Ptr<i8>,
        scope: Ptr<i8>,
        id: usize,
        bind_id: usize,
        num_args: i32,
        arg_names: Ptr<Ptr<i8>>,
        arg_types: Ptr<u8>,
        arg_values: Ptr<usize>,
        arg_convertables: Ptr<unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>>,
        flags: u32,
        timestamp: isize,
    ) -> usize {
        ((*self.p().cast::<Ptr<TracingControllerVtable>>()).add_trace_event_with_timestamp)(
            self.p().raw(),
            phase,
            category_enabled_flag.raw(),
            name.raw(),
            scope.raw(),
            id,
            bind_id,
            num_args,
            arg_names.raw(),
            arg_types.raw(),
            arg_values.raw(),
            arg_convertables.raw(),
            flags,
            timestamp,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn add_trace_event_with_timestamp(
        &self,
        phase: i8,
        category_enabled_flag: Ptr<u8>,
        name: Ptr<i8>,
        scope: Ptr<i8>,
        id: usize,
        bind_id: usize,
        num_args: i32,
        arg_names: Ptr<Ptr<i8>>,
        arg_types: Ptr<u8>,
        arg_values: Ptr<usize>,
        arg_convertables: Ptr<unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>>,
        flags: u32,
        timestamp: isize,
    ) -> usize {
        0
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn dyn_update_trace_event_duration(&self, category_enabled_flag: Ptr<u8>, name: Ptr<i8>, handle: usize) {
        ((*self.p().cast::<Ptr<TracingControllerVtable>>()).update_trace_event_duration)(
            self.p().raw(),
            category_enabled_flag.raw(),
            name.raw(),
            handle,
        )
    }

    /// Sets the duration field of a COMPLETE trace event. It must be called with
    /// the handle returned from add_trace_event().
    #[inline]
    pub unsafe fn update_trace_event_duration(&self, category_enabled_flag: Ptr<u8>, name: Ptr<i8>, handle: usize) {}
}

impl TraceStateObserver {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(TRACE_STATE_OBSERVER_VTABLE)) } }
}

#[cfg(not(feature = "libv8.so"))]
pub static TRACE_STATE_OBSERVER_VTABLE: rt::Const<(rt::VTable<TraceStateObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TraceStateObserverVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            on_trace_enabled: |p0| rt::pure_virtual(),
            on_trace_disabled: |p0| rt::pure_virtual(),
        },
    },));

impl TracingController {
    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn dyn_add_trace_state_observer(&self, p1: Ptr<TraceStateObserver>) {
        ((*self.p().cast::<Ptr<TracingControllerVtable>>()).add_trace_state_observer)(self.p().raw(), p1.raw())
    }

    /// Adds tracing state change observer.
    /// Does nothing in Perfetto SDK build (v8_use_perfetto = true).
    #[inline]
    pub unsafe fn add_trace_state_observer(&self, p1: Ptr<TraceStateObserver>) {}

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn dyn_remove_trace_state_observer(&self, p1: Ptr<TraceStateObserver>) {
        ((*self.p().cast::<Ptr<TracingControllerVtable>>()).remove_trace_state_observer)(self.p().raw(), p1.raw())
    }

    /// Removes tracing state change observer.
    /// Does nothing in Perfetto SDK build (v8_use_perfetto = true).
    #[inline]
    pub unsafe fn remove_trace_state_observer(&self, p1: Ptr<TraceStateObserver>) {}
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingControllerVtable {
    pub destroy: unsafe fn(*mut TracingController),
    pub delete: unsafe fn(*mut TracingController),
    pub get_category_group_enabled: unsafe fn(*mut TracingController, *const i8) -> *const u8,
    pub add_trace_event: unsafe fn(
        *mut TracingController,
        i8,
        *const u8,
        *const i8,
        *const i8,
        usize,
        usize,
        i32,
        *mut Ptr<i8>,
        *const u8,
        *const usize,
        *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        u32,
    ) -> usize,
    pub add_trace_event_with_timestamp: unsafe fn(
        *mut TracingController,
        i8,
        *const u8,
        *const i8,
        *const i8,
        usize,
        usize,
        i32,
        *mut Ptr<i8>,
        *const u8,
        *const usize,
        *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        u32,
        isize,
    ) -> usize,
    pub update_trace_event_duration: unsafe fn(*mut TracingController, *const u8, *const i8, usize),
    pub add_trace_state_observer: unsafe fn(*mut TracingController, *mut TraceStateObserver),
    pub remove_trace_state_observer: unsafe fn(*mut TracingController, *mut TraceStateObserver),
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub static TRACING_CONTROLLER_VTABLE: rt::Const<(rt::VTable<TracingControllerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TracingControllerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_category_group_enabled: |p0, p1| unsafe {
                (*p0).get_category_group_enabled(Ptr::new(p1)).raw() as *const u8
            },
            add_trace_event: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12| unsafe {
                (*p0).add_trace_event(
                    p1,
                    Ptr::new(p2),
                    Ptr::new(p3),
                    Ptr::new(p4),
                    p5,
                    p6,
                    p7,
                    Ptr::new(p8),
                    Ptr::new(p9),
                    Ptr::new(p10),
                    Ptr::new(p11),
                    p12,
                )
            },
            add_trace_event_with_timestamp: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13| unsafe {
                (*p0).add_trace_event_with_timestamp(
                    p1,
                    Ptr::new(p2),
                    Ptr::new(p3),
                    Ptr::new(p4),
                    p5,
                    p6,
                    p7,
                    Ptr::new(p8),
                    Ptr::new(p9),
                    Ptr::new(p10),
                    Ptr::new(p11),
                    p12,
                    p13,
                )
            },
            update_trace_event_duration: |p0, p1, p2, p3| unsafe {
                (*p0).update_trace_event_duration(Ptr::new(p1), Ptr::new(p2), p3)
            },
            add_trace_state_observer: |p0, p1| unsafe { (*p0).add_trace_state_observer(Ptr::new(p1)) },
            remove_trace_state_observer: |p0, p1| unsafe { (*p0).remove_trace_state_observer(Ptr::new(p1)) },
        },
    },));

/// Opaque type representing a handle to a shared memory region.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMemoryHandle {
    pub handle: i32,
}

impl SharedMemoryHandle {
    #[inline]
    pub unsafe fn from_platform_handle(handle: i32) -> Self { Self::new(handle) }

    #[inline]
    pub unsafe fn get_platform_handle(self) -> i32 { self.handle }

    #[inline]
    pub unsafe fn new(handle: i32) -> Self { Self { handle } }
}

/// A V8 memory page allocator.
///
/// Can be implemented by an embedder to manage large host OS allocations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocator {
    pub vptr: Ptr<rt::Table>,
}

impl PageAllocator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(PAGE_ALLOCATOR_VTABLE)) } }
}

/// Memory permissions.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PageAllocatorPermission {
    NoAccess,
    Read,
    ReadWrite,
    ReadWriteExecute,
    ReadExecute,
    /// Set this when reserving memory that will later require ReadWriteExecute
    /// permissions. The resulting behavior is platform-specific, currently
    /// this is used to set the MAP_JIT flag on Apple Silicon.
    /// TODO(jkummerow): Remove this when Wasm has a platform-independent
    /// w^x implementation.
    /// TODO(saelo): Remove this once all JIT pages are allocated through the
    /// VirtualAddressSpace API.
    NoAccessWillJitLater,
}

/// Optional hints for allocate_pages().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocatorAllocationHint {
    pub address: Ptr<rt::c_void>,
    pub may_grow: bool,
}

impl PageAllocatorAllocationHint {
    #[inline]
    pub unsafe fn new() -> Self { Self { address: Ptr::null(), may_grow: false } }

    #[inline]
    pub unsafe fn with_address(self, address: Ptr<rt::c_void>) -> Self { Self::with_address_(address, self.may_grow) }

    #[inline]
    pub unsafe fn with_may_grow(self) -> Self { Self::with_address_(self.address, true) }

    #[inline]
    pub unsafe fn may_grow(self) -> bool { self.may_grow }

    #[inline]
    pub unsafe fn address(self) -> Ptr<rt::c_void> { self.address }

    #[inline]
    pub unsafe fn with_address_(address: Ptr<rt::c_void>, may_grow: bool) -> Self { Self { address, may_grow } }
}

/// INTERNAL ONLY: This interface has not been stabilised and may change
/// without notice from one release to another without being deprecated first.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocatorSharedMemoryMapping {
    pub vptr: Ptr<rt::Table>,
}

impl PageAllocatorSharedMemoryMapping {
    /// Implementations are expected to free the shared memory mapping in the
    /// destructor.
    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocatorSharedMemoryMappingVtable {
    pub destroy: unsafe fn(*mut PageAllocatorSharedMemoryMapping),
    pub delete: unsafe fn(*mut PageAllocatorSharedMemoryMapping),
    pub get_memory: unsafe fn(*const PageAllocatorSharedMemoryMapping) -> *mut rt::c_void,
}

/// INTERNAL ONLY: This interface has not been stabilised and may change
/// without notice from one release to another without being deprecated first.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocatorSharedMemory {
    pub vptr: Ptr<rt::Table>,
}

impl PageAllocatorSharedMemory {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PageAllocatorSharedMemoryVtable>>()).delete)(self.p().raw()) }

    /// Implementations are expected to free the shared memory in the destructor.
    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocatorSharedMemoryVtable {
    pub destroy: unsafe fn(*mut PageAllocatorSharedMemory),
    pub delete: unsafe fn(*mut PageAllocatorSharedMemory),
    pub remap_to:
        unsafe fn(
            *const PageAllocatorSharedMemory,
            *mut rt::c_void,
        )
            -> unique_ptr<PageAllocatorSharedMemoryMapping, default_delete<PageAllocatorSharedMemoryMapping>>,
    pub get_memory: unsafe fn(*const PageAllocatorSharedMemory) -> *mut rt::c_void,
    pub get_size: unsafe fn(*const PageAllocatorSharedMemory) -> usize,
}

impl PageAllocator {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PageAllocatorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    /// Gets the page granularity for allocate_pages and free_pages. Addresses and
    /// lengths for those calls should be multiples of allocate_page_size().
    #[inline(always)]
    pub unsafe fn allocate_page_size(&self) -> usize {
        ((*self.p().cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(self.p().raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Gets the page granularity for set_permissions and release_pages. Addresses
    /// and lengths for those calls should be multiples of commit_page_size().
    #[inline(always)]
    pub unsafe fn commit_page_size(&self) -> usize {
        ((*self.p().cast::<Ptr<PageAllocatorVtable>>()).commit_page_size)(self.p().raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Sets the random seed so that get_random_mmap_addr() will generate repeatable
    /// sequences of random mmap addresses.
    #[inline(always)]
    pub unsafe fn set_random_mmap_seed(&self, seed: isize) {
        ((*self.p().cast::<Ptr<PageAllocatorVtable>>()).set_random_mmap_seed)(self.p().raw(), seed)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns a randomized address, suitable for memory allocation under ASLR.
    /// The address will be aligned to allocate_page_size.
    #[inline(always)]
    pub unsafe fn get_random_mmap_addr(&self) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<PageAllocatorVtable>>()).get_random_mmap_addr)(self.p().raw()))
    }
}

impl PageAllocatorPermission {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::NoAccessWillJitLater as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl PageAllocator {
    #[cfg(not(feature = "libv8.so"))]
    /// Allocates memory in range with the given alignment and permission.
    #[inline(always)]
    pub unsafe fn allocate_pages(
        &self,
        address: Ptr<rt::c_void>,
        length: usize,
        alignment: usize,
        permissions: PageAllocatorPermission,
    ) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<PageAllocatorVtable>>()).allocate_pages)(
            self.p().raw(),
            address.raw(),
            length,
            alignment,
            permissions as u32,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_allocate_pages(
        &self,
        length: usize,
        alignment: usize,
        permissions: PageAllocatorPermission,
        hint: PageAllocatorAllocationHint,
    ) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<PageAllocatorVtable>>()).allocate_pages_2)(
            self.p().raw(),
            length,
            alignment,
            permissions as u32,
            hint,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Allocates memory in range with the given alignment and permission. In
    /// addition to allocate_pages it allows to pass in allocation hints. The
    /// underlying implementation may not make use of hints.
    #[inline]
    pub unsafe fn allocate_pages_usize(
        &self,
        length: usize,
        alignment: usize,
        permissions: PageAllocatorPermission,
        hint: PageAllocatorAllocationHint,
    ) -> Ptr<rt::c_void> {
        self.allocate_pages(hint.address(), length, alignment, permissions)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_resize_allocation_at(
        &self,
        address: Ptr<rt::c_void>,
        old_length: usize,
        new_length: usize,
        permissions: PageAllocatorPermission,
    ) -> bool {
        ((*self.p().cast::<Ptr<PageAllocatorVtable>>()).resize_allocation_at)(
            self.p().raw(),
            address.raw(),
            old_length,
            new_length,
            permissions as u32,
        )
    }

    /// Resizes the previously allocated memory at the given address. Returns true
    /// if the allocation could be resized. Returns false if this operation is
    /// either not supported or the object could not be resized in-place.
    #[inline]
    pub unsafe fn resize_allocation_at(
        &self,
        address: Ptr<rt::c_void>,
        old_length: usize,
        new_length: usize,
        permissions: PageAllocatorPermission,
    ) -> bool {
        false
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Frees memory in a range that was allocated by a call to allocate_pages.
    #[inline(always)]
    pub unsafe fn free_pages(&self, address: Ptr<rt::c_void>, length: usize) -> bool {
        ((*self.p().cast::<Ptr<PageAllocatorVtable>>()).free_pages)(self.p().raw(), address.raw(), length)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Releases memory in a range that was allocated by a call to allocate_pages.
    #[inline(always)]
    pub unsafe fn release_pages(&self, address: Ptr<rt::c_void>, length: usize, new_length: usize) -> bool {
        ((*self.p().cast::<Ptr<PageAllocatorVtable>>()).release_pages)(
            self.p().raw(),
            address.raw(),
            length,
            new_length,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Sets permissions on pages in an allocated range.
    #[inline(always)]
    pub unsafe fn set_permissions(
        &self,
        address: Ptr<rt::c_void>,
        length: usize,
        permissions: PageAllocatorPermission,
    ) -> bool {
        ((*self.p().cast::<Ptr<PageAllocatorVtable>>()).set_permissions)(
            self.p().raw(),
            address.raw(),
            length,
            permissions as u32,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_recommit_pages(
        &self,
        address: Ptr<rt::c_void>,
        length: usize,
        permissions: PageAllocatorPermission,
    ) -> bool {
        ((*self.p().cast::<Ptr<PageAllocatorVtable>>()).recommit_pages)(
            self.p().raw(),
            address.raw(),
            length,
            permissions as u32,
        )
    }

    /// Recommits discarded pages in the given range with given permissions.
    /// Discarded pages must be recommitted with their original permissions
    /// before they are used again.
    #[inline]
    pub unsafe fn recommit_pages(
        &self,
        address: Ptr<rt::c_void>,
        length: usize,
        permissions: PageAllocatorPermission,
    ) -> bool {
        // TODO(v8:12797): make it pure once it's implemented on Chromium side.
        false
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_discard_system_pages(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        ((*self.p().cast::<Ptr<PageAllocatorVtable>>()).discard_system_pages)(self.p().raw(), address.raw(), size)
    }

    /// Frees memory in the given [address, address + size) range. address and size
    /// should be operating system page-aligned. The next write to this
    /// memory area brings the memory transparently back. This should be treated as
    /// a hint to the OS that the pages are no longer needed. It does not guarantee
    /// that the pages will be discarded immediately or at all.
    #[inline]
    pub unsafe fn discard_system_pages(&self, address: Ptr<rt::c_void>, size: usize) -> bool { true }

    #[cfg(not(feature = "libv8.so"))]
    /// Decommits any wired memory pages in the given range, allowing the OS to
    /// reclaim them, and marks the region as inacessible (NoAccess). The address
    /// range stays reserved and can be accessed again later by changing its
    /// permissions. However, in that case the memory content is guaranteed to be
    /// zero-initialized again. The memory must have been previously allocated by a
    /// call to allocate_pages. Returns true on success, false otherwise.
    #[inline(always)]
    pub unsafe fn decommit_pages(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        ((*self.p().cast::<Ptr<PageAllocatorVtable>>()).decommit_pages)(self.p().raw(), address.raw(), size)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_seal_pages(&self, address: Ptr<rt::c_void>, length: usize) -> bool {
        ((*self.p().cast::<Ptr<PageAllocatorVtable>>()).seal_pages)(self.p().raw(), address.raw(), length)
    }

    /// Block any modifications to the given mapping such as changing permissions
    /// or unmapping the pages on supported platforms.
    /// The address space reservation will exist until the process ends, but it's
    /// possible to release the memory using discard_system_pages. Note that this
    /// might require write permissions to the page as e.g. on Linux, mseal will
    /// block discarding sealed anonymous memory.
    #[inline]
    pub unsafe fn seal_pages(&self, address: Ptr<rt::c_void>, length: usize) -> bool {
        // TODO(360048056): make it pure once it's implemented on Chromium side.
        false
    }
}

impl PageAllocatorSharedMemoryMapping {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(PAGE_ALLOCATOR_SHARED_MEMORY_MAPPING_VTABLE)) } }
}

#[cfg(not(feature = "libv8.so"))]
pub static PAGE_ALLOCATOR_SHARED_MEMORY_MAPPING_VTABLE: rt::Const<(
    rt::VTable<PageAllocatorSharedMemoryMappingVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PageAllocatorSharedMemoryMappingVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_memory: |p0| rt::pure_virtual(),
    },
},));

impl PageAllocatorSharedMemory {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(PAGE_ALLOCATOR_SHARED_MEMORY_VTABLE)) } }
}

#[cfg(not(feature = "libv8.so"))]
pub static PAGE_ALLOCATOR_SHARED_MEMORY_VTABLE: rt::Const<(rt::VTable<PageAllocatorSharedMemoryVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PageAllocatorSharedMemoryVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            remap_to: |p0, p1| rt::pure_virtual(),
            get_memory: |p0| rt::pure_virtual(),
            get_size: |p0| rt::pure_virtual(),
        },
    },));

impl PageAllocator {
    /// INTERNAL ONLY: This interface has not been stabilised and may change
    /// without notice from one release to another without being deprecated first.
    ///
    /// Reserve pages at a fixed address returning whether the reservation is
    /// possible. The reserved memory is detached from the PageAllocator and so
    /// should not be freed by it. It's intended for use with
    /// SharedMemory::remap_to, where ~SharedMemoryMapping would free the memory.
    #[inline]
    pub unsafe fn reserve_for_shared_memory_mapping(&self, address: Ptr<rt::c_void>, size: usize) -> bool { false }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_allocate_shared_pages(
        &self,
        length: usize,
        original_address: Ptr<rt::c_void>,
    ) -> unique_ptr<PageAllocatorSharedMemory, default_delete<PageAllocatorSharedMemory>> {
        ((*self.p().cast::<Ptr<PageAllocatorVtable>>()).allocate_shared_pages)(
            self.p().raw(),
            length,
            original_address.raw(),
        )
    }

    /// INTERNAL ONLY: This interface has not been stabilised and may change
    /// without notice from one release to another without being deprecated first.
    ///
    /// Allocates shared memory pages. Not all PageAllocators need support this and
    /// so this method need not be overridden.
    /// Allocates a new read-only shared memory region of size |length| and copies
    /// the memory at |original_address| into it.
    #[inline]
    pub unsafe fn allocate_shared_pages(
        &self,
        length: usize,
        original_address: Ptr<rt::c_void>,
    ) -> unique_ptr<PageAllocatorSharedMemory, default_delete<PageAllocatorSharedMemory>> {
        unique_ptr::new()
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_can_allocate_shared_pages(&self) -> bool {
        ((*self.p().cast::<Ptr<PageAllocatorVtable>>()).can_allocate_shared_pages)(self.p().raw())
    }

    /// INTERNAL ONLY: This interface has not been stabilised and may change
    /// without notice from one release to another without being deprecated first.
    ///
    /// If not overridden and changed to return true, V8 will not attempt to call
    /// allocate_shared_pages or RemapSharedPages. If overridden, allocate_shared_pages
    /// and RemapSharedPages must also be overridden.
    #[inline]
    pub unsafe fn can_allocate_shared_pages(&self) -> bool { false }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocatorVtable {
    pub destroy: unsafe fn(*mut PageAllocator),
    pub delete: unsafe fn(*mut PageAllocator),
    pub allocate_page_size: unsafe fn(*mut PageAllocator) -> usize,
    pub commit_page_size: unsafe fn(*mut PageAllocator) -> usize,
    pub set_random_mmap_seed: unsafe fn(*mut PageAllocator, isize),
    pub get_random_mmap_addr: unsafe fn(*mut PageAllocator) -> *mut rt::c_void,
    pub allocate_pages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize, usize, u32) -> *mut rt::c_void,
    pub allocate_pages_2:
        unsafe fn(*mut PageAllocator, usize, usize, u32, PageAllocatorAllocationHint) -> *mut rt::c_void,
    pub resize_allocation_at: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize, usize, u32) -> bool,
    pub free_pages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub release_pages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize, usize) -> bool,
    pub set_permissions: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub recommit_pages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub discard_system_pages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub decommit_pages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub seal_pages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub reserve_for_shared_memory_mapping: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub allocate_shared_pages:
        unsafe fn(
            *mut PageAllocator,
            usize,
            *const rt::c_void,
        ) -> unique_ptr<PageAllocatorSharedMemory, default_delete<PageAllocatorSharedMemory>>,
    pub can_allocate_shared_pages: unsafe fn(*mut PageAllocator) -> bool,
}

#[cfg(not(feature = "libv8.so"))]
pub static PAGE_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<PageAllocatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PageAllocatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        allocate_page_size: |p0| rt::pure_virtual(),
        commit_page_size: |p0| rt::pure_virtual(),
        set_random_mmap_seed: |p0, p1| rt::pure_virtual(),
        get_random_mmap_addr: |p0| rt::pure_virtual(),
        allocate_pages: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        allocate_pages_2: |p0, p1, p2, p3, p4| unsafe {
            (*p0).allocate_pages_usize(p1, p2, PageAllocatorPermission::from_raw(p3), p4).raw()
        },
        resize_allocation_at: |p0, p1, p2, p3, p4| unsafe {
            (*p0).resize_allocation_at(Ptr::new(p1), p2, p3, PageAllocatorPermission::from_raw(p4))
        },
        free_pages: |p0, p1, p2| rt::pure_virtual(),
        release_pages: |p0, p1, p2, p3| rt::pure_virtual(),
        set_permissions: |p0, p1, p2, p3| rt::pure_virtual(),
        recommit_pages: |p0, p1, p2, p3| unsafe {
            (*p0).recommit_pages(Ptr::new(p1), p2, PageAllocatorPermission::from_raw(p3))
        },
        discard_system_pages: |p0, p1, p2| unsafe { (*p0).discard_system_pages(Ptr::new(p1), p2) },
        decommit_pages: |p0, p1, p2| rt::pure_virtual(),
        seal_pages: |p0, p1, p2| unsafe { (*p0).seal_pages(Ptr::new(p1), p2) },
        reserve_for_shared_memory_mapping: |p0, p1, p2| unsafe {
            (*p0).reserve_for_shared_memory_mapping(Ptr::new(p1), p2)
        },
        allocate_shared_pages: |p0, p1, p2| unsafe { (*p0).allocate_shared_pages(p1, Ptr::new(p2)) },
        can_allocate_shared_pages: |p0| unsafe { (*p0).can_allocate_shared_pages() },
    },
},));

/// An allocator interface for managing memory explicitly.
///
/// Implementations of this interface must be thread-safe as V8 will
/// invoke these methods concurrently from multiple threads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Allocator {
    pub vptr: Ptr<rt::Table>,
}

impl Allocator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(ALLOCATOR_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    /// Allocates zero-initialized memory.
    ///
    /// \param size The number of bytes to allocate.
    /// \returns Pointer to the allocated memory or nullptr on failure.
    #[inline(always)]
    pub unsafe fn allocate(&self, size: usize) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<AllocatorVtable>>()).allocate)(self.p().raw(), size))
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Allocates uninitialized memory.
    ///
    /// \param size The number of bytes to allocate.
    /// \returns Pointer to the allocated memory or nullptr on failure.
    #[inline(always)]
    pub unsafe fn allocate_uninitialized(&self, size: usize) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<AllocatorVtable>>()).allocate_uninitialized)(self.p().raw(), size))
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Allocates uninitialized memory.
    ///
    /// \param size The number of bytes to allocate.
    /// \returns Pointer to the allocated memory. Crashes on failure (e.g. OOM).
    /// This is intended for critical allocations where failure means the process
    /// cannot continue.
    #[inline(always)]
    pub unsafe fn allocate_uninitialized_or_crash(&self, size: usize) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<AllocatorVtable>>()).allocate_uninitialized_or_crash)(self.p().raw(), size))
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Frees memory that was acquired with one of the allocation methods.
    ///
    /// \param ptr Pointer to the memory to free. If ptr is nullptr, no operation
    /// is performed.
    #[inline(always)]
    pub unsafe fn free(&self, ptr: Ptr<rt::c_void>) {
        ((*self.p().cast::<Ptr<AllocatorVtable>>()).free)(self.p().raw(), ptr.raw())
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocatorVtable {
    pub destroy: unsafe fn(*mut Allocator),
    pub delete: unsafe fn(*mut Allocator),
    pub allocate: unsafe fn(*mut Allocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized: unsafe fn(*mut Allocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized_or_crash: unsafe fn(*mut Allocator, usize) -> *mut rt::c_void,
    pub free: unsafe fn(*mut Allocator, *mut rt::c_void),
}

#[cfg(not(feature = "libv8.so"))]
pub static ALLOCATOR_VTABLE: rt::Const<(rt::VTable<AllocatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AllocatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        allocate: |p0, p1| rt::pure_virtual(),
        allocate_uninitialized: |p0, p1| rt::pure_virtual(),
        allocate_uninitialized_or_crash: |p0, p1| rt::pure_virtual(),
        free: |p0, p1| rt::pure_virtual(),
    },
},));

/// An allocator that uses per-thread permissions to protect the memory.
///
/// The implementation is platform/hardware specific, e.g. using pkeys on x64.
///
/// INTERNAL ONLY: This interface has not been stabilised and may change
/// without notice from one release to another without being deprecated first.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolatedAllocator {
    pub vptr: Ptr<rt::Table>,
}

impl ThreadIsolatedAllocator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(THREAD_ISOLATED_ALLOCATOR_VTABLE)) } }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThreadIsolatedAllocatorType {
    Pkey,
}

impl ThreadIsolatedAllocator {
    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_pkey(&self) -> i32 {
        ((*self.p().cast::<Ptr<ThreadIsolatedAllocatorVtable>>()).pkey)(self.p().raw())
    }

    /// Return the pkey used to implement the thread isolation if Type == Pkey.
    #[inline]
    pub unsafe fn pkey(&self) -> i32 { -1 }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolatedAllocatorVtable {
    pub destroy: unsafe fn(*mut ThreadIsolatedAllocator),
    pub delete: unsafe fn(*mut ThreadIsolatedAllocator),
    pub allocate: unsafe fn(*mut ThreadIsolatedAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe fn(*mut ThreadIsolatedAllocator, *mut rt::c_void),
    pub type_: unsafe fn(*const ThreadIsolatedAllocator) -> i32,
    pub pkey: unsafe fn(*const ThreadIsolatedAllocator) -> i32,
}

#[cfg(not(feature = "libv8.so"))]
pub static THREAD_ISOLATED_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<ThreadIsolatedAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ThreadIsolatedAllocatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            allocate: |p0, p1| rt::pure_virtual(),
            free: |p0, p1| rt::pure_virtual(),
            type_: |p0| rt::pure_virtual(),
            pkey: |p0| unsafe { (*p0).pkey() },
        },
    },));

/// Possible permissions for memory pages.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PagePermissions {
    NoAccess = 0,
    Read = 1,
    Write = 2,
    Execute = 4,
    ReadWrite = 3,
    ReadExecute = 5,
    WriteExecute,
    ReadWriteExecute,
}

impl PagePermissions {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::NoAccess as i32 || number > Self::ReadWriteExecute as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[inline]
pub unsafe fn bitor(lhs: PagePermissions, rhs: PagePermissions) -> PagePermissions {
    PagePermissions::from_raw(lhs as i32 | rhs as i32)
}

#[inline]
pub unsafe fn bitand(lhs: PagePermissions, rhs: PagePermissions) -> PagePermissions {
    PagePermissions::from_raw(lhs as i32 & rhs as i32)
}

#[inline]
pub unsafe fn bitor_assign(lhs: Ptr<PagePermissions>, rhs: PagePermissions) -> Ptr<PagePermissions> {
    *lhs.m() = bitor(*lhs, rhs);
    lhs
}

/// Helper routine to determine whether one set of page permissions (the lhs) is
/// a subset of another one (the rhs).
#[inline]
pub unsafe fn is_subset(lhs: PagePermissions, rhs: PagePermissions) -> bool { bitand(lhs, rhs) == lhs }

/// Class to manage a virtual memory address space.
///
/// This class represents a contiguous region of virtual address space in which
/// sub-spaces and (private or shared) memory pages can be allocated, freed, and
/// modified. This interface is meant to eventually replace the PageAllocator
/// interface, and can be used as an alternative in the meantime.
///
/// This API is not yet stable and may change without notice!
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpace {
    pub vptr: Ptr<rt::Table>,
    pub page_size: usize,
    pub allocation_granularity: usize,
    pub base: usize,
    pub size: usize,
    pub max_page_permissions: PagePermissions,
}

impl VirtualAddressSpace {
    #[inline]
    pub unsafe fn new(
        page_size: usize,
        allocation_granularity: usize,
        base: usize,
        size: usize,
        max_page_permissions: PagePermissions,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(VIRTUAL_ADDRESS_SPACE_VTABLE)),
            page_size,
            allocation_granularity,
            base,
            size,
            max_page_permissions,
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<VirtualAddressSpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    /// The page size used inside this space. Guaranteed to be a power of two.
    /// Used as granularity for all page-related operations except for allocation,
    /// which use the allocation_granularity(), see below.
    ///
    /// \returns the page size in bytes.
    #[inline]
    pub unsafe fn page_size(&self) -> usize { self.page_size }

    /// The granularity of page allocations and, by extension, of subspace
    /// allocations. This is guaranteed to be a power of two and a multiple of the
    /// page_size(). In practice, this is equal to the page size on most OSes, but
    /// on Windows it is usually 64KB, while the page size is 4KB.
    ///
    /// \returns the allocation granularity in bytes.
    #[inline]
    pub unsafe fn allocation_granularity(&self) -> usize { self.allocation_granularity }

    /// The base address of the address space managed by this instance.
    ///
    /// \returns the base address of this address space.
    #[inline]
    pub unsafe fn base(&self) -> usize { self.base }

    /// The size of the address space managed by this instance.
    ///
    /// \returns the size of this address space in bytes.
    #[inline]
    pub unsafe fn size(&self) -> usize { self.size }

    /// The maximum page permissions that pages allocated inside this space can
    /// obtain.
    ///
    /// \returns the maximum page permissions.
    #[inline]
    pub unsafe fn max_page_permissions(&self) -> PagePermissions { self.max_page_permissions }

    #[cfg(not(feature = "libv8.so"))]
    /// Sets the random seed so that GetRandomPageAddress() will generate
    /// repeatable sequences of random addresses.
    ///
    /// \param The seed for the PRNG.
    #[inline(always)]
    pub unsafe fn set_random_seed(&self, seed: isize) {
        ((*self.p().cast::<Ptr<VirtualAddressSpaceVtable>>()).set_random_seed)(self.p().raw(), seed)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns a random address inside this address space, suitable for page
    /// allocations hints.
    ///
    /// \returns a random address aligned to allocation_granularity().
    #[inline(always)]
    pub unsafe fn random_page_address(&self) -> usize {
        ((*self.p().cast::<Ptr<VirtualAddressSpaceVtable>>()).random_page_address)(self.p().raw())
    }

    /// Allocates private memory pages with the given alignment and permissions.
    ///
    /// \param hint If nonzero, the allocation is attempted to be placed at the
    /// given address first. If that fails, the allocation is attempted to be
    /// placed elsewhere, possibly nearby, but that is not guaranteed. Specifying
    /// zero for the hint always causes this function to choose a random address.
    /// The hint, if specified, must be aligned to the specified alignment.
    ///
    /// \param size The size of the allocation in bytes. Must be a multiple of the
    /// allocation_granularity().
    ///
    /// \param alignment The alignment of the allocation in bytes. Must be a
    /// multiple of the allocation_granularity() and should be a power of two.
    ///
    /// \param permissions The page permissions of the newly allocated pages.
    ///
    /// \returns the start address of the allocated pages on success, zero on
    /// failure.
    pub const NO_HINT: usize = 0;

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn allocate_pages(
        &self,
        hint: usize,
        size: usize,
        alignment: usize,
        permissions: PagePermissions,
    ) -> usize {
        ((*self.p().cast::<Ptr<VirtualAddressSpaceVtable>>()).allocate_pages)(
            self.p().raw(),
            hint,
            size,
            alignment,
            permissions as i32,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Frees previously allocated pages.
    ///
    /// This function will terminate the process on failure as this implies a bug
    /// in the client. As such, there is no return value.
    ///
    /// \param address The start address of the pages to free. This address must
    /// have been obtained through a call to allocate_pages.
    ///
    /// \param size The size in bytes of the region to free. This must match the
    /// size passed to allocate_pages when the pages were allocated.
    #[inline(always)]
    pub unsafe fn free_pages(&self, address: usize, size: usize) {
        ((*self.p().cast::<Ptr<VirtualAddressSpaceVtable>>()).free_pages)(self.p().raw(), address, size)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Sets permissions of all allocated pages in the given range.
    ///
    /// This operation can fail due to OOM, in which case false is returned. If
    /// the operation fails for a reason other than OOM, this function will
    /// terminate the process as this implies a bug in the client.
    ///
    /// \param address The start address of the range. Must be aligned to
    /// page_size().
    ///
    /// \param size The size in bytes of the range. Must be a multiple
    /// of page_size().
    ///
    /// \param permissions The new permissions for the range.
    ///
    /// \returns true on success, false on OOM.
    #[inline(always)]
    pub unsafe fn set_page_permissions(&self, address: usize, size: usize, permissions: PagePermissions) -> bool {
        ((*self.p().cast::<Ptr<VirtualAddressSpaceVtable>>()).set_page_permissions)(
            self.p().raw(),
            address,
            size,
            permissions as i32,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Creates a guard region at the specified address.
    ///
    /// Guard regions are guaranteed to cause a fault when accessed and generally
    /// do not count towards any memory consumption limits. Further, allocating
    /// guard regions can usually not fail in subspaces if the region does not
    /// overlap with another region, subspace, or page allocation.
    ///
    /// \param address The start address of the guard region. Must be aligned to
    /// the allocation_granularity().
    ///
    /// \param size The size of the guard region in bytes. Must be a multiple of
    /// the allocation_granularity().
    ///
    /// \returns true on success, false otherwise.
    #[inline(always)]
    pub unsafe fn allocate_guard_region(&self, address: usize, size: usize) -> bool {
        ((*self.p().cast::<Ptr<VirtualAddressSpaceVtable>>()).allocate_guard_region)(self.p().raw(), address, size)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Frees an existing guard region.
    ///
    /// This function will terminate the process on failure as this implies a bug
    /// in the client. As such, there is no return value.
    ///
    /// \param address The start address of the guard region to free. This address
    /// must have previously been used as address parameter in a successful
    /// invocation of allocate_guard_region.
    ///
    /// \param size The size in bytes of the guard region to free. This must match
    /// the size passed to allocate_guard_region when the region was created.
    #[inline(always)]
    pub unsafe fn free_guard_region(&self, address: usize, size: usize) {
        ((*self.p().cast::<Ptr<VirtualAddressSpaceVtable>>()).free_guard_region)(self.p().raw(), address, size)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Allocates shared memory pages with the given permissions.
    ///
    /// \param hint Placement hint. See allocate_pages.
    ///
    /// \param size The size of the allocation in bytes. Must be a multiple of the
    /// allocation_granularity().
    ///
    /// \param permissions The page permissions of the newly allocated pages.
    ///
    /// \param handle A platform-specific handle to a shared memory object. See
    /// the SharedMemoryHandleFromX routines above for ways to obtain these.
    ///
    /// \param offset The offset in the shared memory object at which the mapping
    /// should start. Must be a multiple of the allocation_granularity().
    ///
    /// \returns the start address of the allocated pages on success, zero on
    /// failure.
    #[inline(always)]
    pub unsafe fn allocate_shared_pages(
        &self,
        hint: usize,
        size: usize,
        permissions: PagePermissions,
        handle: SharedMemoryHandle,
        offset: usize,
    ) -> usize {
        ((*self.p().cast::<Ptr<VirtualAddressSpaceVtable>>()).allocate_shared_pages)(
            self.p().raw(),
            hint,
            size,
            permissions as i32,
            rt::same_bytes(handle),
            offset,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Frees previously allocated shared pages.
    ///
    /// This function will terminate the process on failure as this implies a bug
    /// in the client. As such, there is no return value.
    ///
    /// \param address The start address of the pages to free. This address must
    /// have been obtained through a call to allocate_shared_pages.
    ///
    /// \param size The size in bytes of the region to free. This must match the
    /// size passed to allocate_shared_pages when the pages were allocated.
    #[inline(always)]
    pub unsafe fn free_shared_pages(&self, address: usize, size: usize) {
        ((*self.p().cast::<Ptr<VirtualAddressSpaceVtable>>()).free_shared_pages)(self.p().raw(), address, size)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// The memory protection key used by this space, if any.
    ///
    /// If this space uses a memory protection key, then all memory pages in it
    /// will have this key set. In that case, this API will return that key.
    ///
    /// \returns the memory protection key used by this space or std::nullopt.
    #[inline(always)]
    pub unsafe fn active_memory_protection_key(&self) -> optional_2<i32> {
        ((*self.p().cast::<Ptr<VirtualAddressSpaceVtable>>()).active_memory_protection_key)(self.p().raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Whether this instance can allocate subspaces or not.
    ///
    /// \returns true if subspaces can be allocated, false if not.
    #[inline(always)]
    pub unsafe fn can_allocate_subspaces(&self) -> bool {
        ((*self.p().cast::<Ptr<VirtualAddressSpaceVtable>>()).can_allocate_subspaces)(self.p().raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Allocate a subspace.
    ///
    /// The address space of a subspace stays reserved in the parent space for the
    /// lifetime of the subspace. As such, it is guaranteed that page allocations
    /// on the parent space cannot end up inside a subspace.
    ///
    /// \param hint Hints where the subspace should be allocated. See
    /// allocate_pages() for more details.
    ///
    /// \param size The size in bytes of the subspace. Must be a multiple of the
    /// allocation_granularity().
    ///
    /// \param alignment The alignment of the subspace in bytes. Must be a multiple
    /// of the allocation_granularity() and should be a power of two.
    ///
    /// \param max_page_permissions The maximum permissions that pages allocated in
    /// the subspace can obtain.
    ///
    /// \param key Optional memory protection key for the subspace. If used, the
    /// returned subspace will use this key for all its memory pages.
    ///
    /// \param handle Optional file descriptor for the subspace. If used, the
    /// returned subspace will use this file descriptor with 0 offset as the
    /// space's underlying file.
    ///
    /// \returns a new subspace or nullptr on failure.
    #[inline(always)]
    pub unsafe fn allocate_subspace(
        &self,
        hint: usize,
        size: usize,
        alignment: usize,
        max_page_permissions: PagePermissions,
        key: optional_2<i32>,
        handle: PlatformSharedMemoryHandle,
    ) -> unique_ptr<Self, default_delete<Self>> {
        ((*self.p().cast::<Ptr<VirtualAddressSpaceVtable>>()).allocate_subspace)(
            self.p().raw(),
            hint,
            size,
            alignment,
            max_page_permissions as i32,
            rt::same_bytes(key),
            rt::same_bytes(handle),
        )
    }

    //
    // TODO(v8) maybe refactor the methods below before stabilizing the API. For
    // example by combining them into some form of page operation method that
    // takes a command enum as parameter.

    #[cfg(not(feature = "libv8.so"))]
    /// Recommits discarded pages in the given range with given permissions.
    /// Discarded pages must be recommitted with their original permissions
    /// before they are used again.
    ///
    /// \param address The start address of the range. Must be aligned to
    /// page_size().
    ///
    /// \param size The size in bytes of the range. Must be a multiple
    /// of page_size().
    ///
    /// \param permissions The permissions for the range that the pages must have.
    ///
    /// \returns true on success, false otherwise.
    #[inline(always)]
    pub unsafe fn recommit_pages(&self, address: usize, size: usize, permissions: PagePermissions) -> bool {
        ((*self.p().cast::<Ptr<VirtualAddressSpaceVtable>>()).recommit_pages)(
            self.p().raw(),
            address,
            size,
            permissions as i32,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_discard_system_pages(&self, address: usize, size: usize) -> bool {
        ((*self.p().cast::<Ptr<VirtualAddressSpaceVtable>>()).discard_system_pages)(self.p().raw(), address, size)
    }

    /// Frees memory in the given [address, address + size) range. address and
    /// size should be aligned to the page_size(). The next write to this memory
    /// area brings the memory transparently back. This should be treated as a
    /// hint to the OS that the pages are no longer needed. It does not guarantee
    /// that the pages will be discarded immediately or at all.
    ///
    /// \returns true on success, false otherwise. Since this method is only a
    /// hint, a successful invocation does not imply that pages have been removed.
    #[inline]
    pub unsafe fn discard_system_pages(&self, address: usize, size: usize) -> bool { true }

    #[cfg(not(feature = "libv8.so"))]
    /// Decommits any wired memory pages in the given range, allowing the OS to
    /// reclaim them, and marks the region as inacessible (NoAccess). The address
    /// range stays reserved and can be accessed again later by changing its
    /// permissions. However, in that case the memory content is guaranteed to be
    /// zero-initialized again. The memory must have been previously allocated by a
    /// call to allocate_pages.
    ///
    /// \returns true on success, false otherwise.
    #[inline(always)]
    pub unsafe fn decommit_pages(&self, address: usize, size: usize) -> bool {
        ((*self.p().cast::<Ptr<VirtualAddressSpaceVtable>>()).decommit_pages)(self.p().raw(), address, size)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_set_name(&self, name: Ptr<string>) -> bool {
        ((*self.p().cast::<Ptr<VirtualAddressSpaceVtable>>()).set_name)(self.p().raw(), name.raw())
    }

    /// Sets a name for the address space.
    ///
    /// This is mostly useful for debugging tools. If supported by the system, the
    /// name will for example show up in /proc/$pid/maps next to the virtual
    /// address reservation:
    ///
    ///    2ae700000000-2ae700010000 r--p 00000000 00:00 0  [anon:foo-bar]
    ///
    /// \param name The name of the address space. The name must only contain
    /// alphanumeric characters or dashes.
    ///
    /// \returns true on success, false otherwise.
    #[inline]
    pub unsafe fn set_name(&self, name: Ptr<string>) -> bool { false }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceVtable {
    pub destroy: unsafe fn(*mut VirtualAddressSpace),
    pub delete: unsafe fn(*mut VirtualAddressSpace),
    pub set_random_seed: unsafe fn(*mut VirtualAddressSpace, isize),
    pub random_page_address: unsafe fn(*mut VirtualAddressSpace) -> usize,
    pub allocate_pages: unsafe fn(*mut VirtualAddressSpace, usize, usize, usize, i32) -> usize,
    pub free_pages: unsafe fn(*mut VirtualAddressSpace, usize, usize),
    pub set_page_permissions: unsafe fn(*mut VirtualAddressSpace, usize, usize, i32) -> bool,
    pub allocate_guard_region: unsafe fn(*mut VirtualAddressSpace, usize, usize) -> bool,
    pub free_guard_region: unsafe fn(*mut VirtualAddressSpace, usize, usize),
    pub allocate_shared_pages: unsafe fn(*mut VirtualAddressSpace, usize, usize, i32, u32, usize) -> usize,
    pub free_shared_pages: unsafe fn(*mut VirtualAddressSpace, usize, usize),
    pub active_memory_protection_key: unsafe fn(*mut VirtualAddressSpace) -> optional_2<i32>,
    pub can_allocate_subspaces: unsafe fn(*mut VirtualAddressSpace) -> bool,
    pub allocate_subspace: unsafe fn(
        *mut VirtualAddressSpace,
        usize,
        usize,
        usize,
        i32,
        usize,
        usize,
    ) -> unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>>,
    pub recommit_pages: unsafe fn(*mut VirtualAddressSpace, usize, usize, i32) -> bool,
    pub discard_system_pages: unsafe fn(*mut VirtualAddressSpace, usize, usize) -> bool,
    pub decommit_pages: unsafe fn(*mut VirtualAddressSpace, usize, usize) -> bool,
    pub set_name: unsafe fn(*mut VirtualAddressSpace, *const string) -> bool,
}

#[cfg(not(feature = "libv8.so"))]
pub static VIRTUAL_ADDRESS_SPACE_VTABLE: rt::Const<(rt::VTable<VirtualAddressSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: VirtualAddressSpaceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_random_seed: |p0, p1| rt::pure_virtual(),
            random_page_address: |p0| rt::pure_virtual(),
            allocate_pages: |p0, p1, p2, p3, p4| rt::pure_virtual(),
            free_pages: |p0, p1, p2| rt::pure_virtual(),
            set_page_permissions: |p0, p1, p2, p3| rt::pure_virtual(),
            allocate_guard_region: |p0, p1, p2| rt::pure_virtual(),
            free_guard_region: |p0, p1, p2| rt::pure_virtual(),
            allocate_shared_pages: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
            free_shared_pages: |p0, p1, p2| rt::pure_virtual(),
            active_memory_protection_key: |p0| rt::pure_virtual(),
            can_allocate_subspaces: |p0| rt::pure_virtual(),
            allocate_subspace: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
            recommit_pages: |p0, p1, p2, p3| rt::pure_virtual(),
            discard_system_pages: |p0, p1, p2| unsafe { (*p0).discard_system_pages(p1, p2) },
            decommit_pages: |p0, p1, p2| rt::pure_virtual(),
            set_name: |p0, p1| unsafe { (*p0).set_name(Ptr::new(p1)) },
        },
    },));

/// Observer used by V8 to notify the embedder about entering/leaving sections
/// with high throughput of malloc/free operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HighAllocationThroughputObserver {
    pub vptr: Ptr<rt::Table>,
}

impl HighAllocationThroughputObserver {
    #[inline]
    pub unsafe fn enter_section(&self) {}

    #[inline]
    pub unsafe fn leave_section(&self) {}
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HighAllocationThroughputObserverVtable {
    pub enter_section: unsafe fn(*mut HighAllocationThroughputObserver),
    pub leave_section: unsafe fn(*mut HighAllocationThroughputObserver),
}

#[cfg(not(feature = "libv8.so"))]
pub static HIGH_ALLOCATION_THROUGHPUT_OBSERVER_VTABLE: rt::Const<
    (rt::VTable<HighAllocationThroughputObserverVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HighAllocationThroughputObserverVtable {
        enter_section: |p0| unsafe { (*p0).enter_section() },
        leave_section: |p0| unsafe { (*p0).leave_section() },
    },
},));

/// V8 Platform abstraction layer.
///
/// The embedder has to provide an implementation of this interface before
/// initializing the rest of V8.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Platform {
    pub vptr: Ptr<rt::Table>,
}

impl Platform {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(PLATFORM_VTABLE)) } }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PlatformVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn dyn_get_page_allocator(&self) -> Ptr<PageAllocator> {
        Ptr::new(((*self.p().cast::<Ptr<PlatformVtable>>()).get_page_allocator)(self.p().raw()))
    }

    /// Allows the embedder to manage memory page allocations.
    /// Returning nullptr will cause V8 to use the default page allocator.
    #[inline]
    pub unsafe fn get_page_allocator(&self) -> Ptr<PageAllocator> { Ptr::null() }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn dyn_get_thread_isolated_allocator(&self) -> Ptr<ThreadIsolatedAllocator> {
        Ptr::new(((*self.p().cast::<Ptr<PlatformVtable>>()).get_thread_isolated_allocator)(self.p().raw()))
    }

    /// Allows the embedder to provide an allocator that uses per-thread memory
    /// permissions to protect allocations.
    /// Returning nullptr will cause V8 to disable protections that rely on this
    /// feature.
    #[inline]
    pub unsafe fn get_thread_isolated_allocator(&self) -> Ptr<ThreadIsolatedAllocator> { Ptr::null() }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn dyn_get_zero_segment_size(&self) -> usize {
        ((*self.p().cast::<Ptr<PlatformVtable>>()).get_zero_segment_size)(self.p().raw())
    }

    /// Returns the size of the zero segment of the process. The segment starts at
    /// address 0x0 and extends up to the returned size. Permissions of the segment
    /// may only be read-only, or no access. The permissions must never change and
    /// the segment must never be reused.
    ///
    /// This API is experimental and may change significantly.
    #[inline]
    pub unsafe fn get_zero_segment_size(&self) -> usize { 0 }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn dyn_on_critical_memory_pressure(&self) {
        ((*self.p().cast::<Ptr<PlatformVtable>>()).on_critical_memory_pressure)(self.p().raw())
    }

    /// Enables the embedder to respond in cases where V8 can't allocate large
    /// blocks of memory. V8 retries the failed allocation once after calling this
    /// method. On success, execution continues; otherwise V8 exits with a fatal
    /// error.
    /// Embedder overrides of this function must NOT call back into V8.
    #[inline]
    pub unsafe fn on_critical_memory_pressure(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    /// Gets the max number of worker threads that may be used to execute
    /// concurrent work scheduled for any single TaskPriority by
    /// Call(BlockingTask)OnWorkerThread() or post_job(). This can be used to
    /// estimate the number of tasks a work package should be split into. A return
    /// value of 0 means that there are no worker threads available. Note that a
    /// value of 0 won't prohibit V8 from posting tasks using |call_on_worker_thread|.
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn number_of_worker_threads(&self) -> i32 {
        ((*self.p().cast::<Ptr<PlatformVtable>>()).number_of_worker_threads)(self.p().raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns a TaskRunner which can be used to post a task on the foreground.
    /// The TaskRunner's non_nestable_tasks_enabled() must be true. This function
    /// should only be called from a foreground thread.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn get_foreground_task_runner(&self, isolate: Ptr<Isolate>) -> shared_ptr<TaskRunner> {
        self.get_foreground_task_runner_with_priority(isolate, TaskPriority::UserBlocking)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns a TaskRunner with a specific |priority| which can be used to post a
    /// task on the foreground thread. The TaskRunner's non_nestable_tasks_enabled()
    /// must be true. This function should only be called from a foreground thread.
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn get_foreground_task_runner_with_priority(
        &self,
        isolate: Ptr<Isolate>,
        priority: TaskPriority,
    ) -> shared_ptr<TaskRunner> {
        ((*self.p().cast::<Ptr<PlatformVtable>>()).get_foreground_task_runner)(
            self.p().raw(),
            isolate.raw(),
            priority as u8,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Schedules a task to be invoked on a worker thread.
    /// Embedders should override post_task_on_worker_thread_impl() instead of
    /// post_task_on_worker_thread().
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn post_task_on_worker_thread(
        &self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: SourceLocation,
    ) {
        let _task = rt::guard(task.p());
        self.post_task_on_worker_thread_impl(priority, unique_ptr::new_move(task.p()), location.p());
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Schedules a task to be invoked on a worker thread after |delay_in_seconds|
    /// expires.
    /// Embedders should override post_delayed_task_on_worker_thread_impl() instead of
    /// post_delayed_task_on_worker_thread().
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn post_delayed_task_on_worker_thread(
        &self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: SourceLocation,
    ) {
        let _task = rt::guard(task.p());
        self.post_delayed_task_on_worker_thread_impl(
            priority,
            unique_ptr::new_move(task.p()),
            delay_in_seconds,
            location.p(),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn dyn_idle_tasks_enabled(&self, isolate: Ptr<Isolate>) -> bool {
        ((*self.p().cast::<Ptr<PlatformVtable>>()).idle_tasks_enabled)(self.p().raw(), isolate.raw())
    }

    /// Returns true if idle tasks are enabled for the given |isolate|.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn idle_tasks_enabled(&self, isolate: Ptr<Isolate>) -> bool { false }

    #[cfg(not(feature = "libv8.so"))]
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
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn post_job(
        &self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
        location: SourceLocation,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(job_task.p());
        let mut handle = self.create_job(priority, unique_ptr::new_move(job_task.p()), location);
        let _handle = rt::guard(handle.p());
        handle.notify_concurrency_increase();
        core::mem::forget(_handle);
        handle
    }

    #[cfg(not(feature = "libv8.so"))]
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
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn create_job(
        &self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
        location: SourceLocation,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(job_task.p());
        self.create_job_impl(priority, unique_ptr::new_move(job_task.p()), location.p())
    }

    /// Instantiates a ScopedBoostablePriority to boost a thread's priority.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn create_boostable_priority_scope(
        &self,
    ) -> unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>> {
        unique_ptr::from_ptrrtcvoid(Ptr::null())
    }

    /// Instantiates a ScopedBlockingCall to annotate a scope that may/will block.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn create_blocking_scope(
        &self,
        blocking_type: BlockingType,
    ) -> unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>> {
        unique_ptr::from_ptrrtcvoid(Ptr::null())
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Monotonically increasing time in seconds from an arbitrary fixed point in
    /// the past. This function is expected to return at least
    /// millisecond-precision values. For this reason,
    /// it is recommended that the fixed point be no further in the past than
    /// the epoch.
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn monotonically_increasing_time(&self) -> f64 {
        ((*self.p().cast::<Ptr<PlatformVtable>>()).monotonically_increasing_time)(self.p().raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Current wall-clock time in milliseconds since epoch. Use
    /// CurrentClockTimeMillisHighResolution() when higher precision is
    /// required.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn current_clock_time_milliseconds(&self) -> isize {
        rt::f64_to_isize(rt::math::floor(self.current_clock_time_millis()))
    }

    #[cfg(not(feature = "libv8.so"))]
    /// This function is deprecated and will be deleted. Use either
    /// current_clock_time_milliseconds() or
    /// current_clock_time_milliseconds_high_resolution().
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn current_clock_time_millis(&self) -> f64 {
        ((*self.p().cast::<Ptr<PlatformVtable>>()).current_clock_time_millis)(self.p().raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Same as current_clock_time_milliseconds(), but with more precision.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn current_clock_time_milliseconds_high_resolution(&self) -> f64 { self.current_clock_time_millis() }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn dyn_get_stack_trace_printer(&self) -> Option<unsafe fn()> {
        ((*self.p().cast::<Ptr<PlatformVtable>>()).get_stack_trace_printer)(self.p().raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns a function pointer that print a stack trace of the current stack
    /// on invocation. Disables printing of the stack trace if nullptr.
    #[inline]
    pub unsafe fn get_stack_trace_printer(&self) -> Option<unsafe fn()> { None }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns an instance of a v8::TracingController. This must be non-nullptr.
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn get_tracing_controller(&self) -> Ptr<TracingController> {
        Ptr::new(((*self.p().cast::<Ptr<PlatformVtable>>()).get_tracing_controller)(self.p().raw()))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn dyn_dump_without_crashing(&self) {
        ((*self.p().cast::<Ptr<PlatformVtable>>()).dump_without_crashing)(self.p().raw())
    }

    /// Tells the embedder to generate and upload a crashdump during an unexpected
    /// but non-critical scenario.
    #[inline]
    pub unsafe fn dump_without_crashing(&self) {}

    /// Allows the embedder to observe sections with high throughput allocation
    /// operations.
    #[inline]
    pub unsafe fn get_high_allocation_throughput_observer(&self) -> Ptr<HighAllocationThroughputObserver> {
        DEFAULT_OBSERVER.p()
    }
}

pub static DEFAULT_OBSERVER: rt::Global<HighAllocationThroughputObserver> =
    rt::Global::new(HighAllocationThroughputObserver {
        vptr: Ptr::new(rt::table!(HIGH_ALLOCATION_THROUGHPUT_OBSERVER_VTABLE)),
    });

#[cfg(not(feature = "libv8.so"))]
impl Platform {
    /// Creates and returns a JobHandle associated with a Job.
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn create_job_impl(
        &self,
        priority: TaskPriority,
        job_task: unique_ptr<JobTask, default_delete<JobTask>>,
        location: Ptr<SourceLocation>,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        ((*self.p().cast::<Ptr<PlatformVtable>>()).create_job_impl)(
            self.p().raw(),
            priority as u8,
            rt::same_bytes(job_task),
            location.raw(),
        )
    }

    /// Schedules a task with |priority| to be invoked on a worker thread.
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn post_task_on_worker_thread_impl(
        &self,
        priority: TaskPriority,
        task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        ((*self.p().cast::<Ptr<PlatformVtable>>()).post_task_on_worker_thread_impl)(
            self.p().raw(),
            priority as u8,
            rt::same_bytes(task),
            location.raw(),
        )
    }

    /// Schedules a task with |priority| to be invoked on a worker thread after
    /// |delay_in_seconds| expires.
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn post_delayed_task_on_worker_thread_impl(
        &self,
        priority: TaskPriority,
        task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        ((*self.p().cast::<Ptr<PlatformVtable>>()).post_delayed_task_on_worker_thread_impl)(
            self.p().raw(),
            priority as u8,
            rt::same_bytes(task),
            delay_in_seconds,
            location.raw(),
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformVtable {
    pub destroy: unsafe fn(*mut Platform),
    pub delete: unsafe fn(*mut Platform),
    pub get_page_allocator: unsafe fn(*mut Platform) -> *mut PageAllocator,
    pub get_thread_isolated_allocator: unsafe fn(*mut Platform) -> *mut ThreadIsolatedAllocator,
    pub get_zero_segment_size: unsafe fn(*mut Platform) -> usize,
    pub on_critical_memory_pressure: unsafe fn(*mut Platform),
    pub number_of_worker_threads: unsafe fn(*mut Platform) -> i32,
    pub get_foreground_task_runner: unsafe fn(*mut Platform, *mut Isolate, u8) -> shared_ptr<TaskRunner>,
    pub idle_tasks_enabled: unsafe fn(*mut Platform, *mut Isolate) -> bool,
    pub create_boostable_priority_scope:
        unsafe fn(*mut Platform) -> unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>,
    pub create_blocking_scope:
        unsafe fn(*mut Platform, i32) -> unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>>,
    pub monotonically_increasing_time: unsafe fn(*mut Platform) -> f64,
    pub current_clock_time_milliseconds: unsafe fn(*mut Platform) -> isize,
    pub current_clock_time_millis: unsafe fn(*mut Platform) -> f64,
    pub current_clock_time_milliseconds_high_resolution: unsafe fn(*mut Platform) -> f64,
    pub get_stack_trace_printer: unsafe fn(*mut Platform) -> Option<unsafe fn()>,
    pub get_tracing_controller: unsafe fn(*mut Platform) -> *mut TracingController,
    pub dump_without_crashing: unsafe fn(*mut Platform),
    pub get_high_allocation_throughput_observer: unsafe fn(*mut Platform) -> *mut HighAllocationThroughputObserver,
    pub create_job_impl:
        unsafe fn(*mut Platform, u8, usize, *const SourceLocation) -> unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub post_task_on_worker_thread_impl: unsafe fn(*mut Platform, u8, usize, *const SourceLocation),
    pub post_delayed_task_on_worker_thread_impl: unsafe fn(*mut Platform, u8, usize, f64, *const SourceLocation),
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub static PLATFORM_VTABLE: rt::Const<(rt::VTable<PlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PlatformVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_page_allocator: |p0| unsafe {
            let p_ = (*p0).get_page_allocator();
            p_.raw()
        },
        get_thread_isolated_allocator: |p0| unsafe {
            let p_ = (*p0).get_thread_isolated_allocator();
            p_.raw()
        },
        get_zero_segment_size: |p0| unsafe { (*p0).get_zero_segment_size() },
        on_critical_memory_pressure: |p0| unsafe { (*p0).on_critical_memory_pressure() },
        number_of_worker_threads: |p0| rt::pure_virtual(),
        get_foreground_task_runner: |p0, p1, p2| rt::pure_virtual(),
        idle_tasks_enabled: |p0, p1| unsafe { (*p0).idle_tasks_enabled(Ptr::new(p1)) },
        create_boostable_priority_scope: |p0| unsafe { (*p0).create_boostable_priority_scope() },
        create_blocking_scope: |p0, p1| unsafe { (*p0).create_blocking_scope(BlockingType::from_raw(p1)) },
        monotonically_increasing_time: |p0| rt::pure_virtual(),
        current_clock_time_milliseconds: |p0| unsafe { (*p0).current_clock_time_milliseconds() },
        current_clock_time_millis: |p0| rt::pure_virtual(),
        current_clock_time_milliseconds_high_resolution: |p0| unsafe {
            (*p0).current_clock_time_milliseconds_high_resolution()
        },
        get_stack_trace_printer: |p0| unsafe { (*p0).get_stack_trace_printer() },
        get_tracing_controller: |p0| rt::pure_virtual(),
        dump_without_crashing: |p0| unsafe { (*p0).dump_without_crashing() },
        get_high_allocation_throughput_observer: |p0| unsafe {
            let p_ = (*p0).get_high_allocation_throughput_observer();
            p_.raw()
        },
        create_job_impl: |p0, p1, p2, p3| rt::pure_virtual(),
        post_task_on_worker_thread_impl: |p0, p1, p2, p3| rt::pure_virtual(),
        post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| rt::pure_virtual(),
    },
},));

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_platform.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
