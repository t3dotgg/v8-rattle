// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/task-queue.cc, src/libplatform/task-queue.h

use std::ptr;
use crate::include::v8_platform::Task;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::queue::QueueTask;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;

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
    unsafe fn destroy(this: *mut TaskQueue) { TaskQueue::destroy(this) }
}

impl TaskQueue {
    pub unsafe fn construct(this: *mut Self) {
        Semaphore::construct(&raw mut (*this).process_queue_semaphore, 0);
        Mutex::construct(&raw mut (*this).lock);
        (*this).task_queue = QueueTask::new();
        (*this).terminated = false;
    }

    pub unsafe fn destroy(this: *mut Self) {
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock));
            rt::dcheck!((*this).terminated);
            // DCHECK(task_queue.empty());
        }
        QueueTask::destroy(&raw mut (*this).task_queue);
        Mutex::destroy(&raw mut (*this).lock);
        Semaphore::destroy(&raw mut (*this).process_queue_semaphore);
    }

    /// Appends a task to the queue. The queue takes ownership of |task|.
    pub unsafe fn append(this: *mut Self, mut task: unique_ptr<Task, default_delete<Task>>) {
        let _task = rt::guard(&raw mut task);
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock));
        rt::dcheck!(!(*this).terminated);
        QueueTask::push(&raw mut (*this).task_queue, &raw mut task);
        Semaphore::signal(&raw mut (*this).process_queue_semaphore);
    }

    /// Returns the next task to process. Blocks if no task is available. Returns
    /// nullptr if the queue is terminated.
    pub unsafe fn get_next(this: *mut Self) -> unique_ptr<Task, default_delete<Task>> {
        loop {
            {
                let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock));
                if !QueueTask::empty(&raw const (*this).task_queue) {
                    let mut result = unique_ptr::new_move(QueueTask::front::<64>(&raw mut (*this).task_queue));
                    let _result = rt::guard(&raw mut result);
                    QueueTask::pop(&raw mut (*this).task_queue);
                    core::mem::forget(_result);
                    return result;
                }
                if (*this).terminated {
                    Semaphore::signal(&raw mut (*this).process_queue_semaphore);
                    return unique_ptr::from_mutrtcvoid(ptr::null_mut());
                }
            }
            Semaphore::wait(&raw mut (*this).process_queue_semaphore);
        }
    }

    /// Terminate the queue.
    pub unsafe fn terminate(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock));
        rt::dcheck!(!(*this).terminated);
        (*this).terminated = true;
        Semaphore::signal(&raw mut (*this).process_queue_semaphore);
    }

    pub unsafe fn block_until_queue_empty_for_testing(this: *mut Self) {
        loop {
            {
                let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock));
                if QueueTask::empty(&raw const (*this).task_queue) {
                    return;
                }
            }
            OS::sleep(TimeDelta::from_milliseconds(5));
        }
    }
}
