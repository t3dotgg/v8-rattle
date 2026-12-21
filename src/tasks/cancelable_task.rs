// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tasks/cancelable-task.cc, src/tasks/cancelable-task.h

use std::ptr;
use crate::include::v8_platform::{IdleTask, IdleTaskVtable, Task, TaskVtable};
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicCancelableStatus, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_ACQ_REL, __cxx_atomic_base_impl,
};
use crate::lib::unordered_map::{UnorderedMapCancelable, eq};
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::execution::isolate::Isolate;
use crate::src::tasks::task_utils::CancelableIdleFuncTask;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// The possible outcomes of trying to abort a job are:
/// (1) The task is already finished running or was canceled before and
///     thus has been removed from the manager.
/// (2) The task is currently running and cannot be canceled anymore.
/// (3) The task is not yet running (or finished) so it is canceled and
///     removed.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TryAbortResult {
    TaskRemoved,
    TaskRunning,
    TaskAborted,
}

/// Keeps track of cancelable tasks. It is possible to register and remove tasks
/// from any fore- and background task/thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManager {
    /// To mitigate the ABA problem, the api refers to tasks through an id.
    pub task_id_counter: usize,
    /// A set of cancelable tasks that are currently registered.
    pub cancelable_tasks: UnorderedMapCancelable,
    /// Mutex and condition variable enabling concurrent register and removing, as
    /// well as waiting for background tasks on {cancel_and_wait}.
    pub cancelable_tasks_barrier: ConditionVariable,
    pub mutex: Mutex,
    pub canceled: bool,
}

impl CancelableTaskManager {
    pub const INVALID_TASK_ID: usize = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cancelable {
    pub vptr: Ptr<rt::Table>,
    pub parent: Ptr<CancelableTaskManager>,
    pub status: AtomicCancelableStatus,
    pub id: usize,
}

/// Identifies the state a cancelable task is in:
/// |Waiting|: The task is scheduled and waiting to be executed. {try_run} will
///   succeed.
/// |Canceled|: The task has been canceled. {try_run} will fail.
/// |Running|: The task is currently running and cannot be canceled anymore.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CancelableStatus {
    Waiting,
    Canceled,
    Running,
}

impl Cancelable {
    #[inline]
    pub unsafe fn construct(&self, parent: Ptr<CancelableTaskManager>) {
        self.m().vptr = Ptr::new(rt::table!(CANCELABLE_VTABLE));
        self.m().parent = parent;
        self.m().status = AtomicCancelableStatus::from_value(CancelableStatus::Waiting);
        self.m().id = parent.register(self.p());
    }

    /// Never invoke after handing over the task to the platform! The reason is
    /// that {Cancelable} is used in combination with {v8::Task} and handed to
    /// a platform. This step transfers ownership to the platform, which destroys
    /// the task after running it. Since the exact time is not known, we cannot
    /// access the object after handing it to a platform.
    #[inline]
    pub unsafe fn id(&self) -> usize { self.id }

    #[inline]
    pub unsafe fn try_run(&self, previous: Ptr<CancelableStatus>) -> bool {
        self.compare_exchange_status(CancelableStatus::Waiting, CancelableStatus::Running, previous)
    }

    /// Use {CancelableTaskManager} to abort a task that has not yet been
    /// executed.
    #[inline]
    pub unsafe fn cancel(&self) -> bool {
        self.compare_exchange_status(CancelableStatus::Waiting, CancelableStatus::Canceled, Ptr::null())
    }

    #[inline]
    pub unsafe fn compare_exchange_status(
        &self,
        mut expected: CancelableStatus,
        desired: CancelableStatus,
        previous: Ptr<CancelableStatus>,
    ) -> bool {
        // {compare_exchange_strong} updates {expected}.
        let success = AtomicBaseFalse::<CancelableStatus, __cxx_atomic_base_impl<CancelableStatus>>::compare_exchange_strong_with_memory_order(&self.status, expected.p(), desired, MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_ACQUIRE);
        if !previous.is_null() {
            *previous.m() = expected;
        }
        success
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableVtable {
    pub destroy: unsafe fn(*mut Cancelable),
    pub delete: unsafe fn(*mut Cancelable),
}

pub static CANCELABLE_VTABLE: rt::Const<(rt::VTable<CancelableVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CancelableVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

/// Multiple inheritance can be used because Task is a pure interface.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTask {
    pub base_cancelable: Cancelable,
    pub base_task: Task,
}

rt::derives!(CancelableTask, base_cancelable: Cancelable);

impl CancelableTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CancelableTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.base_task.destroy();
        Cancelable::destroy(self);
    }

    /// Task overrides.
    #[inline]
    pub unsafe fn run(&self) {
        if self.try_run(Ptr::null()) {
            self.run_internal();
        }
    }

    #[inline(always)]
    pub unsafe fn run_internal(&self) { ((*self.p().cast::<Ptr<CancelableTaskVtable>>()).run_internal)(self.p().raw()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskVtable {
    pub destroy: unsafe fn(*mut CancelableTask),
    pub delete: unsafe fn(*mut CancelableTask),
    pub run: unsafe fn(*mut CancelableTask),
    pub run_internal: unsafe fn(*mut CancelableTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static CANCELABLE_TASK_VTABLE: rt::Const<(rt::VTable<CancelableTaskVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: CancelableTaskVtable {
                destroy: |p0| unsafe { (*p0).destroy() },
                delete: |p0| unsafe {
                    (*p0).destroy();
                    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
                },
                run: |p0| unsafe { (*p0).run() },
                run_internal: |p0| rt::pure_virtual(),
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(CancelableTask, base_task) as isize),
            type_info: ptr::null(),
            slots: TaskVtable {
                destroy: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(CancelableTask, base_task))
                        .cast::<CancelableTask>()
                        .destroy()
                },
                delete: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(CancelableTask, base_task))
                        .cast::<CancelableTask>()
                        .destroy();
                    rt::operator_delete(
                        Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<rt::c_void>(),
                    );
                },
                run: |p0| unsafe {
                    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
                },
            },
        },
    ));

/// Multiple inheritance can be used because IdleTask is a pure interface.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableIdleTask {
    pub base_cancelable: Cancelable,
    pub base_idle_task: IdleTask,
}

rt::derives!(CancelableIdleTask, base_cancelable: Cancelable);

impl CancelableIdleTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CancelableIdleTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.base_idle_task.destroy();
        Cancelable::destroy(self);
    }

    /// IdleTask overrides.
    #[inline]
    pub unsafe fn run(&self, deadline_in_seconds: f64) {
        if self.try_run(Ptr::null()) {
            self.p().cast::<CancelableIdleFuncTask>().run_internal(deadline_in_seconds);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableIdleTaskVtable {
    pub destroy: unsafe fn(*mut CancelableIdleTask),
    pub delete: unsafe fn(*mut CancelableIdleTask),
    pub run: unsafe fn(*mut CancelableIdleTask, f64),
    pub run_internal: unsafe fn(*mut CancelableIdleTask, f64),
}

#[cfg(not(feature = "libv8.so"))]
pub static CANCELABLE_IDLE_TASK_VTABLE: rt::Const<(rt::VTable<CancelableIdleTaskVtable>, rt::VTable<IdleTaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: CancelableIdleTaskVtable {
                destroy: |p0| unsafe { (*p0).destroy() },
                delete: |p0| unsafe {
                    (*p0).destroy();
                    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
                },
                run: |p0, p1| unsafe { (*p0).run(p1) },
                run_internal: |p0, p1| rt::pure_virtual(),
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(CancelableIdleTask, base_idle_task) as isize),
            type_info: ptr::null(),
            slots: IdleTaskVtable {
                destroy: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(CancelableIdleTask, base_idle_task))
                        .cast::<CancelableIdleTask>()
                        .destroy()
                },
                delete: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(CancelableIdleTask, base_idle_task))
                        .cast::<CancelableIdleTask>()
                        .destroy();
                    rt::operator_delete(
                        Ptr::new(p0 as *mut u8)
                            .sub(offset_of!(CancelableIdleTask, base_idle_task))
                            .cast::<rt::c_void>(),
                    );
                },
                run: |p0, p1| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(CancelableIdleTask, base_idle_task))
                        .cast::<CancelableIdleTask>()
                        .run(p1)
                },
            },
        },
    ));

impl Cancelable {
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CANCELABLE_VTABLE));
        // The following check is needed to avoid calling an already terminated
        // manager object. This happens when the manager cancels all pending tasks
        // in {cancel_and_wait} only before destroying the manager object.
        let mut previous = CancelableStatus::Waiting;
        if self.try_run(previous.p()) || matches!(previous, CancelableStatus::Running) {
            self.parent.remove_finished_task(self.id);
        }
    }
}

impl CancelableTaskManager {
    pub unsafe fn construct(&self) {
        self.m().task_id_counter = Self::INVALID_TASK_ID;
        self.m().cancelable_tasks = UnorderedMapCancelable::new();
        self.cancelable_tasks_barrier.construct();
        self.mutex.construct();
        self.m().canceled = false;
    }

    pub unsafe fn destroy(&self) {
        // It is required that {cancel_and_wait} is called before the manager object is
        // destroyed. This guarantees that all tasks managed by this
        // {CancelableTaskManager} are either canceled or finished their execution
        // when the {CancelableTaskManager} dies.
        check!(self.canceled, c"canceled_");
        self.mutex.destroy();
        self.cancelable_tasks_barrier.destroy();
        self.cancelable_tasks.destroy_2();
    }

    /// Registers a new cancelable {task}. Returns the unique {id} of the task that
    /// can be used to try to abort a task by calling {Abort}.
    /// If {Register} is called after {cancel_and_wait}, then the task will be
    /// aborted immediately.
    /// {Register} should only be called by the thread which owns the
    /// {CancelableTaskManager}, or by a task which is managed by the
    /// {CancelableTaskManager}.
    pub unsafe fn register(&self, task: Ptr<Cancelable>) -> usize {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.canceled {
            // The CancelableTaskManager has already been canceled. Therefore we mark
            // the new task immediately as canceled so that it does not get executed.
            task.cancel();
            return Self::INVALID_TASK_ID;
        }
        self.m().task_id_counter = self.task_id_counter.wrapping_add(1);
        let id = self.task_id_counter;
        // Id overflows are not supported.
        let _cmp = Self::INVALID_TASK_ID != id;
        rt::check!(_cmp, v8_fatal, c"kInvalidTaskId != id");
        check!(!self.canceled, c"!canceled_");
        *self.cancelable_tasks.index_copy_2(id.p()).m() = task;
        id
    }

    /// Only called by {Cancelable} destructor. The task is done with executing,
    /// but needs to be removed.
    pub unsafe fn remove_finished_task(&self, id: usize) {
        let _cmp = Self::INVALID_TASK_ID != id;
        rt::check!(_cmp, v8_fatal, c"kInvalidTaskId != id");
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.cancelable_tasks.erase_value(id.p());
        // DCHECK_NE(0u, removed);
        self.cancelable_tasks_barrier.notify_one();
    }

    /// Try to abort running a task identified by {id}.
    pub unsafe fn try_abort(&self, id: usize) -> TryAbortResult {
        let _cmp = Self::INVALID_TASK_ID != id;
        rt::check!(_cmp, v8_fatal, c"kInvalidTaskId != id");
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let entry = self.cancelable_tasks.find_mut_2(id.p());
        if !eq(entry, self.cancelable_tasks.end_mut()) {
            let value = entry.second;
            if value.cancel() {
                // Cannot call remove_finished_task here because of recursive locking.
                self.cancelable_tasks.erase(entry);
                self.cancelable_tasks_barrier.notify_one();
                return TryAbortResult::TaskAborted;
            } else {
                return TryAbortResult::TaskRunning;
            }
        }
        TryAbortResult::TaskRemoved
    }

    /// Cancels all remaining registered tasks and waits for tasks that are
    /// already running. This disallows subsequent Register calls.
    pub unsafe fn cancel_and_wait(&self) {
        // Clean up all cancelable fore- and background tasks. Tasks are canceled on
        // the way if possible, i.e., if they have not started yet.  After each round
        // of canceling we wait for the background tasks that have already been
        // started.
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.m().canceled = true;
        // Cancelable tasks could be running or could potentially register new
        // tasks, requiring a loop here.
        while !self.cancelable_tasks.empty() {
            let it = self.cancelable_tasks.begin_mut();
            while !eq(it, self.cancelable_tasks.end_mut()) {
                let current = it;
                // We need to get to the next element before erasing the current.
                it.inc();
                if current.second.cancel() {
                    self.cancelable_tasks.erase(current);
                }
            }
            // Wait for already running background tasks.
            if !self.cancelable_tasks.empty() {
                self.cancelable_tasks_barrier.wait(self.mutex.p());
            }
        }
    }

    /// Tries to cancel all remaining registered tasks. The return value indicates
    /// whether
    ///
    /// 1) No tasks were registered (TaskRemoved), or
    ///
    /// 2) There is at least one remaining task that couldn't be cancelled
    /// (TaskRunning), or
    ///
    /// 3) All registered tasks were cancelled (TaskAborted).
    pub unsafe fn try_abort_all(&self) -> TryAbortResult {
        // Clean up all cancelable fore- and background tasks. Tasks are canceled on
        // the way if possible, i.e., if they have not started yet.
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.cancelable_tasks.empty() {
            return TryAbortResult::TaskRemoved;
        }
        let mut it = self.cancelable_tasks.begin_mut();
        while !eq(it, self.cancelable_tasks.end_mut()) {
            if it.second.cancel() {
                it = self.cancelable_tasks.erase(it);
            } else {
                it.inc();
            }
        }
        if self.cancelable_tasks.empty() { TryAbortResult::TaskAborted } else { TryAbortResult::TaskRunning }
    }
}

impl CancelableTask {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.construct_from_cancelable_task_manager(isolate.cancelable_task_manager());
    }

    pub unsafe fn construct_from_cancelable_task_manager(&self, manager: Ptr<CancelableTaskManager>) {
        Cancelable::construct(self, manager);
        self.m().base_task = Task::new();
        self.m().vptr = Ptr::new(rt::table!(CANCELABLE_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(CANCELABLE_TASK_VTABLE, 1));
    }
}

impl CancelableIdleTask {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.construct_from_cancelable_task_manager(isolate.cancelable_task_manager());
    }

    pub unsafe fn construct_from_cancelable_task_manager(&self, manager: Ptr<CancelableTaskManager>) {
        Cancelable::construct(self, manager);
        self.m().base_idle_task = IdleTask::new();
        self.m().vptr = Ptr::new(rt::table!(CANCELABLE_IDLE_TASK_VTABLE));
        self.m().base_idle_task.vptr = Ptr::new(rt::table!(CANCELABLE_IDLE_TASK_VTABLE, 1));
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/tasks/cancelable_task.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
