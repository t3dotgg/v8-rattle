// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/default-job.cc, src/libplatform/default-job.h

use std::ptr;
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, Platform, Task, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicBool, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __atomic_base,
    __cxx_atomic_base_impl, atomic,
};
use crate::lib::memory::{default_delete, enable_shared_from_this, eq_value_ptrrtcvoid, shared_ptr, unique_ptr, weak_ptr};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_76_VALUE, source_location};
use crate::src::base::bits::count_trailing_zeros32;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::lib::memory::make_unique_with_args_default_job_worker;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::copies::base::bits::count_population_u32};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobState {
    pub vptr: Ptr<rt::Table>,
    pub base: enable_shared_from_this<DefaultJobState>,
    pub platform: Ptr<Platform>,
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
    pub assigned_task_ids: atomic<u32, __atomic_base<u32>>,
}

rt::derives!(DefaultJobState, base: enable_shared_from_this<DefaultJobState>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobStateJobDelegate {
    pub base: JobDelegate,
    pub outer: Ptr<DefaultJobState>,
    pub task_id: u8,
    pub is_joining_thread: bool,
    pub was_told_to_yield: bool,
}

rt::derives!(DefaultJobStateJobDelegate, base: JobDelegate);

impl DefaultJobStateJobDelegate {
    #[inline]
    pub unsafe fn new(outer: Ptr<DefaultJobState>, is_joining_thread: bool) -> Self {
        let mut this = Self {
            base: JobDelegate::new(),
            outer,
            task_id: Self::INVALID_TASK_ID,
            is_joining_thread,
            was_told_to_yield: false,
        };
        this.vptr = Ptr::new(rt::table!(DEFAULT_JOB_STATE_JOB_DELEGATE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn notify_concurrency_increase(&self) { self.outer.notify_concurrency_increase(); }

    #[inline]
    pub unsafe fn should_yield(&self) -> bool {
        // After {should_yield} returned true, the job is expected to return and
        // not call {should_yield} again. This resembles a similar DCHECK in the
        // gin platform.
        rt::dcheck!(!self.was_told_to_yield);
        // Thread-safe but may return an outdated result.
        self.m().was_told_to_yield |=
            AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.outer.is_canceled, MEMORY_ORDER_RELAXED);
        self.was_told_to_yield
    }

    #[inline]
    pub unsafe fn is_joining_thread(&self) -> bool { self.is_joining_thread }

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
    unsafe fn destroy(this: *mut DefaultJobStateJobDelegate) { DefaultJobStateJobDelegate::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
pub static DEFAULT_JOB_STATE_JOB_DELEGATE_VTABLE: rt::Const<(rt::VTable<DefaultJobStateJobDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DefaultJobStateJobDelegateVtable {
            should_yield: |p0| unsafe { (*p0).should_yield() },
            notify_concurrency_increase: |p0| unsafe { (*p0).notify_concurrency_increase() },
            get_task_id: |p0| unsafe { (*p0).get_task_id() },
            is_joining_thread: |p0| unsafe { (*p0).is_joining_thread() },
        },
    },));

impl DefaultJobState {
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<DefaultJobStateVtable>>()).destroy)(self.p().raw()) }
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobHandle {
    pub base: JobHandle,
    pub state: shared_ptr<DefaultJobState>,
}

rt::derives!(DefaultJobHandle, base: JobHandle);

impl DefaultJobHandle {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DefaultJobHandleVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn notify_concurrency_increase(&self) { self.state.notify_concurrency_increase(); }

    #[inline]
    pub unsafe fn is_valid(&self) -> bool { !eq_value_ptrrtcvoid(self.state, Ptr::null()) }

    #[inline]
    pub unsafe fn update_priority_enabled(&self) -> bool { true }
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        notify_concurrency_increase: |p0| unsafe { (*p0).notify_concurrency_increase() },
        join: |p0| unsafe { (*p0).join() },
        cancel: |p0| unsafe { (*p0).cancel() },
        cancel_and_detach: |p0| unsafe { (*p0).cancel_and_detach() },
        is_active: |p0| unsafe { (*p0).is_active() },
        is_valid: |p0| unsafe { (*p0).is_valid() },
        update_priority_enabled: |p0| unsafe { (*p0).update_priority_enabled() },
        update_priority: |p0, p1| unsafe { (*p0).update_priority(TaskPriority::from_raw(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobWorker {
    pub base: Task,
    pub state: weak_ptr<DefaultJobState>,
    pub job_task: Ptr<JobTask>,
}

rt::derives!(DefaultJobWorker, base: Task);

impl DefaultJobWorker {
    #[inline]
    pub unsafe fn new(mut state: weak_ptr<DefaultJobState>, job_task: Ptr<JobTask>) -> Self {
        let _state = rt::guard(state.p());
        let mut this = Self { base: Task::new(), state: weak_ptr::new_move(state.p()), job_task };
        this.vptr = Ptr::new(rt::table!(DEFAULT_JOB_WORKER_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DefaultJobWorkerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_JOB_WORKER_VTABLE));
        self.state.destroy();
        Task::destroy(self);
    }

    #[cfg(not(feature = "libv8.so"))]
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
                self.job_task.run(delegate.p().cast());
            }
            if !shared_state.did_run_task() {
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
    },
},));

/// Capped to allow assigning task_ids from a bitfield.
pub const MAX_WORKERS_PER_JOB: usize = 32;

impl DefaultJobStateJobDelegate {
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_JOB_STATE_JOB_DELEGATE_VTABLE));
        const {
            assert!(
                Self::INVALID_TASK_ID as usize >= MAX_WORKERS_PER_JOB,
                "kInvalidTaskId must be outside of the range of valid task_ids [0, kMaxWorkersPerJob)"
            )
        };
        if self.task_id != Self::INVALID_TASK_ID {
            self.outer.release_task_id(self.task_id);
        }
    }

    pub unsafe fn get_task_id(&self) -> u8 {
        if self.task_id == Self::INVALID_TASK_ID {
            self.m().task_id = self.outer.acquire_task_id();
        }
        self.task_id
    }
}

impl DefaultJobState {
    pub unsafe fn construct(
        &self,
        platform: Ptr<Platform>,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
        priority: TaskPriority,
        num_worker_threads: usize,
    ) {
        let _job_task = rt::guard(job_task.p());
        self.m().base = enable_shared_from_this::<Self>::new();
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_JOB_STATE_VTABLE));
        self.m().platform = platform;
        self.m().job_task = unique_ptr::new_move(job_task.p());
        self.mutex.construct();
        self.m().priority = priority;
        self.m().active_workers = 0;
        self.m().pending_tasks = 0;
        self.m().is_canceled = AtomicBool::from_value(false);
        self.m().num_worker_threads = num_worker_threads.min(MAX_WORKERS_PER_JOB);
        self.worker_released_condition.construct();
        self.m().assigned_task_ids = atomic::<u32, __atomic_base<u32>>::from_value(0);
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_JOB_STATE_VTABLE));
        rt::dcheck!(0 == self.active_workers);
        self.worker_released_condition.destroy();
        self.mutex.destroy();
        self.job_task.destroy::<(), (), (), ()>();
        enable_shared_from_this::<Self>::destroy(self);
    }

    pub unsafe fn notify_concurrency_increase(&self) {
        if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.is_canceled, MEMORY_ORDER_RELAXED) {
            return;
        }
        let mut num_tasks_to_post: usize = 0;
        let mut priority = TaskPriority::BestEffort;
        {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            let max_concurrency = self.capped_max_concurrency(self.active_workers);
            // Consider |pending_tasks| to avoid posting too many tasks.
            if max_concurrency > self.active_workers.wrapping_add(self.pending_tasks) {
                num_tasks_to_post = max_concurrency.wrapping_sub(self.active_workers).wrapping_sub(self.pending_tasks);
                self.m().pending_tasks = self.pending_tasks.wrapping_add(num_tasks_to_post);
            }
            priority = self.priority;
        }
        // Post additional worker tasks to reach |max_concurrency|.
        for _ in 0..num_tasks_to_post {
            self.call_on_worker_thread(
                priority,
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique_with_args_default_job_worker(
                        rt::scoped(self.shared_from_this()).0,
                        Ptr::to(&mut self.job_task.get()),
                    ))
                    .0,
                )),
            );
        }
    }

    pub unsafe fn acquire_task_id(&self) -> u8 {
        let mut assigned_task_ids = self.assigned_task_ids.load(MEMORY_ORDER_RELAXED);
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
            if self.assigned_task_ids.compare_exchange_weak_with_memory_order(
                assigned_task_ids.p(),
                new_assigned_task_ids,
                MEMORY_ORDER_ACQUIRE,
                MEMORY_ORDER_RELAXED,
            ) {
                break;
            }
        }
        task_id
    }

    pub unsafe fn release_task_id(&self, task_id: u8) {
        // memory_order_release to match acquire_task_id().
        self.assigned_task_ids.fetch_and(!1u32.wrapping_shl(task_id as u32), MEMORY_ORDER_RELEASE);
        // DCHECK(previous_task_ids & (uint32_t(1) << task_id));
    }

    #[cfg(not(feature = "libv8.so"))]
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
            rt::dcheck!(0 <= max_concurrency);
            if max_concurrency != 0 {
                return max_concurrency;
            }
            // The job is done (max_concurrency dropped to zero).
            rt::dcheck!(1 == self.active_workers);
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
            self.job_task.run(delegate.p().cast());
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            if wait_for_participation_opportunity() == 0 {
                return;
            }
        }
    }

    pub unsafe fn cancel_and_wait(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.is_canceled, true, MEMORY_ORDER_RELAXED);
        while self.active_workers > 0 {
            self.worker_released_condition.wait(self.mutex.p());
        }
    }

    pub unsafe fn cancel_and_detach(&self) {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.is_canceled, true, MEMORY_ORDER_RELAXED);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn is_active(&self) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.job_task.get_max_concurrency(self.active_workers) != 0 || self.active_workers != 0
    }

    /// Must be called before running |job_task| for the first time. If it returns
    /// true, then the worker thread must contribute and must call did_run_task(), or
    /// false if it should return.
    pub unsafe fn can_run_first_task(&self) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.m().pending_tasks = self.pending_tasks.wrapping_sub(1);
        if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.is_canceled, MEMORY_ORDER_RELAXED) {
            return false;
        }
        if self.active_workers >= self.capped_max_concurrency(self.active_workers) {
            return false;
        }
        // Acquire current worker.
        self.m().active_workers = self.active_workers.wrapping_add(1);
        true
    }

    /// Must be called after running |job_task|. Returns true if the worker thread
    /// must contribute again, or false if it should return.
    pub unsafe fn did_run_task(&self) -> bool {
        let mut num_tasks_to_post: usize = 0;
        let mut priority = TaskPriority::BestEffort;
        {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            let max_concurrency = self.capped_max_concurrency(self.active_workers.wrapping_sub(1));
            if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.is_canceled, MEMORY_ORDER_RELAXED)
                || self.active_workers > max_concurrency
            {
                // Release current worker and notify.
                self.m().active_workers = self.active_workers.wrapping_sub(1);
                self.worker_released_condition.notify_one();
                return false;
            }
            // Consider |pending_tasks| to avoid posting too many tasks.
            if max_concurrency > self.active_workers.wrapping_add(self.pending_tasks) {
                num_tasks_to_post = max_concurrency.wrapping_sub(self.active_workers).wrapping_sub(self.pending_tasks);
                self.m().pending_tasks = self.pending_tasks.wrapping_add(num_tasks_to_post);
            }
            priority = self.priority;
        }
        // Post additional worker tasks to reach |max_concurrency| in the case that
        // max concurrency increased. This is not strictly necessary, since
        // notify_concurrency_increase() should eventually be invoked. However, some
        // users of post_job() batch work and tend to call notify_concurrency_increase()
        // late. Posting here allows us to spawn new workers sooner.
        for _ in 0..num_tasks_to_post {
            self.call_on_worker_thread(
                priority,
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique_with_args_default_job_worker(
                        rt::scoped(self.shared_from_this()).0,
                        Ptr::to(&mut self.job_task.get()),
                    ))
                    .0,
                )),
            );
        }
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns get_max_concurrency() capped by the number of threads used by this
    /// job.
    pub unsafe fn capped_max_concurrency(&self, worker_count: usize) -> usize {
        self.job_task.get_max_concurrency(worker_count).min(self.num_worker_threads)
    }

    pub unsafe fn call_on_worker_thread(
        &self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
    ) {
        let _task = rt::guard(task.p());
        self.platform.post_task_on_worker_thread(
            priority,
            unique_ptr::new_move(task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_76_VALUE.p() }),
        );
    }

    pub unsafe fn update_priority(&self, priority: TaskPriority) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.m().priority = priority;
    }
}

impl DefaultJobHandle {
    pub unsafe fn construct(&self, mut state: shared_ptr<DefaultJobState>) {
        let _state = rt::guard(state.p());
        *self.p().cast::<JobHandle>().m() = JobHandle::new();
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_JOB_HANDLE_VTABLE));
        self.m().state = shared_ptr::new_move(state.p());
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_JOB_HANDLE_VTABLE));
        // DCHECK_EQ(nullptr, state);
        self.state.destroy();
        JobHandle::destroy(self);
    }

    pub unsafe fn join(&self) {
        self.state.join();
        self.state.assign_move(Ptr::to(&mut rt::scoped(<shared_ptr<DefaultJobState>>::from_ptrrtcvoid(Ptr::null())).0));
    }

    pub unsafe fn cancel(&self) {
        self.state.cancel_and_wait();
        self.state.assign_move(Ptr::to(&mut rt::scoped(<shared_ptr<DefaultJobState>>::from_ptrrtcvoid(Ptr::null())).0));
    }

    pub unsafe fn cancel_and_detach(&self) {
        self.state.cancel_and_detach();
        self.state.assign_move(Ptr::to(&mut rt::scoped(<shared_ptr<DefaultJobState>>::from_ptrrtcvoid(Ptr::null())).0));
    }

    pub unsafe fn is_active(&self) -> bool { self.state.is_active() }

    pub unsafe fn update_priority(&self, priority: TaskPriority) { self.state.update_priority(priority); }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/libplatform/default_job.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
