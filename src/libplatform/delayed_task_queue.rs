// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/delayed-task-queue.cc, src/libplatform/delayed-task-queue.h

use crate::include::v8_platform::Task;
use crate::lib::map::{MapIteratorTask, MultimapTask};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::queue::QueueTask;
use crate::src::base::platform::time::{TimeConstants, TimeDelta};

/// DelayedTaskQueue provides queueing for immediate and delayed tasks. It does
/// not provide any guarantees about ordering of tasks, except that immediate
/// tasks will be run in the order that they are posted.
///
/// This class is not thread-safe, and should be guarded by a lock.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedTaskQueue {
    pub task_queue: QueueTask,
    pub delayed_task_queue: MultimapTask,
    pub terminated: bool,
    pub time_function: Option<unsafe fn() -> f64>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeNextTask {
    pub state: MaybeNextTaskEnum,
    pub task: unique_ptr<Task, default_delete<Task>>,
    pub wait_time: TimeDelta,
}

pub type MaybeNextTaskEnum = u32;
impl MaybeNextTask {
    pub const TASK: MaybeNextTaskEnum = 0;
    pub const WAIT_INDEFINITE: MaybeNextTaskEnum = 1;
    pub const WAIT_DELAYED: MaybeNextTaskEnum = 2;
    pub const TERMINATED: MaybeNextTaskEnum = 3;
}

impl rt::Destroy for MaybeNextTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaybeNextTask) { MaybeNextTask::destroy(this) }
}

#[cfg(not(feature = "libv8.so"))]
impl MaybeNextTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<Task, default_delete<Task>>::destroy::<(), (), ()>(&raw mut (*this).task);
    }
}

impl DelayedTaskQueue {
    pub unsafe fn construct(this: *mut Self, time_function: Option<unsafe fn() -> f64>) {
        (*this).task_queue = QueueTask::new();
        MultimapTask::construct(&raw mut (*this).delayed_task_queue);
        (*this).terminated = false;
        (*this).time_function = time_function;
    }

    pub unsafe fn destroy(this: *mut Self) {
        MultimapTask::destroy(&raw mut (*this).delayed_task_queue);
        QueueTask::destroy(&raw mut (*this).task_queue);
    }

    pub unsafe fn monotonically_increasing_time(this: *mut Self) -> f64 { rt::known((*this).time_function)() }

    /// Appends an immediate task to the queue. The queue takes ownership of
    /// |task|. Tasks appended via this method will be run in order.
    pub unsafe fn append(this: *mut Self, mut task: unique_ptr<Task, default_delete<Task>>) {
        let _task = rt::guard(&raw mut task);
        QueueTask::push(&raw mut (*this).task_queue, &raw mut task);
    }

    /// Appends a delayed task to the queue. There is no ordering guarantee
    /// provided regarding delayed tasks, both with respect to other delayed tasks
    /// and non-delayed tasks that were appended using Append().
    pub unsafe fn append_delayed(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
    ) {
        let _task = rt::guard(&raw mut task);
        let mut deadline = Self::monotonically_increasing_time(this) + delay_in_seconds;
        MultimapTask::emplace::<
            *mut f64,
            *mut unique_ptr<Task, default_delete<Task>>,
            unique_ptr<Task, default_delete<Task>>,
        >(&raw mut (*this).delayed_task_queue, &raw mut deadline, &raw mut task);
    }

    /// Returns the next task to process, or the amount of time to wait until the
    /// next delayed task.  Returns nullptr if the queue is terminated. Will return
    /// either an immediate task posted using Append() or a delayed task where the
    /// deadline has passed, according to the |time_function| provided in the
    /// constructor.
    pub unsafe fn try_get_next(this: *mut Self) -> MaybeNextTask {
        loop {
            // Move delayed tasks that have hit their deadline to the main queue.
            let now = Self::monotonically_increasing_time(this);
            loop {
                rt::scoped!(unique_ptr<Task, default_delete<Task>>, task = Self::pop_task_from_delayed_queue(this, now));
                if !task.to_bool() {
                    break;
                }
                QueueTask::push(&raw mut (*this).task_queue, &raw mut task);
            }
            if !QueueTask::empty(&raw const (*this).task_queue) {
                rt::scoped!(unique_ptr<Task, default_delete<Task>>, task = unique_ptr::<Task, default_delete<Task>>::new_move(QueueTask::front::<64>(&raw mut (*this).task_queue)));
                QueueTask::pop(&raw mut (*this).task_queue);
                return MaybeNextTask {
                    state: MaybeNextTask::TASK,
                    task: unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
                    wait_time: TimeDelta::new(),
                };
            }
            if (*this).terminated {
                return MaybeNextTask {
                    state: MaybeNextTask::TERMINATED,
                    task: unique_ptr::<Task, default_delete<Task>>::new(),
                    wait_time: TimeDelta::new(),
                };
            }
            if QueueTask::empty(&raw const (*this).task_queue)
                && !MultimapTask::empty(&raw const (*this).delayed_task_queue)
            {
                // Wait for the next delayed task or a newly posted task.
                let wait_in_seconds =
                    (*MapIteratorTask::arrow(&MultimapTask::begin_mut(&raw mut (*this).delayed_task_queue))).first
                        - now;
                return MaybeNextTask {
                    state: MaybeNextTask::WAIT_DELAYED,
                    task: unique_ptr::<Task, default_delete<Task>>::new(),
                    wait_time: TimeDelta::from_microseconds(rt::f64_to_isize(
                        TimeConstants::MICROSECONDS_PER_SECOND as f64 * wait_in_seconds,
                    )),
                };
            } else {
                return MaybeNextTask {
                    state: MaybeNextTask::WAIT_INDEFINITE,
                    task: unique_ptr::<Task, default_delete<Task>>::new(),
                    wait_time: TimeDelta::new(),
                };
            }
        }
    }

    /// Gets the next task from the delayed queue for which the deadline has passed
    /// according to |now|. Returns nullptr if no such task exists.
    pub unsafe fn pop_task_from_delayed_queue(this: *mut Self, now: f64) -> unique_ptr<Task, default_delete<Task>> {
        if MultimapTask::empty(&raw const (*this).delayed_task_queue) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let it = MultimapTask::begin_mut(&raw mut (*this).delayed_task_queue);
        if (*MapIteratorTask::arrow(&raw const it)).first > now {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let mut result = unique_ptr::<Task, default_delete<Task>>::new_move(
            &raw mut (*MapIteratorTask::arrow(&raw const it)).second,
        );
        let _result = rt::guard(&raw mut result);
        MultimapTask::erase_f64(&raw mut (*this).delayed_task_queue, it);
        core::mem::forget(_result);
        result
    }

    /// Terminate the queue.
    pub unsafe fn terminate(this: *mut Self) { (*this).terminated = true; }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/libplatform/delayed_task_queue.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
