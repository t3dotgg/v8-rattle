// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/default-foreground-task-runner.cc, src/libplatform/default-foreground-task-runner.h

use crate::include::libplatform::libplatform::{
    IdleTaskSupport, MessageLoopBehavior, idle_task_support, message_loop_behavior,
};
use crate::include::v8_platform::TaskRunner;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::shared_ptr::shared_ptr_DefaultForegroundTaskRunner;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::{TimeConstants, TimeDelta};
use crate::src::copies::base::logging::CmpEQImpl_IdleTaskSupport_IdleTaskSupport;
use crate::src::copies::lib::__iterator::move_iterator::make_move_iterator___wrap_iter_unique_ptr_Task_ptr;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_const_unique_ptr_Task_ptr;
use crate::src::copies::lib::__memory::unique_ptr::{__Cr_unique_ptr_Task_abff1, unique_ptr_IdleTask};
use crate::src::copies::lib::__utility::pair::make_pair_Nestability_ref_unique_ptr_Task;
use crate::src::copies::lib::__vector::vector::vector_unique_ptr_Task;
use crate::src::copies::lib::deque::{
    __deque_iterator_eb47, __deque_iterator_fe89, deque_pair_Nestability_unique_ptr_Task,
    op_eq___deque_iterator_eb47_ref, op_eq___deque_iterator_fe89_ref,
};
use crate::src::copies::lib::queue::{priority_queue_DelayedEntry_4b47, queue_unique_ptr_IdleTask};

impl DefaultForegroundTaskRunner_RunTaskScope {
    pub unsafe fn ctor(this: *mut Self, mut task_runner: shared_ptr_DefaultForegroundTaskRunner) {
        let _task_runner = rt::guard(&raw mut task_runner);
        (*this).task_runner_ =
            shared_ptr_DefaultForegroundTaskRunner::__Cr_new_shared_ptr_DefaultForegroundTaskRunner_ref_f9d62(
                task_runner,
            );
        let p_1 = &raw mut (*task_runner.op_arrow()).nesting_depth_;
        *p_1 = (*p_1).wrapping_add(1);
    }

    pub unsafe fn dtor(this: *mut Self) {
        let p_1 = &raw mut (*(*this).task_runner_.op_arrow()).nesting_depth_;
        *p_1 = (*p_1).wrapping_sub(1);
        shared_ptr_DefaultForegroundTaskRunner::dtor(&raw mut (*this).task_runner_);
    }
}

impl DefaultForegroundTaskRunner {
    pub unsafe fn ctor(this: *mut Self, idle_task_support: IdleTaskSupport, time_function: Option<unsafe fn() -> f64>) {
        *(this as *mut TaskRunner) = TaskRunner::new();
        (*this).base.vptr = &raw const DefaultForegroundTaskRunner_VTABLE.0.0.slots as *const rt::Table;
        (*this).terminated_ = false;
        Mutex::ctor(&raw mut (*this).mutex_);
        ConditionVariable::ctor(&raw mut (*this).event_loop_control_);
        (*this).nesting_depth_ = 0;
        (*this).task_queue_ = deque_pair_Nestability_unique_ptr_Task::new();
        (*this).idle_task_support_ = idle_task_support;
        (*this).idle_task_queue_ = queue_unique_ptr_IdleTask::new();
        (*this).delayed_task_queue_ = priority_queue_DelayedEntry_4b47::new();
        (*this).time_function_ = time_function;
    }

    pub unsafe fn Terminate(this: *mut Self) {
        // Drain the task queues.
        // We make sure to delete tasks outside the TaskRunner lock, to avoid
        // potential deadlocks.
        let mut obsolete_tasks = deque_pair_Nestability_unique_ptr_Task::new();
        let _obsolete_tasks = rt::guard(&raw mut obsolete_tasks);
        let mut obsolete_delayed_tasks = priority_queue_DelayedEntry_4b47::new();
        let _obsolete_delayed_tasks = rt::guard(&raw mut obsolete_delayed_tasks);
        let mut obsolete_idle_tasks = queue_unique_ptr_IdleTask::new();
        let _obsolete_idle_tasks = rt::guard(&raw mut obsolete_idle_tasks);
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
            (*this).terminated_ = true;
            deque_pair_Nestability_unique_ptr_Task::swap(&raw mut (*this).task_queue_, &raw mut obsolete_tasks);
            priority_queue_DelayedEntry_4b47::swap(
                &raw mut (*this).delayed_task_queue_,
                &raw mut obsolete_delayed_tasks,
            );
            queue_unique_ptr_IdleTask::swap(&raw mut (*this).idle_task_queue_, &raw mut obsolete_idle_tasks);
        }
        while !deque_pair_Nestability_unique_ptr_Task::empty(&raw const obsolete_tasks) {
            deque_pair_Nestability_unique_ptr_Task::pop_front(&raw mut obsolete_tasks);
        }
        while !priority_queue_DelayedEntry_4b47::empty(&raw const obsolete_delayed_tasks) {
            priority_queue_DelayedEntry_4b47::pop(&raw mut obsolete_delayed_tasks);
        }
        while !queue_unique_ptr_IdleTask::empty(&raw const obsolete_idle_tasks) {
            queue_unique_ptr_IdleTask::pop(&raw mut obsolete_idle_tasks);
        }
    }

    pub unsafe fn PostTaskLocked(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        nestability: DefaultForegroundTaskRunner_Nestability,
    ) -> __Cr_unique_ptr_Task_abff1 {
        let _task = rt::guard(&raw mut task);
        if (*this).terminated_ {
            return __Cr_unique_ptr_Task_abff1::new(&raw mut task);
        }
        deque_pair_Nestability_unique_ptr_Task::push_back(
            &raw mut (*this).task_queue_,
            &mut rt::scoped(make_pair_Nestability_ref_unique_ptr_Task(nestability, &raw mut task)).0,
        );
        ConditionVariable::NotifyOne(&raw mut (*this).event_loop_control_);
        __Cr_unique_ptr_Task_abff1::new_default_delete_Task_0()
    }

    pub unsafe fn PostTaskImpl(this: *mut Self, mut task: __Cr_unique_ptr_Task_abff1, location: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        __Cr_unique_ptr_Task_abff1::op_assign(
            &raw mut task,
            &mut rt::scoped(Self::PostTaskLocked(
                this,
                __Cr_unique_ptr_Task_abff1::new(&raw mut task),
                Self::kNestable,
            ))
            .0,
        );
    }

    pub unsafe fn MonotonicallyIncreasingTime(this: *mut Self) -> f64 { rt::known((*this).time_function_)() }

    pub unsafe fn PostDelayedTaskLocked(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        nestability: DefaultForegroundTaskRunner_Nestability,
    ) {
        let _task = rt::guard(&raw mut task);
        if (*this).terminated_ {
            return;
        }
        let deadline: f64 = Self::MonotonicallyIncreasingTime(this) + delay_in_seconds;
        priority_queue_DelayedEntry_4b47::push(
            &raw mut (*this).delayed_task_queue_,
            &mut rt::scoped(DefaultForegroundTaskRunner_DelayedEntry {
                timeout_time: deadline,
                nestability,
                task: __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            })
            .0,
        );
        ConditionVariable::NotifyOne(&raw mut (*this).event_loop_control_);
    }

    pub unsafe fn PostDelayedTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        Self::PostDelayedTaskLocked(
            this,
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            delay_in_seconds,
            Self::kNestable,
        );
    }

    pub unsafe fn PostNonNestableDelayedTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        Self::PostDelayedTaskLocked(
            this,
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            delay_in_seconds,
            Self::kNonNestable,
        );
    }

    pub unsafe fn PostIdleTaskImpl(this: *mut Self, mut task: unique_ptr_IdleTask, location: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        let _cmp = CmpEQImpl_IdleTaskSupport_IdleTaskSupport(idle_task_support::kEnabled, (*this).idle_task_support_);
        rt::check!(_cmp, V8_Fatal, c"IdleTaskSupport::kEnabled == idle_task_support_");
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        if (*this).terminated_ {
            return;
        }
        queue_unique_ptr_IdleTask::push(&raw mut (*this).idle_task_queue_, &raw mut task);
    }

    pub unsafe fn IdleTasksEnabled(this: *mut Self) -> bool {
        (*this).idle_task_support_ == idle_task_support::kEnabled
    }

    pub unsafe fn PostNonNestableTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        __Cr_unique_ptr_Task_abff1::op_assign(
            &raw mut task,
            &mut rt::scoped(Self::PostTaskLocked(
                this,
                __Cr_unique_ptr_Task_abff1::new(&raw mut task),
                Self::kNonNestable,
            ))
            .0,
        );
    }

    pub unsafe fn NonNestableTasksEnabled(this: *const Self) -> bool { true }

    pub unsafe fn NonNestableDelayedTasksEnabled(this: *const Self) -> bool { true }

    pub unsafe fn HasPoppableTaskInQueue(this: *const Self) -> bool {
        if (*this).nesting_depth_ == 0 {
            return !deque_pair_Nestability_unique_ptr_Task::empty(&raw const (*this).task_queue_);
        }
        let mut it = deque_pair_Nestability_unique_ptr_Task::cbegin(&raw const (*this).task_queue_);
        while !op_eq___deque_iterator_eb47_ref(
            it,
            deque_pair_Nestability_unique_ptr_Task::cend(&raw const (*this).task_queue_),
        ) {
            if (*it.op_arrow()).first as i32 == Self::kNestable as i32 {
                return true;
            }
            __deque_iterator_eb47::op_post_inc(&raw mut it, 0);
        }
        false
    }

    pub unsafe fn MoveExpiredDelayedTasksLocked(ret: *mut vector_unique_ptr_Task, this: *mut Self) {
        let mut nestability: DefaultForegroundTaskRunner_Nestability = 0;
        *ret = vector_unique_ptr_Task::new();
        let _expired_tasks_to_delete = rt::guard(ret);
        loop {
            let mut task = Self::PopTaskFromDelayedQueueLocked(this, &raw mut nestability);
            let _task = rt::guard(&raw mut task);
            if !task.to_bool() {
                break;
            }
            let mut to_delete = Self::PostTaskLocked(this, __Cr_unique_ptr_Task_abff1::new(&raw mut task), nestability);
            let _to_delete = rt::guard(&raw mut to_delete);
            if to_delete.to_bool() {
                vector_unique_ptr_Task::emplace_back_unique_ptr_Task(ret, &raw mut to_delete);
            }
        }
        _expired_tasks_to_delete.forget();
    }

    pub unsafe fn PopTaskFromQueue(this: *mut Self, wait_for_work: MessageLoopBehavior) -> __Cr_unique_ptr_Task_abff1 {
        let mut tasks_to_delete = vector_unique_ptr_Task::new();
        let _tasks_to_delete = rt::guard(&raw mut tasks_to_delete);
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        {
            rt::temp!(t_1, vector_unique_ptr_Task);
            Self::MoveExpiredDelayedTasksLocked(t_1.p(), this);
            vector_unique_ptr_Task::op_assign(&raw mut tasks_to_delete, t_1.live())
        };
        while !Self::HasPoppableTaskInQueue(this) {
            if wait_for_work == message_loop_behavior::kDoNotWait {
                return __Cr_unique_ptr_Task_abff1::new_default_delete_Task_0();
            }
            Self::WaitForTaskLocked(this);
            let mut new_tasks_to_delete = rt::room!(vector_unique_ptr_Task);
            Self::MoveExpiredDelayedTasksLocked(&raw mut new_tasks_to_delete, this);
            let _new_tasks_to_delete = rt::guard(&raw mut new_tasks_to_delete);
            vector_unique_ptr_Task::insert_7b69(
                &raw mut tasks_to_delete,
                __wrap_iter_const_unique_ptr_Task_ptr::new_unique_ptr_Task_ptr_0(vector_unique_ptr_Task::end(
                    &raw mut tasks_to_delete,
                )),
                make_move_iterator___wrap_iter_unique_ptr_Task_ptr(vector_unique_ptr_Task::begin(
                    &raw mut new_tasks_to_delete,
                )),
                make_move_iterator___wrap_iter_unique_ptr_Task_ptr(vector_unique_ptr_Task::end(
                    &raw mut new_tasks_to_delete,
                )),
            );
        }
        let mut it = deque_pair_Nestability_unique_ptr_Task::begin(&raw mut (*this).task_queue_);
        while !op_eq___deque_iterator_fe89_ref(
            it,
            deque_pair_Nestability_unique_ptr_Task::end(&raw mut (*this).task_queue_),
        ) {
            // When the task queue is nested (i.e. popping a task from the queue from
            // within a task), only nestable tasks may run. Otherwise, any task may run.
            if (*this).nesting_depth_ == 0 || (*it.op_arrow()).first as i32 == Self::kNestable as i32 {
                break;
            }
            __deque_iterator_fe89::op_post_inc(&raw mut it, 0);
        }
        let mut task = __Cr_unique_ptr_Task_abff1::new(&raw mut (*it.op_arrow()).second);
        let _task = rt::guard(&raw mut task);
        deque_pair_Nestability_unique_ptr_Task::erase(
            &raw mut (*this).task_queue_,
            __deque_iterator_eb47::new_1166(it),
        );
        _task.forget();
        task
    }

    pub unsafe fn PopTaskFromDelayedQueueLocked(
        this: *mut Self,
        nestability: *mut DefaultForegroundTaskRunner_Nestability,
    ) -> __Cr_unique_ptr_Task_abff1 {
        if priority_queue_DelayedEntry_4b47::empty(&raw const (*this).delayed_task_queue_) {
            return __Cr_unique_ptr_Task_abff1::new_default_delete_Task_0();
        }
        let now = Self::MonotonicallyIncreasingTime(this);
        let entry: *const DefaultForegroundTaskRunner_DelayedEntry =
            priority_queue_DelayedEntry_4b47::top(&raw const (*this).delayed_task_queue_);
        if (*entry).timeout_time > now {
            return __Cr_unique_ptr_Task_abff1::new_default_delete_Task_0();
        }
        // The const_cast here is necessary because there does not exist a clean way
        // to get a unique_ptr out of the priority queue. We provide the priority
        // queue with a custom comparison operator to make sure that the priority
        // queue does not access the unique_ptr. Therefore it should be safe to reset
        // the unique_ptr in the priority queue here. Note that the DelayedEntry is
        // removed from the priority_queue immediately afterwards.
        let mut task =
            __Cr_unique_ptr_Task_abff1::new(&raw mut (*(entry as *mut DefaultForegroundTaskRunner_DelayedEntry)).task);
        let _task = rt::guard(&raw mut task);
        *nestability = (*entry).nestability;
        priority_queue_DelayedEntry_4b47::pop(&raw mut (*this).delayed_task_queue_);
        _task.forget();
        task
    }

    pub unsafe fn PopTaskFromIdleQueue(this: *mut Self) -> unique_ptr_IdleTask {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        if queue_unique_ptr_IdleTask::empty(&raw const (*this).idle_task_queue_) {
            return unique_ptr_IdleTask::new_default_delete_IdleTask_0();
        }
        let mut task = unique_ptr_IdleTask::new(queue_unique_ptr_IdleTask::front(&raw mut (*this).idle_task_queue_));
        let _task = rt::guard(&raw mut task);
        queue_unique_ptr_IdleTask::pop(&raw mut (*this).idle_task_queue_);
        _task.forget();
        task
    }

    pub unsafe fn WaitForTaskLocked(this: *mut Self) {
        if !priority_queue_DelayedEntry_4b47::empty(&raw const (*this).delayed_task_queue_) {
            let now = Self::MonotonicallyIncreasingTime(this);
            let entry: *const DefaultForegroundTaskRunner_DelayedEntry =
                priority_queue_DelayedEntry_4b47::top(&raw const (*this).delayed_task_queue_);
            let time_until_task: f64 = (*entry).timeout_time - now;
            if time_until_task > 0.0 {
                let woken_up = ConditionVariable::WaitFor(
                    &raw mut (*this).event_loop_control_,
                    &raw mut (*this).mutex_,
                    &TimeDelta::FromMicroseconds(rt::f64_to_isize(
                        time_until_task * TimeConstants::kMicrosecondsPerSecond as f64,
                    )),
                );
            }
        } else {
            ConditionVariable::Wait(&raw mut (*this).event_loop_control_, &raw mut (*this).mutex_);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultForegroundTaskRunner_vtable {
    pub IdleTasksEnabled: unsafe fn(*mut DefaultForegroundTaskRunner) -> bool,
    pub NonNestableTasksEnabled: unsafe fn(*const DefaultForegroundTaskRunner) -> bool,
    pub NonNestableDelayedTasksEnabled: unsafe fn(*const DefaultForegroundTaskRunner) -> bool,
    pub destroy: unsafe fn(*mut DefaultForegroundTaskRunner),
    pub delete: unsafe fn(*mut DefaultForegroundTaskRunner),
    pub PostTaskImpl: unsafe fn(*mut DefaultForegroundTaskRunner, usize, *const SourceLocation),
    pub PostNonNestableTaskImpl: unsafe fn(*mut DefaultForegroundTaskRunner, usize, *const SourceLocation),
    pub PostDelayedTaskImpl: unsafe fn(*mut DefaultForegroundTaskRunner, usize, f64, *const SourceLocation),
    pub PostNonNestableDelayedTaskImpl: unsafe fn(*mut DefaultForegroundTaskRunner, usize, f64, *const SourceLocation),
    pub PostIdleTaskImpl: unsafe fn(*mut DefaultForegroundTaskRunner, usize, *const SourceLocation),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultForegroundTaskRunner {
    pub base: TaskRunner,
    pub terminated_: bool,
    pub mutex_: Mutex,
    pub event_loop_control_: ConditionVariable,
    pub nesting_depth_: i32,
    pub task_queue_: deque_pair_Nestability_unique_ptr_Task,
    pub idle_task_support_: IdleTaskSupport,
    pub idle_task_queue_: queue_unique_ptr_IdleTask,
    pub delayed_task_queue_: priority_queue_DelayedEntry_4b47,
    pub time_function_: Option<unsafe fn() -> f64>,
}

pub static DefaultForegroundTaskRunner_VTABLE: rt::Const<(rt::VTable<DefaultForegroundTaskRunner_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultForegroundTaskRunner_vtable {
            IdleTasksEnabled: DefaultForegroundTaskRunner::IdleTasksEnabled,
            NonNestableTasksEnabled: DefaultForegroundTaskRunner::NonNestableTasksEnabled,
            NonNestableDelayedTasksEnabled: DefaultForegroundTaskRunner::NonNestableDelayedTasksEnabled,
            destroy: DefaultForegroundTaskRunner::dtor,
            delete: |p0| unsafe {
                DefaultForegroundTaskRunner::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PostTaskImpl: |p0, p1, p2| unsafe { DefaultForegroundTaskRunner::PostTaskImpl(p0, rt::same_bytes(p1), p2) },
            PostNonNestableTaskImpl: |p0, p1, p2| unsafe {
                DefaultForegroundTaskRunner::PostNonNestableTaskImpl(p0, rt::same_bytes(p1), p2)
            },
            PostDelayedTaskImpl: |p0, p1, p2, p3| unsafe {
                DefaultForegroundTaskRunner::PostDelayedTaskImpl(p0, rt::same_bytes(p1), p2, p3)
            },
            PostNonNestableDelayedTaskImpl: |p0, p1, p2, p3| unsafe {
                DefaultForegroundTaskRunner::PostNonNestableDelayedTaskImpl(p0, rt::same_bytes(p1), p2, p3)
            },
            PostIdleTaskImpl: |p0, p1, p2| unsafe {
                DefaultForegroundTaskRunner::PostIdleTaskImpl(p0, rt::same_bytes(p1), p2)
            },
        },
    },));

impl DefaultForegroundTaskRunner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const DefaultForegroundTaskRunner_VTABLE.0.0.slots as *const rt::Table;
        priority_queue_DelayedEntry_4b47::dtor(&raw mut (*this).delayed_task_queue_);
        queue_unique_ptr_IdleTask::dtor(&raw mut (*this).idle_task_queue_);
        deque_pair_Nestability_unique_ptr_Task::dtor(&raw mut (*this).task_queue_);
        ConditionVariable::dtor(&raw mut (*this).event_loop_control_);
        Mutex::dtor(&raw mut (*this).mutex_);
        TaskRunner::dtor(this as *mut TaskRunner);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultForegroundTaskRunner_RunTaskScope {
    pub task_runner_: shared_ptr_DefaultForegroundTaskRunner,
}

impl rt::Destroy for DefaultForegroundTaskRunner_RunTaskScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefaultForegroundTaskRunner_RunTaskScope) {
        DefaultForegroundTaskRunner_RunTaskScope::dtor(this)
    }
}

pub type DefaultForegroundTaskRunner_Nestability = u32;
impl DefaultForegroundTaskRunner {
    pub const kNestable: DefaultForegroundTaskRunner_Nestability = 0;
    pub const kNonNestable: DefaultForegroundTaskRunner_Nestability = 1;
}

// Some helper constructs for the {delayed_task_queue_}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultForegroundTaskRunner_DelayedEntry {
    pub timeout_time: f64,
    pub nestability: DefaultForegroundTaskRunner_Nestability,
    pub task: __Cr_unique_ptr_Task_abff1,
}

impl rt::Destroy for DefaultForegroundTaskRunner_DelayedEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefaultForegroundTaskRunner_DelayedEntry) {
        DefaultForegroundTaskRunner_DelayedEntry::dtor(this)
    }
}

impl DefaultForegroundTaskRunner_DelayedEntry {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            timeout_time: (*p1).timeout_time,
            nestability: (*p1).nestability,
            task: __Cr_unique_ptr_Task_abff1::new(&raw mut (*p1).task),
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).timeout_time = (*p1).timeout_time;
        (*this).nestability = (*p1).nestability;
        __Cr_unique_ptr_Task_abff1::op_assign(&raw mut (*this).task, &raw mut (*p1).task);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_unique_ptr_Task_abff1::dtor(&raw mut (*this).task); }
}

// Define a comparison operator for the delayed_task_queue_ to make sure
// that the unique_ptr in the DelayedEntry is not accessed in the priority
// queue. This is necessary because we have to reset the unique_ptr when we
// remove a DelayedEntry from the priority queue.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultForegroundTaskRunner_DelayedEntryCompare {
    pub _empty: u8,
}

impl DefaultForegroundTaskRunner_DelayedEntryCompare {
    #[inline]
    pub unsafe fn call(
        self,
        left: *const DefaultForegroundTaskRunner_DelayedEntry,
        right: *const DefaultForegroundTaskRunner_DelayedEntry,
    ) -> bool {
        (*left).timeout_time > (*right).timeout_time
    }
}
