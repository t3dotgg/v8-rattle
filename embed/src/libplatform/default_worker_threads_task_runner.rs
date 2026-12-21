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
    pub post_task_impl: unsafe extern "C" fn(*mut DefaultWorkerThreadsTaskRunner, u64, *const SourceLocation),
    pub post_non_nestable_task_impl:
        unsafe extern "C" fn(*mut DefaultWorkerThreadsTaskRunner, u64, *const SourceLocation),
    pub post_delayed_task_impl:
        unsafe extern "C" fn(*mut DefaultWorkerThreadsTaskRunner, u64, f64, *const SourceLocation),
    pub post_non_nestable_delayed_task_impl:
        unsafe extern "C" fn(*mut DefaultWorkerThreadsTaskRunner, u64, f64, *const SourceLocation),
    pub post_idle_task_impl: unsafe extern "C" fn(*mut DefaultWorkerThreadsTaskRunner, u64, *const SourceLocation),
}

unsafe extern "C" fn default_worker_threads_task_runner_vtable_idle_tasks_enabled(
    p0: *mut DefaultWorkerThreadsTaskRunner,
) -> bool {
    (*p0).idle_tasks_enabled()
}

unsafe extern "C" fn default_worker_threads_task_runner_vtable_non_nestable_tasks_enabled(
    p0: *const DefaultWorkerThreadsTaskRunner,
) -> bool {
    Ptr::new(p0 as *mut TaskRunner).non_nestable_tasks_enabled()
}

unsafe extern "C" fn default_worker_threads_task_runner_vtable_non_nestable_delayed_tasks_enabled(
    p0: *const DefaultWorkerThreadsTaskRunner,
) -> bool {
    Ptr::new(p0 as *mut TaskRunner).non_nestable_delayed_tasks_enabled()
}

unsafe extern "C" fn default_worker_threads_task_runner_vtable_destroy(p0: *mut DefaultWorkerThreadsTaskRunner) {
    (*p0).destroy()
}

unsafe extern "C" fn default_worker_threads_task_runner_vtable_delete(p0: *mut DefaultWorkerThreadsTaskRunner) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn default_worker_threads_task_runner_vtable_post_task_impl(
    p0: *mut DefaultWorkerThreadsTaskRunner,
    p1: u64,
    p2: *const SourceLocation,
) {
    (*p0).post_task_impl(rt::same_bytes(p1), Ptr::new(p2))
}

unsafe extern "C" fn default_worker_threads_task_runner_vtable_post_non_nestable_task_impl(
    p0: *mut DefaultWorkerThreadsTaskRunner,
    p1: u64,
    p2: *const SourceLocation,
) {
    Ptr::new(p0 as *mut TaskRunner).post_non_nestable_task_impl(rt::same_bytes(p1), Ptr::new(p2))
}

unsafe extern "C" fn default_worker_threads_task_runner_vtable_post_delayed_task_impl(
    p0: *mut DefaultWorkerThreadsTaskRunner,
    p1: u64,
    p2: f64,
    p3: *const SourceLocation,
) {
    (*p0).post_delayed_task_impl(rt::same_bytes(p1), p2, Ptr::new(p3))
}

unsafe extern "C" fn default_worker_threads_task_runner_vtable_post_non_nestable_delayed_task_impl(
    p0: *mut DefaultWorkerThreadsTaskRunner,
    p1: u64,
    p2: f64,
    p3: *const SourceLocation,
) {
    Ptr::new(p0 as *mut TaskRunner).post_non_nestable_delayed_task_impl(rt::same_bytes(p1), p2, Ptr::new(p3))
}

unsafe extern "C" fn default_worker_threads_task_runner_vtable_post_idle_task_impl(
    p0: *mut DefaultWorkerThreadsTaskRunner,
    p1: u64,
    p2: *const SourceLocation,
) {
    (*p0).post_idle_task_impl(rt::same_bytes(p1), Ptr::new(p2))
}

pub static DEFAULT_WORKER_THREADS_TASK_RUNNER_VTABLE: rt::Const<(rt::VTable<DefaultWorkerThreadsTaskRunnerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
    pub unsafe fn run(&self) {
        // A thread inherits the permissions of the one that starts it, and that one
        // could be about to write code.
        if self.runner.thread_isolation_key != MemoryProtectionKey::NO_MEMORY_PROTECTION_KEY {
            MemoryProtectionKey::set_permissions_for_key(
                self.runner.thread_isolation_key,
                MemoryProtectionKeyPermission::DisableWrite,
            );
        }
        let _guard = rt::scoped(MutexGuard::new(self.runner.lock.p()));
        loop {
            rt::scoped!(MaybeNextTask, next_task = self.runner.queue.try_get_next());
            match next_task.state {
                MaybeNextTask::TASK => {
                    Mutex::unlock(self.runner.lock.p().raw());
                    let object = next_task.task.arrow();
                    ((*object.cast::<Ptr<TaskVtable>>()).run)(object.raw());
                    Mutex::lock(self.runner.lock.p().raw());
                }
                MaybeNextTask::TERMINATED => return,
                MaybeNextTask::WAIT_INDEFINITE => {
                    self.runner.idle_threads.push_back_move(self.p());
                    self.condition_var.wait(self.runner.lock.p());
                    erase(self.runner.idle_threads.p(), Ptr::to(&mut { self.p() }));
                }
                MaybeNextTask::WAIT_DELAYED => {
                    // wait_for unfortunately doesn't care about our fake time and will wait
                    // the 'real' amount of time, based on whatever clock the system call
                    // uses.
                    self.runner.idle_threads.push_back_move(self.p());
                    self.condition_var.wait_for(self.runner.lock.p(), next_task.wait_time.p());
                    // Nobody has done that if the time is over. A busy thread in the list
                    // would be woken in place of an idle or a new one.
                    erase(self.runner.idle_threads.p(), Ptr::to(&mut { self.p() }));
                }
                _ => {}
            }
        }
    }
}
