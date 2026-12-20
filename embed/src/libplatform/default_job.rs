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
    DefaultJobStateJobDelegate::should_yield(p0)
}

unsafe extern "C" fn default_job_state_job_delegate_vtable_notify_concurrency_increase(
    p0: *mut DefaultJobStateJobDelegate,
) {
    DefaultJobStateJobDelegate::notify_concurrency_increase(p0)
}

unsafe extern "C" fn default_job_state_job_delegate_vtable_get_task_id(p0: *mut DefaultJobStateJobDelegate) -> u8 {
    DefaultJobStateJobDelegate::get_task_id(p0)
}

unsafe extern "C" fn default_job_state_job_delegate_vtable_is_joining_thread(
    p0: *const DefaultJobStateJobDelegate,
) -> bool {
    DefaultJobStateJobDelegate::is_joining_thread(p0)
}

pub static DEFAULT_JOB_STATE_JOB_DELEGATE_VTABLE: rt::Const<(rt::VTable<DefaultJobStateJobDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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

unsafe extern "C" fn default_job_handle_vtable_destroy(p0: *mut DefaultJobHandle) { DefaultJobHandle::destroy(p0) }

unsafe extern "C" fn default_job_handle_vtable_delete(p0: *mut DefaultJobHandle) {
    DefaultJobHandle::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn default_job_handle_vtable_notify_concurrency_increase(p0: *mut DefaultJobHandle) {
    DefaultJobHandle::notify_concurrency_increase(p0)
}

unsafe extern "C" fn default_job_handle_vtable_join(p0: *mut DefaultJobHandle) { DefaultJobHandle::join(p0) }

unsafe extern "C" fn default_job_handle_vtable_cancel(p0: *mut DefaultJobHandle) { DefaultJobHandle::cancel(p0) }

unsafe extern "C" fn default_job_handle_vtable_cancel_and_detach(p0: *mut DefaultJobHandle) {
    DefaultJobHandle::cancel_and_detach(p0)
}

unsafe extern "C" fn default_job_handle_vtable_is_active(p0: *mut DefaultJobHandle) -> bool {
    DefaultJobHandle::is_active(p0)
}

unsafe extern "C" fn default_job_handle_vtable_is_valid(p0: *mut DefaultJobHandle) -> bool {
    DefaultJobHandle::is_valid(p0)
}

unsafe extern "C" fn default_job_handle_vtable_update_priority_enabled(p0: *const DefaultJobHandle) -> bool {
    DefaultJobHandle::update_priority_enabled(p0)
}

unsafe extern "C" fn default_job_handle_vtable_update_priority(p0: *mut DefaultJobHandle, p1: u8) {
    DefaultJobHandle::update_priority(p0, TaskPriority::from_raw(p1))
}

pub static DEFAULT_JOB_HANDLE_VTABLE: rt::Const<(rt::VTable<DefaultJobHandleVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    pub unsafe fn run(this: *mut Self) {
        rt::scoped!(
            shared_ptr<DefaultJobState>,
            shared_state = weak_ptr::<DefaultJobState>::lock(&raw const (*this).state)
        );
        if !shared_state.to_bool() {
            return;
        }
        if !DefaultJobState::can_run_first_task(shared_state.arrow()) {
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
                ((**((*this).job_task as *const *const JobTaskVtable)).run)(
                    (*this).job_task,
                    &raw mut delegate as *mut JobDelegate,
                );
            }
            if !DefaultJobState::did_run_task(shared_state.arrow()) {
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

unsafe extern "C" fn default_job_worker_vtable_destroy(p0: *mut DefaultJobWorker) { DefaultJobWorker::destroy(p0) }

unsafe extern "C" fn default_job_worker_vtable_delete(p0: *mut DefaultJobWorker) {
    DefaultJobWorker::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn default_job_worker_vtable_run(p0: *mut DefaultJobWorker) { DefaultJobWorker::run(p0) }

pub static DEFAULT_JOB_WORKER_VTABLE: rt::Const<(rt::VTable<DefaultJobWorkerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobWorkerVtable {
        destroy: default_job_worker_vtable_destroy,
        delete: default_job_worker_vtable_delete,
        run: default_job_worker_vtable_run,
    },
},));

impl DefaultJobState {
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(DEFAULT_JOB_STATE_VTABLE);
        ConditionVariable::destroy(&raw mut (*this).worker_released_condition);
        Mutex::destroy(&raw mut (*this).mutex);
        unique_ptr::<JobTask, default_delete<JobTask>>::destroy_job_task(&raw mut (*this).job_task);
        enable_shared_from_this::<Self>::destroy(&raw mut (*this).base);
    }

    pub unsafe fn join(this: *mut Self) {
        let wait_for_participation_opportunity = move || -> usize {
            // Subtract one from active_workers since the current thread is not
            // participating yet.
            let mut max_concurrency = Self::capped_max_concurrency(
                this,
                __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
                    &raw const (*this).active_workers.base.base,
                )
                .wrapping_sub(1),
            );
            // Wait until we can participate in the job.
            while __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
                &raw const (*this).active_workers.base.base,
            ) > max_concurrency
                && __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
                    &raw const (*this).active_workers.base.base,
                ) > 1
            {
                Self::look_for_released_worker(this);
                max_concurrency = Self::capped_max_concurrency(
                    this,
                    __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
                        &raw const (*this).active_workers.base.base,
                    )
                    .wrapping_sub(1),
                );
                if __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
                    &raw const (*this).active_workers.base.base,
                ) <= max_concurrency
                    || __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
                        &raw const (*this).active_workers.base.base,
                    ) == 1
                {
                    break;
                }
                ConditionVariable::wait(&raw mut (*this).worker_released_condition, &raw mut (*this).mutex);
                max_concurrency = Self::capped_max_concurrency(
                    this,
                    __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
                        &raw const (*this).active_workers.base.base,
                    )
                    .wrapping_sub(1),
                );
            }
            if max_concurrency != 0 {
                return max_concurrency;
            }
            // The job is done (max_concurrency dropped to zero).
            atomic::<usize, AtomicBaseTrue<usize>>::assign(&raw mut (*this).active_workers, 0);
            __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(
                &raw mut (*this).is_canceled.base,
                true,
                MEMORY_ORDER_RELAXED,
            );
            0
        };
        let mut num_tasks_to_post: usize = 0;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            (*this).priority = TaskPriority::UserBlocking;
            // Reserve a worker for the joining (current) thread.
            // get_max_concurrency() is ignored here, but if necessary we wait below
            // for workers to return so we don't exceed get_max_concurrency().
            (*this).num_worker_threads = (*this).num_worker_threads.wrapping_add(1);
            AtomicBaseTrue::<usize>::inc(&raw mut (*this).active_workers.base);
            let mut max_concurrency: usize = wait_for_participation_opportunity();
            if max_concurrency == 0 {
                return;
            }
            // Compute the number of additional worker tasks to spawn.
            if max_concurrency
                > __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
                    &raw const (*this).active_workers.base.base,
                )
                .wrapping_add((*this).pending_tasks)
            {
                num_tasks_to_post = max_concurrency
                    .wrapping_sub(__atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
                        &raw const (*this).active_workers.base.base,
                    ))
                    .wrapping_sub((*this).pending_tasks);
                (*this).pending_tasks = (*this).pending_tasks.wrapping_add(num_tasks_to_post);
            }
        }
        // Spawn more worker tasks if needed.
        for _ in 0..num_tasks_to_post {
            Self::call_on_worker_thread(
                this,
                TaskPriority::UserBlocking,
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr::<
                    unique_ptr<DefaultJobWorker, default_delete<DefaultJobWorker>>,
                    DefaultJobWorker,
                >(
                    &mut rt::scoped(make_unique_default_job_worker(
                        rt::scoped(enable_shared_from_this::<Self>::shared_from_this(&raw mut (*this).base)).0,
                        &mut (*this).job_task.get(),
                    ))
                    .0,
                ),
            );
        }
        rt::scoped!(DefaultJobStateJobDelegate, delegate = DefaultJobStateJobDelegate::new(this, true));
        loop {
            // Participate in job execution, as one active worker.
            let object = (*this).job_task.arrow();
            ((**(object as *const *const JobTaskVtable)).run)(object, &raw mut delegate as *mut JobDelegate);
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            if wait_for_participation_opportunity() == 0 {
                return;
            }
        }
    }
}

impl DefaultJobState {
    pub unsafe fn is_active(this: *mut Self) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let object = (*this).job_task.arrow() as *const JobTask;
        ((**(object as *const *const JobTaskVtable)).get_max_concurrency)(
            object,
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
                &raw const (*this).active_workers.base.base,
            ),
        ) != 0
            || __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
                &raw const (*this).active_workers.base.base,
            ) != 0
    }

    /// Returns get_max_concurrency() capped by the number of threads used by this
    /// job.
    pub unsafe fn capped_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        let object = (*this).job_task.arrow() as *const JobTask;
        ((**(object as *const *const JobTaskVtable)).get_max_concurrency)(object, worker_count)
            .min((*this).num_worker_threads)
    }
}
