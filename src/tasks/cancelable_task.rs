// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tasks/cancelable-task.cc, src/tasks/cancelable-task.h

use crate::include::v8_platform::{IdleTask, IdleTask_vtable, Task, Task_vtable};
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr_atomic_d82f7};
use crate::lib::__atomic::memory_order::{memory_order_acq_rel, memory_order_acquire};
use crate::lib::__hash_table::{__hash_iterator, __hash_node_6213};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, __hash_map_iterator, unordered_map_usize_Cancelable_ptr};
use crate::src::base::logging::{CmpNEImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::execution::isolate::Isolate;
use crate::src::tasks::task_utils::CancelableIdleFuncTask;
use rt::offset_of;

impl Cancelable {
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const Cancelable_VTABLE.0.0.slots as *const rt::Table;
        // The following check is needed to avoid calling an already terminated
        // manager object. This happens when the manager cancels all pending tasks
        // in {CancelAndWait} only before destroying the manager object.
        let mut previous: Cancelable_Status = 0;
        if Self::TryRun(this, &raw mut previous) || previous == Self::kRunning {
            CancelableTaskManager::RemoveFinishedTask((*this).parent_, (*this).id_);
        }
    }
}

impl CancelableTaskManager {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).task_id_counter_ = Self::kInvalidTaskId;
        (*this).cancelable_tasks_ = unordered_map_usize_Cancelable_ptr::new();
        ConditionVariable::ctor(&raw mut (*this).cancelable_tasks_barrier_);
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).canceled_ = false;
    }

    pub unsafe fn dtor(this: *mut Self) {
        // It is required that {CancelAndWait} is called before the manager object is
        // destroyed. This guarantees that all tasks managed by this
        // {CancelableTaskManager} are either canceled or finished their execution
        // when the {CancelableTaskManager} dies.
        rt::check!((*this).canceled_, V8_Fatal, c"canceled_");
        Mutex::dtor(&raw mut (*this).mutex_);
        ConditionVariable::dtor(&raw mut (*this).cancelable_tasks_barrier_);
        unordered_map_usize_Cancelable_ptr::__Cr_dtor_0fbf7(&raw mut (*this).cancelable_tasks_);
    }

    /// Registers a new cancelable {task}. Returns the unique {id} of the task that
    /// can be used to try to abort a task by calling {Abort}.
    /// If {Register} is called after {CancelAndWait}, then the task will be
    /// aborted immediately.
    /// {Register} should only be called by the thread which owns the
    /// {CancelableTaskManager}, or by a task which is managed by the
    /// {CancelableTaskManager}.
    pub unsafe fn Register(this: *mut Self, task: *mut Cancelable) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if (*this).canceled_ {
            // The CancelableTaskManager has already been canceled. Therefore we mark
            // the new task immediately as canceled so that it does not get executed.
            Cancelable::Cancel(task);
            return Self::kInvalidTaskId;
        }
        (*this).task_id_counter_ = (*this).task_id_counter_.wrapping_add(1);
        let id = (*this).task_id_counter_;
        // Id overflows are not supported.
        let _cmp = CmpNEImpl_usize_usize(Self::kInvalidTaskId, id);
        rt::check!(_cmp, V8_Fatal, c"kInvalidTaskId != id");
        rt::check!(!(*this).canceled_, V8_Fatal, c"!canceled_");
        *unordered_map_usize_Cancelable_ptr::__Cr_op_index_usize_ref_89ea6(
            &raw mut (*this).cancelable_tasks_,
            &raw const id,
        ) = task;
        id
    }

    /// Only called by {Cancelable} destructor. The task is done with executing,
    /// but needs to be removed.
    pub unsafe fn RemoveFinishedTask(this: *mut Self, id: usize) {
        let _cmp = CmpNEImpl_usize_usize(Self::kInvalidTaskId, id);
        rt::check!(_cmp, V8_Fatal, c"kInvalidTaskId != id");
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        unordered_map_usize_Cancelable_ptr::__Cr_erase_usize_ref_6d37f(
            &raw mut (*this).cancelable_tasks_,
            &raw const id,
        );
        ConditionVariable::NotifyOne(&raw mut (*this).cancelable_tasks_barrier_);
    }

    /// Try to abort running a task identified by {id}.
    pub unsafe fn TryAbort(this: *mut Self, id: usize) -> TryAbortResult {
        let _cmp = CmpNEImpl_usize_usize(Self::kInvalidTaskId, id);
        rt::check!(_cmp, V8_Fatal, c"kInvalidTaskId != id");
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let entry = unordered_map_usize_Cancelable_ptr::__Cr_find_usize_ref_ddded(
            &raw mut (*this).cancelable_tasks_,
            &raw const id,
        );
        if !__Cr_op_eq_T_T_95895::<usize, *mut Cancelable>(
            entry,
            unordered_map_usize_Cancelable_ptr::end(&raw mut (*this).cancelable_tasks_),
        ) {
            let value = (*entry.op_arrow()).second;
            if Cancelable::Cancel(value) {
                // Cannot call RemoveFinishedTask here because of recursive locking.
                unordered_map_usize_Cancelable_ptr::__Cr_erase_T_d10a5(&raw mut (*this).cancelable_tasks_, entry);
                ConditionVariable::NotifyOne(&raw mut (*this).cancelable_tasks_barrier_);
                return try_abort_result::kTaskAborted;
            } else {
                return try_abort_result::kTaskRunning;
            }
        }
        try_abort_result::kTaskRemoved
    }

    /// Cancels all remaining registered tasks and waits for tasks that are
    /// already running. This disallows subsequent Register calls.
    pub unsafe fn CancelAndWait(this: *mut Self) {
        // Clean up all cancelable fore- and background tasks. Tasks are canceled on
        // the way if possible, i.e., if they have not started yet.  After each round
        // of canceling we wait for the background tasks that have already been
        // started.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        (*this).canceled_ = true;
        // Cancelable tasks could be running or could potentially register new
        // tasks, requiring a loop here.
        while !unordered_map_usize_Cancelable_ptr::empty(&raw const (*this).cancelable_tasks_) {
            let mut it = unordered_map_usize_Cancelable_ptr::begin(&raw mut (*this).cancelable_tasks_);
            while !__Cr_op_eq_T_T_95895::<usize, *mut Cancelable>(
                it,
                unordered_map_usize_Cancelable_ptr::end(&raw mut (*this).cancelable_tasks_),
            ) {
                let current = it;
                // We need to get to the next element before erasing the current.
                __hash_map_iterator::<__hash_iterator<*mut __hash_node_6213>>::op_inc(&raw mut it);
                if Cancelable::Cancel((*current.op_arrow()).second) {
                    unordered_map_usize_Cancelable_ptr::__Cr_erase_T_d10a5(&raw mut (*this).cancelable_tasks_, current);
                }
            }
            // Wait for already running background tasks.
            if !unordered_map_usize_Cancelable_ptr::empty(&raw const (*this).cancelable_tasks_) {
                ConditionVariable::Wait(&raw mut (*this).cancelable_tasks_barrier_, &raw mut (*this).mutex_);
            }
        }
    }

    /// Tries to cancel all remaining registered tasks. The return value indicates
    /// whether
    ///
    /// 1) No tasks were registered (kTaskRemoved), or
    ///
    /// 2) There is at least one remaining task that couldn't be cancelled
    /// (kTaskRunning), or
    ///
    /// 3) All registered tasks were cancelled (kTaskAborted).
    pub unsafe fn TryAbortAll(this: *mut Self) -> TryAbortResult {
        // Clean up all cancelable fore- and background tasks. Tasks are canceled on
        // the way if possible, i.e., if they have not started yet.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if unordered_map_usize_Cancelable_ptr::empty(&raw const (*this).cancelable_tasks_) {
            return try_abort_result::kTaskRemoved;
        }
        let mut it = unordered_map_usize_Cancelable_ptr::begin(&raw mut (*this).cancelable_tasks_);
        while !__Cr_op_eq_T_T_95895::<usize, *mut Cancelable>(
            it,
            unordered_map_usize_Cancelable_ptr::end(&raw mut (*this).cancelable_tasks_),
        ) {
            if Cancelable::Cancel((*it.op_arrow()).second) {
                it = unordered_map_usize_Cancelable_ptr::__Cr_erase_T_d10a5(&raw mut (*this).cancelable_tasks_, it);
            } else {
                __hash_map_iterator::<__hash_iterator<*mut __hash_node_6213>>::op_inc(&raw mut it);
            }
        }
        if unordered_map_usize_Cancelable_ptr::empty(&raw const (*this).cancelable_tasks_) {
            try_abort_result::kTaskAborted
        } else {
            try_abort_result::kTaskRunning
        }
    }
}

impl CancelableTask {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        Self::ctor_CancelableTaskManager_ptr(this, Isolate::cancelable_task_manager(isolate));
    }

    pub unsafe fn ctor_CancelableTaskManager_ptr(this: *mut Self, manager: *mut CancelableTaskManager) {
        Cancelable::ctor(this as *mut Cancelable, manager);
        (*this).base_Task = Task::new();
        (*this).base_Cancelable.vptr = &raw const CancelableTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_Task.vptr = &raw const CancelableTask_VTABLE.0.1.slots as *const rt::Table;
    }
}

impl CancelableIdleTask {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        Self::ctor_CancelableTaskManager_ptr(this, Isolate::cancelable_task_manager(isolate));
    }

    pub unsafe fn ctor_CancelableTaskManager_ptr(this: *mut Self, manager: *mut CancelableTaskManager) {
        Cancelable::ctor(this as *mut Cancelable, manager);
        (*this).base_IdleTask = IdleTask::new();
        (*this).base_Cancelable.vptr = &raw const CancelableIdleTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_IdleTask.vptr = &raw const CancelableIdleTask_VTABLE.0.1.slots as *const rt::Table;
    }
}

/// The possible outcomes of trying to abort a job are:
/// (1) The task is already finished running or was canceled before and
///     thus has been removed from the manager.
/// (2) The task is currently running and cannot be canceled anymore.
/// (3) The task is not yet running (or finished) so it is canceled and
///     removed.
pub type TryAbortResult = i32;
pub mod try_abort_result {
    pub const kTaskRemoved: i32 = 0;
    pub const kTaskRunning: i32 = 1;
    pub const kTaskAborted: i32 = 2;
}

/// Keeps track of cancelable tasks. It is possible to register and remove tasks
/// from any fore- and background task/thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTaskManager {
    /// To mitigate the ABA problem, the api refers to tasks through an id.
    pub task_id_counter_: usize,
    /// A set of cancelable tasks that are currently registered.
    pub cancelable_tasks_: unordered_map_usize_Cancelable_ptr,
    /// Mutex and condition variable enabling concurrent register and removing, as
    /// well as waiting for background tasks on {CancelAndWait}.
    pub cancelable_tasks_barrier_: ConditionVariable,
    pub mutex_: Mutex,
    pub canceled_: bool,
}

impl CancelableTaskManager {
    pub const kInvalidTaskId: usize = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cancelable_vtable {
    pub destroy: unsafe fn(*mut Cancelable),
    pub delete: unsafe fn(*mut Cancelable),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cancelable {
    pub vptr: *const rt::Table,
    pub parent_: *mut CancelableTaskManager,
    pub status_: __Cr_atomic_d82f7<u32>,
    pub id_: usize,
}

pub static Cancelable_VTABLE: rt::Const<(rt::VTable<Cancelable_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Cancelable_vtable {
        destroy: Cancelable::dtor,
        delete: |p0| unsafe {
            Cancelable::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl Cancelable {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, parent: *mut CancelableTaskManager) {
        (*this).vptr = &raw const Cancelable_VTABLE.0.0.slots as *const rt::Table;
        (*this).parent_ = parent;
        (*this).status_ = <__Cr_atomic_d82f7<u32>>::__Cr_new_T_e4ee5(Self::kWaiting);
        (*this).id_ = CancelableTaskManager::Register(parent, this);
    }

    /// Never invoke after handing over the task to the platform! The reason is
    /// that {Cancelable} is used in combination with {v8::Task} and handed to
    /// a platform. This step transfers ownership to the platform, which destroys
    /// the task after running it. Since the exact time is not known, we cannot
    /// access the object after handing it to a platform.
    #[inline]
    pub unsafe fn id(this: *mut Self) -> usize { (*this).id_ }
}

/// Identifies the state a cancelable task is in:
/// |kWaiting|: The task is scheduled and waiting to be executed. {TryRun} will
///   succeed.
/// |kCanceled|: The task has been canceled. {TryRun} will fail.
/// |kRunning|: The task is currently running and cannot be canceled anymore.
pub type Cancelable_Status = u32;
impl Cancelable {
    pub const kWaiting: Cancelable_Status = 0;
    pub const kCanceled: Cancelable_Status = 1;
    pub const kRunning: Cancelable_Status = 2;

    #[inline]
    pub unsafe fn TryRun(this: *mut Self, previous: *mut Cancelable_Status) -> bool {
        Self::CompareExchangeStatus(this, Self::kWaiting, Self::kRunning, previous)
    }

    /// Use {CancelableTaskManager} to abort a task that has not yet been
    /// executed.
    #[inline]
    pub unsafe fn Cancel(this: *mut Self) -> bool {
        Self::CompareExchangeStatus(this, Self::kWaiting, Self::kCanceled, std::ptr::null_mut::<Cancelable_Status>())
    }

    #[inline]
    pub unsafe fn CompareExchangeStatus(
        this: *mut Self,
        mut expected: Cancelable_Status,
        desired: Cancelable_Status,
        previous: *mut Cancelable_Status,
    ) -> bool {
        // {compare_exchange_strong} updates {expected}.
        let success = <__Cr___atomic_base_65f19<u32>>::compare_exchange_strong_memory_order(
            &raw mut (*this).status_.base,
            &raw mut expected,
            desired,
            memory_order_acq_rel,
            memory_order_acquire,
        );
        if !previous.is_null() {
            *previous = expected;
        }
        success
    }
}

/// Multiple inheritance can be used because Task is a pure interface.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTask {
    pub base_Cancelable: Cancelable,
    pub base_Task: Task,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableTask_vtable {
    pub destroy: unsafe fn(*mut CancelableTask),
    pub delete: unsafe fn(*mut CancelableTask),
    pub Run: unsafe fn(*mut CancelableTask),
    pub RunInternal: unsafe fn(*mut CancelableTask),
}

pub static CancelableTask_VTABLE: rt::Const<(rt::VTable<CancelableTask_vtable>, rt::VTable<Task_vtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: CancelableTask_vtable {
                destroy: CancelableTask::dtor,
                delete: |p0| unsafe {
                    CancelableTask::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                Run: CancelableTask::Run,
                RunInternal: |p0| rt::pure_virtual(),
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(CancelableTask, base_Task) as isize),
            type_info: std::ptr::null(),
            slots: Task_vtable {
                destroy: |p0| unsafe {
                    CancelableTask::dtor(
                        (p0 as *mut u8).sub(offset_of!(CancelableTask, base_Task)) as *mut CancelableTask
                    )
                },
                delete: |p0| unsafe {
                    CancelableTask::dtor(
                        (p0 as *mut u8).sub(offset_of!(CancelableTask, base_Task)) as *mut CancelableTask
                    );
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(CancelableTask, base_Task)) as *mut rt::c_void);
                },
                Run: |p0| unsafe {
                    CancelableTask::Run(
                        (p0 as *mut u8).sub(offset_of!(CancelableTask, base_Task)) as *mut CancelableTask
                    )
                },
            },
        },
    ));

impl CancelableTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Task::dtor(&raw mut (*this).base_Task);
        Cancelable::dtor(this as *mut Cancelable);
    }

    /// Task overrides.
    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        if Cancelable::TryRun(this as *mut Cancelable, std::ptr::null_mut::<Cancelable_Status>()) {
            ((**(this as *const *const CancelableTask_vtable)).RunInternal)(this);
        }
    }
}

/// Multiple inheritance can be used because IdleTask is a pure interface.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableIdleTask {
    pub base_Cancelable: Cancelable,
    pub base_IdleTask: IdleTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CancelableIdleTask_vtable {
    pub destroy: unsafe fn(*mut CancelableIdleTask),
    pub delete: unsafe fn(*mut CancelableIdleTask),
    pub Run: unsafe fn(*mut CancelableIdleTask, f64),
    pub RunInternal: unsafe fn(*mut CancelableIdleTask, f64),
}

pub static CancelableIdleTask_VTABLE: rt::Const<(rt::VTable<CancelableIdleTask_vtable>, rt::VTable<IdleTask_vtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: CancelableIdleTask_vtable {
                destroy: CancelableIdleTask::dtor,
                delete: |p0| unsafe {
                    CancelableIdleTask::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                Run: CancelableIdleTask::Run,
                RunInternal: |p0, p1| rt::pure_virtual(),
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(CancelableIdleTask, base_IdleTask) as isize),
            type_info: std::ptr::null(),
            slots: IdleTask_vtable {
                destroy: |p0| unsafe {
                    CancelableIdleTask::dtor(
                        (p0 as *mut u8).sub(offset_of!(CancelableIdleTask, base_IdleTask)) as *mut CancelableIdleTask
                    )
                },
                delete: |p0| unsafe {
                    CancelableIdleTask::dtor(
                        (p0 as *mut u8).sub(offset_of!(CancelableIdleTask, base_IdleTask)) as *mut CancelableIdleTask
                    );
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(CancelableIdleTask, base_IdleTask)) as *mut rt::c_void
                    );
                },
                Run: |p0, p1| unsafe {
                    CancelableIdleTask::Run(
                        (p0 as *mut u8).sub(offset_of!(CancelableIdleTask, base_IdleTask)) as *mut CancelableIdleTask,
                        p1,
                    )
                },
            },
        },
    ));

impl CancelableIdleTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        IdleTask::dtor(&raw mut (*this).base_IdleTask);
        Cancelable::dtor(this as *mut Cancelable);
    }

    /// IdleTask overrides.
    #[inline]
    pub unsafe fn Run(this: *mut Self, deadline_in_seconds: f64) {
        if Cancelable::TryRun(this as *mut Cancelable, std::ptr::null_mut::<Cancelable_Status>()) {
            CancelableIdleFuncTask::RunInternal(this as *mut CancelableIdleFuncTask, deadline_in_seconds);
        }
    }
}
