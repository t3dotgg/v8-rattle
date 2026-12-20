// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/default-foreground-task-runner.cc, src/libplatform/default-foreground-task-runner.h

use crate::include::libplatform::libplatform::{
    IdleTaskSupport, MessageLoopBehavior, idle_task_support, message_loop_behavior,
};
use crate::include::v8_platform::{Task, TaskRunner};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__iterator::move_iterator::make_move_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Task_abff1, unique_ptr_IdleTask};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_4eb0f, pair};
use crate::lib::__vector::vector::vector_unique_ptr_Task;
use crate::lib::deque::{
    __Cr_op_eq_T_T_4611b, __Cr_op_eq_T_T_74c59, __deque_iterator_eb47, __deque_iterator_fe89,
    deque_pair_Nestability_unique_ptr_Task,
};
use crate::lib::queue::{priority_queue_DelayedEntry_4b47, queue_unique_ptr_IdleTask};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::{TimeConstants, TimeDelta};
use crate::src::copies::base::logging::CmpEQImpl_IdleTaskSupport_IdleTaskSupport;

impl DefaultForegroundTaskRunner_RunTaskScope {
    pub unsafe fn ctor(
        this: *mut Self,
        mut task_runner: shared_ptr<DefaultForegroundTaskRunner, *mut DefaultForegroundTaskRunner>,
    ) {
        let _task_runner = rt::guard(&raw mut task_runner);
        (*this).task_runner_ =
            shared_ptr::<DefaultForegroundTaskRunner, *mut DefaultForegroundTaskRunner>::__Cr_new_T_d58d3(task_runner);
        let p_1 = &raw mut (*task_runner.op_arrow()).nesting_depth_;
        *p_1 = (*p_1).wrapping_add(1);
    }

    pub unsafe fn dtor(this: *mut Self) {
        let p_1 = &raw mut (*(*this).task_runner_.op_arrow()).nesting_depth_;
        *p_1 = (*p_1).wrapping_sub(1);
        shared_ptr::<DefaultForegroundTaskRunner, *mut DefaultForegroundTaskRunner>::dtor(
            &raw mut (*this).task_runner_,
        );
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
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            (*this).terminated_ = true;
            deque_pair_Nestability_unique_ptr_Task::swap(&raw mut (*this).task_queue_, &raw mut obsolete_tasks);
            priority_queue_DelayedEntry_4b47::swap(
                &raw mut (*this).delayed_task_queue_,
                &raw mut obsolete_delayed_tasks,
            );
            queue_unique_ptr_IdleTask::swap(&raw mut (*this).idle_task_queue_, &raw mut obsolete_idle_tasks);
        }
        while !deque_pair_Nestability_unique_ptr_Task::empty(&raw const obsolete_tasks) {
            deque_pair_Nestability_unique_ptr_Task::__Cr_pop_front_3d2d3(&raw mut obsolete_tasks);
        }
        while !priority_queue_DelayedEntry_4b47::__Cr_empty_const_b9449(&raw const obsolete_delayed_tasks) {
            priority_queue_DelayedEntry_4b47::__Cr_pop_5e671(&raw mut obsolete_delayed_tasks);
        }
        while !queue_unique_ptr_IdleTask::__Cr_empty_const_db18b(&raw const obsolete_idle_tasks) {
            queue_unique_ptr_IdleTask::__Cr_pop_2b540(&raw mut obsolete_idle_tasks);
        }
    }

    /// The same as PostTask or PostNonNestableTask, but the lock is already held
    /// by the caller. If the task runner is already terminated, the task is
    /// returned (such that it can be deleted later, after releasing the lock).
    /// Otherwise, nullptr is returned.
    pub unsafe fn PostTaskLocked(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        nestability: DefaultForegroundTaskRunner_Nestability,
    ) -> __Cr_unique_ptr_Task_abff1 {
        let _task = rt::guard(&raw mut task);
        if (*this).terminated_ {
            return __Cr_unique_ptr_Task_abff1::new(&raw mut task);
        }
        deque_pair_Nestability_unique_ptr_Task::push_back_pair_Nestability_unique_ptr_Task_ref(
            &raw mut (*this).task_queue_,
            &mut rt::scoped(__Cr_make_pair_T_T_525_4eb0f::<DefaultForegroundTaskRunner_Nestability, Task>(
                nestability,
                &raw mut task,
            ))
            .0,
        );
        ConditionVariable::NotifyOne(&raw mut (*this).event_loop_control_);
        __Cr_unique_ptr_Task_abff1::new_157()
    }

    /// v8::TaskRunner implementation.
    pub unsafe fn PostTaskImpl(this: *mut Self, mut task: __Cr_unique_ptr_Task_abff1, location: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        __Cr_unique_ptr_Task_abff1::__Cr_op_assign_unique_ptr_Task_ref_7f4da(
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

    /// The same as PostDelayedTask or PostNonNestableDelayedTask, but the lock is
    /// already held by the caller.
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
        let deadline = Self::MonotonicallyIncreasingTime(this) + delay_in_seconds;
        priority_queue_DelayedEntry_4b47::push_DelayedEntry_ref(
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
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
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
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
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
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if (*this).terminated_ {
            return;
        }
        queue_unique_ptr_IdleTask::__Cr_push_T_ea41d(&raw mut (*this).idle_task_queue_, &raw mut task);
    }

    /// v8::TaskRunner implementation.
    pub unsafe fn IdleTasksEnabled(this: *mut Self) -> bool {
        (*this).idle_task_support_ == idle_task_support::kEnabled
    }

    pub unsafe fn PostNonNestableTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        __Cr_unique_ptr_Task_abff1::__Cr_op_assign_unique_ptr_Task_ref_7f4da(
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

    /// A non-nestable task is poppable only if the task runner is not nested,
    /// i.e. if a task is not being run from within a task. A nestable task is
    /// always poppable.
    pub unsafe fn HasPoppableTaskInQueue(this: *const Self) -> bool {
        if (*this).nesting_depth_ == 0 {
            return !deque_pair_Nestability_unique_ptr_Task::empty(&raw const (*this).task_queue_);
        }
        let mut it = deque_pair_Nestability_unique_ptr_Task::cbegin(&raw const (*this).task_queue_);
        while !__Cr_op_eq_T_T_74c59::<pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>>(
            it,
            deque_pair_Nestability_unique_ptr_Task::cend(&raw const (*this).task_queue_),
        ) {
            if (*it.op_arrow()).first == Self::kNestable {
                return true;
            }
            __deque_iterator_eb47::__Cr_op_post_inc_i32_c2b13(&raw mut it, 0);
        }
        false
    }

    /// Move delayed tasks that hit their deadline to the main queue. Returns all
    /// tasks that expired but were not scheduled because the task runner was
    /// terminated.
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
                vector_unique_ptr_Task::__Cr_emplace_back_T_1091_e9251(ret, &raw mut to_delete);
            }
        }
        core::mem::forget(_expired_tasks_to_delete);
    }

    pub unsafe fn PopTaskFromQueue(this: *mut Self, wait_for_work: MessageLoopBehavior) -> __Cr_unique_ptr_Task_abff1 {
        let mut tasks_to_delete = vector_unique_ptr_Task::new();
        let _tasks_to_delete = rt::guard(&raw mut tasks_to_delete);
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        {
            rt::temp!(t_1, vector_unique_ptr_Task);
            Self::MoveExpiredDelayedTasksLocked(t_1.p(), this);
            vector_unique_ptr_Task::op_assign_vector_unique_ptr_Task_ref(&raw mut tasks_to_delete, t_1.live());
        }
        while !Self::HasPoppableTaskInQueue(this) {
            if wait_for_work == message_loop_behavior::kDoNotWait {
                return __Cr_unique_ptr_Task_abff1::new_157();
            }
            Self::WaitForTaskLocked(this);
            rt::local!(new_tasks_to_delete, vector_unique_ptr_Task);
            Self::MoveExpiredDelayedTasksLocked(new_tasks_to_delete, this);
            let _new_tasks_to_delete = rt::guard(new_tasks_to_delete);
            vector_unique_ptr_Task::insert_7b69(
                &raw mut tasks_to_delete,
                __wrap_iter::<*const __Cr_unique_ptr_Task_abff1>::new_T_56(vector_unique_ptr_Task::end(
                    &raw mut tasks_to_delete,
                )),
                make_move_iterator::<__Cr_unique_ptr_Task_abff1>(vector_unique_ptr_Task::begin(new_tasks_to_delete)),
                make_move_iterator::<__Cr_unique_ptr_Task_abff1>(vector_unique_ptr_Task::end(new_tasks_to_delete)),
            );
        }
        let mut it = deque_pair_Nestability_unique_ptr_Task::__Cr_begin_a401d::<32>(&raw mut (*this).task_queue_);
        while !__Cr_op_eq_T_T_4611b::<pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>>(
            it,
            deque_pair_Nestability_unique_ptr_Task::__Cr_end_062c3::<32>(&raw mut (*this).task_queue_),
        ) {
            // When the task queue is nested (i.e. popping a task from the queue from
            // within a task), only nestable tasks may run. Otherwise, any task may run.
            if (*this).nesting_depth_ == 0 || (*it.op_arrow()).first == Self::kNestable {
                break;
            }
            __deque_iterator_fe89::__Cr_op_post_inc_i32_2ff3c(&raw mut it, 0);
        }
        let mut task = __Cr_unique_ptr_Task_abff1::new(&raw mut (*it.op_arrow()).second);
        let _task = rt::guard(&raw mut task);
        deque_pair_Nestability_unique_ptr_Task::erase(&raw mut (*this).task_queue_, __deque_iterator_eb47::new_331(it));
        core::mem::forget(_task);
        task
    }

    /// A caller of this function has to hold {mutex_}.
    pub unsafe fn PopTaskFromDelayedQueueLocked(
        this: *mut Self,
        nestability: *mut DefaultForegroundTaskRunner_Nestability,
    ) -> __Cr_unique_ptr_Task_abff1 {
        if priority_queue_DelayedEntry_4b47::__Cr_empty_const_b9449(&raw const (*this).delayed_task_queue_) {
            return __Cr_unique_ptr_Task_abff1::new_157();
        }
        let now = Self::MonotonicallyIncreasingTime(this);
        let entry = priority_queue_DelayedEntry_4b47::__Cr_top_const_44901(&raw const (*this).delayed_task_queue_);
        if (*entry).timeout_time > now {
            return __Cr_unique_ptr_Task_abff1::new_157();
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
        priority_queue_DelayedEntry_4b47::__Cr_pop_5e671(&raw mut (*this).delayed_task_queue_);
        core::mem::forget(_task);
        task
    }

    pub unsafe fn PopTaskFromIdleQueue(this: *mut Self) -> unique_ptr_IdleTask {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if queue_unique_ptr_IdleTask::__Cr_empty_const_db18b(&raw const (*this).idle_task_queue_) {
            return unique_ptr_IdleTask::new_157();
        }
        let mut task = unique_ptr_IdleTask::new(queue_unique_ptr_IdleTask::__Cr_front_b235f::<64>(
            &raw mut (*this).idle_task_queue_,
        ));
        let _task = rt::guard(&raw mut task);
        queue_unique_ptr_IdleTask::__Cr_pop_2b540(&raw mut (*this).idle_task_queue_);
        core::mem::forget(_task);
        task
    }

    pub unsafe fn WaitForTaskLocked(this: *mut Self) {
        if !priority_queue_DelayedEntry_4b47::__Cr_empty_const_b9449(&raw const (*this).delayed_task_queue_) {
            let now = Self::MonotonicallyIncreasingTime(this);
            let entry = priority_queue_DelayedEntry_4b47::__Cr_top_const_44901(&raw const (*this).delayed_task_queue_);
            let time_until_task = (*entry).timeout_time - now;
            if time_until_task > 0.0 {
                ConditionVariable::WaitFor(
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
        priority_queue_DelayedEntry_4b47::__Cr_dtor_c7a61(&raw mut (*this).delayed_task_queue_);
        queue_unique_ptr_IdleTask::__Cr_dtor_9fde7(&raw mut (*this).idle_task_queue_);
        deque_pair_Nestability_unique_ptr_Task::__Cr_dtor_add0e(&raw mut (*this).task_queue_);
        ConditionVariable::dtor(&raw mut (*this).event_loop_control_);
        Mutex::dtor(&raw mut (*this).mutex_);
        TaskRunner::dtor(this as *mut TaskRunner);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultForegroundTaskRunner_RunTaskScope {
    pub task_runner_: shared_ptr<DefaultForegroundTaskRunner, *mut DefaultForegroundTaskRunner>,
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

/// Some helper constructs for the {delayed_task_queue_}.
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
        __Cr_unique_ptr_Task_abff1::__Cr_op_assign_unique_ptr_Task_ref_7f4da(
            &raw mut (*this).task,
            &raw mut (*p1).task,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_unique_ptr_Task_abff1::__Cr_dtor_82e25(&raw mut (*this).task); }
}

/// Define a comparison operator for the delayed_task_queue_ to make sure
/// that the unique_ptr in the DelayedEntry is not accessed in the priority
/// queue. This is necessary because we have to reset the unique_ptr when we
/// remove a DelayedEntry from the priority queue.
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
