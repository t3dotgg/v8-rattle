// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/default-foreground-task-runner.cc, src/libplatform/default-foreground-task-runner.h

use crate::include::libplatform::libplatform::{IdleTaskSupport, MessageLoopBehavior};
use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::include::v8_platform::{IdleTask, Task, TaskRunner};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::deque::{__deque_iterator, deque, eq, eq_2};
use crate::lib::iterator::{__wrap_iter, make_move_iterator};
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use crate::lib::queue::{PriorityQueueDelayedEntry, QueueIdleTask};
use crate::lib::utility::{PairDefaultForegroundTaskRunnerNestability, make_pair_move};
use crate::lib::vector::VectorTask;
use crate::src::base::logging::v8_fatal;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::{TimeConstants, TimeDelta};
use crate::src::copies::base::logging::cmp_eq_impl_idle_task_support;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultForegroundTaskRunner {
    pub base: TaskRunner,
    pub terminated: bool,
    pub mutex: Mutex,
    pub event_loop_control: ConditionVariable,
    pub nesting_depth: i32,
    pub task_queue: deque<PairDefaultForegroundTaskRunnerNestability>,
    pub idle_task_support: IdleTaskSupport,
    pub idle_task_queue: QueueIdleTask,
    pub delayed_task_queue: PriorityQueueDelayedEntry,
    pub time_function: Option<unsafe fn() -> f64>,
}

#[cfg(not(feature = "libv8.so"))]
impl DefaultForegroundTaskRunner {
    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) {
        ((**(this as *const *const DefaultForegroundTaskRunnerVtable)).destroy)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(DEFAULT_FOREGROUND_TASK_RUNNER_VTABLE);
        PriorityQueueDelayedEntry::destroy_delayed_entry(&raw mut (*this).delayed_task_queue);
        QueueIdleTask::destroy(&raw mut (*this).idle_task_queue);
        deque::<PairDefaultForegroundTaskRunnerNestability>::destroy_2::<32, 32>(&raw mut (*this).task_queue);
        ConditionVariable::destroy(&raw mut (*this).event_loop_control);
        Mutex::destroy(&raw mut (*this).mutex);
        TaskRunner::destroy(this as *mut TaskRunner);
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(DefaultForegroundTaskRunner as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::dyn_destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTaskScope {
    pub task_runner: shared_ptr<DefaultForegroundTaskRunner>,
}

impl rt::Destroy for RunTaskScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut RunTaskScope) { RunTaskScope::destroy(this) }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DefaultForegroundTaskRunnerNestability {
    Nestable,
    NonNestable,
}

/// Some helper constructs for the {delayed_task_queue}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedEntry {
    pub timeout_time: f64,
    pub nestability: DefaultForegroundTaskRunnerNestability,
    pub task: unique_ptr<Task, default_delete<Task>>,
}

impl rt::Destroy for DelayedEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut DelayedEntry) { DelayedEntry::destroy(this) }
}

/// Define a comparison operator for the delayed_task_queue to make sure
/// that the unique_ptr in the DelayedEntry is not accessed in the priority
/// queue. This is necessary because we have to reset the unique_ptr when we
/// remove a DelayedEntry from the priority queue.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedEntryCompare {
    pub _empty: u8,
}

impl DelayedEntryCompare {
    #[inline]
    pub unsafe fn call(self, left: *const DelayedEntry, right: *const DelayedEntry) -> bool {
        (*left).timeout_time > (*right).timeout_time
    }
}

impl DelayedEntry {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            timeout_time: (*other).timeout_time,
            nestability: (*other).nestability,
            task: unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut (*other).task),
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).timeout_time = (*other).timeout_time;
        (*this).nestability = (*other).nestability;
        unique_ptr::<Task, default_delete<Task>>::assign_move::<(), (), ()>(
            &raw mut (*this).task,
            &raw mut (*other).task,
        );
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<Task, default_delete<Task>>::destroy::<(), (), ()>(&raw mut (*this).task);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultForegroundTaskRunnerVtable {
    pub idle_tasks_enabled: unsafe fn(*mut DefaultForegroundTaskRunner) -> bool,
    pub non_nestable_tasks_enabled: unsafe fn(*const DefaultForegroundTaskRunner) -> bool,
    pub non_nestable_delayed_tasks_enabled: unsafe fn(*const DefaultForegroundTaskRunner) -> bool,
    pub destroy: unsafe fn(*mut DefaultForegroundTaskRunner),
    pub delete: unsafe fn(*mut DefaultForegroundTaskRunner),
    pub post_task_impl: unsafe fn(*mut DefaultForegroundTaskRunner, usize, *const SourceLocation),
    pub post_non_nestable_task_impl: unsafe fn(*mut DefaultForegroundTaskRunner, usize, *const SourceLocation),
    pub post_delayed_task_impl: unsafe fn(*mut DefaultForegroundTaskRunner, usize, f64, *const SourceLocation),
    pub post_non_nestable_delayed_task_impl:
        unsafe fn(*mut DefaultForegroundTaskRunner, usize, f64, *const SourceLocation),
    pub post_idle_task_impl: unsafe fn(*mut DefaultForegroundTaskRunner, usize, *const SourceLocation),
}

#[cfg(not(feature = "libv8.so"))]
pub static DEFAULT_FOREGROUND_TASK_RUNNER_VTABLE: rt::Const<(rt::VTable<DefaultForegroundTaskRunnerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultForegroundTaskRunnerVtable {
            idle_tasks_enabled: DefaultForegroundTaskRunner::idle_tasks_enabled,
            non_nestable_tasks_enabled: DefaultForegroundTaskRunner::non_nestable_tasks_enabled,
            non_nestable_delayed_tasks_enabled: DefaultForegroundTaskRunner::non_nestable_delayed_tasks_enabled,
            destroy: DefaultForegroundTaskRunner::destroy,
            delete: |p0| unsafe {
                DefaultForegroundTaskRunner::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            post_task_impl: |p0, p1, p2| unsafe {
                DefaultForegroundTaskRunner::post_task_impl(p0, rt::same_bytes(p1), p2)
            },
            post_non_nestable_task_impl: |p0, p1, p2| unsafe {
                DefaultForegroundTaskRunner::post_non_nestable_task_impl(p0, rt::same_bytes(p1), p2)
            },
            post_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                DefaultForegroundTaskRunner::post_delayed_task_impl(p0, rt::same_bytes(p1), p2, p3)
            },
            post_non_nestable_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                DefaultForegroundTaskRunner::post_non_nestable_delayed_task_impl(p0, rt::same_bytes(p1), p2, p3)
            },
            post_idle_task_impl: |p0, p1, p2| unsafe {
                DefaultForegroundTaskRunner::post_idle_task_impl(p0, rt::same_bytes(p1), p2)
            },
        },
    },));

rt::forward!(DelayedEntry as NewWithZone<*mut DelayedEntry, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(DelayedEntry as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl RunTaskScope {
    pub unsafe fn construct(this: *mut Self, mut task_runner: shared_ptr<DefaultForegroundTaskRunner>) {
        let _task_runner = rt::guard(&raw mut task_runner);
        (*this).task_runner = <shared_ptr<DefaultForegroundTaskRunner>>::new_copy(task_runner);
        let p = &raw mut (*task_runner.arrow()).nesting_depth;
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn destroy(this: *mut Self) {
        let p = &raw mut (*(*this).task_runner.arrow()).nesting_depth;
        *p = (*p).wrapping_sub(1);
        <shared_ptr<DefaultForegroundTaskRunner>>::destroy(&raw mut (*this).task_runner);
    }
}

impl DefaultForegroundTaskRunner {
    pub unsafe fn construct(
        this: *mut Self,
        idle_task_support: IdleTaskSupport,
        time_function: Option<unsafe fn() -> f64>,
    ) {
        *(this as *mut TaskRunner) = TaskRunner::new();
        (*this).base.vptr = rt::table!(DEFAULT_FOREGROUND_TASK_RUNNER_VTABLE);
        (*this).terminated = false;
        Mutex::construct(&raw mut (*this).mutex);
        ConditionVariable::construct(&raw mut (*this).event_loop_control);
        (*this).nesting_depth = 0;
        (*this).task_queue = deque::<PairDefaultForegroundTaskRunnerNestability>::new();
        (*this).idle_task_support = idle_task_support;
        (*this).idle_task_queue = QueueIdleTask::new();
        (*this).delayed_task_queue = PriorityQueueDelayedEntry::new();
        (*this).time_function = time_function;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn terminate(this: *mut Self) {
        // Drain the task queues.
        // We make sure to delete tasks outside the TaskRunner lock, to avoid
        // potential deadlocks.
        rt::scoped!(
            deque<PairDefaultForegroundTaskRunnerNestability>,
            obsolete_tasks = deque::<PairDefaultForegroundTaskRunnerNestability>::new()
        );
        rt::scoped!(PriorityQueueDelayedEntry, obsolete_delayed_tasks = PriorityQueueDelayedEntry::new());
        rt::scoped!(QueueIdleTask, obsolete_idle_tasks = QueueIdleTask::new());
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            (*this).terminated = true;
            deque::<PairDefaultForegroundTaskRunnerNestability>::swap(
                &raw mut (*this).task_queue,
                &raw mut obsolete_tasks,
            );
            PriorityQueueDelayedEntry::swap(&raw mut (*this).delayed_task_queue, &raw mut obsolete_delayed_tasks);
            QueueIdleTask::swap(&raw mut (*this).idle_task_queue, &raw mut obsolete_idle_tasks);
        }
        while !deque::<PairDefaultForegroundTaskRunnerNestability>::empty(&raw const obsolete_tasks) {
            deque::<PairDefaultForegroundTaskRunnerNestability>::pop_front_2::<32>(&raw mut obsolete_tasks);
        }
        while !PriorityQueueDelayedEntry::empty(&raw const obsolete_delayed_tasks) {
            PriorityQueueDelayedEntry::pop_delayed_entry(&raw mut obsolete_delayed_tasks);
        }
        while !QueueIdleTask::empty(&raw const obsolete_idle_tasks) {
            QueueIdleTask::pop(&raw mut obsolete_idle_tasks);
        }
    }

    /// The same as post_task or post_non_nestable_task, but the lock is already held
    /// by the caller. If the task runner is already terminated, the task is
    /// returned (such that it can be deleted later, after releasing the lock).
    /// Otherwise, nullptr is returned.
    pub unsafe fn post_task_locked(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        nestability: DefaultForegroundTaskRunnerNestability,
    ) -> unique_ptr<Task, default_delete<Task>> {
        let _task = rt::guard(&raw mut task);
        if (*this).terminated {
            return unique_ptr::new_move(&raw mut task);
        }
        deque::<PairDefaultForegroundTaskRunnerNestability>::push_back::<32>(
            &raw mut (*this).task_queue,
            &mut rt::scoped(make_pair_move::<
                DefaultForegroundTaskRunnerNestability,
                unique_ptr<Task, default_delete<Task>>,
            >(nestability, &raw mut task))
            .0,
        );
        ConditionVariable::notify_one(&raw mut (*this).event_loop_control);
        unique_ptr::new()
    }

    #[cfg(not(feature = "libv8.so"))]
    /// v8::TaskRunner implementation.
    pub unsafe fn post_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        unique_ptr::<Task, default_delete<Task>>::assign_move::<(), (), ()>(
            &raw mut task,
            &mut rt::scoped(Self::post_task_locked(
                this,
                unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
                DefaultForegroundTaskRunnerNestability::Nestable,
            ))
            .0,
        );
    }

    pub unsafe fn monotonically_increasing_time(this: *mut Self) -> f64 { rt::known((*this).time_function)() }

    /// The same as post_delayed_task or post_non_nestable_delayed_task, but the lock is
    /// already held by the caller.
    pub unsafe fn post_delayed_task_locked(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        nestability: DefaultForegroundTaskRunnerNestability,
    ) {
        let _task = rt::guard(&raw mut task);
        if (*this).terminated {
            return;
        }
        let deadline = Self::monotonically_increasing_time(this) + delay_in_seconds;
        PriorityQueueDelayedEntry::push_move_delayed_entry(
            &raw mut (*this).delayed_task_queue,
            &mut rt::scoped(DelayedEntry {
                timeout_time: deadline,
                nestability,
                task: unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
            })
            .0,
        );
        ConditionVariable::notify_one(&raw mut (*this).event_loop_control);
    }

    pub unsafe fn post_delayed_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        Self::post_delayed_task_locked(
            this,
            unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
            delay_in_seconds,
            DefaultForegroundTaskRunnerNestability::Nestable,
        );
    }

    pub unsafe fn post_non_nestable_delayed_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        Self::post_delayed_task_locked(
            this,
            unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
            delay_in_seconds,
            DefaultForegroundTaskRunnerNestability::NonNestable,
        );
    }

    pub unsafe fn post_idle_task_impl(
        this: *mut Self,
        mut task: unique_ptr<IdleTask, default_delete<IdleTask>>,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        let _cmp = cmp_eq_impl_idle_task_support(IdleTaskSupport::Enabled, (*this).idle_task_support);
        rt::check!(_cmp, v8_fatal, c"IdleTaskSupport::kEnabled == idle_task_support_");
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if (*this).terminated {
            return;
        }
        QueueIdleTask::push(&raw mut (*this).idle_task_queue, &raw mut task);
    }

    /// v8::TaskRunner implementation.
    pub unsafe fn idle_tasks_enabled(this: *mut Self) -> bool {
        matches!((*this).idle_task_support, IdleTaskSupport::Enabled)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn post_non_nestable_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        unique_ptr::<Task, default_delete<Task>>::assign_move::<(), (), ()>(
            &raw mut task,
            &mut rt::scoped(Self::post_task_locked(
                this,
                unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
                DefaultForegroundTaskRunnerNestability::NonNestable,
            ))
            .0,
        );
    }

    pub unsafe fn non_nestable_tasks_enabled(this: *const Self) -> bool { true }

    pub unsafe fn non_nestable_delayed_tasks_enabled(this: *const Self) -> bool { true }

    /// A non-nestable task is poppable only if the task runner is not nested,
    /// i.e. if a task is not being run from within a task. A nestable task is
    /// always poppable.
    pub unsafe fn has_poppable_task_in_queue(this: *const Self) -> bool {
        if (*this).nesting_depth == 0 {
            return !deque::<PairDefaultForegroundTaskRunnerNestability>::empty(&raw const (*this).task_queue);
        }
        let mut it = deque::<PairDefaultForegroundTaskRunnerNestability>::cbegin(&raw const (*this).task_queue);
        while !eq_2::<PairDefaultForegroundTaskRunnerNestability>(
            it,
            deque::<PairDefaultForegroundTaskRunnerNestability>::cend(&raw const (*this).task_queue),
        ) {
            if matches!((*it.arrow()).first, DefaultForegroundTaskRunnerNestability::Nestable) {
                return true;
            }
            __deque_iterator::<
                PairDefaultForegroundTaskRunnerNestability,
                *const PairDefaultForegroundTaskRunnerNestability,
                *const *const PairDefaultForegroundTaskRunnerNestability,
            >::post_inc(&raw mut it, 0);
        }
        false
    }

    /// Move delayed tasks that hit their deadline to the main queue. Returns all
    /// tasks that expired but were not scheduled because the task runner was
    /// terminated.
    pub unsafe fn move_expired_delayed_tasks_locked(ret: *mut VectorTask, this: *mut Self) {
        let mut nestability = DefaultForegroundTaskRunnerNestability::Nestable;
        *ret = VectorTask::new();
        let _expired_tasks_to_delete = rt::guard(ret);
        loop {
            rt::scoped!(unique_ptr<Task, default_delete<Task>>, task = Self::pop_task_from_delayed_queue_locked(this, &raw mut nestability));
            if !task.to_bool() {
                break;
            }
            rt::scoped!(unique_ptr<Task, default_delete<Task>>, to_delete = Self::post_task_locked(this, unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task), nestability));
            if to_delete.to_bool() {
                VectorTask::emplace_back_10::<*mut unique_ptr<Task, default_delete<Task>>>(ret, &raw mut to_delete);
            }
        }
        core::mem::forget(_expired_tasks_to_delete);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn pop_task_from_queue(
        this: *mut Self,
        wait_for_work: MessageLoopBehavior,
    ) -> unique_ptr<Task, default_delete<Task>> {
        rt::scoped!(VectorTask, tasks_to_delete = VectorTask::new());
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        {
            rt::temp!(t, VectorTask);
            Self::move_expired_delayed_tasks_locked(t.p(), this);
            VectorTask::assign_move_move(&raw mut tasks_to_delete, t.live());
        }
        while !Self::has_poppable_task_in_queue(this) {
            if matches!(wait_for_work, MessageLoopBehavior::DoNotWait) {
                return unique_ptr::new();
            }
            Self::wait_for_task_locked(this);
            rt::object!(VectorTask, new_tasks_to_delete = Self::move_expired_delayed_tasks_locked(this));
            VectorTask::insert_copy_with_last_task(
                &raw mut tasks_to_delete,
                __wrap_iter::<*const unique_ptr<Task, default_delete<Task>>>::from_ptr(VectorTask::end_mut(
                    &raw mut tasks_to_delete,
                )),
                make_move_iterator::<unique_ptr<Task, default_delete<Task>>>(VectorTask::begin_mut(
                    new_tasks_to_delete,
                )),
                make_move_iterator::<unique_ptr<Task, default_delete<Task>>>(VectorTask::end_mut(new_tasks_to_delete)),
            );
        }
        let mut it = deque::<PairDefaultForegroundTaskRunnerNestability>::begin_mut::<32>(&raw mut (*this).task_queue);
        while !eq::<PairDefaultForegroundTaskRunnerNestability>(
            it,
            deque::<PairDefaultForegroundTaskRunnerNestability>::end_mut::<32>(&raw mut (*this).task_queue),
        ) {
            // When the task queue is nested (i.e. popping a task from the queue from
            // within a task), only nestable tasks may run. Otherwise, any task may run.
            if (*this).nesting_depth == 0
                || matches!((*it.arrow()).first, DefaultForegroundTaskRunnerNestability::Nestable)
            {
                break;
            }
            __deque_iterator::<
                PairDefaultForegroundTaskRunnerNestability,
                *mut PairDefaultForegroundTaskRunnerNestability,
                *mut *mut PairDefaultForegroundTaskRunnerNestability,
            >::post_inc(&raw mut it, 0);
        }
        let mut task = unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut (*it.arrow()).second);
        let _task = rt::guard(&raw mut task);
        deque::<PairDefaultForegroundTaskRunnerNestability>::erase(
            &raw mut (*this).task_queue,
            __deque_iterator::<
                PairDefaultForegroundTaskRunnerNestability,
                *const PairDefaultForegroundTaskRunnerNestability,
                *const *const PairDefaultForegroundTaskRunnerNestability,
            >::new(it),
        );
        core::mem::forget(_task);
        task
    }

    /// A caller of this function has to hold {mutex}.
    pub unsafe fn pop_task_from_delayed_queue_locked(
        this: *mut Self,
        nestability: *mut DefaultForegroundTaskRunnerNestability,
    ) -> unique_ptr<Task, default_delete<Task>> {
        if PriorityQueueDelayedEntry::empty(&raw const (*this).delayed_task_queue) {
            return unique_ptr::new();
        }
        let now = Self::monotonically_increasing_time(this);
        let entry = PriorityQueueDelayedEntry::top(&raw const (*this).delayed_task_queue);
        if (*entry).timeout_time > now {
            return unique_ptr::new();
        }
        // The const_cast here is necessary because there does not exist a clean way
        // to get a unique_ptr out of the priority queue. We provide the priority
        // queue with a custom comparison operator to make sure that the priority
        // queue does not access the unique_ptr. Therefore it should be safe to reset
        // the unique_ptr in the priority queue here. Note that the DelayedEntry is
        // removed from the priority_queue immediately afterwards.
        let mut task =
            unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut (*(entry as *mut DelayedEntry)).task);
        let _task = rt::guard(&raw mut task);
        *nestability = (*entry).nestability;
        PriorityQueueDelayedEntry::pop_delayed_entry(&raw mut (*this).delayed_task_queue);
        core::mem::forget(_task);
        task
    }

    pub unsafe fn pop_task_from_idle_queue(this: *mut Self) -> unique_ptr<IdleTask, default_delete<IdleTask>> {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if QueueIdleTask::empty(&raw const (*this).idle_task_queue) {
            return unique_ptr::new();
        }
        let mut task = unique_ptr::<IdleTask, default_delete<IdleTask>>::new_move(QueueIdleTask::front::<64>(
            &raw mut (*this).idle_task_queue,
        ));
        let _task = rt::guard(&raw mut task);
        QueueIdleTask::pop(&raw mut (*this).idle_task_queue);
        core::mem::forget(_task);
        task
    }

    pub unsafe fn wait_for_task_locked(this: *mut Self) {
        if !PriorityQueueDelayedEntry::empty(&raw const (*this).delayed_task_queue) {
            let now = Self::monotonically_increasing_time(this);
            let entry = PriorityQueueDelayedEntry::top(&raw const (*this).delayed_task_queue);
            let time_until_task = (*entry).timeout_time - now;
            if time_until_task > 0.0 {
                ConditionVariable::wait_for(
                    &raw mut (*this).event_loop_control,
                    &raw mut (*this).mutex,
                    &TimeDelta::from_microseconds(rt::f64_to_isize(
                        time_until_task * TimeConstants::MICROSECONDS_PER_SECOND as f64,
                    )),
                );
            }
        } else {
            ConditionVariable::wait(&raw mut (*this).event_loop_control, &raw mut (*this).mutex);
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/libplatform/default_foreground_task_runner.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
