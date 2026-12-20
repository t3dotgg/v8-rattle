// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/delayed-task-queue.cc, src/libplatform/delayed-task-queue.h

use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_Task_abff1;
use crate::lib::__tree::__tree_iterator_0941;
use crate::lib::map::{__map_iterator, multimap_f64_unique_ptr_Task};
use crate::lib::queue::queue_unique_ptr_Task;
use crate::src::base::platform::time::{TimeConstants, TimeDelta};

impl DelayedTaskQueue {
    pub unsafe fn ctor(this: *mut Self, time_function: Option<unsafe fn() -> f64>) {
        (*this).task_queue_ = queue_unique_ptr_Task::new();
        multimap_f64_unique_ptr_Task::ctor(&raw mut (*this).delayed_task_queue_);
        (*this).terminated_ = false;
        (*this).time_function_ = time_function;
    }

    pub unsafe fn dtor(this: *mut Self) {
        multimap_f64_unique_ptr_Task::__Cr_dtor_aa572(&raw mut (*this).delayed_task_queue_);
        queue_unique_ptr_Task::__Cr_dtor_85011(&raw mut (*this).task_queue_);
    }

    pub unsafe fn MonotonicallyIncreasingTime(this: *mut Self) -> f64 { rt::known((*this).time_function_)() }

    /// Appends an immediate task to the queue. The queue takes ownership of
    /// |task|. Tasks appended via this method will be run in order.
    pub unsafe fn Append(this: *mut Self, mut task: __Cr_unique_ptr_Task_abff1) {
        let _task = rt::guard(&raw mut task);
        queue_unique_ptr_Task::__Cr_push_T_ea41d(&raw mut (*this).task_queue_, &raw mut task);
    }

    /// Appends a delayed task to the queue. There is no ordering guarantee
    /// provided regarding delayed tasks, both with respect to other delayed tasks
    /// and non-delayed tasks that were appended using Append().
    pub unsafe fn AppendDelayed(this: *mut Self, mut task: __Cr_unique_ptr_Task_abff1, delay_in_seconds: f64) {
        let _task = rt::guard(&raw mut task);
        let mut deadline = Self::MonotonicallyIncreasingTime(this) + delay_in_seconds;
        multimap_f64_unique_ptr_Task::emplace_f64_ref_unique_ptr_Task(
            &raw mut (*this).delayed_task_queue_,
            &raw mut deadline,
            &raw mut task,
        );
    }

    /// Returns the next task to process, or the amount of time to wait until the
    /// next delayed task.  Returns nullptr if the queue is terminated. Will return
    /// either an immediate task posted using Append() or a delayed task where the
    /// deadline has passed, according to the |time_function| provided in the
    /// constructor.
    pub unsafe fn TryGetNext(this: *mut Self) -> DelayedTaskQueue_MaybeNextTask {
        loop {
            // Move delayed tasks that have hit their deadline to the main queue.
            let now = Self::MonotonicallyIncreasingTime(this);
            loop {
                let mut task = Self::PopTaskFromDelayedQueue(this, now);
                let _task = rt::guard(&raw mut task);
                if !task.to_bool() {
                    break;
                }
                queue_unique_ptr_Task::__Cr_push_T_ea41d(&raw mut (*this).task_queue_, &raw mut task);
            }
            if !queue_unique_ptr_Task::__Cr_empty_const_db18b(&raw const (*this).task_queue_) {
                let mut task = __Cr_unique_ptr_Task_abff1::new(queue_unique_ptr_Task::__Cr_front_b235f::<64>(
                    &raw mut (*this).task_queue_,
                ));
                let _task_2 = rt::guard(&raw mut task);
                queue_unique_ptr_Task::__Cr_pop_27120(&raw mut (*this).task_queue_);
                return DelayedTaskQueue_MaybeNextTask {
                    state: DelayedTaskQueue_MaybeNextTask::kTask,
                    task: __Cr_unique_ptr_Task_abff1::new(&raw mut task),
                    wait_time: TimeDelta::new(),
                };
            }
            if (*this).terminated_ {
                return DelayedTaskQueue_MaybeNextTask {
                    state: DelayedTaskQueue_MaybeNextTask::kTerminated,
                    task: __Cr_unique_ptr_Task_abff1::new_157(),
                    wait_time: TimeDelta::new(),
                };
            }
            if queue_unique_ptr_Task::__Cr_empty_const_db18b(&raw const (*this).task_queue_)
                && !multimap_f64_unique_ptr_Task::empty(&raw const (*this).delayed_task_queue_)
            {
                // Wait for the next delayed task or a newly posted task.
                let wait_in_seconds = (*__map_iterator::<__tree_iterator_0941>::__Cr_op_arrow_const_f7497(
                    &multimap_f64_unique_ptr_Task::__Cr_begin_3da83(&raw mut (*this).delayed_task_queue_),
                ))
                .first
                    - now;
                return DelayedTaskQueue_MaybeNextTask {
                    state: DelayedTaskQueue_MaybeNextTask::kWaitDelayed,
                    task: __Cr_unique_ptr_Task_abff1::new_157(),
                    wait_time: TimeDelta::FromMicroseconds(rt::f64_to_isize(
                        TimeConstants::kMicrosecondsPerSecond as f64 * wait_in_seconds,
                    )),
                };
            } else {
                return DelayedTaskQueue_MaybeNextTask {
                    state: DelayedTaskQueue_MaybeNextTask::kWaitIndefinite,
                    task: __Cr_unique_ptr_Task_abff1::new_157(),
                    wait_time: TimeDelta::new(),
                };
            }
        }
    }

    /// Gets the next task from the delayed queue for which the deadline has passed
    /// according to |now|. Returns nullptr if no such task exists.
    pub unsafe fn PopTaskFromDelayedQueue(this: *mut Self, now: f64) -> __Cr_unique_ptr_Task_abff1 {
        if multimap_f64_unique_ptr_Task::empty(&raw const (*this).delayed_task_queue_) {
            return __Cr_unique_ptr_Task_abff1::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let it = multimap_f64_unique_ptr_Task::__Cr_begin_3da83(&raw mut (*this).delayed_task_queue_);
        if (*__map_iterator::<__tree_iterator_0941>::__Cr_op_arrow_const_f7497(&raw const it)).first > now {
            return __Cr_unique_ptr_Task_abff1::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let mut result = __Cr_unique_ptr_Task_abff1::new(
            &raw mut (*__map_iterator::<__tree_iterator_0941>::__Cr_op_arrow_const_f7497(&raw const it)).second,
        );
        let _result = rt::guard(&raw mut result);
        multimap_f64_unique_ptr_Task::erase___map_iterator_6fe5(&raw mut (*this).delayed_task_queue_, it);
        core::mem::forget(_result);
        result
    }

    /// Terminate the queue.
    pub unsafe fn Terminate(this: *mut Self) { (*this).terminated_ = true; }
}

/// DelayedTaskQueue provides queueing for immediate and delayed tasks. It does
/// not provide any guarantees about ordering of tasks, except that immediate
/// tasks will be run in the order that they are posted.
///
/// This class is not thread-safe, and should be guarded by a lock.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedTaskQueue {
    pub task_queue_: queue_unique_ptr_Task,
    pub delayed_task_queue_: multimap_f64_unique_ptr_Task,
    pub terminated_: bool,
    pub time_function_: Option<unsafe fn() -> f64>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedTaskQueue_MaybeNextTask {
    pub state: DelayedTaskQueue_MaybeNextTask_Enum,
    pub task: __Cr_unique_ptr_Task_abff1,
    pub wait_time: TimeDelta,
}

impl rt::Destroy for DelayedTaskQueue_MaybeNextTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut DelayedTaskQueue_MaybeNextTask) { DelayedTaskQueue_MaybeNextTask::dtor(this) }
}

impl DelayedTaskQueue_MaybeNextTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_unique_ptr_Task_abff1::__Cr_dtor_82e25(&raw mut (*this).task); }
}

pub type DelayedTaskQueue_MaybeNextTask_Enum = u32;
impl DelayedTaskQueue_MaybeNextTask {
    pub const kTask: DelayedTaskQueue_MaybeNextTask_Enum = 0;
    pub const kWaitIndefinite: DelayedTaskQueue_MaybeNextTask_Enum = 1;
    pub const kWaitDelayed: DelayedTaskQueue_MaybeNextTask_Enum = 2;
    pub const kTerminated: DelayedTaskQueue_MaybeNextTask_Enum = 3;
}
