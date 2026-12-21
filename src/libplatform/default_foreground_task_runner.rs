// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/default-foreground-task-runner.cc, src/libplatform/default-foreground-task-runner.h

use std::ptr;
use crate::include::libplatform::libplatform::{IdleTaskSupport, MessageLoopBehavior};
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_platform::{IdleTask, Task, TaskRunner};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::deque::{__deque_iterator, deque, eq};
use crate::lib::iterator::{__wrap_iter, make_move_iterator};
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use crate::lib::queue::{PriorityQueueDelayedEntry, QueueIdleTask};
use crate::lib::utility::{PairDefaultForegroundTaskRunnerNestability, make_pair};
use crate::lib::vector::VectorTask;
use crate::src::base::logging::v8_fatal;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::{TimeConstants, TimeDelta};
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(DefaultForegroundTaskRunner, base: TaskRunner);

impl DefaultForegroundTaskRunner {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) {
        ((*self.p().cast::<Ptr<DefaultForegroundTaskRunnerVtable>>()).destroy)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_FOREGROUND_TASK_RUNNER_VTABLE));
        self.delayed_task_queue.destroy_delayed_entry();
        self.idle_task_queue.destroy::<64, 64>();
        self.task_queue.destroy_2::<32, 32>();
        self.event_loop_control.destroy();
        self.mutex.destroy();
        TaskRunner::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunTaskScope {
    pub task_runner: shared_ptr<DefaultForegroundTaskRunner>,
}

impl rt::Destroy for RunTaskScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut RunTaskScope) { RunTaskScope::destroy(&*this) }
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
    unsafe fn destroy(this: *mut DelayedEntry) { DelayedEntry::destroy(&*this) }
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
    pub unsafe fn call(self, left: Ptr<DelayedEntry>, right: Ptr<DelayedEntry>) -> bool {
        left.timeout_time > right.timeout_time
    }
}

impl DelayedEntry {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            timeout_time: other.timeout_time,
            nestability: other.nestability,
            task: unique_ptr::new_move(other.task.p()),
        }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().timeout_time = other.timeout_time;
        self.m().nestability = other.nestability;
        self.task.assign_move::<(), (), ()>(other.task.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.task.destroy::<(), (), (), ()>(); }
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
        type_info: ptr::null(),
        slots: DefaultForegroundTaskRunnerVtable {
            idle_tasks_enabled: |p0| unsafe { (*p0).idle_tasks_enabled() },
            non_nestable_tasks_enabled: |p0| unsafe { (*p0).non_nestable_tasks_enabled() },
            non_nestable_delayed_tasks_enabled: |p0| unsafe { (*p0).non_nestable_delayed_tasks_enabled() },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            post_task_impl: |p0, p1, p2| unsafe { (*p0).post_task_impl(rt::same_bytes(p1), Ptr::new(p2)) },
            post_non_nestable_task_impl: |p0, p1, p2| unsafe {
                (*p0).post_non_nestable_task_impl(rt::same_bytes(p1), Ptr::new(p2))
            },
            post_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                (*p0).post_delayed_task_impl(rt::same_bytes(p1), p2, Ptr::new(p3))
            },
            post_non_nestable_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                (*p0).post_non_nestable_delayed_task_impl(rt::same_bytes(p1), p2, Ptr::new(p3))
            },
            post_idle_task_impl: |p0, p1, p2| unsafe { (*p0).post_idle_task_impl(rt::same_bytes(p1), Ptr::new(p2)) },
        },
    },));

rt::forward!(DelayedEntry as NewWithZone<Ptr<DelayedEntry>, false, (), (), (), false>: new(other: Ptr<DelayedEntry>) -> Self = Self::new_move);

impl RunTaskScope {
    pub unsafe fn construct(&self, mut task_runner: shared_ptr<DefaultForegroundTaskRunner>) {
        let _task_runner = rt::guard(task_runner.p());
        self.m().task_runner = shared_ptr::new_copy(task_runner);
        // DCHECK_GE(task_runner->nesting_depth, 0);
        let p = task_runner.nesting_depth.p();
        *p.m() = (*p).wrapping_add(1);
    }

    pub unsafe fn destroy(&self) {
        // DCHECK_GT(task_runner->nesting_depth, 0);
        let p = self.task_runner.nesting_depth.p();
        *p.m() = (*p).wrapping_sub(1);
        self.task_runner.destroy();
    }
}

impl DefaultForegroundTaskRunner {
    pub unsafe fn construct(&self, idle_task_support: IdleTaskSupport, time_function: Option<unsafe fn() -> f64>) {
        *self.p().cast::<TaskRunner>().m() = TaskRunner::new();
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_FOREGROUND_TASK_RUNNER_VTABLE));
        self.m().terminated = false;
        self.mutex.construct();
        self.event_loop_control.construct();
        self.m().nesting_depth = 0;
        self.m().task_queue = deque::<PairDefaultForegroundTaskRunnerNestability>::new();
        self.m().idle_task_support = idle_task_support;
        self.m().idle_task_queue = QueueIdleTask::new();
        self.m().delayed_task_queue = PriorityQueueDelayedEntry::new();
        self.m().time_function = time_function;
    }

    pub unsafe fn terminate(&self) {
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
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            self.m().terminated = true;
            self.task_queue.swap(obsolete_tasks.p());
            self.delayed_task_queue.swap(obsolete_delayed_tasks.p());
            self.idle_task_queue.swap(obsolete_idle_tasks.p());
        }
        while !obsolete_tasks.empty() {
            obsolete_tasks.pop_front::<32>();
        }
        while !obsolete_delayed_tasks.empty() {
            obsolete_delayed_tasks.pop_delayed_entry();
        }
        while !obsolete_idle_tasks.empty() {
            obsolete_idle_tasks.pop::<64>();
        }
    }

    /// The same as post_task or post_non_nestable_task, but the lock is already held
    /// by the caller. If the task runner is already terminated, the task is
    /// returned (such that it can be deleted later, after releasing the lock).
    /// Otherwise, nullptr is returned.
    pub unsafe fn post_task_locked(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        nestability: DefaultForegroundTaskRunnerNestability,
    ) -> unique_ptr<Task, default_delete<Task>> {
        let _task = rt::guard(task.p());
        if self.terminated {
            return unique_ptr::new_move(task.p());
        }
        self.task_queue.push_back::<32>(Ptr::to(
            &mut rt::scoped(make_pair::<
                Ptr<DefaultForegroundTaskRunnerNestability>,
                unique_ptr<Task, default_delete<Task>>,
                _,
                _,
                DefaultForegroundTaskRunnerNestability,
                unique_ptr<Task, default_delete<Task>>,
            >(nestability, task.p()))
            .0,
        ));
        self.event_loop_control.notify_one();
        unique_ptr::new()
    }

    /// v8::TaskRunner implementation.
    pub unsafe fn post_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        task.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(
                self.post_task_locked(unique_ptr::new_move(task.p()), DefaultForegroundTaskRunnerNestability::Nestable),
            )
            .0,
        ));
    }

    pub unsafe fn monotonically_increasing_time(&self) -> f64 { rt::known(self.time_function)() }

    /// The same as post_delayed_task or post_non_nestable_delayed_task, but the lock is
    /// already held by the caller.
    pub unsafe fn post_delayed_task_locked(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        nestability: DefaultForegroundTaskRunnerNestability,
    ) {
        let _task = rt::guard(task.p());
        rt::dcheck!(delay_in_seconds >= 0.0);
        if self.terminated {
            return;
        }
        let deadline = self.monotonically_increasing_time() + delay_in_seconds;
        self.delayed_task_queue.push_move_delayed_entry(Ptr::to(
            &mut rt::scoped(DelayedEntry { timeout_time: deadline, nestability, task: unique_ptr::new_move(task.p()) })
                .0,
        ));
        self.event_loop_control.notify_one();
    }

    pub unsafe fn post_delayed_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.post_delayed_task_locked(
            unique_ptr::new_move(task.p()),
            delay_in_seconds,
            DefaultForegroundTaskRunnerNestability::Nestable,
        );
    }

    pub unsafe fn post_non_nestable_delayed_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.post_delayed_task_locked(
            unique_ptr::new_move(task.p()),
            delay_in_seconds,
            DefaultForegroundTaskRunnerNestability::NonNestable,
        );
    }

    pub unsafe fn post_idle_task_impl(
        &self,
        mut task: unique_ptr<IdleTask, default_delete<IdleTask>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        let _cmp = matches!(self.idle_task_support, IdleTaskSupport::Enabled);
        rt::check!(_cmp, v8_fatal, c"IdleTaskSupport::kEnabled == idle_task_support_");
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.terminated {
            return;
        }
        self.idle_task_queue.push(task.p());
    }

    /// v8::TaskRunner implementation.
    pub unsafe fn idle_tasks_enabled(&self) -> bool { matches!(self.idle_task_support, IdleTaskSupport::Enabled) }

    pub unsafe fn post_non_nestable_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        task.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(
                self.post_task_locked(
                    unique_ptr::new_move(task.p()),
                    DefaultForegroundTaskRunnerNestability::NonNestable,
                ),
            )
            .0,
        ));
    }

    pub unsafe fn non_nestable_tasks_enabled(&self) -> bool { true }

    pub unsafe fn non_nestable_delayed_tasks_enabled(&self) -> bool { true }

    /// A non-nestable task is poppable only if the task runner is not nested,
    /// i.e. if a task is not being run from within a task. A nestable task is
    /// always poppable.
    pub unsafe fn has_poppable_task_in_queue(&self) -> bool {
        if self.nesting_depth == 0 {
            return !self.task_queue.empty();
        }
        let it = self.task_queue.cbegin();
        while !eq(it, self.task_queue.cend()) {
            if matches!(it.first, DefaultForegroundTaskRunnerNestability::Nestable) {
                return true;
            }
            it.post_inc(0);
        }
        false
    }

    /// Move delayed tasks that hit their deadline to the main queue. Returns all
    /// tasks that expired but were not scheduled because the task runner was
    /// terminated.
    pub unsafe fn move_expired_delayed_tasks_locked(&self, ret: Ptr<VectorTask>) {
        let mut nestability = DefaultForegroundTaskRunnerNestability::Nestable;
        *ret.m() = VectorTask::new();
        let _expired_tasks_to_delete = rt::guard(ret);
        loop {
            rt::scoped!(unique_ptr<Task, default_delete<Task>>, task = self.pop_task_from_delayed_queue_locked(nestability.p()));
            if !task.to_bool() {
                break;
            }
            rt::scoped!(unique_ptr<Task, default_delete<Task>>, to_delete = self.post_task_locked(unique_ptr::new_move(task.p()), nestability));
            if to_delete.to_bool() {
                ret.emplace_back_with_arg::<unique_ptr<Task, default_delete<Task>>, _>(to_delete.p());
            }
        }
        core::mem::forget(_expired_tasks_to_delete);
    }

    pub unsafe fn pop_task_from_queue(
        &self,
        wait_for_work: MessageLoopBehavior,
    ) -> unique_ptr<Task, default_delete<Task>> {
        rt::scoped!(VectorTask, tasks_to_delete = VectorTask::new());
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        {
            rt::object!(VectorTask, t = self.move_expired_delayed_tasks_locked());
            tasks_to_delete.assign_move_move(t);
        }
        while !self.has_poppable_task_in_queue() {
            if matches!(wait_for_work, MessageLoopBehavior::DoNotWait) {
                return unique_ptr::new();
            }
            self.wait_for_task_locked();
            rt::object!(VectorTask, new_tasks_to_delete = self.move_expired_delayed_tasks_locked());
            tasks_to_delete.insert_copy_with_last_task(
                __wrap_iter::from_ptr(tasks_to_delete.end_mut()),
                make_move_iterator(new_tasks_to_delete.begin_mut()),
                make_move_iterator(new_tasks_to_delete.end_mut()),
            );
        }
        let it = self.task_queue.begin_mut::<32>();
        while !eq(it, self.task_queue.end_mut::<32>()) {
            // When the task queue is nested (i.e. popping a task from the queue from
            // within a task), only nestable tasks may run. Otherwise, any task may run.
            if self.nesting_depth == 0 || matches!(it.first, DefaultForegroundTaskRunnerNestability::Nestable) {
                break;
            }
            it.post_inc(0);
        }
        // DCHECK(it != task_queue.end());
        let mut task = unique_ptr::new_move(it.second.p());
        let _task = rt::guard(task.p());
        self.task_queue.erase(__deque_iterator::new(it));
        core::mem::forget(_task);
        task
    }

    /// A caller of this function has to hold {mutex}.
    pub unsafe fn pop_task_from_delayed_queue_locked(
        &self,
        nestability: Ptr<DefaultForegroundTaskRunnerNestability>,
    ) -> unique_ptr<Task, default_delete<Task>> {
        if self.delayed_task_queue.empty() {
            return unique_ptr::new();
        }
        let now = self.monotonically_increasing_time();
        let entry = self.delayed_task_queue.top();
        if entry.timeout_time > now {
            return unique_ptr::new();
        }
        // The const_cast here is necessary because there does not exist a clean way
        // to get a unique_ptr out of the priority queue. We provide the priority
        // queue with a custom comparison operator to make sure that the priority
        // queue does not access the unique_ptr. Therefore it should be safe to reset
        // the unique_ptr in the priority queue here. Note that the DelayedEntry is
        // removed from the priority_queue immediately afterwards.
        let mut task = unique_ptr::new_move(entry.task.p());
        let _task = rt::guard(task.p());
        *nestability.m() = entry.nestability;
        self.delayed_task_queue.pop_delayed_entry();
        core::mem::forget(_task);
        task
    }

    pub unsafe fn pop_task_from_idle_queue(&self) -> unique_ptr<IdleTask, default_delete<IdleTask>> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.idle_task_queue.empty() {
            return unique_ptr::new();
        }
        let mut task = unique_ptr::new_move(self.idle_task_queue.front::<64>());
        let _task = rt::guard(task.p());
        self.idle_task_queue.pop::<64>();
        core::mem::forget(_task);
        task
    }

    pub unsafe fn wait_for_task_locked(&self) {
        if !self.delayed_task_queue.empty() {
            let now = self.monotonically_increasing_time();
            let entry = self.delayed_task_queue.top();
            let time_until_task = entry.timeout_time - now;
            if time_until_task > 0.0 {
                self.event_loop_control.wait_for(
                    self.mutex.p(),
                    Ptr::to(&mut TimeDelta::from_microseconds(rt::f64_to_isize(
                        time_until_task * TimeConstants::MICROSECONDS_PER_SECOND as f64,
                    ))),
                );
            }
        } else {
            self.event_loop_control.wait(self.mutex.p());
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/libplatform/default_foreground_task_runner.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
