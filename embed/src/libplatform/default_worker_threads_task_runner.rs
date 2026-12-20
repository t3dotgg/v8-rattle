// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/default-worker-threads-task-runner.cc, src/libplatform/default-worker-threads-task-runner.h
// What libv8.so has in another form than src/libplatform/default_worker_threads_task_runner.rs, or alone.

use super::*;
use crate::include::v8_platform::TaskVtable;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultWorkerThreadsTaskRunnerVtable {
    pub idle_tasks_enabled: unsafe extern "C" fn(*mut DefaultWorkerThreadsTaskRunner) -> bool,
    pub non_nestable_tasks_enabled: unsafe extern "C" fn(*const DefaultWorkerThreadsTaskRunner) -> bool,
    pub non_nestable_delayed_tasks_enabled: unsafe extern "C" fn(*const DefaultWorkerThreadsTaskRunner) -> bool,
    pub destroy: unsafe extern "C" fn(*mut DefaultWorkerThreadsTaskRunner),
    pub delete: unsafe extern "C" fn(*mut DefaultWorkerThreadsTaskRunner),
    pub post_task_impl: unsafe extern "C" fn(*mut DefaultWorkerThreadsTaskRunner, usize, *const SourceLocation),
    pub post_non_nestable_task_impl:
        unsafe extern "C" fn(*mut DefaultWorkerThreadsTaskRunner, usize, *const SourceLocation),
    pub post_delayed_task_impl:
        unsafe extern "C" fn(*mut DefaultWorkerThreadsTaskRunner, usize, f64, *const SourceLocation),
    pub post_non_nestable_delayed_task_impl:
        unsafe extern "C" fn(*mut DefaultWorkerThreadsTaskRunner, usize, f64, *const SourceLocation),
    pub post_idle_task_impl: unsafe extern "C" fn(*mut DefaultWorkerThreadsTaskRunner, usize, *const SourceLocation),
}

unsafe extern "C" fn default_worker_threads_task_runner_vtable_idle_tasks_enabled(
    p0: *mut DefaultWorkerThreadsTaskRunner,
) -> bool {
    DefaultWorkerThreadsTaskRunner::idle_tasks_enabled(p0)
}

unsafe extern "C" fn default_worker_threads_task_runner_vtable_non_nestable_tasks_enabled(
    p0: *const DefaultWorkerThreadsTaskRunner,
) -> bool {
    TaskRunner::non_nestable_tasks_enabled(p0 as *const TaskRunner)
}

unsafe extern "C" fn default_worker_threads_task_runner_vtable_non_nestable_delayed_tasks_enabled(
    p0: *const DefaultWorkerThreadsTaskRunner,
) -> bool {
    TaskRunner::non_nestable_delayed_tasks_enabled(p0 as *const TaskRunner)
}

unsafe extern "C" fn default_worker_threads_task_runner_vtable_destroy(p0: *mut DefaultWorkerThreadsTaskRunner) {
    DefaultWorkerThreadsTaskRunner::destroy(p0)
}

unsafe extern "C" fn default_worker_threads_task_runner_vtable_delete(p0: *mut DefaultWorkerThreadsTaskRunner) {
    DefaultWorkerThreadsTaskRunner::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn default_worker_threads_task_runner_vtable_post_task_impl(
    p0: *mut DefaultWorkerThreadsTaskRunner,
    p1: usize,
    p2: *const SourceLocation,
) {
    DefaultWorkerThreadsTaskRunner::post_task_impl(p0, rt::same_bytes(p1), p2)
}

unsafe extern "C" fn default_worker_threads_task_runner_vtable_post_non_nestable_task_impl(
    p0: *mut DefaultWorkerThreadsTaskRunner,
    p1: usize,
    p2: *const SourceLocation,
) {
    TaskRunner::post_non_nestable_task_impl(p0 as *mut TaskRunner, rt::same_bytes(p1), p2)
}

unsafe extern "C" fn default_worker_threads_task_runner_vtable_post_delayed_task_impl(
    p0: *mut DefaultWorkerThreadsTaskRunner,
    p1: usize,
    p2: f64,
    p3: *const SourceLocation,
) {
    DefaultWorkerThreadsTaskRunner::post_delayed_task_impl(p0, rt::same_bytes(p1), p2, p3)
}

unsafe extern "C" fn default_worker_threads_task_runner_vtable_post_non_nestable_delayed_task_impl(
    p0: *mut DefaultWorkerThreadsTaskRunner,
    p1: usize,
    p2: f64,
    p3: *const SourceLocation,
) {
    TaskRunner::post_non_nestable_delayed_task_impl(p0 as *mut TaskRunner, rt::same_bytes(p1), p2, p3)
}

unsafe extern "C" fn default_worker_threads_task_runner_vtable_post_idle_task_impl(
    p0: *mut DefaultWorkerThreadsTaskRunner,
    p1: usize,
    p2: *const SourceLocation,
) {
    DefaultWorkerThreadsTaskRunner::post_idle_task_impl(p0, rt::same_bytes(p1), p2)
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_VTABLE: rt::Const<(rt::VTable<DefaultWorkerThreadsTaskRunnerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultWorkerThreadsTaskRunnerVtable {
            idle_tasks_enabled: default_worker_threads_task_runner_vtable_idle_tasks_enabled,
            non_nestable_tasks_enabled: default_worker_threads_task_runner_vtable_non_nestable_tasks_enabled,
            non_nestable_delayed_tasks_enabled:
                default_worker_threads_task_runner_vtable_non_nestable_delayed_tasks_enabled,
            destroy: default_worker_threads_task_runner_vtable_destroy,
            delete: default_worker_threads_task_runner_vtable_delete,
            post_task_impl: default_worker_threads_task_runner_vtable_post_task_impl,
            post_non_nestable_task_impl: default_worker_threads_task_runner_vtable_post_non_nestable_task_impl,
            post_delayed_task_impl: default_worker_threads_task_runner_vtable_post_delayed_task_impl,
            post_non_nestable_delayed_task_impl:
                default_worker_threads_task_runner_vtable_post_non_nestable_delayed_task_impl,
            post_idle_task_impl: default_worker_threads_task_runner_vtable_post_idle_task_impl,
        },
    },));

impl DefaultWorkerThreadsTaskRunnerWorkerThread {
    /// This thread attempts to get tasks in a loop from |runner| and run them.
    pub unsafe fn run(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(*this).runner).lock));
        loop {
            rt::scoped!(MaybeNextTask, next_task = DelayedTaskQueue::try_get_next(&raw mut (*(*this).runner).queue));
            match next_task.state {
                MaybeNextTask::TASK => {
                    Mutex::unlock(&raw mut (*(*this).runner).lock);
                    let object = next_task.task.arrow();
                    ((**(object as *const *const TaskVtable)).run)(object);
                    Mutex::lock(&raw mut (*(*this).runner).lock);
                }
                MaybeNextTask::TERMINATED => return,
                MaybeNextTask::WAIT_INDEFINITE => {
                    vector::<*mut Self, allocator<*mut Self>>::push_back_move(
                        &raw mut (*(*this).runner).idle_threads,
                        this,
                    );
                    ConditionVariable::wait(&raw mut (*this).condition_var, &raw mut (*(*this).runner).lock);
                }
                MaybeNextTask::WAIT_DELAYED => {
                    // wait_for unfortunately doesn't care about our fake time and will wait
                    // the 'real' amount of time, based on whatever clock the system call
                    // uses.
                    vector::<*mut Self, allocator<*mut Self>>::push_back_move(
                        &raw mut (*(*this).runner).idle_threads,
                        this,
                    );
                    ConditionVariable::wait_for(
                        &raw mut (*this).condition_var,
                        &raw mut (*(*this).runner).lock,
                        &raw const next_task.wait_time,
                    );
                }
                _ => {}
            }
        }
    }
}
