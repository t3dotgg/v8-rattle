// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/default-job.cc, src/libplatform/default-job.h
// What libv8.so has in another form than src/libplatform/default_job.rs, or alone.

use super::*;
use crate::include::v8_platform::JobTaskVtable;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobStateJobDelegateVtable {
    pub should_yield: unsafe extern "C" fn(*mut DefaultJobStateJobDelegate) -> bool,
    pub notify_concurrency_increase: unsafe extern "C" fn(*mut DefaultJobStateJobDelegate),
    pub get_task_id: unsafe extern "C" fn(*mut DefaultJobStateJobDelegate) -> u8,
    pub is_joining_thread: unsafe extern "C" fn(*const DefaultJobStateJobDelegate) -> bool,
}

unsafe extern "C" fn default_job_state_job_delegate_vtable_should_yield(p0: *mut DefaultJobStateJobDelegate) -> bool {
    (*p0).should_yield()
}

unsafe extern "C" fn default_job_state_job_delegate_vtable_notify_concurrency_increase(
    p0: *mut DefaultJobStateJobDelegate,
) {
    (*p0).notify_concurrency_increase()
}

unsafe extern "C" fn default_job_state_job_delegate_vtable_get_task_id(p0: *mut DefaultJobStateJobDelegate) -> u8 {
    (*p0).get_task_id()
}

unsafe extern "C" fn default_job_state_job_delegate_vtable_is_joining_thread(
    p0: *const DefaultJobStateJobDelegate,
) -> bool {
    (*p0).is_joining_thread()
}

pub static DEFAULT_JOB_STATE_JOB_DELEGATE_VTABLE: rt::Const<(rt::VTable<DefaultJobStateJobDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DefaultJobStateJobDelegateVtable {
            should_yield: default_job_state_job_delegate_vtable_should_yield,
            notify_concurrency_increase: default_job_state_job_delegate_vtable_notify_concurrency_increase,
            get_task_id: default_job_state_job_delegate_vtable_get_task_id,
            is_joining_thread: default_job_state_job_delegate_vtable_is_joining_thread,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobHandleVtable {
    pub destroy: unsafe extern "C" fn(*mut DefaultJobHandle),
    pub delete: unsafe extern "C" fn(*mut DefaultJobHandle),
    pub notify_concurrency_increase: unsafe extern "C" fn(*mut DefaultJobHandle),
    pub join: unsafe extern "C" fn(*mut DefaultJobHandle),
    pub cancel: unsafe extern "C" fn(*mut DefaultJobHandle),
    pub cancel_and_detach: unsafe extern "C" fn(*mut DefaultJobHandle),
    pub is_active: unsafe extern "C" fn(*mut DefaultJobHandle) -> bool,
    pub is_valid: unsafe extern "C" fn(*mut DefaultJobHandle) -> bool,
    pub update_priority_enabled: unsafe extern "C" fn(*const DefaultJobHandle) -> bool,
    pub update_priority: unsafe extern "C" fn(*mut DefaultJobHandle, u8),
}

unsafe extern "C" fn default_job_handle_vtable_destroy(p0: *mut DefaultJobHandle) { (*p0).destroy() }

unsafe extern "C" fn default_job_handle_vtable_delete(p0: *mut DefaultJobHandle) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn default_job_handle_vtable_notify_concurrency_increase(p0: *mut DefaultJobHandle) {
    (*p0).notify_concurrency_increase()
}

unsafe extern "C" fn default_job_handle_vtable_join(p0: *mut DefaultJobHandle) { (*p0).join() }

unsafe extern "C" fn default_job_handle_vtable_cancel(p0: *mut DefaultJobHandle) { (*p0).cancel() }

unsafe extern "C" fn default_job_handle_vtable_cancel_and_detach(p0: *mut DefaultJobHandle) {
    (*p0).cancel_and_detach()
}

unsafe extern "C" fn default_job_handle_vtable_is_active(p0: *mut DefaultJobHandle) -> bool { (*p0).is_active() }

unsafe extern "C" fn default_job_handle_vtable_is_valid(p0: *mut DefaultJobHandle) -> bool { (*p0).is_valid() }

unsafe extern "C" fn default_job_handle_vtable_update_priority_enabled(p0: *const DefaultJobHandle) -> bool {
    (*p0).update_priority_enabled()
}

unsafe extern "C" fn default_job_handle_vtable_update_priority(p0: *mut DefaultJobHandle, p1: u8) {
    (*p0).update_priority(TaskPriority::from_raw(p1))
}

pub static DEFAULT_JOB_HANDLE_VTABLE: rt::Const<(rt::VTable<DefaultJobHandleVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DefaultJobHandleVtable {
        destroy: default_job_handle_vtable_destroy,
        delete: default_job_handle_vtable_delete,
        notify_concurrency_increase: default_job_handle_vtable_notify_concurrency_increase,
        join: default_job_handle_vtable_join,
        cancel: default_job_handle_vtable_cancel,
        cancel_and_detach: default_job_handle_vtable_cancel_and_detach,
        is_active: default_job_handle_vtable_is_active,
        is_valid: default_job_handle_vtable_is_valid,
        update_priority_enabled: default_job_handle_vtable_update_priority_enabled,
        update_priority: default_job_handle_vtable_update_priority,
    },
},));

impl DefaultJobWorker {
    #[inline]
    pub unsafe fn run(&self) {
        rt::scoped!(shared_ptr<DefaultJobState>, shared_state = self.state.lock());
        if !shared_state.to_bool() {
            return;
        }
        if !shared_state.can_run_first_task() {
            return;
        }
        loop {
            {
                // Scope of |delegate| must not outlive did_run_task() so that associated
                // state is freed before the worker becomes inactive.
                rt::scoped!(
                    DefaultJobStateJobDelegate,
                    delegate = DefaultJobStateJobDelegate::new(shared_state.get(), false)
                );
                ((*self.job_task.cast::<Ptr<JobTaskVtable>>()).run)(
                    self.job_task.raw(),
                    delegate.p().raw() as *mut JobDelegate,
                );
            }
            if !shared_state.did_run_task() {
                break;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobWorkerVtable {
    pub destroy: unsafe extern "C" fn(*mut DefaultJobWorker),
    pub delete: unsafe extern "C" fn(*mut DefaultJobWorker),
    pub run: unsafe extern "C" fn(*mut DefaultJobWorker),
}

unsafe extern "C" fn default_job_worker_vtable_destroy(p0: *mut DefaultJobWorker) { (*p0).destroy() }

unsafe extern "C" fn default_job_worker_vtable_delete(p0: *mut DefaultJobWorker) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn default_job_worker_vtable_run(p0: *mut DefaultJobWorker) { (*p0).run() }

pub static DEFAULT_JOB_WORKER_VTABLE: rt::Const<(rt::VTable<DefaultJobWorkerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DefaultJobWorkerVtable {
        destroy: default_job_worker_vtable_destroy,
        delete: default_job_worker_vtable_delete,
        run: default_job_worker_vtable_run,
    },
},));

impl DefaultJobState {
    pub unsafe fn join(&self) {
        let wait_for_participation_opportunity = move || -> usize {
            // Subtract one from active_workers since the current thread is not
            // participating yet.
            let mut max_concurrency = self.capped_max_concurrency(self.active_workers.wrapping_sub(1));
            // Wait until we can participate in the job.
            while self.active_workers > max_concurrency && self.active_workers > 1 {
                self.worker_released_condition.wait(self.mutex.p());
                max_concurrency = self.capped_max_concurrency(self.active_workers.wrapping_sub(1));
            }
            if max_concurrency != 0 {
                return max_concurrency;
            }
            // The job is done (max_concurrency dropped to zero).
            self.m().active_workers = 0;
            AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.is_canceled, true, MEMORY_ORDER_RELAXED);
            0
        };
        let mut num_tasks_to_post: usize = 0;
        {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            self.m().priority = TaskPriority::UserBlocking;
            // Reserve a worker for the joining (current) thread.
            // get_max_concurrency() is ignored here, but if necessary we wait below
            // for workers to return so we don't exceed get_max_concurrency().
            self.m().num_worker_threads = self.num_worker_threads.wrapping_add(1);
            self.m().active_workers = self.active_workers.wrapping_add(1);
            let mut max_concurrency: usize = wait_for_participation_opportunity();
            if max_concurrency == 0 {
                return;
            }
            // Compute the number of additional worker tasks to spawn.
            if max_concurrency > self.active_workers.wrapping_add(self.pending_tasks) {
                num_tasks_to_post = max_concurrency.wrapping_sub(self.active_workers).wrapping_sub(self.pending_tasks);
                self.m().pending_tasks = self.pending_tasks.wrapping_add(num_tasks_to_post);
            }
        }
        // Spawn more worker tasks if needed.
        for _ in 0..num_tasks_to_post {
            self.call_on_worker_thread(
                TaskPriority::UserBlocking,
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique_with_args_default_job_worker(
                        rt::scoped(self.shared_from_this()).0,
                        Ptr::to(&mut self.job_task.get()),
                    ))
                    .0,
                )),
            );
        }
        rt::scoped!(DefaultJobStateJobDelegate, delegate = DefaultJobStateJobDelegate::new(self.p(), true));
        loop {
            // Participate in job execution, as one active worker.
            let object = self.job_task.arrow();
            ((*object.cast::<Ptr<JobTaskVtable>>()).run)(object.raw(), delegate.p().raw() as *mut JobDelegate);
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            if wait_for_participation_opportunity() == 0 {
                return;
            }
        }
    }

    pub unsafe fn is_active(&self) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let object = self.job_task.arrow();
        ((*object.cast::<Ptr<JobTaskVtable>>()).get_max_concurrency)(object.raw(), self.active_workers) != 0
            || self.active_workers != 0
    }

    /// Returns get_max_concurrency() capped by the number of threads used by this
    /// job.
    pub unsafe fn capped_max_concurrency(&self, worker_count: usize) -> usize {
        let object = self.job_task.arrow();
        ((*object.cast::<Ptr<JobTaskVtable>>()).get_max_concurrency)(object.raw(), worker_count)
            .min(self.num_worker_threads)
    }
}
