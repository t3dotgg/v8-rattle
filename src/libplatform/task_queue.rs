// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/task-queue.cc, src/libplatform/task-queue.h

use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::copies::lib::__memory::unique_ptr::__Cr_unique_ptr_Task_abff1;
use crate::src::copies::lib::queue::queue_unique_ptr_Task;

impl TaskQueue {
    pub unsafe fn ctor(this: *mut Self) {
        Semaphore::ctor(&raw mut (*this).process_queue_semaphore_, 0);
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).task_queue_ = queue_unique_ptr_Task::new();
        (*this).terminated_ = false;
    }

    pub unsafe fn dtor(this: *mut Self) {
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        }
        queue_unique_ptr_Task::dtor(&raw mut (*this).task_queue_);
        Mutex::dtor(&raw mut (*this).lock_);
        Semaphore::dtor(&raw mut (*this).process_queue_semaphore_);
    }

    pub unsafe fn Append(this: *mut Self, mut task: __Cr_unique_ptr_Task_abff1) {
        let _task = rt::guard(&raw mut task);
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        queue_unique_ptr_Task::push(&raw mut (*this).task_queue_, &raw mut task);
        Semaphore::Signal(&raw mut (*this).process_queue_semaphore_);
    }

    pub unsafe fn GetNext(this: *mut Self) -> __Cr_unique_ptr_Task_abff1 {
        loop {
            {
                let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
                if !queue_unique_ptr_Task::empty(&raw const (*this).task_queue_) {
                    let mut result =
                        __Cr_unique_ptr_Task_abff1::new(queue_unique_ptr_Task::front(&raw mut (*this).task_queue_));
                    let _result = rt::guard(&raw mut result);
                    queue_unique_ptr_Task::pop(&raw mut (*this).task_queue_);
                    _result.forget();
                    return result;
                }
                if (*this).terminated_ {
                    Semaphore::Signal(&raw mut (*this).process_queue_semaphore_);
                    return __Cr_unique_ptr_Task_abff1::new_default_delete_Task_0_mutrtcvoid(std::ptr::null_mut::<
                        rt::c_void,
                    >());
                }
            }
            Semaphore::Wait(&raw mut (*this).process_queue_semaphore_);
        }
    }

    pub unsafe fn Terminate(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        (*this).terminated_ = true;
        Semaphore::Signal(&raw mut (*this).process_queue_semaphore_);
    }

    pub unsafe fn BlockUntilQueueEmptyForTesting(this: *mut Self) {
        loop {
            {
                let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
                if queue_unique_ptr_Task::empty(&raw const (*this).task_queue_) {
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
