// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/task-queue.cc, src/libplatform/task-queue.h

use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_Task_abff1;
use crate::lib::queue::queue_unique_ptr_Task;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;

impl TaskQueue {
    pub unsafe fn ctor(this: *mut Self) {
        Semaphore::ctor(&raw mut (*this).process_queue_semaphore_, 0);
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).task_queue_ = queue_unique_ptr_Task::new();
        (*this).terminated_ = false;
    }

    pub unsafe fn dtor(this: *mut Self) {
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
        }
        queue_unique_ptr_Task::__Cr_dtor_85011(&raw mut (*this).task_queue_);
        Mutex::dtor(&raw mut (*this).lock_);
        Semaphore::dtor(&raw mut (*this).process_queue_semaphore_);
    }

    /// Appends a task to the queue. The queue takes ownership of |task|.
    pub unsafe fn Append(this: *mut Self, mut task: __Cr_unique_ptr_Task_abff1) {
        let _task = rt::guard(&raw mut task);
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
        queue_unique_ptr_Task::__Cr_push_T_ea41d(&raw mut (*this).task_queue_, &raw mut task);
        Semaphore::Signal(&raw mut (*this).process_queue_semaphore_);
    }

    /// Returns the next task to process. Blocks if no task is available. Returns
    /// nullptr if the queue is terminated.
    pub unsafe fn GetNext(this: *mut Self) -> __Cr_unique_ptr_Task_abff1 {
        loop {
            {
                let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
                if !queue_unique_ptr_Task::__Cr_empty_const_db18b(&raw const (*this).task_queue_) {
                    let mut result = __Cr_unique_ptr_Task_abff1::new(queue_unique_ptr_Task::__Cr_front_b235f::<64>(
                        &raw mut (*this).task_queue_,
                    ));
                    let _result = rt::guard(&raw mut result);
                    queue_unique_ptr_Task::__Cr_pop_27120(&raw mut (*this).task_queue_);
                    core::mem::forget(_result);
                    return result;
                }
                if (*this).terminated_ {
                    Semaphore::Signal(&raw mut (*this).process_queue_semaphore_);
                    return __Cr_unique_ptr_Task_abff1::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
                }
            }
            Semaphore::Wait(&raw mut (*this).process_queue_semaphore_);
        }
    }

    /// Terminate the queue.
    pub unsafe fn Terminate(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
        (*this).terminated_ = true;
        Semaphore::Signal(&raw mut (*this).process_queue_semaphore_);
    }

    pub unsafe fn BlockUntilQueueEmptyForTesting(this: *mut Self) {
        loop {
            {
                let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
                if queue_unique_ptr_Task::__Cr_empty_const_db18b(&raw const (*this).task_queue_) {
                    return;
                }
            }
            OS::Sleep(TimeDelta::FromMilliseconds(5));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskQueue {
    pub process_queue_semaphore_: Semaphore,
    pub lock_: Mutex,
    pub task_queue_: queue_unique_ptr_Task,
    pub terminated_: bool,
}

impl rt::Destroy for TaskQueue {
    #[inline(always)]
    unsafe fn destroy(this: *mut TaskQueue) { TaskQueue::dtor(this) }
}
