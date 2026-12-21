// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/task-queue.cc, src/libplatform/task-queue.h

use crate::include::v8_platform::Task;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::queue::QueueTask;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskQueue {
    pub process_queue_semaphore: Semaphore,
    pub lock: Mutex,
    pub task_queue: QueueTask,
    pub terminated: bool,
}

impl rt::Destroy for TaskQueue {
    #[inline(always)]
    unsafe fn destroy(this: *mut TaskQueue) { TaskQueue::destroy(&*this) }
}

impl TaskQueue {
    pub unsafe fn construct(&self) {
        self.process_queue_semaphore.construct(0);
        self.lock.construct();
        self.m().task_queue = QueueTask::new();
        self.m().terminated = false;
    }

    pub unsafe fn destroy(&self) {
        {
            let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
            rt::dcheck!(self.terminated);
            // DCHECK(task_queue.empty());
        }
        self.task_queue.destroy::<64, 64>();
        self.lock.destroy();
        self.process_queue_semaphore.destroy();
    }

    /// Appends a task to the queue. The queue takes ownership of |task|.
    pub unsafe fn append(&self, mut task: unique_ptr<Task, default_delete<Task>>) {
        let _task = rt::guard(task.p());
        let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
        rt::dcheck!(!self.terminated);
        self.task_queue.push(task.p());
        self.process_queue_semaphore.signal();
    }

    /// Returns the next task to process. Blocks if no task is available. Returns
    /// nullptr if the queue is terminated.
    pub unsafe fn get_next(&self) -> unique_ptr<Task, default_delete<Task>> {
        loop {
            {
                let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
                if !self.task_queue.empty() {
                    let mut result = unique_ptr::new_move(self.task_queue.front::<64>());
                    let _result = rt::guard(result.p());
                    self.task_queue.pop::<64>();
                    core::mem::forget(_result);
                    return result;
                }
                if self.terminated {
                    self.process_queue_semaphore.signal();
                    return unique_ptr::from_ptrrtcvoid(Ptr::null());
                }
            }
            self.process_queue_semaphore.wait();
        }
    }

    /// Terminate the queue.
    pub unsafe fn terminate(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
        rt::dcheck!(!self.terminated);
        self.m().terminated = true;
        self.process_queue_semaphore.signal();
    }

    pub unsafe fn block_until_queue_empty_for_testing(&self) {
        loop {
            {
                let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
                if self.task_queue.empty() {
                    return;
                }
            }
            OS::sleep(TimeDelta::from_milliseconds(5));
        }
    }
}
