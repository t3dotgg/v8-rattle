// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/default-foreground-task-runner.cc, src/libplatform/default-foreground-task-runner.h
// What libv8.so has in another form than src/libplatform/default_foreground_task_runner.rs, or alone.

use super::*;

impl DefaultForegroundTaskRunner {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(DEFAULT_FOREGROUND_TASK_RUNNER_VTABLE);
        PriorityQueueDelayedEntry::destroy_delayed_entry(&raw mut (*this).delayed_task_queue);
        QueueIdleTask::destroy(&raw mut (*this).idle_task_queue);
        deque::<PairDefaultForegroundTaskRunnerNestability>::destroy_default_foreground_task_runner_nestability(
            &raw mut (*this).task_queue,
        );
        ConditionVariable::destroy(&raw mut (*this).event_loop_control);
        Mutex::destroy(&raw mut (*this).mutex);
        TaskRunner::destroy(this as *mut TaskRunner);
    }
}

impl DelayedEntry {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).timeout_time = (*other).timeout_time;
        (*this).nestability = (*other).nestability;
        unique_ptr::<Task, default_delete<Task>>::assign_move_task(&raw mut (*this).task, &raw mut (*other).task);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<Task, default_delete<Task>>::destroy_task(&raw mut (*this).task);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultForegroundTaskRunnerVtable {
    pub idle_tasks_enabled: unsafe extern "C" fn(*mut DefaultForegroundTaskRunner) -> bool,
    pub non_nestable_tasks_enabled: unsafe extern "C" fn(*const DefaultForegroundTaskRunner) -> bool,
    pub non_nestable_delayed_tasks_enabled: unsafe extern "C" fn(*const DefaultForegroundTaskRunner) -> bool,
    pub destroy: unsafe extern "C" fn(*mut DefaultForegroundTaskRunner),
    pub delete: unsafe extern "C" fn(*mut DefaultForegroundTaskRunner),
    pub post_task_impl: unsafe extern "C" fn(*mut DefaultForegroundTaskRunner, usize, *const SourceLocation),
    pub post_non_nestable_task_impl:
        unsafe extern "C" fn(*mut DefaultForegroundTaskRunner, usize, *const SourceLocation),
    pub post_delayed_task_impl:
        unsafe extern "C" fn(*mut DefaultForegroundTaskRunner, usize, f64, *const SourceLocation),
    pub post_non_nestable_delayed_task_impl:
        unsafe extern "C" fn(*mut DefaultForegroundTaskRunner, usize, f64, *const SourceLocation),
    pub post_idle_task_impl: unsafe extern "C" fn(*mut DefaultForegroundTaskRunner, usize, *const SourceLocation),
}

unsafe extern "C" fn default_foreground_task_runner_vtable_idle_tasks_enabled(
    p0: *mut DefaultForegroundTaskRunner,
) -> bool {
    DefaultForegroundTaskRunner::idle_tasks_enabled(p0)
}

unsafe extern "C" fn default_foreground_task_runner_vtable_non_nestable_tasks_enabled(
    p0: *const DefaultForegroundTaskRunner,
) -> bool {
    DefaultForegroundTaskRunner::non_nestable_tasks_enabled(p0)
}

unsafe extern "C" fn default_foreground_task_runner_vtable_non_nestable_delayed_tasks_enabled(
    p0: *const DefaultForegroundTaskRunner,
) -> bool {
    DefaultForegroundTaskRunner::non_nestable_delayed_tasks_enabled(p0)
}

unsafe extern "C" fn default_foreground_task_runner_vtable_destroy(p0: *mut DefaultForegroundTaskRunner) {
    DefaultForegroundTaskRunner::destroy(p0)
}

unsafe extern "C" fn default_foreground_task_runner_vtable_delete(p0: *mut DefaultForegroundTaskRunner) {
    DefaultForegroundTaskRunner::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn default_foreground_task_runner_vtable_post_task_impl(
    p0: *mut DefaultForegroundTaskRunner,
    p1: usize,
    p2: *const SourceLocation,
) {
    DefaultForegroundTaskRunner::post_task_impl(p0, rt::same_bytes(p1), p2)
}

unsafe extern "C" fn default_foreground_task_runner_vtable_post_non_nestable_task_impl(
    p0: *mut DefaultForegroundTaskRunner,
    p1: usize,
    p2: *const SourceLocation,
) {
    DefaultForegroundTaskRunner::post_non_nestable_task_impl(p0, rt::same_bytes(p1), p2)
}

unsafe extern "C" fn default_foreground_task_runner_vtable_post_delayed_task_impl(
    p0: *mut DefaultForegroundTaskRunner,
    p1: usize,
    p2: f64,
    p3: *const SourceLocation,
) {
    DefaultForegroundTaskRunner::post_delayed_task_impl(p0, rt::same_bytes(p1), p2, p3)
}

unsafe extern "C" fn default_foreground_task_runner_vtable_post_non_nestable_delayed_task_impl(
    p0: *mut DefaultForegroundTaskRunner,
    p1: usize,
    p2: f64,
    p3: *const SourceLocation,
) {
    DefaultForegroundTaskRunner::post_non_nestable_delayed_task_impl(p0, rt::same_bytes(p1), p2, p3)
}

unsafe extern "C" fn default_foreground_task_runner_vtable_post_idle_task_impl(
    p0: *mut DefaultForegroundTaskRunner,
    p1: usize,
    p2: *const SourceLocation,
) {
    DefaultForegroundTaskRunner::post_idle_task_impl(p0, rt::same_bytes(p1), p2)
}

pub static DEFAULT_FOREGROUND_TASK_RUNNER_VTABLE: rt::Const<(rt::VTable<DefaultForegroundTaskRunnerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultForegroundTaskRunnerVtable {
            idle_tasks_enabled: default_foreground_task_runner_vtable_idle_tasks_enabled,
            non_nestable_tasks_enabled: default_foreground_task_runner_vtable_non_nestable_tasks_enabled,
            non_nestable_delayed_tasks_enabled:
                default_foreground_task_runner_vtable_non_nestable_delayed_tasks_enabled,
            destroy: default_foreground_task_runner_vtable_destroy,
            delete: default_foreground_task_runner_vtable_delete,
            post_task_impl: default_foreground_task_runner_vtable_post_task_impl,
            post_non_nestable_task_impl: default_foreground_task_runner_vtable_post_non_nestable_task_impl,
            post_delayed_task_impl: default_foreground_task_runner_vtable_post_delayed_task_impl,
            post_non_nestable_delayed_task_impl:
                default_foreground_task_runner_vtable_post_non_nestable_delayed_task_impl,
            post_idle_task_impl: default_foreground_task_runner_vtable_post_idle_task_impl,
        },
    },));

impl DefaultForegroundTaskRunner {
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
            deque::<PairDefaultForegroundTaskRunnerNestability>::pop_front_default_foreground_task_runner_nestability(
                &raw mut obsolete_tasks,
            );
        }
        while !PriorityQueueDelayedEntry::empty(&raw const obsolete_delayed_tasks) {
            PriorityQueueDelayedEntry::pop_delayed_entry(&raw mut obsolete_delayed_tasks);
        }
        while !QueueIdleTask::empty(&raw const obsolete_idle_tasks) {
            QueueIdleTask::pop(&raw mut obsolete_idle_tasks);
        }
    }

    /// v8::TaskRunner implementation.
    pub unsafe fn post_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        unique_ptr::<Task, default_delete<Task>>::assign_move_task(
            &raw mut task,
            &mut rt::scoped(Self::post_task_locked(
                this,
                unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
                DefaultForegroundTaskRunnerNestability::Nestable,
            ))
            .0,
        );
    }

    pub unsafe fn post_non_nestable_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        unique_ptr::<Task, default_delete<Task>>::assign_move_task(
            &raw mut task,
            &mut rt::scoped(Self::post_task_locked(
                this,
                unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
                DefaultForegroundTaskRunnerNestability::NonNestable,
            ))
            .0,
        );
    }

    pub unsafe fn pop_task_from_queue(
        this: *mut Self,
        wait_for_work: MessageLoopBehavior,
    ) -> unique_ptr<Task, default_delete<Task>> {
        rt::scoped!(VectorTask, tasks_to_delete = VectorTask::new());
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        {
            rt::temp!(t, VectorTask);
            Self::move_expired_delayed_tasks_locked(t.p(), this);
            VectorTask::assign_move_task(&raw mut tasks_to_delete, t.live());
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
}
