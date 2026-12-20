// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/default-job.cc, src/libplatform/default-job.h

use crate::include::v8_platform::{
    JobDelegate, JobHandle, JobTask, JobTask_vtable, Platform, Task, TaskPriority, task_priority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, atomic_u32};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_5d793, enable_shared_from_this, shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_JobTask_1a2db, __Cr_unique_ptr_Task_abff1};
use crate::lib::source_location::{__Cr_source_location___impl_value_062d4, source_location};
use crate::src::base::bits::CountTrailingZeros32;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_DefaultJobWorker_c68e;

/// Capped to allow assigning task_ids from a bitfield.
pub const kMaxWorkersPerJob: usize = 32;

impl DefaultJobState_JobDelegate {
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const DefaultJobState_JobDelegate_VTABLE.0.0.slots as *const rt::Table;
        const {
            assert!(
                Self::kInvalidTaskId as usize >= kMaxWorkersPerJob,
                "kInvalidTaskId must be outside of the range of valid task_ids [0, kMaxWorkersPerJob)"
            )
        };
        if (*this).task_id_ != Self::kInvalidTaskId {
            DefaultJobState::ReleaseTaskId((*this).outer_, (*this).task_id_);
        }
    }

    pub unsafe fn GetTaskId(this: *mut Self) -> u8 {
        if (*this).task_id_ == Self::kInvalidTaskId {
            (*this).task_id_ = DefaultJobState::AcquireTaskId((*this).outer_);
        }
        (*this).task_id_
    }
}

impl DefaultJobState {
    pub unsafe fn ctor(
        this: *mut Self,
        platform: *mut Platform,
        mut job_task: __Cr_unique_ptr_JobTask_1a2db,
        priority: TaskPriority,
        num_worker_threads: usize,
    ) {
        let _job_task = rt::guard(&raw mut job_task);
        (*this).base = enable_shared_from_this::<Self>::new();
        (*this).vptr = &raw const DefaultJobState_VTABLE.0.0.slots as *const rt::Table;
        (*this).platform_ = platform;
        (*this).job_task_ = __Cr_unique_ptr_JobTask_1a2db::new(&raw mut job_task);
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).priority_ = priority;
        (*this).active_workers_ = 0;
        (*this).pending_tasks_ = 0;
        (*this).is_canceled_ = <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(false);
        (*this).num_worker_threads_ = num_worker_threads.min(kMaxWorkersPerJob);
        ConditionVariable::ctor(&raw mut (*this).worker_released_condition_);
        (*this).assigned_task_ids_ = atomic_u32::__Cr_new_T_c444d(0);
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const DefaultJobState_VTABLE.0.0.slots as *const rt::Table;
        ConditionVariable::dtor(&raw mut (*this).worker_released_condition_);
        Mutex::dtor(&raw mut (*this).mutex_);
        __Cr_unique_ptr_JobTask_1a2db::__Cr_dtor_de31a(&raw mut (*this).job_task_);
        enable_shared_from_this::<Self>::dtor(&raw mut (*this).base);
    }

    pub unsafe fn NotifyConcurrencyIncrease(this: *mut Self) {
        if <__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).is_canceled_.base,
            memory_order_relaxed,
        ) {
            return;
        }
        let mut num_tasks_to_post: usize = 0;
        let priority: TaskPriority = {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            let max_concurrency = Self::CappedMaxConcurrency(this, (*this).active_workers_);
            // Consider |pending_tasks_| to avoid posting too many tasks.
            if max_concurrency > (*this).active_workers_.wrapping_add((*this).pending_tasks_) {
                num_tasks_to_post =
                    max_concurrency.wrapping_sub((*this).active_workers_).wrapping_sub((*this).pending_tasks_);
                (*this).pending_tasks_ = (*this).pending_tasks_.wrapping_add(num_tasks_to_post);
            }
            (*this).priority_
        };
        // Post additional worker tasks to reach |max_concurrency|.
        for _ in 0..num_tasks_to_post {
            Self::CallOnWorkerThread(
                this,
                priority,
                __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<DefaultJobWorker>(
                    &mut rt::scoped(make_unique_DefaultJobWorker_c68e(
                        rt::scoped(enable_shared_from_this::<Self>::shared_from_this(&raw mut (*this).base)).0,
                        &mut (*this).job_task_.get(),
                    ))
                    .0,
                ),
            );
        }
    }

    pub unsafe fn AcquireTaskId(this: *mut Self) -> u8 {
        const {
            assert!(
                kMaxWorkersPerJob <= size_of::<atomic_u32>() * 8,
                "TaskId bitfield isn't big enough to fit kMaxWorkersPerJob."
            )
        };
        let mut assigned_task_ids = <__Cr___atomic_base_65f19<u32>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).assigned_task_ids_.base.base,
            memory_order_relaxed,
        );
        let mut new_assigned_task_ids: u32 = 0;
        let mut task_id: u8 = 0;
        // memory_order_acquire on success, matched with memory_order_release in
        // ReleaseTaskId() so that operations done by previous threads that had
        // the same task_id become visible to the current thread.
        loop {
            // Count trailing one bits. This is the id of the right-most 0-bit in
            // |assigned_task_ids|.
            task_id = CountTrailingZeros32(!assigned_task_ids) as u8;
            new_assigned_task_ids = assigned_task_ids | 1u32.wrapping_shl(task_id as u32);
            if <__Cr___atomic_base_65f19<u32>>::compare_exchange_weak_memory_order(
                &raw mut (*this).assigned_task_ids_.base.base,
                &raw mut assigned_task_ids,
                new_assigned_task_ids,
                memory_order_acquire,
                memory_order_relaxed,
            ) {
                break;
            }
        }
        task_id
    }

    pub unsafe fn ReleaseTaskId(this: *mut Self, task_id: u8) {
        // memory_order_release to match AcquireTaskId().
        __Cr___atomic_base_b8bb1::<u32>::fetch_and_u32(
            &raw mut (*this).assigned_task_ids_.base,
            !1u32.wrapping_shl(task_id as u32),
            memory_order_release,
        );
    }

    pub unsafe fn Join(this: *mut Self) {
        let WaitForParticipationOpportunity = DefaultJobState_Join_Lambda { this_: this };
        let mut num_tasks_to_post: usize = 0;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            (*this).priority_ = task_priority::kUserBlocking;
            // Reserve a worker for the joining (current) thread.
            // GetMaxConcurrency() is ignored here, but if necessary we wait below
            // for workers to return so we don't exceed GetMaxConcurrency().
            (*this).num_worker_threads_ = (*this).num_worker_threads_.wrapping_add(1);
            (*this).active_workers_ = (*this).active_workers_.wrapping_add(1);
            let max_concurrency = DefaultJobState_Join_Lambda::call(&raw const WaitForParticipationOpportunity);
            if max_concurrency == 0 {
                return;
            }
            // Compute the number of additional worker tasks to spawn.
            if max_concurrency > (*this).active_workers_.wrapping_add((*this).pending_tasks_) {
                num_tasks_to_post =
                    max_concurrency.wrapping_sub((*this).active_workers_).wrapping_sub((*this).pending_tasks_);
                (*this).pending_tasks_ = (*this).pending_tasks_.wrapping_add(num_tasks_to_post);
            }
        }
        // Spawn more worker tasks if needed.
        for _ in 0..num_tasks_to_post {
            Self::CallOnWorkerThread(
                this,
                task_priority::kUserBlocking,
                __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<DefaultJobWorker>(
                    &mut rt::scoped(make_unique_DefaultJobWorker_c68e(
                        rt::scoped(enable_shared_from_this::<Self>::shared_from_this(&raw mut (*this).base)).0,
                        &mut (*this).job_task_.get(),
                    ))
                    .0,
                ),
            );
        }
        let mut delegate = DefaultJobState_JobDelegate::new(this, true);
        let _delegate = rt::guard(&raw mut delegate);
        loop {
            // Participate in job execution, as one active worker.
            let this_1 = (*this).job_task_.op_arrow();
            ((**(this_1 as *const *const JobTask_vtable)).Run)(this_1, &raw mut delegate as *mut JobDelegate);
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            if DefaultJobState_Join_Lambda::call(&raw const WaitForParticipationOpportunity) == 0 {
                return;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobState_Join_Lambda {
    pub this_: *mut DefaultJobState,
}

impl DefaultJobState_Join_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        // Subtract one from active_workers_ since the current thread is not
        // participating yet.
        let mut max_concurrency =
            DefaultJobState::CappedMaxConcurrency((*this).this_, (*(*this).this_).active_workers_.wrapping_sub(1));
        // Wait until we can participate in the job.
        while (*(*this).this_).active_workers_ > max_concurrency && (*(*this).this_).active_workers_ > 1 {
            ConditionVariable::Wait(
                &raw mut (*(*this).this_).worker_released_condition_,
                &raw mut (*(*this).this_).mutex_,
            );
            max_concurrency =
                DefaultJobState::CappedMaxConcurrency((*this).this_, (*(*this).this_).active_workers_.wrapping_sub(1));
        }
        if max_concurrency != 0 {
            return max_concurrency;
        }
        // The job is done (max_concurrency dropped to zero).
        (*(*this).this_).active_workers_ = 0;
        <__Cr___atomic_base_65f19<bool>>::store(
            &raw mut (*(*this).this_).is_canceled_.base,
            true,
            memory_order_relaxed,
        );
        0
    }
}

impl DefaultJobState {
    pub unsafe fn CancelAndWait(this: *mut Self) {
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            <__Cr___atomic_base_65f19<bool>>::store(&raw mut (*this).is_canceled_.base, true, memory_order_relaxed);
            while (*this).active_workers_ > 0 {
                ConditionVariable::Wait(&raw mut (*this).worker_released_condition_, &raw mut (*this).mutex_);
            }
        }
    }

    pub unsafe fn CancelAndDetach(this: *mut Self) {
        <__Cr___atomic_base_65f19<bool>>::store(&raw mut (*this).is_canceled_.base, true, memory_order_relaxed);
    }

    pub unsafe fn IsActive(this: *mut Self) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let this_1 = (*this).job_task_.op_arrow() as *const JobTask;
        ((**(this_1 as *const *const JobTask_vtable)).GetMaxConcurrency)(this_1, (*this).active_workers_) != 0
            || (*this).active_workers_ != 0
    }

    /// Must be called before running |job_task_| for the first time. If it returns
    /// true, then the worker thread must contribute and must call DidRunTask(), or
    /// false if it should return.
    pub unsafe fn CanRunFirstTask(this: *mut Self) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        (*this).pending_tasks_ = (*this).pending_tasks_.wrapping_sub(1);
        if <__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).is_canceled_.base,
            memory_order_relaxed,
        ) {
            return false;
        }
        if (*this).active_workers_ >= Self::CappedMaxConcurrency(this, (*this).active_workers_) {
            return false;
        }
        // Acquire current worker.
        (*this).active_workers_ = (*this).active_workers_.wrapping_add(1);
        true
    }

    /// Must be called after running |job_task_|. Returns true if the worker thread
    /// must contribute again, or false if it should return.
    pub unsafe fn DidRunTask(this: *mut Self) -> bool {
        let mut num_tasks_to_post: usize = 0;
        let priority: TaskPriority = {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            let max_concurrency = Self::CappedMaxConcurrency(this, (*this).active_workers_.wrapping_sub(1));
            if <__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).is_canceled_.base,
                memory_order_relaxed,
            ) || (*this).active_workers_ > max_concurrency
            {
                // Release current worker and notify.
                (*this).active_workers_ = (*this).active_workers_.wrapping_sub(1);
                ConditionVariable::NotifyOne(&raw mut (*this).worker_released_condition_);
                return false;
            }
            // Consider |pending_tasks_| to avoid posting too many tasks.
            if max_concurrency > (*this).active_workers_.wrapping_add((*this).pending_tasks_) {
                num_tasks_to_post =
                    max_concurrency.wrapping_sub((*this).active_workers_).wrapping_sub((*this).pending_tasks_);
                (*this).pending_tasks_ = (*this).pending_tasks_.wrapping_add(num_tasks_to_post);
            }
            (*this).priority_
        };
        // Post additional worker tasks to reach |max_concurrency| in the case that
        // max concurrency increased. This is not strictly necessary, since
        // NotifyConcurrencyIncrease() should eventually be invoked. However, some
        // users of PostJob() batch work and tend to call NotifyConcurrencyIncrease()
        // late. Posting here allows us to spawn new workers sooner.
        for _ in 0..num_tasks_to_post {
            Self::CallOnWorkerThread(
                this,
                priority,
                __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<DefaultJobWorker>(
                    &mut rt::scoped(make_unique_DefaultJobWorker_c68e(
                        rt::scoped(enable_shared_from_this::<Self>::shared_from_this(&raw mut (*this).base)).0,
                        &mut (*this).job_task_.get(),
                    ))
                    .0,
                ),
            );
        }
        true
    }

    /// Returns GetMaxConcurrency() capped by the number of threads used by this
    /// job.
    pub unsafe fn CappedMaxConcurrency(this: *const Self, worker_count: usize) -> usize {
        let this_1 = (*this).job_task_.op_arrow() as *const JobTask;
        ((**(this_1 as *const *const JobTask_vtable)).GetMaxConcurrency)(this_1, worker_count)
            .min((*this).num_worker_threads_)
    }

    pub unsafe fn CallOnWorkerThread(this: *mut Self, priority: TaskPriority, mut task: __Cr_unique_ptr_Task_abff1) {
        let _task = rt::guard(&raw mut task);
        Platform::PostTaskOnWorkerThread(
            (*this).platform_,
            priority,
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_062d4.p() }),
        );
    }

    pub unsafe fn UpdatePriority(this: *mut Self, priority: TaskPriority) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        (*this).priority_ = priority;
    }
}

impl DefaultJobHandle {
    pub unsafe fn ctor(this: *mut Self, mut state: shared_ptr<DefaultJobState>) {
        let _state = rt::guard(&raw mut state);
        *(this as *mut JobHandle) = JobHandle::new();
        (*this).base.vptr = &raw const DefaultJobHandle_VTABLE.0.0.slots as *const rt::Table;
        (*this).state_ = <shared_ptr<DefaultJobState>>::__Cr_new_T_8c1f9(&raw mut state);
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const DefaultJobHandle_VTABLE.0.0.slots as *const rt::Table;
        <shared_ptr<DefaultJobState>>::dtor(&raw mut (*this).state_);
        JobHandle::dtor(this as *mut JobHandle);
    }

    pub unsafe fn Join(this: *mut Self) {
        DefaultJobState::Join((*this).state_.op_arrow());
        <shared_ptr<DefaultJobState>>::__Cr_op_assign_T_9eac1(
            &raw mut (*this).state_,
            &mut rt::scoped(<shared_ptr<DefaultJobState>>::__Cr_new_mutrtcvoid_870db(
                std::ptr::null_mut::<rt::c_void>(),
            ))
            .0,
        );
    }

    pub unsafe fn Cancel(this: *mut Self) {
        DefaultJobState::CancelAndWait((*this).state_.op_arrow());
        <shared_ptr<DefaultJobState>>::__Cr_op_assign_T_9eac1(
            &raw mut (*this).state_,
            &mut rt::scoped(<shared_ptr<DefaultJobState>>::__Cr_new_mutrtcvoid_870db(
                std::ptr::null_mut::<rt::c_void>(),
            ))
            .0,
        );
    }

    pub unsafe fn CancelAndDetach(this: *mut Self) {
        DefaultJobState::CancelAndDetach((*this).state_.op_arrow());
        <shared_ptr<DefaultJobState>>::__Cr_op_assign_T_9eac1(
            &raw mut (*this).state_,
            &mut rt::scoped(<shared_ptr<DefaultJobState>>::__Cr_new_mutrtcvoid_870db(
                std::ptr::null_mut::<rt::c_void>(),
            ))
            .0,
        );
    }

    pub unsafe fn IsActive(this: *mut Self) -> bool { DefaultJobState::IsActive((*this).state_.op_arrow()) }

    pub unsafe fn UpdatePriority(this: *mut Self, priority: TaskPriority) {
        DefaultJobState::UpdatePriority((*this).state_.op_arrow(), priority);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobState_vtable {
    pub destroy: unsafe fn(*mut DefaultJobState),
    pub delete: unsafe fn(*mut DefaultJobState),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobState {
    pub vptr: *const rt::Table,
    pub base: enable_shared_from_this<DefaultJobState>,
    pub platform_: *mut Platform,
    pub job_task_: __Cr_unique_ptr_JobTask_1a2db,
    /// All members below are protected by |mutex_|.
    pub mutex_: Mutex,
    pub priority_: TaskPriority,
    /// Number of workers running this job.
    pub active_workers_: usize,
    /// Number of posted tasks that aren't running this job yet.
    pub pending_tasks_: usize,
    /// Indicates if the job is canceled.
    pub is_canceled_: __Cr_atomic_d82f7<bool>,
    /// Number of worker threads available to schedule the worker task.
    pub num_worker_threads_: usize,
    /// Signaled when a worker returns.
    pub worker_released_condition_: ConditionVariable,
    pub assigned_task_ids_: atomic_u32,
}

pub static DefaultJobState_VTABLE: rt::Const<(rt::VTable<DefaultJobState_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobState_vtable {
        destroy: DefaultJobState::dtor,
        delete: |p0| unsafe {
            DefaultJobState::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobState_JobDelegate_vtable {
    pub ShouldYield: unsafe fn(*mut DefaultJobState_JobDelegate) -> bool,
    pub NotifyConcurrencyIncrease: unsafe fn(*mut DefaultJobState_JobDelegate),
    pub GetTaskId: unsafe fn(*mut DefaultJobState_JobDelegate) -> u8,
    pub IsJoiningThread: unsafe fn(*const DefaultJobState_JobDelegate) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobState_JobDelegate {
    pub base: JobDelegate,
    pub outer_: *mut DefaultJobState,
    pub task_id_: u8,
    pub is_joining_thread_: bool,
    pub was_told_to_yield_: bool,
}

impl rt::Destroy for DefaultJobState_JobDelegate {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefaultJobState_JobDelegate) { DefaultJobState_JobDelegate::dtor(this) }
}

pub static DefaultJobState_JobDelegate_VTABLE: rt::Const<(rt::VTable<DefaultJobState_JobDelegate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultJobState_JobDelegate_vtable {
            ShouldYield: DefaultJobState_JobDelegate::ShouldYield,
            NotifyConcurrencyIncrease: DefaultJobState_JobDelegate::NotifyConcurrencyIncrease,
            GetTaskId: DefaultJobState_JobDelegate::GetTaskId,
            IsJoiningThread: DefaultJobState_JobDelegate::IsJoiningThread,
        },
    },));

impl DefaultJobState_JobDelegate {
    #[inline]
    pub unsafe fn new(outer: *mut DefaultJobState, is_joining_thread: bool) -> Self {
        let mut this = Self {
            base: JobDelegate::new(),
            outer_: outer,
            task_id_: Self::kInvalidTaskId,
            is_joining_thread_: is_joining_thread,
            was_told_to_yield_: false,
        };
        this.base.vptr = &raw const DefaultJobState_JobDelegate_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn NotifyConcurrencyIncrease(this: *mut Self) {
        DefaultJobState::NotifyConcurrencyIncrease((*this).outer_);
    }

    #[inline]
    pub unsafe fn ShouldYield(this: *mut Self) -> bool {
        // After {ShouldYield} returned true, the job is expected to return and
        // not call {ShouldYield} again. This resembles a similar DCHECK in the
        // gin platform.
        // Thread-safe but may return an outdated result.
        (*this).was_told_to_yield_ |= <__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*(*this).outer_).is_canceled_.base,
            memory_order_relaxed,
        );
        (*this).was_told_to_yield_
    }

    #[inline]
    pub unsafe fn IsJoiningThread(this: *const Self) -> bool { (*this).is_joining_thread_ }

    pub const kInvalidTaskId: u8 = u8::MAX;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobHandle {
    pub base: JobHandle,
    pub state_: shared_ptr<DefaultJobState>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobHandle_vtable {
    pub destroy: unsafe fn(*mut DefaultJobHandle),
    pub delete: unsafe fn(*mut DefaultJobHandle),
    pub NotifyConcurrencyIncrease: unsafe fn(*mut DefaultJobHandle),
    pub Join: unsafe fn(*mut DefaultJobHandle),
    pub Cancel: unsafe fn(*mut DefaultJobHandle),
    pub CancelAndDetach: unsafe fn(*mut DefaultJobHandle),
    pub IsActive: unsafe fn(*mut DefaultJobHandle) -> bool,
    pub IsValid: unsafe fn(*mut DefaultJobHandle) -> bool,
    pub UpdatePriorityEnabled: unsafe fn(*const DefaultJobHandle) -> bool,
    pub UpdatePriority: unsafe fn(*mut DefaultJobHandle, TaskPriority),
}

pub static DefaultJobHandle_VTABLE: rt::Const<(rt::VTable<DefaultJobHandle_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobHandle_vtable {
        destroy: DefaultJobHandle::dtor,
        delete: |p0| unsafe {
            DefaultJobHandle::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        NotifyConcurrencyIncrease: DefaultJobHandle::NotifyConcurrencyIncrease,
        Join: DefaultJobHandle::Join,
        Cancel: DefaultJobHandle::Cancel,
        CancelAndDetach: DefaultJobHandle::CancelAndDetach,
        IsActive: DefaultJobHandle::IsActive,
        IsValid: DefaultJobHandle::IsValid,
        UpdatePriorityEnabled: DefaultJobHandle::UpdatePriorityEnabled,
        UpdatePriority: DefaultJobHandle::UpdatePriority,
    },
},));

impl DefaultJobHandle {
    #[inline]
    pub unsafe fn NotifyConcurrencyIncrease(this: *mut Self) {
        DefaultJobState::NotifyConcurrencyIncrease((*this).state_.op_arrow());
    }

    #[inline]
    pub unsafe fn IsValid(this: *mut Self) -> bool {
        !__Cr_op_eq_T_mutrtcvoid_1005_5d793::<DefaultJobState>((*this).state_, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn UpdatePriorityEnabled(this: *const Self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobWorker {
    pub base: Task,
    pub state_: weak_ptr<DefaultJobState>,
    pub job_task_: *mut JobTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultJobWorker_vtable {
    pub destroy: unsafe fn(*mut DefaultJobWorker),
    pub delete: unsafe fn(*mut DefaultJobWorker),
    pub Run: unsafe fn(*mut DefaultJobWorker),
}

pub static DefaultJobWorker_VTABLE: rt::Const<(rt::VTable<DefaultJobWorker_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultJobWorker_vtable {
        destroy: DefaultJobWorker::dtor,
        delete: |p0| unsafe {
            DefaultJobWorker::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: DefaultJobWorker::Run,
    },
},));

impl DefaultJobWorker {
    #[inline]
    pub unsafe fn new(mut state: weak_ptr<DefaultJobState>, job_task: *mut JobTask) -> Self {
        let _state = rt::guard(&raw mut state);
        let mut this = Self {
            base: Task::new(),
            state_: weak_ptr::<DefaultJobState>::__Cr_new_T_c68df(&raw mut state),
            job_task_: job_task,
        };
        this.base.vptr = &raw const DefaultJobWorker_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const DefaultJobWorker_VTABLE.0.0.slots as *const rt::Table;
        weak_ptr::<DefaultJobState>::dtor(&raw mut (*this).state_);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let mut shared_state = weak_ptr::<DefaultJobState>::lock(&raw const (*this).state_);
        let _shared_state = rt::guard(&raw mut shared_state);
        if !shared_state.__Cr_to_bool_const_8afed() {
            return;
        }
        if !DefaultJobState::CanRunFirstTask(shared_state.op_arrow()) {
            return;
        }
        loop {
            {
                // Scope of |delegate| must not outlive DidRunTask() so that associated
                // state is freed before the worker becomes inactive.
                let mut delegate = DefaultJobState_JobDelegate::new(shared_state.get(), false);
                let _delegate = rt::guard(&raw mut delegate);
                ((**((*this).job_task_ as *const *const JobTask_vtable)).Run)(
                    (*this).job_task_,
                    &raw mut delegate as *mut JobDelegate,
                );
            }
            if !DefaultJobState::DidRunTask(shared_state.op_arrow()) {
                break;
            }
        }
    }
}
