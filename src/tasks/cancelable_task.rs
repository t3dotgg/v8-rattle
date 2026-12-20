// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tasks/cancelable-task.cc, src/tasks/cancelable-task.h

use crate::include::v8_maybe::Destroy;
use crate::include::v8_platform::{IdleTask, IdleTaskVtable, Task, TaskVtable};
use crate::lib::atomic::{
    AtomicCancelableStatus, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_ACQ_REL, __atomic_base, __cxx_atomic_base_impl,
};
use crate::lib::hash_table::{HashNodeCancelable, __hash_iterator};
use crate::lib::memory::Delete;
use crate::lib::unordered_map::{UnorderedMapCancelable, __hash_map_iterator, eq};
use crate::src::base::lazy_instance::Construct;
use crate::src::base::logging::{check, check_ne};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::execution::isolate::Isolate;
use crate::src::tasks::task_utils::CancelableIdleFuncTask;
use rt::offset_of;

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
    pub vptr: *const rt::Table,
    pub parent: *mut CancelableTaskManager,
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
    pub unsafe fn construct(this: *mut Self, parent: *mut CancelableTaskManager) {
        (*this).vptr = rt::table!(CANCELABLE_VTABLE);
        (*this).parent = parent;
        (*this).status = AtomicCancelableStatus::from_d(CancelableStatus::Waiting);
        (*this).id = CancelableTaskManager::register(parent, this);
    }

    /// Never invoke after handing over the task to the platform! The reason is
    /// that {Cancelable} is used in combination with {v8::Task} and handed to
    /// a platform. This step transfers ownership to the platform, which destroys
    /// the task after running it. Since the exact time is not known, we cannot
    /// access the object after handing it to a platform.
    #[inline]
    pub unsafe fn id(this: *mut Self) -> usize { (*this).id }

    #[inline]
    pub unsafe fn try_run(this: *mut Self, previous: *mut CancelableStatus) -> bool {
        Self::compare_exchange_status(this, CancelableStatus::Waiting, CancelableStatus::Running, previous)
    }

    /// Use {CancelableTaskManager} to abort a task that has not yet been
    /// executed.
    #[inline]
    pub unsafe fn cancel(this: *mut Self) -> bool {
        Self::compare_exchange_status(
            this,
            CancelableStatus::Waiting,
            CancelableStatus::Canceled,
            std::ptr::null_mut::<CancelableStatus>(),
        )
    }

    #[inline]
    pub unsafe fn compare_exchange_status(
        this: *mut Self,
        mut expected: CancelableStatus,
        desired: CancelableStatus,
        previous: *mut CancelableStatus,
    ) -> bool {
        // {compare_exchange_strong} updates {expected}.
        let success =
            __atomic_base::<CancelableStatus, __cxx_atomic_base_impl<CancelableStatus>>::compare_exchange_strong_with_f(
                &raw mut (*this).status.base,
                &raw mut expected,
                desired,
                MEMORY_ORDER_ACQ_REL,
                MEMORY_ORDER_ACQUIRE,
            );
        if !previous.is_null() {
            *previous = expected;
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
    type_info: std::ptr::null(),
    slots: CancelableVtable {
        destroy: Cancelable::destroy,
        delete: |p0| unsafe {
            Cancelable::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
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

impl CancelableTask {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CancelableTaskVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Task::destroy(&raw mut (*this).base_task);
        Cancelable::destroy(this as *mut Cancelable);
    }
}

rt::forward!(CancelableTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl CancelableTask {
    /// Task overrides.
    #[inline]
    pub unsafe fn run(this: *mut Self) {
        if Cancelable::try_run(this as *mut Cancelable, std::ptr::null_mut::<CancelableStatus>()) {
            Self::run_internal(this);
        }
    }

    #[inline(always)]
    pub unsafe fn run_internal(this: *mut Self) {
        ((**(this as *const *const CancelableTaskVtable)).run_internal)(this)
    }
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
            type_info: std::ptr::null(),
            slots: CancelableTaskVtable {
                destroy: CancelableTask::destroy,
                delete: |p0| unsafe {
                    CancelableTask::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                run: CancelableTask::run,
                run_internal: |p0| rt::pure_virtual(),
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(CancelableTask, base_task) as isize),
            type_info: std::ptr::null(),
            slots: TaskVtable {
                destroy: |p0| unsafe {
                    CancelableTask::destroy(
                        (p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask
                    )
                },
                delete: |p0| unsafe {
                    CancelableTask::destroy(
                        (p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask
                    );
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut rt::c_void);
                },
                run: |p0| unsafe {
                    CancelableTask::run(
                        (p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask
                    )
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

impl CancelableIdleTask {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CancelableIdleTaskVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IdleTask::destroy(&raw mut (*this).base_idle_task);
        Cancelable::destroy(this as *mut Cancelable);
    }
}

rt::forward!(CancelableIdleTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl CancelableIdleTask {
    /// IdleTask overrides.
    #[inline]
    pub unsafe fn run(this: *mut Self, deadline_in_seconds: f64) {
        if Cancelable::try_run(this as *mut Cancelable, std::ptr::null_mut::<CancelableStatus>()) {
            CancelableIdleFuncTask::run_internal(this as *mut CancelableIdleFuncTask, deadline_in_seconds);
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
            type_info: std::ptr::null(),
            slots: CancelableIdleTaskVtable {
                destroy: CancelableIdleTask::destroy,
                delete: |p0| unsafe {
                    CancelableIdleTask::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                run: CancelableIdleTask::run,
                run_internal: |p0, p1| rt::pure_virtual(),
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(CancelableIdleTask, base_idle_task) as isize),
            type_info: std::ptr::null(),
            slots: IdleTaskVtable {
                destroy: |p0| unsafe {
                    CancelableIdleTask::destroy(
                        (p0 as *mut u8).sub(offset_of!(CancelableIdleTask, base_idle_task)) as *mut CancelableIdleTask
                    )
                },
                delete: |p0| unsafe {
                    CancelableIdleTask::destroy(
                        (p0 as *mut u8).sub(offset_of!(CancelableIdleTask, base_idle_task)) as *mut CancelableIdleTask
                    );
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(CancelableIdleTask, base_idle_task)) as *mut rt::c_void
                    );
                },
                run: |p0, p1| unsafe {
                    CancelableIdleTask::run(
                        (p0 as *mut u8).sub(offset_of!(CancelableIdleTask, base_idle_task)) as *mut CancelableIdleTask,
                        p1,
                    )
                },
            },
        },
    ));

impl Cancelable {
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(CANCELABLE_VTABLE);
        // The following check is needed to avoid calling an already terminated
        // manager object. This happens when the manager cancels all pending tasks
        // in {cancel_and_wait} only before destroying the manager object.
        let mut previous = CancelableStatus::Waiting;
        if Self::try_run(this, &raw mut previous) || matches!(previous, CancelableStatus::Running) {
            CancelableTaskManager::remove_finished_task((*this).parent, (*this).id);
        }
    }
}

impl CancelableTaskManager {
    pub unsafe fn construct(this: *mut Self) {
        (*this).task_id_counter = Self::INVALID_TASK_ID;
        (*this).cancelable_tasks = UnorderedMapCancelable::new();
        ConditionVariable::construct(&raw mut (*this).cancelable_tasks_barrier);
        Mutex::construct(&raw mut (*this).mutex);
        (*this).canceled = false;
    }
}

rt::forward!(CancelableTaskManager as Construct: construct(this: *mut Self) = Self::construct);

impl CancelableTaskManager {
    pub unsafe fn destroy(this: *mut Self) {
        // It is required that {cancel_and_wait} is called before the manager object is
        // destroyed. This guarantees that all tasks managed by this
        // {CancelableTaskManager} are either canceled or finished their execution
        // when the {CancelableTaskManager} dies.
        check!((*this).canceled, c"canceled_");
        Mutex::destroy(&raw mut (*this).mutex);
        ConditionVariable::destroy(&raw mut (*this).cancelable_tasks_barrier);
        UnorderedMapCancelable::destroy(&raw mut (*this).cancelable_tasks);
    }
}

rt::forward!(CancelableTaskManager as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl CancelableTaskManager {
    /// Registers a new cancelable {task}. Returns the unique {id} of the task that
    /// can be used to try to abort a task by calling {Abort}.
    /// If {Register} is called after {cancel_and_wait}, then the task will be
    /// aborted immediately.
    /// {Register} should only be called by the thread which owns the
    /// {CancelableTaskManager}, or by a task which is managed by the
    /// {CancelableTaskManager}.
    pub unsafe fn register(this: *mut Self, task: *mut Cancelable) -> usize {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if (*this).canceled {
            // The CancelableTaskManager has already been canceled. Therefore we mark
            // the new task immediately as canceled so that it does not get executed.
            Cancelable::cancel(task);
            return Self::INVALID_TASK_ID;
        }
        (*this).task_id_counter = (*this).task_id_counter.wrapping_add(1);
        let id = (*this).task_id_counter;
        // Id overflows are not supported.
        check_ne!(id);
        check!(!(*this).canceled, c"!canceled_");
        *UnorderedMapCancelable::index_copy_4(&raw mut (*this).cancelable_tasks, &raw const id) = task;
        id
    }

    /// Only called by {Cancelable} destructor. The task is done with executing,
    /// but needs to be removed.
    pub unsafe fn remove_finished_task(this: *mut Self, id: usize) {
        check_ne!(id);
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        UnorderedMapCancelable::erase_k(&raw mut (*this).cancelable_tasks, &raw const id);
        ConditionVariable::notify_one(&raw mut (*this).cancelable_tasks_barrier);
    }

    /// Try to abort running a task identified by {id}.
    pub unsafe fn try_abort(this: *mut Self, id: usize) -> TryAbortResult {
        check_ne!(id);
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let entry = UnorderedMapCancelable::find_mut(&raw mut (*this).cancelable_tasks, &raw const id);
        if !eq::<usize, *mut Cancelable>(entry, UnorderedMapCancelable::end_mut(&raw mut (*this).cancelable_tasks)) {
            let value = (*entry.arrow()).second;
            if Cancelable::cancel(value) {
                // Cannot call remove_finished_task here because of recursive locking.
                UnorderedMapCancelable::erase(&raw mut (*this).cancelable_tasks, entry);
                ConditionVariable::notify_one(&raw mut (*this).cancelable_tasks_barrier);
                return TryAbortResult::TaskAborted;
            } else {
                return TryAbortResult::TaskRunning;
            }
        }
        TryAbortResult::TaskRemoved
    }

    /// Cancels all remaining registered tasks and waits for tasks that are
    /// already running. This disallows subsequent Register calls.
    pub unsafe fn cancel_and_wait(this: *mut Self) {
        // Clean up all cancelable fore- and background tasks. Tasks are canceled on
        // the way if possible, i.e., if they have not started yet.  After each round
        // of canceling we wait for the background tasks that have already been
        // started.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        (*this).canceled = true;
        // Cancelable tasks could be running or could potentially register new
        // tasks, requiring a loop here.
        while !UnorderedMapCancelable::empty(&raw const (*this).cancelable_tasks) {
            let mut it = UnorderedMapCancelable::begin_mut(&raw mut (*this).cancelable_tasks);
            while !eq::<usize, *mut Cancelable>(it, UnorderedMapCancelable::end_mut(&raw mut (*this).cancelable_tasks))
            {
                let current = it;
                // We need to get to the next element before erasing the current.
                __hash_map_iterator::<__hash_iterator<*mut HashNodeCancelable>>::inc(&raw mut it);
                if Cancelable::cancel((*current.arrow()).second) {
                    UnorderedMapCancelable::erase(&raw mut (*this).cancelable_tasks, current);
                }
            }
            // Wait for already running background tasks.
            if !UnorderedMapCancelable::empty(&raw const (*this).cancelable_tasks) {
                ConditionVariable::wait(&raw mut (*this).cancelable_tasks_barrier, &raw mut (*this).mutex);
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
    pub unsafe fn try_abort_all(this: *mut Self) -> TryAbortResult {
        // Clean up all cancelable fore- and background tasks. Tasks are canceled on
        // the way if possible, i.e., if they have not started yet.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if UnorderedMapCancelable::empty(&raw const (*this).cancelable_tasks) {
            return TryAbortResult::TaskRemoved;
        }
        let mut it = UnorderedMapCancelable::begin_mut(&raw mut (*this).cancelable_tasks);
        while !eq::<usize, *mut Cancelable>(it, UnorderedMapCancelable::end_mut(&raw mut (*this).cancelable_tasks)) {
            if Cancelable::cancel((*it.arrow()).second) {
                it = UnorderedMapCancelable::erase(&raw mut (*this).cancelable_tasks, it);
            } else {
                __hash_map_iterator::<__hash_iterator<*mut HashNodeCancelable>>::inc(&raw mut it);
            }
        }
        if UnorderedMapCancelable::empty(&raw const (*this).cancelable_tasks) {
            TryAbortResult::TaskAborted
        } else {
            TryAbortResult::TaskRunning
        }
    }
}

impl CancelableTask {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        Self::construct_from_cancelable_task_manager(this, Isolate::cancelable_task_manager(isolate));
    }

    pub unsafe fn construct_from_cancelable_task_manager(this: *mut Self, manager: *mut CancelableTaskManager) {
        Cancelable::construct(this as *mut Cancelable, manager);
        (*this).base_task = Task::new();
        (*this).base_cancelable.vptr = rt::table!(CANCELABLE_TASK_VTABLE);
        (*this).base_task.vptr = rt::table!(CANCELABLE_TASK_VTABLE, 1);
    }
}

impl CancelableIdleTask {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        Self::construct_from_cancelable_task_manager(this, Isolate::cancelable_task_manager(isolate));
    }

    pub unsafe fn construct_from_cancelable_task_manager(this: *mut Self, manager: *mut CancelableTaskManager) {
        Cancelable::construct(this as *mut Cancelable, manager);
        (*this).base_idle_task = IdleTask::new();
        (*this).base_cancelable.vptr = rt::table!(CANCELABLE_IDLE_TASK_VTABLE);
        (*this).base_idle_task.vptr = rt::table!(CANCELABLE_IDLE_TASK_VTABLE, 1);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/tasks/cancelable_task.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
