// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/default-job.cc, src/libplatform/default-job.h

use crate::include::v8_maybe::Dtor;
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, Platform, Task, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::atomic::{
    AtomicBaseTrue, AtomicBool, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __atomic_base, atomic,
};
use crate::lib::memory::{
    ConstructWithImpl, default_delete, enable_shared_from_this, eq_value, shared_ptr, unique_ptr, weak_ptr,
};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_231_VALUE, source_location};
use crate::src::base::bits::count_trailing_zeros32;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::lib::memory::make_unique_default_job_worker;
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;
#[cfg(feature = "dchecks")]
use crate::{src::copies::base::bits::count_population_u32};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobState {
    pub vptr: *const rt::Table,
    pub base: enable_shared_from_this<DefaultJobState>,
    pub platform: *mut Platform,
    pub job_task: unique_ptr<JobTask, default_delete<JobTask>>,
    /// All members below are protected by |mutex|.
    pub mutex: Mutex,
    pub priority: TaskPriority,
    /// Number of workers running this job.
    pub active_workers: usize,
    /// Number of posted tasks that aren't running this job yet.
    pub pending_tasks: usize,
    /// Indicates if the job is canceled.
    pub is_canceled: AtomicBool,
    /// Number of worker threads available to schedule the worker task.
    pub num_worker_threads: usize,
    /// Signaled when a worker returns.
    pub worker_released_condition: ConditionVariable,
    pub assigned_task_ids: atomic<u32, AtomicBaseTrue<u32>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobStateJobDelegate {
    pub base: JobDelegate,
    pub outer: *mut DefaultJobState,
    pub task_id: u8,
    pub is_joining_thread: bool,
    pub was_told_to_yield: bool,
}

impl DefaultJobStateJobDelegate {
    #[inline]
    pub unsafe fn new(outer: *mut DefaultJobState, is_joining_thread: bool) -> Self {
        let mut this = Self {
            base: JobDelegate::new(),
            outer,
            task_id: Self::INVALID_TASK_ID,
            is_joining_thread,
            was_told_to_yield: false,
        };
        this.base.vptr = rt::table!(DEFAULT_JOB_STATE_JOB_DELEGATE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn notify_concurrency_increase(this: *mut Self) {
        DefaultJobState::notify_concurrency_increase((*this).outer);
    }

    #[inline]
    pub unsafe fn should_yield(this: *mut Self) -> bool {
        // After {should_yield} returned true, the job is expected to return and
        // not call {should_yield} again. This resembles a similar DCHECK in the
        // gin platform.
        rt::dcheck!(!(*this).was_told_to_yield);
        // Thread-safe but may return an outdated result.
        (*this).was_told_to_yield |=
            __atomic_base::load(&raw const (*(*this).outer).is_canceled.base, MEMORY_ORDER_RELAXED);
        (*this).was_told_to_yield
    }

    #[inline]
    pub unsafe fn is_joining_thread(this: *const Self) -> bool { (*this).is_joining_thread }

    pub const INVALID_TASK_ID: u8 = u8::MAX;
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobStateJobDelegateVtable {
    pub should_yield: unsafe fn(*mut DefaultJobStateJobDelegate) -> bool,
    pub notify_concurrency_increase: unsafe fn(*mut DefaultJobStateJobDelegate),
    pub get_task_id: unsafe fn(*mut DefaultJobStateJobDelegate) -> u8,
    pub is_joining_thread: unsafe fn(*const DefaultJobStateJobDelegate) -> bool,
}

impl rt::Destroy for DefaultJobStateJobDelegate {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefaultJobStateJobDelegate) { DefaultJobStateJobDelegate::destroy(this) }
}

#[cfg(not(feature = "libv8.so"))]
pub static DEFAULT_JOB_STATE_JOB_DELEGATE_VTABLE: rt::Const<(rt::VTable<DefaultJobStateJobDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DefaultJobStateJobDelegateVtable {
            should_yield: DefaultJobStateJobDelegate::should_yield,
            notify_concurrency_increase: DefaultJobStateJobDelegate::notify_concurrency_increase,
            get_task_id: DefaultJobStateJobDelegate::get_task_id,
            is_joining_thread: DefaultJobStateJobDelegate::is_joining_thread,
        },
    },));

impl DefaultJobState {
    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) { ((**(this as *const *const DefaultJobStateVtable)).destroy)(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobStateVtable {
    pub destroy: unsafe fn(*mut DefaultJobState),
    pub delete: unsafe fn(*mut DefaultJobState),
}

pub static DEFAULT_JOB_STATE_VTABLE: rt::Const<(rt::VTable<DefaultJobStateVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DefaultJobStateVtable {
        destroy: DefaultJobState::destroy,
        delete: |p0| unsafe {
            DefaultJobState::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

rt::forward!(DefaultJobState as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::dyn_destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobHandle {
    pub base: JobHandle,
    pub state: shared_ptr<DefaultJobState>,
}

impl DefaultJobHandle {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DefaultJobHandleVtable)).delete)(this) }

    #[inline]
    pub unsafe fn notify_concurrency_increase(this: *mut Self) {
        DefaultJobState::notify_concurrency_increase((*this).state.arrow());
    }

    #[inline]
    pub unsafe fn is_valid(this: *mut Self) -> bool { !eq_value((*this).state, ptr::null_mut()) }

    #[inline]
    pub unsafe fn update_priority_enabled(this: *const Self) -> bool { true }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobHandleVtable {
    pub destroy: unsafe fn(*mut DefaultJobHandle),
    pub delete: unsafe fn(*mut DefaultJobHandle),
    pub notify_concurrency_increase: unsafe fn(*mut DefaultJobHandle),
    pub join: unsafe fn(*mut DefaultJobHandle),
    pub cancel: unsafe fn(*mut DefaultJobHandle),
    pub cancel_and_detach: unsafe fn(*mut DefaultJobHandle),
    pub is_active: unsafe fn(*mut DefaultJobHandle) -> bool,
    pub is_valid: unsafe fn(*mut DefaultJobHandle) -> bool,
    pub update_priority_enabled: unsafe fn(*const DefaultJobHandle) -> bool,
    pub update_priority: unsafe fn(*mut DefaultJobHandle, u8),
}

#[cfg(not(feature = "libv8.so"))]
pub static DEFAULT_JOB_HANDLE_VTABLE: rt::Const<(rt::VTable<DefaultJobHandleVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DefaultJobHandleVtable {
        destroy: DefaultJobHandle::destroy,
        delete: |p0| unsafe {
            DefaultJobHandle::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        notify_concurrency_increase: DefaultJobHandle::notify_concurrency_increase,
        join: DefaultJobHandle::join,
        cancel: DefaultJobHandle::cancel,
        cancel_and_detach: DefaultJobHandle::cancel_and_detach,
        is_active: DefaultJobHandle::is_active,
        is_valid: DefaultJobHandle::is_valid,
        update_priority_enabled: DefaultJobHandle::update_priority_enabled,
        update_priority: |p0, p1| unsafe { DefaultJobHandle::update_priority(p0, TaskPriority::from_raw(p1)) },
    },
},));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(DefaultJobHandle as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobWorker {
    pub base: Task,
    pub state: weak_ptr<DefaultJobState>,
    pub job_task: *mut JobTask,
}

impl DefaultJobWorker {
    #[inline]
    pub unsafe fn new(mut state: weak_ptr<DefaultJobState>, job_task: *mut JobTask) -> Self {
        let _state = rt::guard(&raw mut state);
        let mut this = Self { base: Task::new(), state: weak_ptr::new_move(&raw mut state), job_task };
        this.base.vptr = rt::table!(DEFAULT_JOB_WORKER_VTABLE);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DefaultJobWorkerVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(DEFAULT_JOB_WORKER_VTABLE);
        weak_ptr::destroy(&raw mut (*this).state);
        Task::destroy(this as *mut Task);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::scoped!(shared_ptr<DefaultJobState>, shared_state = weak_ptr::lock(&raw const (*this).state));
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
                JobTask::run((*this).job_task, &raw mut delegate as *mut JobDelegate);
            }
            if !DefaultJobState::did_run_task(shared_state.arrow()) {
                break;
            }
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobWorkerVtable {
    pub destroy: unsafe fn(*mut DefaultJobWorker),
    pub delete: unsafe fn(*mut DefaultJobWorker),
    pub run: unsafe fn(*mut DefaultJobWorker),
}

#[cfg(not(feature = "libv8.so"))]
pub static DEFAULT_JOB_WORKER_VTABLE: rt::Const<(rt::VTable<DefaultJobWorkerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DefaultJobWorkerVtable {
        destroy: DefaultJobWorker::destroy,
        delete: |p0| unsafe {
            DefaultJobWorker::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: DefaultJobWorker::run,
    },
},));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(DefaultJobWorker as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// Capped to allow assigning task_ids from a bitfield.
pub const MAX_WORKERS_PER_JOB: usize = 32;

impl DefaultJobStateJobDelegate {
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(DEFAULT_JOB_STATE_JOB_DELEGATE_VTABLE);
        const {
            assert!(
                Self::INVALID_TASK_ID as usize >= MAX_WORKERS_PER_JOB,
                "kInvalidTaskId must be outside of the range of valid task_ids [0, kMaxWorkersPerJob)"
            )
        };
        if (*this).task_id != Self::INVALID_TASK_ID {
            DefaultJobState::release_task_id((*this).outer, (*this).task_id);
        }
    }

    pub unsafe fn get_task_id(this: *mut Self) -> u8 {
        if (*this).task_id == Self::INVALID_TASK_ID {
            (*this).task_id = DefaultJobState::acquire_task_id((*this).outer);
        }
        (*this).task_id
    }
}

impl DefaultJobState {
    pub unsafe fn construct(
        this: *mut Self,
        platform: *mut Platform,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
        priority: TaskPriority,
        num_worker_threads: usize,
    ) {
        let _job_task = rt::guard(&raw mut job_task);
        (*this).base = enable_shared_from_this::new();
        (*this).vptr = rt::table!(DEFAULT_JOB_STATE_VTABLE);
        (*this).platform = platform;
        (*this).job_task = unique_ptr::new_move(&raw mut job_task);
        Mutex::construct(&raw mut (*this).mutex);
        (*this).priority = priority;
        (*this).active_workers = 0;
        (*this).pending_tasks = 0;
        (*this).is_canceled = AtomicBool::from_value(false);
        (*this).num_worker_threads = num_worker_threads.min(MAX_WORKERS_PER_JOB);
        ConditionVariable::construct(&raw mut (*this).worker_released_condition);
        (*this).assigned_task_ids = atomic::from_value(0);
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(DEFAULT_JOB_STATE_VTABLE);
        rt::dcheck!(0 == (*this).active_workers);
        ConditionVariable::destroy(&raw mut (*this).worker_released_condition);
        Mutex::destroy(&raw mut (*this).mutex);
        unique_ptr::destroy::<(), (), ()>(&raw mut (*this).job_task);
        enable_shared_from_this::destroy(&raw mut (*this).base);
    }

    pub unsafe fn notify_concurrency_increase(this: *mut Self) {
        if __atomic_base::load(&raw const (*this).is_canceled.base, MEMORY_ORDER_RELAXED) {
            return;
        }
        let mut num_tasks_to_post: usize = 0;
        let mut priority = TaskPriority::BestEffort;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            let max_concurrency = Self::capped_max_concurrency(this, (*this).active_workers);
            // Consider |pending_tasks| to avoid posting too many tasks.
            if max_concurrency > (*this).active_workers.wrapping_add((*this).pending_tasks) {
                num_tasks_to_post =
                    max_concurrency.wrapping_sub((*this).active_workers).wrapping_sub((*this).pending_tasks);
                (*this).pending_tasks = (*this).pending_tasks.wrapping_add(num_tasks_to_post);
            }
            priority = (*this).priority;
        }
        // Post additional worker tasks to reach |max_concurrency|.
        for _ in 0..num_tasks_to_post {
            Self::call_on_worker_thread(
                this,
                priority,
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(
                    &mut rt::scoped(make_unique_default_job_worker(
                        rt::scoped(enable_shared_from_this::shared_from_this(&raw mut (*this).base)).0,
                        &mut (*this).job_task.get(),
                    ))
                    .0,
                ),
            );
        }
    }

    pub unsafe fn acquire_task_id(this: *mut Self) -> u8 {
        let mut assigned_task_ids =
            __atomic_base::load(&raw const (*this).assigned_task_ids.base.base, MEMORY_ORDER_RELAXED);
        rt::dcheck!(count_population_u32(assigned_task_ids).wrapping_add(1) as usize <= MAX_WORKERS_PER_JOB);
        let mut new_assigned_task_ids: u32 = 0;
        let mut task_id: u8 = 0;
        // memory_order_acquire on success, matched with memory_order_release in
        // release_task_id() so that operations done by previous threads that had
        // the same task_id become visible to the current thread.
        loop {
            // Count trailing one bits. This is the id of the right-most 0-bit in
            // |assigned_task_ids|.
            task_id = count_trailing_zeros32(!assigned_task_ids) as u8;
            new_assigned_task_ids = assigned_task_ids | 1u32.wrapping_shl(task_id as u32);
            if __atomic_base::compare_exchange_weak_with_memory_order(
                &raw mut (*this).assigned_task_ids.base.base,
                &raw mut assigned_task_ids,
                new_assigned_task_ids,
                MEMORY_ORDER_ACQUIRE,
                MEMORY_ORDER_RELAXED,
            ) {
                break;
            }
        }
        task_id
    }

    pub unsafe fn release_task_id(this: *mut Self, task_id: u8) {
        // memory_order_release to match acquire_task_id().
        AtomicBaseTrue::<u32>::fetch_and(
            &raw mut (*this).assigned_task_ids.base,
            !1u32.wrapping_shl(task_id as u32),
            MEMORY_ORDER_RELEASE,
        );
        // DCHECK(previous_task_ids & (uint32_t(1) << task_id));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn join(this: *mut Self) {
        let wait_for_participation_opportunity = move || -> usize {
            // Subtract one from active_workers since the current thread is not
            // participating yet.
            let mut max_concurrency = Self::capped_max_concurrency(this, (*this).active_workers.wrapping_sub(1));
            // Wait until we can participate in the job.
            while (*this).active_workers > max_concurrency && (*this).active_workers > 1 {
                ConditionVariable::wait(&raw mut (*this).worker_released_condition, &raw mut (*this).mutex);
                max_concurrency = Self::capped_max_concurrency(this, (*this).active_workers.wrapping_sub(1));
            }
            rt::dcheck!(0 <= max_concurrency);
            if max_concurrency != 0 {
                return max_concurrency;
            }
            // The job is done (max_concurrency dropped to zero).
            rt::dcheck!(1 == (*this).active_workers);
            (*this).active_workers = 0;
            __atomic_base::store(&raw mut (*this).is_canceled.base, true, MEMORY_ORDER_RELAXED);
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
            (*this).active_workers = (*this).active_workers.wrapping_add(1);
            let mut max_concurrency: usize = wait_for_participation_opportunity();
            if max_concurrency == 0 {
                return;
            }
            // Compute the number of additional worker tasks to spawn.
            if max_concurrency > (*this).active_workers.wrapping_add((*this).pending_tasks) {
                num_tasks_to_post =
                    max_concurrency.wrapping_sub((*this).active_workers).wrapping_sub((*this).pending_tasks);
                (*this).pending_tasks = (*this).pending_tasks.wrapping_add(num_tasks_to_post);
            }
        }
        // Spawn more worker tasks if needed.
        for _ in 0..num_tasks_to_post {
            Self::call_on_worker_thread(
                this,
                TaskPriority::UserBlocking,
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(
                    &mut rt::scoped(make_unique_default_job_worker(
                        rt::scoped(enable_shared_from_this::shared_from_this(&raw mut (*this).base)).0,
                        &mut (*this).job_task.get(),
                    ))
                    .0,
                ),
            );
        }
        rt::scoped!(DefaultJobStateJobDelegate, delegate = DefaultJobStateJobDelegate::new(this, true));
        loop {
            // Participate in job execution, as one active worker.
            JobTask::run((*this).job_task.arrow(), &raw mut delegate as *mut JobDelegate);
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            if wait_for_participation_opportunity() == 0 {
                return;
            }
        }
    }

    pub unsafe fn cancel_and_wait(this: *mut Self) {
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            __atomic_base::store(&raw mut (*this).is_canceled.base, true, MEMORY_ORDER_RELAXED);
            while (*this).active_workers > 0 {
                ConditionVariable::wait(&raw mut (*this).worker_released_condition, &raw mut (*this).mutex);
            }
        }
    }

    pub unsafe fn cancel_and_detach(this: *mut Self) {
        __atomic_base::store(&raw mut (*this).is_canceled.base, true, MEMORY_ORDER_RELAXED);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn is_active(this: *mut Self) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        JobTask::get_max_concurrency((*this).job_task.arrow(), (*this).active_workers) != 0
            || (*this).active_workers != 0
    }

    /// Must be called before running |job_task| for the first time. If it returns
    /// true, then the worker thread must contribute and must call did_run_task(), or
    /// false if it should return.
    pub unsafe fn can_run_first_task(this: *mut Self) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        (*this).pending_tasks = (*this).pending_tasks.wrapping_sub(1);
        if __atomic_base::load(&raw const (*this).is_canceled.base, MEMORY_ORDER_RELAXED) {
            return false;
        }
        if (*this).active_workers >= Self::capped_max_concurrency(this, (*this).active_workers) {
            return false;
        }
        // Acquire current worker.
        (*this).active_workers = (*this).active_workers.wrapping_add(1);
        true
    }

    /// Must be called after running |job_task|. Returns true if the worker thread
    /// must contribute again, or false if it should return.
    pub unsafe fn did_run_task(this: *mut Self) -> bool {
        let mut num_tasks_to_post: usize = 0;
        let mut priority = TaskPriority::BestEffort;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            let max_concurrency = Self::capped_max_concurrency(this, (*this).active_workers.wrapping_sub(1));
            if __atomic_base::load(&raw const (*this).is_canceled.base, MEMORY_ORDER_RELAXED)
                || (*this).active_workers > max_concurrency
            {
                // Release current worker and notify.
                (*this).active_workers = (*this).active_workers.wrapping_sub(1);
                ConditionVariable::notify_one(&raw mut (*this).worker_released_condition);
                return false;
            }
            // Consider |pending_tasks| to avoid posting too many tasks.
            if max_concurrency > (*this).active_workers.wrapping_add((*this).pending_tasks) {
                num_tasks_to_post =
                    max_concurrency.wrapping_sub((*this).active_workers).wrapping_sub((*this).pending_tasks);
                (*this).pending_tasks = (*this).pending_tasks.wrapping_add(num_tasks_to_post);
            }
            priority = (*this).priority;
        }
        // Post additional worker tasks to reach |max_concurrency| in the case that
        // max concurrency increased. This is not strictly necessary, since
        // notify_concurrency_increase() should eventually be invoked. However, some
        // users of post_job() batch work and tend to call notify_concurrency_increase()
        // late. Posting here allows us to spawn new workers sooner.
        for _ in 0..num_tasks_to_post {
            Self::call_on_worker_thread(
                this,
                priority,
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(
                    &mut rt::scoped(make_unique_default_job_worker(
                        rt::scoped(enable_shared_from_this::shared_from_this(&raw mut (*this).base)).0,
                        &mut (*this).job_task.get(),
                    ))
                    .0,
                ),
            );
        }
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns get_max_concurrency() capped by the number of threads used by this
    /// job.
    pub unsafe fn capped_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        JobTask::get_max_concurrency((*this).job_task.arrow(), worker_count).min((*this).num_worker_threads)
    }

    pub unsafe fn call_on_worker_thread(
        this: *mut Self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
    ) {
        let _task = rt::guard(&raw mut task);
        Platform::post_task_on_worker_thread(
            (*this).platform,
            priority,
            unique_ptr::new_move(&raw mut task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_231_VALUE.p() }),
        );
    }

    pub unsafe fn update_priority(this: *mut Self, priority: TaskPriority) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        (*this).priority = priority;
    }
}

impl DefaultJobHandle {
    pub unsafe fn construct(this: *mut Self, mut state: shared_ptr<DefaultJobState>) {
        let _state = rt::guard(&raw mut state);
        *(this as *mut JobHandle) = JobHandle::new();
        (*this).base.vptr = rt::table!(DEFAULT_JOB_HANDLE_VTABLE);
        (*this).state = <shared_ptr<DefaultJobState>>::new_move(&raw mut state);
    }
}

rt::forward!(DefaultJobHandle as ConstructWithImpl<shared_ptr<DefaultJobState>>: construct(this: *mut Self, state: shared_ptr<DefaultJobState>) = Self::construct);

impl DefaultJobHandle {
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(DEFAULT_JOB_HANDLE_VTABLE);
        // DCHECK_EQ(nullptr, state);
        shared_ptr::destroy(&raw mut (*this).state);
        JobHandle::destroy(this as *mut JobHandle);
    }

    pub unsafe fn join(this: *mut Self) {
        DefaultJobState::join((*this).state.arrow());
        shared_ptr::assign_move(
            &raw mut (*this).state,
            &mut rt::scoped(<shared_ptr<DefaultJobState>>::from_mutrtcvoid(ptr::null_mut())).0,
        );
    }

    pub unsafe fn cancel(this: *mut Self) {
        DefaultJobState::cancel_and_wait((*this).state.arrow());
        shared_ptr::assign_move(
            &raw mut (*this).state,
            &mut rt::scoped(<shared_ptr<DefaultJobState>>::from_mutrtcvoid(ptr::null_mut())).0,
        );
    }

    pub unsafe fn cancel_and_detach(this: *mut Self) {
        DefaultJobState::cancel_and_detach((*this).state.arrow());
        shared_ptr::assign_move(
            &raw mut (*this).state,
            &mut rt::scoped(<shared_ptr<DefaultJobState>>::from_mutrtcvoid(ptr::null_mut())).0,
        );
    }

    pub unsafe fn is_active(this: *mut Self) -> bool { DefaultJobState::is_active((*this).state.arrow()) }

    pub unsafe fn update_priority(this: *mut Self, priority: TaskPriority) {
        DefaultJobState::update_priority((*this).state.arrow(), priority);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/libplatform/default_job.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
