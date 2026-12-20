// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-platform.h

use crate::imports::abort;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, __Cr_unique_ptr_SharedMemoryMapping_ef776, __Cr_unique_ptr_SharedMemory_2ba76,
    __Cr_unique_ptr_Task_abff1, unique_ptr_ConvertableToTraceFormat, unique_ptr_IdleTask, unique_ptr_JobHandle,
    unique_ptr_ScopedBlockingCall, unique_ptr_ScopedBoostablePriority, unique_ptr_VirtualAddressSpace,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::string::string;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::include::v8_source_location::SourceLocation;

/// Valid priorities supported by the task scheduling infrastructure.
pub type TaskPriority = u8;
pub mod task_priority {
    /// *
    /// Best effort tasks are not critical for performance of the application. The
    /// platform implementation should preempt such tasks if higher priority tasks
    /// arrive.
    pub const kBestEffort: u8 = 0;
    /// *
    /// User visible tasks are long running background tasks that will
    /// improve performance and memory usage of the application upon completion.
    /// Example: background compilation and garbage collection.
    pub const kUserVisible: u8 = 1;
    /// *
    /// User blocking tasks are highest priority tasks that block the execution
    /// thread (e.g. major garbage collection). They must be finished as soon as
    /// possible.
    pub const kUserBlocking: u8 = 2;
    pub const kMaxPriority: u8 = kUserBlocking;
}

/// *
/// A Task represents a unit of work.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Task_vtable {
    pub destroy: unsafe fn(*mut Task),
    pub delete: unsafe fn(*mut Task),
    pub Run: unsafe fn(*mut Task),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Task {
    pub vptr: *const rt::Table,
}

pub static Task_VTABLE: rt::Const<(rt::VTable<Task_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Task_vtable {
        destroy: Task::dtor,
        delete: |p0| unsafe {
            Task::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0| rt::pure_virtual(),
    },
},));

impl Task {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const Task_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// *
/// An IdleTask represents a unit of work to be performed in idle time.
/// The Run method is invoked with an argument that specifies the deadline in
/// seconds returned by MonotonicallyIncreasingTime().
/// The idle task is expected to complete by this deadline.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdleTask_vtable {
    pub destroy: unsafe fn(*mut IdleTask),
    pub delete: unsafe fn(*mut IdleTask),
    pub Run: unsafe fn(*mut IdleTask, f64),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdleTask {
    pub vptr: *const rt::Table,
}

pub static IdleTask_VTABLE: rt::Const<(rt::VTable<IdleTask_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IdleTask_vtable {
        destroy: IdleTask::dtor,
        delete: |p0| unsafe {
            IdleTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0, p1| rt::pure_virtual(),
    },
},));

impl IdleTask {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const IdleTask_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// *
/// A TaskRunner allows scheduling of tasks. The TaskRunner may still be used to
/// post tasks after the isolate gets destructed, but these tasks may not get
/// executed anymore. All tasks posted to a given TaskRunner will be invoked in
/// sequence. Tasks can be posted from any thread.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskRunner_vtable {
    pub IdleTasksEnabled: unsafe fn(*mut TaskRunner) -> bool,
    pub NonNestableTasksEnabled: unsafe fn(*const TaskRunner) -> bool,
    pub NonNestableDelayedTasksEnabled: unsafe fn(*const TaskRunner) -> bool,
    pub destroy: unsafe fn(*mut TaskRunner),
    pub delete: unsafe fn(*mut TaskRunner),
    pub PostTaskImpl: unsafe fn(*mut TaskRunner, usize, *const SourceLocation),
    pub PostNonNestableTaskImpl: unsafe fn(*mut TaskRunner, usize, *const SourceLocation),
    pub PostDelayedTaskImpl: unsafe fn(*mut TaskRunner, usize, f64, *const SourceLocation),
    pub PostNonNestableDelayedTaskImpl: unsafe fn(*mut TaskRunner, usize, f64, *const SourceLocation),
    pub PostIdleTaskImpl: unsafe fn(*mut TaskRunner, usize, *const SourceLocation),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskRunner {
    pub vptr: *const rt::Table,
}

#[cfg(feature = "v8")]
pub static TaskRunner_VTABLE: rt::Const<(rt::VTable<TaskRunner_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TaskRunner_vtable {
        IdleTasksEnabled: |p0| rt::pure_virtual(),
        NonNestableTasksEnabled: TaskRunner::NonNestableTasksEnabled,
        NonNestableDelayedTasksEnabled: TaskRunner::NonNestableDelayedTasksEnabled,
        destroy: TaskRunner::dtor,
        delete: |p0| unsafe {
            TaskRunner::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        PostTaskImpl: |p0, p1, p2| rt::pure_virtual(),
        PostNonNestableTaskImpl: |p0, p1, p2| unsafe {
            TaskRunner::PostNonNestableTaskImpl(p0, rt::same_bytes(p1), p2)
        },
        PostDelayedTaskImpl: |p0, p1, p2, p3| rt::pure_virtual(),
        PostNonNestableDelayedTaskImpl: |p0, p1, p2, p3| unsafe {
            TaskRunner::PostNonNestableDelayedTaskImpl(p0, rt::same_bytes(p1), p2, p3)
        },
        PostIdleTaskImpl: |p0, p1, p2| unsafe { TaskRunner::PostIdleTaskImpl(p0, rt::same_bytes(p1), p2) },
    },
},));

impl TaskRunner {
    /// *
    /// Schedules a task to be invoked by this TaskRunner. The TaskRunner
    /// implementation takes ownership of |task|.
    ///
    /// Embedders should override PostTaskImpl instead of this.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn PostTask(this: *mut Self, mut task: __Cr_unique_ptr_Task_abff1, location: SourceLocation) {
        let _task = rt::guard(&raw mut task);
        ((**(this as *const *const TaskRunner_vtable)).PostTaskImpl)(
            this,
            rt::same_bytes(__Cr_unique_ptr_Task_abff1::new(&raw mut task)),
            &raw const location,
        );
    }

    /// *
    /// Schedules a task to be invoked by this TaskRunner. The TaskRunner
    /// implementation takes ownership of |task|. The |task| cannot be nested
    /// within other task executions.
    ///
    /// Tasks which shouldn't be interleaved with JS execution must be posted with
    /// |PostNonNestableTask| or |PostNonNestableDelayedTask|. This is because the
    /// embedder may process tasks in a callback which is called during JS
    /// execution.
    ///
    /// In particular, tasks which execute JS must be non-nestable, since JS
    /// execution is not allowed to nest.
    ///
    /// Requires that |TaskRunner::NonNestableTasksEnabled()| is true.
    ///
    /// Embedders should override PostNonNestableTaskImpl instead of this.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn PostNonNestableTask(this: *mut Self, mut task: __Cr_unique_ptr_Task_abff1, location: SourceLocation) {
        let _task = rt::guard(&raw mut task);
        ((**(this as *const *const TaskRunner_vtable)).PostNonNestableTaskImpl)(
            this,
            rt::same_bytes(__Cr_unique_ptr_Task_abff1::new(&raw mut task)),
            &raw const location,
        );
    }

    /// *
    /// Schedules a task to be invoked by this TaskRunner. The task is scheduled
    /// after the given number of seconds |delay_in_seconds|. The TaskRunner
    /// implementation takes ownership of |task|.
    ///
    /// Embedders should override PostDelayedTaskImpl instead of this.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn PostDelayedTask(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        ((**(this as *const *const TaskRunner_vtable)).PostDelayedTaskImpl)(
            this,
            rt::same_bytes(__Cr_unique_ptr_Task_abff1::new(&raw mut task)),
            delay_in_seconds,
            &raw const location,
        );
    }

    /// *
    /// Schedules a task to be invoked by this TaskRunner. The task is scheduled
    /// after the given number of seconds |delay_in_seconds|. The TaskRunner
    /// implementation takes ownership of |task|. The |task| cannot be nested
    /// within other task executions.
    ///
    /// Tasks which shouldn't be interleaved with JS execution must be posted with
    /// |PostNonNestableTask| or |PostNonNestableDelayedTask|. This is because the
    /// embedder may process tasks in a callback which is called during JS
    /// execution.
    ///
    /// In particular, tasks which execute JS must be non-nestable, since JS
    /// execution is not allowed to nest.
    ///
    /// Requires that |TaskRunner::NonNestableDelayedTasksEnabled()| is true.
    ///
    /// Embedders should override PostNonNestableDelayedTaskImpl instead of this.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn PostNonNestableDelayedTask(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        ((**(this as *const *const TaskRunner_vtable)).PostNonNestableDelayedTaskImpl)(
            this,
            rt::same_bytes(__Cr_unique_ptr_Task_abff1::new(&raw mut task)),
            delay_in_seconds,
            &raw const location,
        );
    }

    /// *
    /// Schedules an idle task to be invoked by this TaskRunner. The task is
    /// scheduled when the embedder is idle. Requires that
    /// |TaskRunner::IdleTasksEnabled()| is true. Idle tasks may be reordered
    /// relative to other task types and may be starved for an arbitrarily long
    /// time if no idle time is available. The TaskRunner implementation takes
    /// ownership of |task|.
    ///
    /// Embedders should override PostIdleTaskImpl instead of this.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn PostIdleTask(this: *mut Self, mut task: unique_ptr_IdleTask, location: SourceLocation) {
        let _task = rt::guard(&raw mut task);
        ((**(this as *const *const TaskRunner_vtable)).PostIdleTaskImpl)(
            this,
            rt::same_bytes(unique_ptr_IdleTask::new(&raw mut task)),
            &raw const location,
        );
    }

    /// *
    /// Returns true if non-nestable tasks are enabled for this TaskRunner.
    #[inline]
    pub unsafe fn NonNestableTasksEnabled(this: *const Self) -> bool { false }

    /// *
    /// Returns true if non-nestable delayed tasks are enabled for this TaskRunner.
    #[inline]
    pub unsafe fn NonNestableDelayedTasksEnabled(this: *const Self) -> bool { false }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const TaskRunner_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn PostNonNestableTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        // This must be overridden if `NonNestableTasksEnabled()`.
        abort()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn PostNonNestableDelayedTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        // This must be overridden if `NonNestableDelayedTasksEnabled()`.
        abort()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn PostIdleTaskImpl(this: *mut Self, mut task: unique_ptr_IdleTask, location: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        // This must be overridden if `IdleTasksEnabled()`.
        abort()
    }
}

/// *
/// Delegate that's passed to Job's worker task, providing an entry point to
/// communicate with the scheduler.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobDelegate_vtable {
    pub ShouldYield: unsafe fn(*mut JobDelegate) -> bool,
    pub NotifyConcurrencyIncrease: unsafe fn(*mut JobDelegate),
    pub GetTaskId: unsafe fn(*mut JobDelegate) -> u8,
    pub IsJoiningThread: unsafe fn(*const JobDelegate) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobDelegate {
    pub vptr: *const rt::Table,
}

pub static JobDelegate_VTABLE: rt::Const<(rt::VTable<JobDelegate_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JobDelegate_vtable {
        ShouldYield: |p0| rt::pure_virtual(),
        NotifyConcurrencyIncrease: |p0| rt::pure_virtual(),
        GetTaskId: |p0| rt::pure_virtual(),
        IsJoiningThread: |p0| rt::pure_virtual(),
    },
},));

impl JobDelegate {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const JobDelegate_VTABLE.0.0.slots as *const rt::Table } }
}

/// *
/// Handle returned when posting a Job. Provides methods to control execution of
/// the posted Job.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobHandle_vtable {
    pub destroy: unsafe fn(*mut JobHandle),
    pub delete: unsafe fn(*mut JobHandle),
    pub NotifyConcurrencyIncrease: unsafe fn(*mut JobHandle),
    pub Join: unsafe fn(*mut JobHandle),
    pub Cancel: unsafe fn(*mut JobHandle),
    pub CancelAndDetach: unsafe fn(*mut JobHandle),
    pub IsActive: unsafe fn(*mut JobHandle) -> bool,
    pub IsValid: unsafe fn(*mut JobHandle) -> bool,
    pub UpdatePriorityEnabled: unsafe fn(*const JobHandle) -> bool,
    pub UpdatePriority: unsafe fn(*mut JobHandle, TaskPriority),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobHandle {
    pub vptr: *const rt::Table,
}

pub static JobHandle_VTABLE: rt::Const<(rt::VTable<JobHandle_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JobHandle_vtable {
        destroy: JobHandle::dtor,
        delete: |p0| unsafe {
            JobHandle::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        NotifyConcurrencyIncrease: |p0| rt::pure_virtual(),
        Join: |p0| rt::pure_virtual(),
        Cancel: |p0| rt::pure_virtual(),
        CancelAndDetach: |p0| rt::pure_virtual(),
        IsActive: |p0| rt::pure_virtual(),
        IsValid: |p0| rt::pure_virtual(),
        UpdatePriorityEnabled: JobHandle::UpdatePriorityEnabled,
        UpdatePriority: JobHandle::UpdatePriority,
    },
},));

impl JobHandle {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const JobHandle_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    /// *
    /// Returns true if job priority can be changed.
    #[inline]
    pub unsafe fn UpdatePriorityEnabled(this: *const Self) -> bool { false }

    /// *
    /// Update this Job's priority.
    #[inline]
    pub unsafe fn UpdatePriority(this: *mut Self, new_priority: TaskPriority) {}
}

/// *
/// A JobTask represents work to run in parallel from Platform::PostJob().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobTask_vtable {
    pub destroy: unsafe fn(*mut JobTask),
    pub delete: unsafe fn(*mut JobTask),
    pub Run: unsafe fn(*mut JobTask, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const JobTask, usize) -> usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JobTask {
    pub vptr: *const rt::Table,
}

pub static JobTask_VTABLE: rt::Const<(rt::VTable<JobTask_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JobTask_vtable {
        destroy: JobTask::dtor,
        delete: |p0| unsafe {
            JobTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0, p1| rt::pure_virtual(),
        GetMaxConcurrency: |p0, p1| rt::pure_virtual(),
    },
},));

impl JobTask {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const JobTask_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// Allows a thread to temporarily boost another thread's priority to match its
/// own priority. The priority is reset when the object is destroyed, which must
/// happens on the boosted thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedBoostablePriority_vtable {
    pub destroy: unsafe fn(*mut ScopedBoostablePriority),
    pub delete: unsafe fn(*mut ScopedBoostablePriority),
    pub BoostPriority: unsafe fn(*mut ScopedBoostablePriority) -> bool,
    pub Reset: unsafe fn(*mut ScopedBoostablePriority),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedBoostablePriority {
    pub vptr: *const rt::Table,
}

// *
// A "blocking call" refers to any call that causes the calling thread to wait
// off-CPU. It includes but is not limited to calls that wait on synchronous
// file I/O operations: read or write a file from disk, interact with a pipe or
// a socket, rename or delete a file, enumerate files in a directory, etc.
// Acquiring a low contention lock is not considered a blocking call.

/// *
/// BlockingType indicates the likelihood that a blocking call will actually
/// block.
pub type BlockingType = i32;
pub mod blocking_type {
    /// The call might block (e.g. file I/O that might hit in memory cache).
    pub const kMayBlock: i32 = 0;
    /// The call will definitely block (e.g. cache already checked and now pinging
    /// server synchronously).
    pub const kWillBlock: i32 = 1;
}

/// *
/// This class is instantiated with CreateBlockingScope() in every scope where a
/// blocking call is made and serves as a precise annotation of the scope that
/// may/will block. May be implemented by an embedder to adjust the thread count.
/// CPU usage should be minimal within that scope. ScopedBlockingCalls can be
/// nested.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedBlockingCall_vtable {
    pub destroy: unsafe fn(*mut ScopedBlockingCall),
    pub delete: unsafe fn(*mut ScopedBlockingCall),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedBlockingCall {
    pub vptr: *const rt::Table,
}

/// *
/// The interface represents complex arguments to trace events.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertableToTraceFormat_vtable {
    pub destroy: unsafe fn(*mut ConvertableToTraceFormat),
    pub delete: unsafe fn(*mut ConvertableToTraceFormat),
    pub AppendAsTraceFormat: unsafe fn(*const ConvertableToTraceFormat, *mut string),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertableToTraceFormat {
    pub vptr: *const rt::Table,
}

pub static ConvertableToTraceFormat_VTABLE: rt::Const<(rt::VTable<ConvertableToTraceFormat_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConvertableToTraceFormat_vtable {
            destroy: ConvertableToTraceFormat::dtor,
            delete: |p0| unsafe {
                ConvertableToTraceFormat::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            AppendAsTraceFormat: |p0, p1| rt::pure_virtual(),
        },
    },));

impl ConvertableToTraceFormat {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const ConvertableToTraceFormat_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// *
/// V8 Tracing controller.
///
/// Can be implemented by an embedder to record trace events from V8.
///
/// Will become obsolete in Perfetto build (v8_use_perfetto = true).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingController_vtable {
    pub destroy: unsafe fn(*mut TracingController),
    pub delete: unsafe fn(*mut TracingController),
    pub GetCategoryGroupEnabled: unsafe fn(*mut TracingController, *const i8) -> *const u8,
    pub AddTraceEvent: unsafe fn(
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
        *mut unique_ptr_ConvertableToTraceFormat,
        u32,
    ) -> usize,
    pub AddTraceEventWithTimestamp: unsafe fn(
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
        *mut unique_ptr_ConvertableToTraceFormat,
        u32,
        isize,
    ) -> usize,
    pub UpdateTraceEventDuration: unsafe fn(*mut TracingController, *const u8, *const i8, usize),
    pub AddTraceStateObserver: unsafe fn(*mut TracingController, *mut TracingController_TraceStateObserver),
    pub RemoveTraceStateObserver: unsafe fn(*mut TracingController, *mut TracingController_TraceStateObserver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingController {
    pub vptr: *const rt::Table,
}

pub static TracingController_VTABLE: rt::Const<(rt::VTable<TracingController_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracingController_vtable {
            destroy: TracingController::dtor,
            delete: |p0| unsafe {
                TracingController::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCategoryGroupEnabled: TracingController::GetCategoryGroupEnabled,
            AddTraceEvent: TracingController::AddTraceEvent,
            AddTraceEventWithTimestamp: TracingController::AddTraceEventWithTimestamp,
            UpdateTraceEventDuration: TracingController::UpdateTraceEventDuration,
            AddTraceStateObserver: TracingController::AddTraceStateObserver,
            RemoveTraceStateObserver: TracingController::RemoveTraceStateObserver,
        },
    },));

impl TracingController {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const TracingController_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    // In Perfetto mode, trace events are written using Perfetto's Track Event
    // API directly without going through the embedder. However, it is still
    // possible to observe tracing being enabled and disabled.

    /// *
    /// Called by TRACE_EVENT* macros, don't call this directly.
    /// The name parameter is a category group for example:
    /// TRACE_EVENT0("v8,parse", "V8.Parse")
    /// The pointer returned points to a value with zero or more of the bits
    /// defined in CategoryGroupEnabledFlags.
    #[inline]
    pub unsafe fn GetCategoryGroupEnabled(this: *mut Self, name: *const i8) -> *const u8 {
        TracingController_GetCategoryGroupEnabled_no.p()
    }
}

pub static TracingController_GetCategoryGroupEnabled_no: rt::Global<u8> = rt::Global::new(0);

impl TracingController {
    /// *
    /// Adds a trace event to the platform tracing system. These function calls are
    /// usually the result of a TRACE_* macro from trace-event-no-perfetto.h when
    /// tracing and the category of the particular trace are enabled. It is not
    /// advisable to call these functions on their own; they are really only meant
    /// to be used by the trace macros. The returned handle can be used by
    /// UpdateTraceEventDuration to update the duration of COMPLETE events.
    #[inline]
    pub unsafe fn AddTraceEvent(
        this: *mut Self,
        phase: i8,
        category_enabled_flag: *const u8,
        name: *const i8,
        scope: *const i8,
        id: usize,
        bind_id: usize,
        num_args: i32,
        arg_names: *mut *const i8,
        arg_types: *const u8,
        arg_values: *const usize,
        arg_convertables: *mut unique_ptr_ConvertableToTraceFormat,
        flags: u32,
    ) -> usize {
        0
    }

    #[inline]
    pub unsafe fn AddTraceEventWithTimestamp(
        this: *mut Self,
        phase: i8,
        category_enabled_flag: *const u8,
        name: *const i8,
        scope: *const i8,
        id: usize,
        bind_id: usize,
        num_args: i32,
        arg_names: *mut *const i8,
        arg_types: *const u8,
        arg_values: *const usize,
        arg_convertables: *mut unique_ptr_ConvertableToTraceFormat,
        flags: u32,
        timestamp: isize,
    ) -> usize {
        0
    }

    /// *
    /// Sets the duration field of a COMPLETE trace event. It must be called with
    /// the handle returned from AddTraceEvent().
    #[inline]
    pub unsafe fn UpdateTraceEventDuration(
        this: *mut Self,
        category_enabled_flag: *const u8,
        name: *const i8,
        handle: usize,
    ) {
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingController_TraceStateObserver_vtable {
    pub destroy: unsafe fn(*mut TracingController_TraceStateObserver),
    pub delete: unsafe fn(*mut TracingController_TraceStateObserver),
    pub OnTraceEnabled: unsafe fn(*mut TracingController_TraceStateObserver),
    pub OnTraceDisabled: unsafe fn(*mut TracingController_TraceStateObserver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingController_TraceStateObserver {
    pub vptr: *const rt::Table,
}

pub static TracingController_TraceStateObserver_VTABLE: rt::Const<(
    rt::VTable<TracingController_TraceStateObserver_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracingController_TraceStateObserver_vtable {
        destroy: TracingController_TraceStateObserver::dtor,
        delete: |p0| unsafe {
            TracingController_TraceStateObserver::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        OnTraceEnabled: |p0| rt::pure_virtual(),
        OnTraceDisabled: |p0| rt::pure_virtual(),
    },
},));

impl TracingController_TraceStateObserver {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const TracingController_TraceStateObserver_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl TracingController {
    /// *
    /// Adds tracing state change observer.
    /// Does nothing in Perfetto SDK build (v8_use_perfetto = true).
    #[inline]
    pub unsafe fn AddTraceStateObserver(this: *mut Self, p1: *mut TracingController_TraceStateObserver) {}

    /// *
    /// Removes tracing state change observer.
    /// Does nothing in Perfetto SDK build (v8_use_perfetto = true).
    #[inline]
    pub unsafe fn RemoveTraceStateObserver(this: *mut Self, p1: *mut TracingController_TraceStateObserver) {}
}

/// Opaque type representing a handle to a shared memory region.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMemoryHandle {
    pub handle_: i32,
}

impl SharedMemoryHandle {
    #[inline]
    pub unsafe fn FromPlatformHandle(handle: i32) -> Self { Self::new(handle) }

    #[inline]
    pub unsafe fn GetPlatformHandle(self) -> i32 { self.handle_ }

    #[inline]
    pub unsafe fn new(handle: i32) -> Self { Self { handle_: handle } }
}

/// *
/// A V8 memory page allocator.
///
/// Can be implemented by an embedder to manage large host OS allocations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocator_vtable {
    pub destroy: unsafe fn(*mut PageAllocator),
    pub delete: unsafe fn(*mut PageAllocator),
    pub AllocatePageSize: unsafe fn(*mut PageAllocator) -> usize,
    pub CommitPageSize: unsafe fn(*mut PageAllocator) -> usize,
    pub SetRandomMmapSeed: unsafe fn(*mut PageAllocator, isize),
    pub GetRandomMmapAddr: unsafe fn(*mut PageAllocator) -> *mut rt::c_void,
    pub AllocatePages:
        unsafe fn(*mut PageAllocator, *mut rt::c_void, usize, usize, PageAllocator_Permission) -> *mut rt::c_void,
    pub AllocatePages_2: unsafe fn(
        *mut PageAllocator,
        usize,
        usize,
        PageAllocator_Permission,
        PageAllocator_AllocationHint,
    ) -> *mut rt::c_void,
    pub ResizeAllocationAt:
        unsafe fn(*mut PageAllocator, *mut rt::c_void, usize, usize, PageAllocator_Permission) -> bool,
    pub FreePages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub ReleasePages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize, usize) -> bool,
    pub SetPermissions: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize, PageAllocator_Permission) -> bool,
    pub RecommitPages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize, PageAllocator_Permission) -> bool,
    pub DiscardSystemPages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub DecommitPages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub SealPages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub ReserveForSharedMemoryMapping: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub AllocateSharedPages:
        unsafe fn(*mut PageAllocator, usize, *const rt::c_void) -> __Cr_unique_ptr_SharedMemory_2ba76,
    pub CanAllocateSharedPages: unsafe fn(*mut PageAllocator) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocator {
    pub vptr: *const rt::Table,
}

pub static PageAllocator_VTABLE: rt::Const<(rt::VTable<PageAllocator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageAllocator_vtable {
        destroy: PageAllocator::dtor,
        delete: |p0| unsafe {
            PageAllocator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        AllocatePageSize: |p0| rt::pure_virtual(),
        CommitPageSize: |p0| rt::pure_virtual(),
        SetRandomMmapSeed: |p0, p1| rt::pure_virtual(),
        GetRandomMmapAddr: |p0| rt::pure_virtual(),
        AllocatePages: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        AllocatePages_2: PageAllocator::AllocatePages,
        ResizeAllocationAt: PageAllocator::ResizeAllocationAt,
        FreePages: |p0, p1, p2| rt::pure_virtual(),
        ReleasePages: |p0, p1, p2, p3| rt::pure_virtual(),
        SetPermissions: |p0, p1, p2, p3| rt::pure_virtual(),
        RecommitPages: PageAllocator::RecommitPages,
        DiscardSystemPages: PageAllocator::DiscardSystemPages,
        DecommitPages: |p0, p1, p2| rt::pure_virtual(),
        SealPages: PageAllocator::SealPages,
        ReserveForSharedMemoryMapping: PageAllocator::ReserveForSharedMemoryMapping,
        AllocateSharedPages: PageAllocator::AllocateSharedPages,
        CanAllocateSharedPages: PageAllocator::CanAllocateSharedPages,
    },
},));

impl PageAllocator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const PageAllocator_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// *
/// Memory permissions.
pub type PageAllocator_Permission = u32;
impl PageAllocator {
    pub const kNoAccess: PageAllocator_Permission = 0;
    pub const kRead: PageAllocator_Permission = 1;
    pub const kReadWrite: PageAllocator_Permission = 2;
    pub const kReadWriteExecute: PageAllocator_Permission = 3;
    pub const kReadExecute: PageAllocator_Permission = 4;
    /// Set this when reserving memory that will later require kReadWriteExecute
    /// permissions. The resulting behavior is platform-specific, currently
    /// this is used to set the MAP_JIT flag on Apple Silicon.
    /// TODO(jkummerow): Remove this when Wasm has a platform-independent
    /// w^x implementation.
    /// TODO(saelo): Remove this once all JIT pages are allocated through the
    /// VirtualAddressSpace API.
    pub const kNoAccessWillJitLater: PageAllocator_Permission = 5;
}

/// *
/// Optional hints for AllocatePages().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocator_AllocationHint {
    pub address_: *mut rt::c_void,
    pub may_grow_: bool,
}

impl PageAllocator_AllocationHint {
    #[inline]
    pub unsafe fn new() -> Self { Self { address_: std::ptr::null_mut::<rt::c_void>(), may_grow_: false } }

    #[inline]
    pub unsafe fn WithAddress(self, address: *mut rt::c_void) -> Self { Self::new_void_ptr(address, self.may_grow_) }

    #[inline]
    pub unsafe fn WithMayGrow(self) -> Self { Self::new_void_ptr(self.address_, true) }

    #[inline]
    pub unsafe fn MayGrow(self) -> bool { self.may_grow_ }

    #[inline]
    pub unsafe fn Address(self) -> *mut rt::c_void { self.address_ }

    #[inline]
    pub unsafe fn new_void_ptr(address: *mut rt::c_void, may_grow: bool) -> Self {
        Self { address_: address, may_grow_: may_grow }
    }
}

impl PageAllocator {
    /// *
    /// Allocates memory in range with the given alignment and permission. In
    /// addition to AllocatePages it allows to pass in allocation hints. The
    /// underlying implementation may not make use of hints.
    #[inline]
    pub unsafe fn AllocatePages(
        this: *mut Self,
        length: usize,
        alignment: usize,
        permissions: PageAllocator_Permission,
        hint: PageAllocator_AllocationHint,
    ) -> *mut rt::c_void {
        ((**(this as *const *const PageAllocator_vtable)).AllocatePages)(
            this,
            hint.Address(),
            length,
            alignment,
            permissions,
        )
    }

    /// *
    /// Resizes the previously allocated memory at the given address. Returns true
    /// if the allocation could be resized. Returns false if this operation is
    /// either not supported or the object could not be resized in-place.
    #[inline]
    pub unsafe fn ResizeAllocationAt(
        this: *mut Self,
        address: *mut rt::c_void,
        old_length: usize,
        new_length: usize,
        permissions: PageAllocator_Permission,
    ) -> bool {
        false
    }

    /// *
    /// Recommits discarded pages in the given range with given permissions.
    /// Discarded pages must be recommitted with their original permissions
    /// before they are used again.
    #[inline]
    pub unsafe fn RecommitPages(
        this: *mut Self,
        address: *mut rt::c_void,
        length: usize,
        permissions: PageAllocator_Permission,
    ) -> bool {
        // TODO(v8:12797): make it pure once it's implemented on Chromium side.
        false
    }

    /// *
    /// Frees memory in the given [address, address + size) range. address and size
    /// should be operating system page-aligned. The next write to this
    /// memory area brings the memory transparently back. This should be treated as
    /// a hint to the OS that the pages are no longer needed. It does not guarantee
    /// that the pages will be discarded immediately or at all.
    #[inline]
    pub unsafe fn DiscardSystemPages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool { true }

    /// *
    /// Block any modifications to the given mapping such as changing permissions
    /// or unmapping the pages on supported platforms.
    /// The address space reservation will exist until the process ends, but it's
    /// possible to release the memory using DiscardSystemPages. Note that this
    /// might require write permissions to the page as e.g. on Linux, mseal will
    /// block discarding sealed anonymous memory.
    #[inline]
    pub unsafe fn SealPages(this: *mut Self, address: *mut rt::c_void, length: usize) -> bool {
        // TODO(360048056): make it pure once it's implemented on Chromium side.
        false
    }
}

/// *
/// INTERNAL ONLY: This interface has not been stabilised and may change
/// without notice from one release to another without being deprecated first.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocator_SharedMemoryMapping_vtable {
    pub destroy: unsafe fn(*mut PageAllocator_SharedMemoryMapping),
    pub delete: unsafe fn(*mut PageAllocator_SharedMemoryMapping),
    pub GetMemory: unsafe fn(*const PageAllocator_SharedMemoryMapping) -> *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocator_SharedMemoryMapping {
    pub vptr: *const rt::Table,
}

pub static PageAllocator_SharedMemoryMapping_VTABLE: rt::Const<
    (rt::VTable<PageAllocator_SharedMemoryMapping_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageAllocator_SharedMemoryMapping_vtable {
        destroy: PageAllocator_SharedMemoryMapping::dtor,
        delete: |p0| unsafe {
            PageAllocator_SharedMemoryMapping::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetMemory: |p0| rt::pure_virtual(),
    },
},));

impl PageAllocator_SharedMemoryMapping {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const PageAllocator_SharedMemoryMapping_VTABLE.0.0.slots as *const rt::Table }
    }

    /// Implementations are expected to free the shared memory mapping in the
    /// destructor.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// *
/// INTERNAL ONLY: This interface has not been stabilised and may change
/// without notice from one release to another without being deprecated first.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocator_SharedMemory_vtable {
    pub destroy: unsafe fn(*mut PageAllocator_SharedMemory),
    pub delete: unsafe fn(*mut PageAllocator_SharedMemory),
    pub RemapTo:
        unsafe fn(*const PageAllocator_SharedMemory, *mut rt::c_void) -> __Cr_unique_ptr_SharedMemoryMapping_ef776,
    pub GetMemory: unsafe fn(*const PageAllocator_SharedMemory) -> *mut rt::c_void,
    pub GetSize: unsafe fn(*const PageAllocator_SharedMemory) -> usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocator_SharedMemory {
    pub vptr: *const rt::Table,
}

pub static PageAllocator_SharedMemory_VTABLE: rt::Const<(rt::VTable<PageAllocator_SharedMemory_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PageAllocator_SharedMemory_vtable {
            destroy: PageAllocator_SharedMemory::dtor,
            delete: |p0| unsafe {
                PageAllocator_SharedMemory::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RemapTo: |p0, p1| rt::pure_virtual(),
            GetMemory: |p0| rt::pure_virtual(),
            GetSize: |p0| rt::pure_virtual(),
        },
    },));

impl PageAllocator_SharedMemory {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const PageAllocator_SharedMemory_VTABLE.0.0.slots as *const rt::Table }
    }

    /// Implementations are expected to free the shared memory in the destructor.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl PageAllocator {
    /// *
    /// INTERNAL ONLY: This interface has not been stabilised and may change
    /// without notice from one release to another without being deprecated first.
    ///
    /// Reserve pages at a fixed address returning whether the reservation is
    /// possible. The reserved memory is detached from the PageAllocator and so
    /// should not be freed by it. It's intended for use with
    /// SharedMemory::RemapTo, where ~SharedMemoryMapping would free the memory.
    #[inline]
    pub unsafe fn ReserveForSharedMemoryMapping(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        false
    }

    /// *
    /// INTERNAL ONLY: This interface has not been stabilised and may change
    /// without notice from one release to another without being deprecated first.
    ///
    /// Allocates shared memory pages. Not all PageAllocators need support this and
    /// so this method need not be overridden.
    /// Allocates a new read-only shared memory region of size |length| and copies
    /// the memory at |original_address| into it.
    #[inline]
    pub unsafe fn AllocateSharedPages(
        this: *mut Self,
        length: usize,
        original_address: *const rt::c_void,
    ) -> __Cr_unique_ptr_SharedMemory_2ba76 {
        __Cr_unique_ptr_SharedMemory_2ba76::new_157()
    }

    /// *
    /// INTERNAL ONLY: This interface has not been stabilised and may change
    /// without notice from one release to another without being deprecated first.
    ///
    /// If not overridden and changed to return true, V8 will not attempt to call
    /// AllocateSharedPages or RemapSharedPages. If overridden, AllocateSharedPages
    /// and RemapSharedPages must also be overridden.
    #[inline]
    pub unsafe fn CanAllocateSharedPages(this: *mut Self) -> bool { false }
}

/// *
/// An allocator interface for managing memory explicitly.
///
/// Implementations of this interface must be thread-safe as V8 will
/// invoke these methods concurrently from multiple threads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Allocator_vtable {
    pub destroy: unsafe fn(*mut Allocator),
    pub delete: unsafe fn(*mut Allocator),
    pub Allocate: unsafe fn(*mut Allocator, usize) -> *mut rt::c_void,
    pub AllocateUninitialized: unsafe fn(*mut Allocator, usize) -> *mut rt::c_void,
    pub AllocateUninitializedOrCrash: unsafe fn(*mut Allocator, usize) -> *mut rt::c_void,
    pub Free: unsafe fn(*mut Allocator, *mut rt::c_void),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Allocator {
    pub vptr: *const rt::Table,
}

pub static Allocator_VTABLE: rt::Const<(rt::VTable<Allocator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Allocator_vtable {
        destroy: Allocator::dtor,
        delete: |p0| unsafe {
            Allocator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Allocate: |p0, p1| rt::pure_virtual(),
        AllocateUninitialized: |p0, p1| rt::pure_virtual(),
        AllocateUninitializedOrCrash: |p0, p1| rt::pure_virtual(),
        Free: |p0, p1| rt::pure_virtual(),
    },
},));

impl Allocator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const Allocator_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// *
/// An allocator that uses per-thread permissions to protect the memory.
///
/// The implementation is platform/hardware specific, e.g. using pkeys on x64.
///
/// INTERNAL ONLY: This interface has not been stabilised and may change
/// without notice from one release to another without being deprecated first.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolatedAllocator_vtable {
    pub destroy: unsafe fn(*mut ThreadIsolatedAllocator),
    pub delete: unsafe fn(*mut ThreadIsolatedAllocator),
    pub Allocate: unsafe fn(*mut ThreadIsolatedAllocator, usize) -> *mut rt::c_void,
    pub Free: unsafe fn(*mut ThreadIsolatedAllocator, *mut rt::c_void),
    pub Type: unsafe fn(*const ThreadIsolatedAllocator) -> ThreadIsolatedAllocator_Type,
    pub Pkey: unsafe fn(*const ThreadIsolatedAllocator) -> i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolatedAllocator {
    pub vptr: *const rt::Table,
}

pub static ThreadIsolatedAllocator_VTABLE: rt::Const<(rt::VTable<ThreadIsolatedAllocator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadIsolatedAllocator_vtable {
            destroy: ThreadIsolatedAllocator::dtor,
            delete: |p0| unsafe {
                ThreadIsolatedAllocator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Allocate: |p0, p1| rt::pure_virtual(),
            Free: |p0, p1| rt::pure_virtual(),
            Type: |p0| rt::pure_virtual(),
            Pkey: ThreadIsolatedAllocator::Pkey,
        },
    },));

impl ThreadIsolatedAllocator {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const ThreadIsolatedAllocator_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

pub type ThreadIsolatedAllocator_Type = i32;
pub mod thread_isolated_allocator_type {
    pub const kPkey: i32 = 0;
}

impl ThreadIsolatedAllocator {
    /// *
    /// Return the pkey used to implement the thread isolation if Type == kPkey.
    #[inline]
    pub unsafe fn Pkey(this: *const Self) -> i32 { -1 }
}

/// *
/// Possible permissions for memory pages.
pub type PagePermissions = i32;
pub mod page_permissions {
    pub const kNoAccess: i32 = 0;
    pub const kRead: i32 = 1;
    pub const kWrite: i32 = 2;
    pub const kExecute: i32 = 4;
    pub const kReadWrite: i32 = kRead | kWrite;
    pub const kReadExecute: i32 = kRead | kExecute;
    pub const kWriteExecute: i32 = kWrite | kExecute;
    pub const kReadWriteExecute: i32 = kRead | kWrite | kExecute;
}

#[inline]
pub unsafe fn op_or(lhs: PagePermissions, rhs: PagePermissions) -> PagePermissions { lhs | rhs }

#[inline]
pub unsafe fn op_and(lhs: PagePermissions, rhs: PagePermissions) -> PagePermissions { lhs & rhs }

#[inline]
pub unsafe fn op_or_assign(lhs: *mut PagePermissions, rhs: PagePermissions) -> *mut PagePermissions {
    *lhs = op_or(*lhs, rhs);
    lhs
}

/// *
/// Helper routine to determine whether one set of page permissions (the lhs) is
/// a subset of another one (the rhs).
#[inline]
pub unsafe fn IsSubset(lhs: PagePermissions, rhs: PagePermissions) -> bool { op_and(lhs, rhs) == lhs }

/// *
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
pub struct VirtualAddressSpace_vtable {
    pub destroy: unsafe fn(*mut VirtualAddressSpace),
    pub delete: unsafe fn(*mut VirtualAddressSpace),
    pub SetRandomSeed: unsafe fn(*mut VirtualAddressSpace, isize),
    pub RandomPageAddress: unsafe fn(*mut VirtualAddressSpace) -> usize,
    pub AllocatePages: unsafe fn(*mut VirtualAddressSpace, usize, usize, usize, PagePermissions) -> usize,
    pub FreePages: unsafe fn(*mut VirtualAddressSpace, usize, usize),
    pub SetPagePermissions: unsafe fn(*mut VirtualAddressSpace, usize, usize, PagePermissions) -> bool,
    pub AllocateGuardRegion: unsafe fn(*mut VirtualAddressSpace, usize, usize) -> bool,
    pub FreeGuardRegion: unsafe fn(*mut VirtualAddressSpace, usize, usize),
    pub AllocateSharedPages: unsafe fn(*mut VirtualAddressSpace, usize, usize, PagePermissions, u32, usize) -> usize,
    pub FreeSharedPages: unsafe fn(*mut VirtualAddressSpace, usize, usize),
    pub ActiveMemoryProtectionKey: unsafe fn(*mut VirtualAddressSpace) -> __Cr_optional_15d95<i32>,
    pub CanAllocateSubspaces: unsafe fn(*mut VirtualAddressSpace) -> bool,
    pub AllocateSubspace: unsafe fn(
        *mut VirtualAddressSpace,
        usize,
        usize,
        usize,
        PagePermissions,
        usize,
        usize,
    ) -> unique_ptr_VirtualAddressSpace,
    pub RecommitPages: unsafe fn(*mut VirtualAddressSpace, usize, usize, PagePermissions) -> bool,
    pub DiscardSystemPages: unsafe fn(*mut VirtualAddressSpace, usize, usize) -> bool,
    pub DecommitPages: unsafe fn(*mut VirtualAddressSpace, usize, usize) -> bool,
    pub SetName: unsafe fn(*mut VirtualAddressSpace, *const string) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpace {
    pub vptr: *const rt::Table,
    pub page_size_: usize,
    pub allocation_granularity_: usize,
    pub base_: usize,
    pub size_: usize,
    pub max_page_permissions_: PagePermissions,
}

pub static VirtualAddressSpace_VTABLE: rt::Const<(rt::VTable<VirtualAddressSpace_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VirtualAddressSpace_vtable {
            destroy: VirtualAddressSpace::dtor,
            delete: |p0| unsafe {
                VirtualAddressSpace::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetRandomSeed: |p0, p1| rt::pure_virtual(),
            RandomPageAddress: |p0| rt::pure_virtual(),
            AllocatePages: |p0, p1, p2, p3, p4| rt::pure_virtual(),
            FreePages: |p0, p1, p2| rt::pure_virtual(),
            SetPagePermissions: |p0, p1, p2, p3| rt::pure_virtual(),
            AllocateGuardRegion: |p0, p1, p2| rt::pure_virtual(),
            FreeGuardRegion: |p0, p1, p2| rt::pure_virtual(),
            AllocateSharedPages: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
            FreeSharedPages: |p0, p1, p2| rt::pure_virtual(),
            ActiveMemoryProtectionKey: |p0| rt::pure_virtual(),
            CanAllocateSubspaces: |p0| rt::pure_virtual(),
            AllocateSubspace: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
            RecommitPages: |p0, p1, p2, p3| rt::pure_virtual(),
            DiscardSystemPages: VirtualAddressSpace::DiscardSystemPages,
            DecommitPages: |p0, p1, p2| rt::pure_virtual(),
            SetName: VirtualAddressSpace::SetName,
        },
    },));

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
            vptr: &raw const VirtualAddressSpace_VTABLE.0.0.slots as *const rt::Table,
            page_size_: page_size,
            allocation_granularity_: allocation_granularity,
            base_: base,
            size_: size,
            max_page_permissions_: max_page_permissions,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    /// *
    /// The page size used inside this space. Guaranteed to be a power of two.
    /// Used as granularity for all page-related operations except for allocation,
    /// which use the allocation_granularity(), see below.
    ///
    /// \returns the page size in bytes.
    #[inline]
    pub unsafe fn page_size(this: *const Self) -> usize { (*this).page_size_ }

    /// *
    /// The granularity of page allocations and, by extension, of subspace
    /// allocations. This is guaranteed to be a power of two and a multiple of the
    /// page_size(). In practice, this is equal to the page size on most OSes, but
    /// on Windows it is usually 64KB, while the page size is 4KB.
    ///
    /// \returns the allocation granularity in bytes.
    #[inline]
    pub unsafe fn allocation_granularity(this: *const Self) -> usize { (*this).allocation_granularity_ }

    /// *
    /// The base address of the address space managed by this instance.
    ///
    /// \returns the base address of this address space.
    #[inline]
    pub unsafe fn base(this: *const Self) -> usize { (*this).base_ }

    /// *
    /// The size of the address space managed by this instance.
    ///
    /// \returns the size of this address space in bytes.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }

    /// *
    /// The maximum page permissions that pages allocated inside this space can
    /// obtain.
    ///
    /// \returns the maximum page permissions.
    #[inline]
    pub unsafe fn max_page_permissions(this: *const Self) -> PagePermissions { (*this).max_page_permissions_ }

    /// *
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
    pub const kNoHint: usize = 0;

    /// *
    /// Frees memory in the given [address, address + size) range. address and
    /// size should be aligned to the page_size(). The next write to this memory
    /// area brings the memory transparently back. This should be treated as a
    /// hint to the OS that the pages are no longer needed. It does not guarantee
    /// that the pages will be discarded immediately or at all.
    ///
    /// \returns true on success, false otherwise. Since this method is only a
    /// hint, a successful invocation does not imply that pages have been removed.
    #[inline]
    pub unsafe fn DiscardSystemPages(this: *mut Self, address: usize, size: usize) -> bool { true }

    /// *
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
    pub unsafe fn SetName(this: *mut Self, name: *const string) -> bool { false }
}

/// *
/// Observer used by V8 to notify the embedder about entering/leaving sections
/// with high throughput of malloc/free operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HighAllocationThroughputObserver_vtable {
    pub EnterSection: unsafe fn(*mut HighAllocationThroughputObserver),
    pub LeaveSection: unsafe fn(*mut HighAllocationThroughputObserver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HighAllocationThroughputObserver {
    pub vptr: *const rt::Table,
}

pub static HighAllocationThroughputObserver_VTABLE: rt::Const<(rt::VTable<HighAllocationThroughputObserver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HighAllocationThroughputObserver_vtable {
            EnterSection: HighAllocationThroughputObserver::EnterSection,
            LeaveSection: HighAllocationThroughputObserver::LeaveSection,
        },
    },));

impl HighAllocationThroughputObserver {
    #[inline]
    pub unsafe fn EnterSection(this: *mut Self) {}

    #[inline]
    pub unsafe fn LeaveSection(this: *mut Self) {}
}

/// *
/// V8 Platform abstraction layer.
///
/// The embedder has to provide an implementation of this interface before
/// initializing the rest of V8.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Platform_vtable {
    pub destroy: unsafe fn(*mut Platform),
    pub delete: unsafe fn(*mut Platform),
    pub GetPageAllocator: unsafe fn(*mut Platform) -> *mut PageAllocator,
    pub GetThreadIsolatedAllocator: unsafe fn(*mut Platform) -> *mut ThreadIsolatedAllocator,
    pub GetZeroSegmentSize: unsafe fn(*mut Platform) -> usize,
    pub OnCriticalMemoryPressure: unsafe fn(*mut Platform),
    pub NumberOfWorkerThreads: unsafe fn(*mut Platform) -> i32,
    pub GetForegroundTaskRunner:
        unsafe fn(*mut Platform, *mut Isolate, TaskPriority) -> shared_ptr<TaskRunner, *mut TaskRunner>,
    pub IdleTasksEnabled: unsafe fn(*mut Platform, *mut Isolate) -> bool,
    pub CreateBoostablePriorityScope: unsafe fn(*mut Platform) -> unique_ptr_ScopedBoostablePriority,
    pub CreateBlockingScope: unsafe fn(*mut Platform, BlockingType) -> unique_ptr_ScopedBlockingCall,
    pub MonotonicallyIncreasingTime: unsafe fn(*mut Platform) -> f64,
    pub CurrentClockTimeMilliseconds: unsafe fn(*mut Platform) -> isize,
    pub CurrentClockTimeMillis: unsafe fn(*mut Platform) -> f64,
    pub CurrentClockTimeMillisecondsHighResolution: unsafe fn(*mut Platform) -> f64,
    pub GetStackTracePrinter: unsafe fn(*mut Platform) -> Option<unsafe fn()>,
    pub GetTracingController: unsafe fn(*mut Platform) -> *mut TracingController,
    pub DumpWithoutCrashing: unsafe fn(*mut Platform),
    pub GetHighAllocationThroughputObserver: unsafe fn(*mut Platform) -> *mut HighAllocationThroughputObserver,
    pub CreateJobImpl: unsafe fn(*mut Platform, TaskPriority, usize, *const SourceLocation) -> unique_ptr_JobHandle,
    pub PostTaskOnWorkerThreadImpl: unsafe fn(*mut Platform, TaskPriority, usize, *const SourceLocation),
    pub PostDelayedTaskOnWorkerThreadImpl: unsafe fn(*mut Platform, TaskPriority, usize, f64, *const SourceLocation),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Platform {
    pub vptr: *const rt::Table,
}

#[cfg(feature = "v8")]
pub static Platform_VTABLE: rt::Const<(rt::VTable<Platform_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Platform_vtable {
        destroy: Platform::dtor,
        delete: |p0| unsafe {
            Platform::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetPageAllocator: Platform::GetPageAllocator,
        GetThreadIsolatedAllocator: Platform::GetThreadIsolatedAllocator,
        GetZeroSegmentSize: Platform::GetZeroSegmentSize,
        OnCriticalMemoryPressure: Platform::OnCriticalMemoryPressure,
        NumberOfWorkerThreads: |p0| rt::pure_virtual(),
        GetForegroundTaskRunner: |p0, p1, p2| rt::pure_virtual(),
        IdleTasksEnabled: Platform::IdleTasksEnabled,
        CreateBoostablePriorityScope: Platform::CreateBoostablePriorityScope,
        CreateBlockingScope: Platform::CreateBlockingScope,
        MonotonicallyIncreasingTime: |p0| rt::pure_virtual(),
        CurrentClockTimeMilliseconds: Platform::CurrentClockTimeMilliseconds,
        CurrentClockTimeMillis: |p0| rt::pure_virtual(),
        CurrentClockTimeMillisecondsHighResolution: Platform::CurrentClockTimeMillisecondsHighResolution,
        GetStackTracePrinter: Platform::GetStackTracePrinter,
        GetTracingController: |p0| rt::pure_virtual(),
        DumpWithoutCrashing: Platform::DumpWithoutCrashing,
        GetHighAllocationThroughputObserver: Platform::GetHighAllocationThroughputObserver,
        CreateJobImpl: |p0, p1, p2, p3| rt::pure_virtual(),
        PostTaskOnWorkerThreadImpl: |p0, p1, p2, p3| rt::pure_virtual(),
        PostDelayedTaskOnWorkerThreadImpl: |p0, p1, p2, p3, p4| rt::pure_virtual(),
    },
},));

impl Platform {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const Platform_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    /// *
    /// Allows the embedder to manage memory page allocations.
    /// Returning nullptr will cause V8 to use the default page allocator.
    #[inline]
    pub unsafe fn GetPageAllocator(this: *mut Self) -> *mut PageAllocator { std::ptr::null_mut::<PageAllocator>() }

    /// *
    /// Allows the embedder to provide an allocator that uses per-thread memory
    /// permissions to protect allocations.
    /// Returning nullptr will cause V8 to disable protections that rely on this
    /// feature.
    #[inline]
    pub unsafe fn GetThreadIsolatedAllocator(this: *mut Self) -> *mut ThreadIsolatedAllocator {
        std::ptr::null_mut::<ThreadIsolatedAllocator>()
    }

    /// *
    /// Returns the size of the zero segment of the process. The segment starts at
    /// address 0x0 and extends up to the returned size. Permissions of the segment
    /// may only be read-only, or no access. The permissions must never change and
    /// the segment must never be reused.
    ///
    /// This API is experimental and may change significantly.
    #[inline]
    pub unsafe fn GetZeroSegmentSize(this: *mut Self) -> usize { 0 }

    /// *
    /// Enables the embedder to respond in cases where V8 can't allocate large
    /// blocks of memory. V8 retries the failed allocation once after calling this
    /// method. On success, execution continues; otherwise V8 exits with a fatal
    /// error.
    /// Embedder overrides of this function must NOT call back into V8.
    #[inline]
    pub unsafe fn OnCriticalMemoryPressure(this: *mut Self) {}

    /// *
    /// Returns a TaskRunner which can be used to post a task on the foreground.
    /// The TaskRunner's NonNestableTasksEnabled() must be true. This function
    /// should only be called from a foreground thread.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn GetForegroundTaskRunner(
        this: *mut Self,
        isolate: *mut Isolate,
    ) -> shared_ptr<TaskRunner, *mut TaskRunner> {
        ((**(this as *const *const Platform_vtable)).GetForegroundTaskRunner)(
            this,
            isolate,
            task_priority::kUserBlocking,
        )
    }

    /// *
    /// Schedules a task to be invoked on a worker thread.
    /// Embedders should override PostTaskOnWorkerThreadImpl() instead of
    /// PostTaskOnWorkerThread().
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn PostTaskOnWorkerThread(
        this: *mut Self,
        priority: TaskPriority,
        mut task: __Cr_unique_ptr_Task_abff1,
        location: SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        ((**(this as *const *const Platform_vtable)).PostTaskOnWorkerThreadImpl)(
            this,
            priority,
            rt::same_bytes(__Cr_unique_ptr_Task_abff1::new(&raw mut task)),
            &raw const location,
        );
    }

    /// *
    /// Schedules a task to be invoked on a worker thread after |delay_in_seconds|
    /// expires.
    /// Embedders should override PostDelayedTaskOnWorkerThreadImpl() instead of
    /// PostDelayedTaskOnWorkerThread().
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn PostDelayedTaskOnWorkerThread(
        this: *mut Self,
        priority: TaskPriority,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        ((**(this as *const *const Platform_vtable)).PostDelayedTaskOnWorkerThreadImpl)(
            this,
            priority,
            rt::same_bytes(__Cr_unique_ptr_Task_abff1::new(&raw mut task)),
            delay_in_seconds,
            &raw const location,
        );
    }

    /// *
    /// Returns true if idle tasks are enabled for the given |isolate|.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn IdleTasksEnabled(this: *mut Self, isolate: *mut Isolate) -> bool { false }

    /// *
    /// Posts |job_task| to run in parallel. Returns a JobHandle associated with
    /// the Job, which can be joined or canceled.
    /// This avoids degenerate cases:
    /// - Calling CallOnWorkerThread() for each work item, causing significant
    ///  overhead.
    /// - Fixed number of CallOnWorkerThread() calls that split the work and might
    ///  run for a long time. This is problematic when many components post
    ///  "num cores" tasks and all expect to use all the cores. In these cases,
    ///  the scheduler lacks context to be fair to multiple same-priority requests
    ///  and/or ability to request lower priority work to yield when high priority
    ///  work comes in.
    /// A canonical implementation of |job_task| looks like:
    /// class MyJobTask : public JobTask {
    /// public:
    ///  MyJobTask(...) : worker_queue_(...) {}
    ///  // JobTask:
    ///  void Run(JobDelegate* delegate) override {
    ///    while (!delegate->ShouldYield()) {
    ///      // Smallest unit of work.
    ///      auto work_item = worker_queue_.TakeWorkItem(); // Thread safe.
    ///      if (!work_item) return;
    ///      ProcessWork(work_item);
    ///    }
    ///  }
    ///
    ///  size_t GetMaxConcurrency() const override {
    ///    return worker_queue_.GetSize(); // Thread safe.
    ///  }
    /// };
    /// auto handle = PostJob(TaskPriority::kUserVisible,
    ///                      std::make_unique<MyJobTask>(...));
    /// handle->Join();
    ///
    /// PostJob() and methods of the returned JobHandle/JobDelegate, must never be
    /// called while holding a lock that could be acquired by JobTask::Run or
    /// JobTask::GetMaxConcurrency -- that could result in a deadlock. This is
    /// because [1] JobTask::GetMaxConcurrency may be invoked while holding
    /// internal lock (A), hence JobTask::GetMaxConcurrency can only use a lock (B)
    /// if that lock is *never* held while calling back into JobHandle from any
    /// thread (A=>B/B=>A deadlock) and [2] JobTask::Run or
    /// JobTask::GetMaxConcurrency may be invoked synchronously from JobHandle
    /// (B=>JobHandle::foo=>B deadlock).
    /// Embedders should override CreateJobImpl() instead of PostJob().
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn PostJob(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: __Cr_unique_ptr_JobTask_1a2db,
        location: SourceLocation,
    ) -> unique_ptr_JobHandle {
        let _job_task = rt::guard(&raw mut job_task);
        let mut handle =
            Self::CreateJob(this, priority, __Cr_unique_ptr_JobTask_1a2db::new(&raw mut job_task), location);
        let _handle = rt::guard(&raw mut handle);
        let this_1 = handle.op_arrow();
        ((**(this_1 as *const *const JobHandle_vtable)).NotifyConcurrencyIncrease)(this_1);
        core::mem::forget(_handle);
        handle
    }

    /// *
    /// Creates and returns a JobHandle associated with a Job. Unlike PostJob(),
    /// this doesn't immediately schedules |worker_task| to run; the Job is then
    /// scheduled by calling either NotifyConcurrencyIncrease() or Join().
    ///
    /// A sufficient CreateJob() implementation that uses the default Job provided
    /// in libplatform looks like:
    /// std::unique_ptr<JobHandle> CreateJob(
    ///     TaskPriority priority, std::unique_ptr<JobTask> job_task) override {
    ///   return v8::platform::NewDefaultJobHandle(
    ///       this, priority, std::move(job_task), NumberOfWorkerThreads());
    /// }
    ///
    /// Embedders should override CreateJobImpl() instead of CreateJob().
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn CreateJob(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: __Cr_unique_ptr_JobTask_1a2db,
        location: SourceLocation,
    ) -> unique_ptr_JobHandle {
        let _job_task = rt::guard(&raw mut job_task);
        ((**(this as *const *const Platform_vtable)).CreateJobImpl)(
            this,
            priority,
            rt::same_bytes(__Cr_unique_ptr_JobTask_1a2db::new(&raw mut job_task)),
            &raw const location,
        )
    }

    /// *
    /// Instantiates a ScopedBoostablePriority to boost a thread's priority.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn CreateBoostablePriorityScope(this: *mut Self) -> unique_ptr_ScopedBoostablePriority {
        unique_ptr_ScopedBoostablePriority::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }

    /// *
    /// Instantiates a ScopedBlockingCall to annotate a scope that may/will block.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn CreateBlockingScope(this: *mut Self, blocking_type: BlockingType) -> unique_ptr_ScopedBlockingCall {
        unique_ptr_ScopedBlockingCall::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }

    /// *
    /// Current wall-clock time in milliseconds since epoch. Use
    /// CurrentClockTimeMillisHighResolution() when higher precision is
    /// required.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn CurrentClockTimeMilliseconds(this: *mut Self) -> isize {
        rt::f64_to_isize(rt::math::floor(((**(this as *const *const Platform_vtable)).CurrentClockTimeMillis)(this)))
    }

    /// *
    /// Same as CurrentClockTimeMilliseconds(), but with more precision.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn CurrentClockTimeMillisecondsHighResolution(this: *mut Self) -> f64 {
        ((**(this as *const *const Platform_vtable)).CurrentClockTimeMillis)(this)
    }

    /// *
    /// Returns a function pointer that print a stack trace of the current stack
    /// on invocation. Disables printing of the stack trace if nullptr.
    #[inline]
    pub unsafe fn GetStackTracePrinter(this: *mut Self) -> Option<unsafe fn()> { None }

    /// *
    /// Tells the embedder to generate and upload a crashdump during an unexpected
    /// but non-critical scenario.
    #[inline]
    pub unsafe fn DumpWithoutCrashing(this: *mut Self) {}

    /// *
    /// Allows the embedder to observe sections with high throughput allocation
    /// operations.
    #[inline]
    pub unsafe fn GetHighAllocationThroughputObserver(this: *mut Self) -> *mut HighAllocationThroughputObserver {
        Platform_GetHighAllocationThroughputObserver_default_observer.p()
    }
}

pub static Platform_GetHighAllocationThroughputObserver_default_observer: rt::Global<HighAllocationThroughputObserver> =
    rt::Global::new(HighAllocationThroughputObserver {
        vptr: &raw const HighAllocationThroughputObserver_VTABLE.0.0.slots as *const rt::Table,
    });
