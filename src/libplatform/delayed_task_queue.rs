// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/delayed-task-queue.cc, src/libplatform/delayed-task-queue.h

use crate::include::v8_platform::Task;
use crate::lib::map::MultimapTask;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::queue::QueueTask;
use crate::src::base::platform::time::{TimeConstants, TimeDelta};
use rt::{Place as _, Ptr, Text as _};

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
    unsafe fn destroy(this: *mut MaybeNextTask) { MaybeNextTask::destroy(&*this) }
}

impl MaybeNextTask {
    #[inline]
    pub unsafe fn destroy(&self) { self.task.destroy::<(), (), (), ()>(); }
}

impl DelayedTaskQueue {
    pub unsafe fn construct(&self, time_function: Option<unsafe fn() -> f64>) {
        self.m().task_queue = QueueTask::new();
        self.delayed_task_queue.construct();
        self.m().terminated = false;
        self.m().time_function = time_function;
    }

    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.terminated);
        // DCHECK(task_queue.empty());
        self.delayed_task_queue.destroy();
        self.task_queue.destroy::<64, 64>();
    }

    pub unsafe fn monotonically_increasing_time(&self) -> f64 { rt::known(self.time_function)() }

    /// Appends an immediate task to the queue. The queue takes ownership of
    /// |task|. Tasks appended via this method will be run in order.
    pub unsafe fn append(&self, mut task: unique_ptr<Task, default_delete<Task>>) {
        let _task = rt::guard(task.p());
        rt::dcheck!(!self.terminated);
        self.task_queue.push(task.p());
    }

    /// Appends a delayed task to the queue. There is no ordering guarantee
    /// provided regarding delayed tasks, both with respect to other delayed tasks
    /// and non-delayed tasks that were appended using Append().
    pub unsafe fn append_delayed(&self, mut task: unique_ptr<Task, default_delete<Task>>, delay_in_seconds: f64) {
        let _task = rt::guard(task.p());
        rt::dcheck!(delay_in_seconds >= 0.0);
        let mut deadline = self.monotonically_increasing_time() + delay_in_seconds;
        rt::dcheck!(!self.terminated);
        self.delayed_task_queue.emplace::<unique_ptr<Task, default_delete<Task>>, _, _>(deadline.p(), task.p());
    }

    /// Returns the next task to process, or the amount of time to wait until the
    /// next delayed task.  Returns nullptr if the queue is terminated. Will return
    /// either an immediate task posted using Append() or a delayed task where the
    /// deadline has passed, according to the |time_function| provided in the
    /// constructor.
    pub unsafe fn try_get_next(&self) -> MaybeNextTask {
        loop {
            // Move delayed tasks that have hit their deadline to the main queue.
            let now = self.monotonically_increasing_time();
            loop {
                rt::scoped!(unique_ptr<Task, default_delete<Task>>, task = self.pop_task_from_delayed_queue(now));
                if !task.to_bool() {
                    break;
                }
                self.task_queue.push(task.p());
            }
            if !self.task_queue.empty() {
                rt::scoped!(unique_ptr<Task, default_delete<Task>>, task = unique_ptr::new_move(self.task_queue.front::<64>()));
                self.task_queue.pop::<64>();
                return MaybeNextTask {
                    state: MaybeNextTask::TASK,
                    task: unique_ptr::new_move(task.p()),
                    wait_time: TimeDelta::new(),
                };
            }
            if self.terminated {
                return MaybeNextTask {
                    state: MaybeNextTask::TERMINATED,
                    task: unique_ptr::new(),
                    wait_time: TimeDelta::new(),
                };
            }
            if self.task_queue.empty() && !self.delayed_task_queue.empty() {
                // Wait for the next delayed task or a newly posted task.
                let wait_in_seconds = self.delayed_task_queue.begin_mut().arrow().first - now;
                return MaybeNextTask {
                    state: MaybeNextTask::WAIT_DELAYED,
                    task: unique_ptr::new(),
                    wait_time: TimeDelta::from_microseconds(rt::f64_to_isize(
                        TimeConstants::MICROSECONDS_PER_SECOND as f64 * wait_in_seconds,
                    )),
                };
            } else {
                return MaybeNextTask {
                    state: MaybeNextTask::WAIT_INDEFINITE,
                    task: unique_ptr::new(),
                    wait_time: TimeDelta::new(),
                };
            }
        }
    }

    /// Gets the next task from the delayed queue for which the deadline has passed
    /// according to |now|. Returns nullptr if no such task exists.
    pub unsafe fn pop_task_from_delayed_queue(&self, now: f64) -> unique_ptr<Task, default_delete<Task>> {
        if self.delayed_task_queue.empty() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let it = self.delayed_task_queue.begin_mut();
        if it.arrow().first > now {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let mut result = unique_ptr::new_move(it.arrow().second.p());
        let _result = rt::guard(result.p());
        self.delayed_task_queue.erase(it);
        core::mem::forget(_result);
        result
    }

    /// Terminate the queue.
    pub unsafe fn terminate(&self) {
        rt::dcheck!(!self.terminated);
        self.m().terminated = true;
    }
}
