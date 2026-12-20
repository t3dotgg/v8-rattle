// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler-dispatcher/lazy-compile-dispatcher.cc, src/compiler-dispatcher/lazy-compile-dispatcher.h

use crate::imports::stdout;
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_platform::{
    JobDelegate, JobDelegate_vtable, JobHandle_vtable, JobTask, Platform, Platform_vtable, TaskRunner,
    TaskRunner_vtable, task_priority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::remove::remove;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_i32_0, __atomic_base_usize_0,
};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__functional::function::{__Cr_function_703b7, __policy_storage};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, make_unique_T_712, unique_ptr_BackgroundCompileTask, unique_ptr_CancelableIdleTask,
    unique_ptr_CancelableTaskManager, unique_ptr_IdleTask, unique_ptr_JobHandle, unique_ptr_Utf16CharacterStream,
};
use crate::lib::__vector::vector::vector_Job_ptr;
use crate::lib::source_location::{
    __Cr_source_location___impl_value_32fb1, __Cr_source_location___impl_value_c243b, source_location,
};
use crate::src::base::atomic_utils::AtomicValue;
use crate::src::base::logging::{CmpNEImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{Stack, Stack_PreventNonDefaultParameters};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeConstants;
use crate::src::codegen::compiler::{BackgroundCompileTask, Compiler};
use crate::src::common::globals::thread_kind;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_4f3a;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_ed83};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::{MaybeHandle_0424, kNullMaybeHandle};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::logging::counters::{Counters, TimedHistogram};
use crate::src::logging::runtime_call_stats::WorkerThreadRuntimeCallStats;
use crate::src::objects::casting::{TryCast_1ceb, TryCast_2125, TryCast_212a, TryCast_4a85, TryCast_e1de, TryCast_f8ee};
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::shared_function_info::{
    PreparseData, SharedFunctionInfo, UncompiledData, UncompiledDataWithPreparseData,
    UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseData, UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::tagged_impl::ShortPrint__IO_FILE_ptr;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::parsing::parse_info::ReusableUnoptimizedCompileState;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::tasks::cancelable_task::CancelableTaskManager;
use crate::src::tasks::task_utils::MakeCancelableIdleTask_CancelableTaskManager_ptr;
use crate::src::utils::utils::PrintF;

/// The maximum amount of time we should allow a single function's FinishNow to
/// spend opportunistically finalizing other finalizable jobs.
pub const kMaxOpportunisticFinalizeTimeMs: i32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcher_JobTask {
    pub base: JobTask,
    pub lazy_compile_dispatcher_: *mut LazyCompileDispatcher,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcher_JobTask_vtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcher_JobTask),
    pub delete: unsafe fn(*mut LazyCompileDispatcher_JobTask),
    pub Run: unsafe fn(*mut LazyCompileDispatcher_JobTask, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const LazyCompileDispatcher_JobTask, usize) -> usize,
}

pub static LazyCompileDispatcher_JobTask_VTABLE: rt::Const<(rt::VTable<LazyCompileDispatcher_JobTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LazyCompileDispatcher_JobTask_vtable {
            destroy: LazyCompileDispatcher_JobTask::dtor,
            delete: |p0| unsafe {
                LazyCompileDispatcher_JobTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: LazyCompileDispatcher_JobTask::Run,
            GetMaxConcurrency: LazyCompileDispatcher_JobTask::GetMaxConcurrency,
        },
    },));

impl LazyCompileDispatcher_JobTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JobTask::dtor(this as *mut JobTask); }

    #[inline]
    pub unsafe fn new(lazy_compile_dispatcher: *mut LazyCompileDispatcher) -> Self {
        let mut this = Self { base: JobTask::new(), lazy_compile_dispatcher_: lazy_compile_dispatcher };
        this.base.vptr = &raw const LazyCompileDispatcher_JobTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        LazyCompileDispatcher::DoBackgroundWork((*this).lazy_compile_dispatcher_, delegate);
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, worker_count: usize) -> usize {
        let n = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*(*this).lazy_compile_dispatcher_).num_jobs_for_background_.base.base,
            memory_order_relaxed,
        );
        if (*v8_flags.p()).lazy_compile_dispatcher_max_threads.to_u32() == 0 {
            return n;
        }
        n.min((*v8_flags.p()).lazy_compile_dispatcher_max_threads.to_u32() as usize)
    }
}

impl LazyCompileDispatcher_Job {
    pub unsafe fn ctor(
        this: *mut Self,
        mut task_arg: unique_ptr_BackgroundCompileTask,
        isolate: *mut LocalIsolate,
        shared_info: DirectHandle<SharedFunctionInfo>,
    ) {
        let _task_arg = rt::guard(&raw mut task_arg);
        (*this).task = unique_ptr_BackgroundCompileTask::new(&raw mut task_arg);
        (*this).owning_uncompiled_data = MaybeHandle_0424::new();
        (*this).state = __Cr_atomic_d82f7::<i32, __atomic_base_i32_0>::__Cr_new_T_e4ee5(
            lazy_compile_dispatcher_job_state::kPending,
        );
        // If the SharedFunctionInfo's UncompiledData has a job slot, then write
        // into it. Otherwise, allocate a new UncompiledData with a job slot, and
        // then write into that. Since we have two optional slots (preparse data and
        // job), this gets a little messy.
        let job_address = this as usize;
        let uncompiled_data = SharedFunctionInfo::uncompiled_data(
            shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_LocalIsolate(isolate),
        );
        let mut data_with_job = internal_Tagged_c3d49::<UncompiledDataWithPreparseDataAndJob, Tagged_HeapObject>::new();
        if TryCast_f8ee(uncompiled_data, &raw mut data_with_job) {
            UncompiledDataWithPreparseDataAndJob::set_job(data_with_job.op_arrow(), job_address);
            (*this).owning_uncompiled_data = MaybeHandle_0424::new_T_39::<UncompiledDataWithPreparseDataAndJob>(
                BackgroundCompileTask::NewPersistentHandle::<UncompiledDataWithPreparseDataAndJob>(
                    (*this).task.op_arrow(),
                    data_with_job,
                ),
            );
        } else {
            let mut data_without_preparse_with_job =
                internal_Tagged_c3d49::<UncompiledDataWithoutPreparseDataWithJob, Tagged_HeapObject>::new();
            if TryCast_212a(uncompiled_data, &raw mut data_without_preparse_with_job) {
                UncompiledDataWithoutPreparseDataWithJob::set_job(
                    data_without_preparse_with_job.op_arrow(),
                    job_address,
                );
                (*this).owning_uncompiled_data = MaybeHandle_0424::new_T_39::<UncompiledDataWithoutPreparseDataWithJob>(
                    BackgroundCompileTask::NewPersistentHandle::<UncompiledDataWithoutPreparseDataWithJob>(
                        (*this).task.op_arrow(),
                        data_without_preparse_with_job,
                    ),
                );
            } else {
                let mut data_with_preparse =
                    internal_Tagged_c3d49::<UncompiledDataWithPreparseData, Tagged_HeapObject>::new();
                if TryCast_1ceb(uncompiled_data, &raw mut data_with_preparse) {
                    let inferred_name = Handle::<String_>::new_T_LocalIsolate_ptr(
                        UncompiledData::inferred_name(data_with_preparse.op_arrow() as *const UncompiledData),
                        isolate,
                    );
                    let preparse_data = Handle::<PreparseData>::new_T_LocalIsolate_ptr(
                        UncompiledDataWithPreparseData::preparse_data(data_with_preparse.op_arrow()),
                        isolate,
                    );
                    let new_uncompiled_data = FactoryBase::<LocalFactory>::internal_NewUncompiledDataWithPreparseDataAndJob_DirectHandle_String__i32_i32_DirectHandle_Prepa_fc7ab(LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>, DirectHandle::<String_>::internal_new_T_674_f08ef(inferred_name), UncompiledData::start_position(data_with_preparse.op_arrow() as *const UncompiledData), UncompiledData::end_position(data_with_preparse.op_arrow() as *const UncompiledData), DirectHandle::<PreparseData>::internal_new_T_674_f08ef(preparse_data));
                    UncompiledDataWithPreparseDataAndJob::set_job(
                        new_uncompiled_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        job_address,
                    );
                    SharedFunctionInfo::set_uncompiled_data(
                        shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        internal_Tagged_c3d49::<UncompiledData, Tagged_HeapObject>::internal_new_T_768_2b277::<
                            UncompiledDataWithPreparseDataAndJob,
                        >(new_uncompiled_data.internal_op_deref_const_6bcd5()),
                        UPDATE_WRITE_BARRIER,
                    );
                    (*this).owning_uncompiled_data = MaybeHandle_0424::new_T_39::<UncompiledDataWithPreparseDataAndJob>(
                        BackgroundCompileTask::NewPersistentHandle::<UncompiledDataWithPreparseDataAndJob>(
                            (*this).task.op_arrow(),
                            new_uncompiled_data.internal_op_deref_const_6bcd5(),
                        ),
                    );
                } else {
                    let mut data_without_preparse =
                        internal_Tagged_c3d49::<UncompiledDataWithoutPreparseData, Tagged_HeapObject>::new();
                    if TryCast_4a85(uncompiled_data, &raw mut data_without_preparse) {
                        let inferred_name = Handle::<String_>::new_T_LocalIsolate_ptr(
                            UncompiledData::inferred_name(data_without_preparse.op_arrow() as *const UncompiledData),
                            isolate,
                        );
                        let new_uncompiled_data = FactoryBase::<LocalFactory>::internal_NewUncompiledDataWithoutPreparseDataWithJob_DirectHandle_String__i32_i32_deebc(LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>, DirectHandle::<String_>::internal_new_T_674_f08ef(inferred_name), UncompiledData::start_position(data_without_preparse.op_arrow() as *const UncompiledData), UncompiledData::end_position(data_without_preparse.op_arrow() as *const UncompiledData));
                        UncompiledDataWithoutPreparseDataWithJob::set_job(
                            new_uncompiled_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            job_address,
                        );
                        SharedFunctionInfo::set_uncompiled_data(
                            shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            internal_Tagged_c3d49::<UncompiledData, Tagged_HeapObject>::internal_new_T_768_2b277::<
                                UncompiledDataWithoutPreparseDataWithJob,
                            >(new_uncompiled_data.internal_op_deref_const_6bcd5()),
                            UPDATE_WRITE_BARRIER,
                        );
                        (*this).owning_uncompiled_data =
                            MaybeHandle_0424::new_T_39::<UncompiledDataWithoutPreparseDataWithJob>(
                                BackgroundCompileTask::NewPersistentHandle::<UncompiledDataWithoutPreparseDataWithJob>(
                                    (*this).task.op_arrow(),
                                    new_uncompiled_data.internal_op_deref_const_6bcd5(),
                                ),
                            );
                    } else {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
            }
        }
    }

    pub unsafe fn ClearFromUncompiledData(this: *mut Self) {
        let mut data = Handle_ed83::new();
        if !(*this).owning_uncompiled_data.internal_ToHandle_T_const_64_87d7b::<internal_Union_e13b5<UncompiledDataWithoutPreparseDataWithJob, UncompiledDataWithPreparseData>>(&raw mut data) {
            return;
        }
        let mut data_with_job = internal_Tagged_c3d49::<UncompiledDataWithPreparseDataAndJob, Tagged_HeapObject>::new();
        if TryCast_e1de(data.internal_op_deref_const_693fd(), &raw mut data_with_job) {
            UncompiledDataWithPreparseDataAndJob::set_job(data_with_job.op_arrow(), kNullAddress);
        } else {
            let mut data_without_preparse_with_job =
                internal_Tagged_c3d49::<UncompiledDataWithoutPreparseDataWithJob, Tagged_HeapObject>::new();
            if TryCast_2125(data.internal_op_deref_const_693fd(), &raw mut data_without_preparse_with_job) {
                UncompiledDataWithoutPreparseDataWithJob::set_job(
                    data_without_preparse_with_job.op_arrow(),
                    kNullAddress,
                );
            } else {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        (*this).owning_uncompiled_data = MaybeHandle_0424::new_NullMaybeHandleType(kNullMaybeHandle);
    }

    pub unsafe fn dtor(this: *mut Self) { unique_ptr_BackgroundCompileTask::__Cr_dtor_e5319(&raw mut (*this).task); }
}

impl LazyCompileDispatcher {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, platform: *mut Platform, max_stack_size: usize) {
        (*this).isolate_ = isolate;
        (*this).worker_thread_runtime_call_stats_ =
            Counters::worker_thread_runtime_call_stats(Isolate::counters(isolate));
        (*this).background_compile_timer_ = Counters::compile_function_on_background(Isolate::counters(isolate));
        (*this).taskrunner_ =
            Platform::GetForegroundTaskRunner(platform, isolate as *mut crate::include::v8_isolate::Isolate);
        (*this).platform_ = platform;
        (*this).max_stack_size_ = max_stack_size;
        (*this).job_handle_ = unique_ptr_JobHandle::new_157();
        (*this).trace_compiler_dispatcher_ = (*v8_flags.p()).trace_compiler_dispatcher.to_bool();
        let p_1 = rt::operator_new(size_of::<CancelableTaskManager>()) as *mut CancelableTaskManager;
        CancelableTaskManager::ctor(p_1);
        (*this).idle_task_manager_ = unique_ptr_CancelableTaskManager::new_165(p_1);
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).idle_task_scheduled_ = false;
        (*this).pending_background_jobs_ = vector_Job_ptr::new();
        (*this).finalizable_jobs_ = vector_Job_ptr::new();
        (*this).num_jobs_for_background_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        (*this).jobs_to_dispose_ = vector_Job_ptr::new();
        (*this).main_thread_blocking_on_job_ = std::ptr::null_mut::<LazyCompileDispatcher_Job>();
        ConditionVariable::ctor(&raw mut (*this).main_thread_blocking_signal_);
        (*this).block_for_testing_ = AtomicValue::<bool>::new_bool(false);
        Semaphore::ctor(&raw mut (*this).semaphore_for_testing_, 0);
        unique_ptr_JobHandle::op_assign_unique_ptr_JobHandle_ref(
            &raw mut (*this).job_handle_,
            &mut rt::scoped(Platform::PostJob(
                (*this).platform_,
                task_priority::kUserVisible,
                __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<LazyCompileDispatcher_JobTask>(
                    &mut rt::scoped(make_unique_T_712::<LazyCompileDispatcher_JobTask>(
                        LazyCompileDispatcher_JobTask::new(this),
                    ))
                    .0,
                ),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_32fb1.p() }),
            ))
            .0,
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        // AbortAll must be called before LazyCompileDispatcher is destroyed.
        let this_1 = (*this).job_handle_.op_arrow();
        rt::check!(
            !((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1),
            V8_Fatal,
            c"!job_handle_->IsValid()"
        );
        Semaphore::dtor(&raw mut (*this).semaphore_for_testing_);
        ConditionVariable::dtor(&raw mut (*this).main_thread_blocking_signal_);
        vector_Job_ptr::__Cr_dtor_6810b(&raw mut (*this).jobs_to_dispose_);
        vector_Job_ptr::__Cr_dtor_6810b(&raw mut (*this).finalizable_jobs_);
        vector_Job_ptr::__Cr_dtor_6810b(&raw mut (*this).pending_background_jobs_);
        Mutex::dtor(&raw mut (*this).mutex_);
        unique_ptr_CancelableTaskManager::__Cr_dtor_e45e4(&raw mut (*this).idle_task_manager_);
        unique_ptr_JobHandle::__Cr_dtor_1a1d1(&raw mut (*this).job_handle_);
        shared_ptr::<TaskRunner, *mut TaskRunner>::dtor(&raw mut (*this).taskrunner_);
    }

    pub unsafe fn Enqueue(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        shared_info: Handle<SharedFunctionInfo>,
        mut character_stream: unique_ptr_Utf16CharacterStream,
    ) {
        let _character_stream = rt::guard(&raw mut character_stream);
        let job = rt::operator_new(size_of::<LazyCompileDispatcher_Job>()) as *mut LazyCompileDispatcher_Job;
        LazyCompileDispatcher_Job::ctor(
            job,
            make_unique_4f3a(
                (*this).isolate_,
                shared_info,
                &raw mut character_stream,
                &raw mut (*this).worker_thread_runtime_call_stats_,
                &raw mut (*this).background_compile_timer_,
                &mut ((*this).max_stack_size_ as i32),
            ),
            isolate,
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(shared_info),
        );
        // Post a background worker task to perform the compilation on the worker
        // thread.
        {
            let mut lock = LockGuard::<Mutex>::new(&raw mut (*this).mutex_);
            let _lock = rt::guard(&raw mut lock);
            if (*this).trace_compiler_dispatcher_ {
                PrintF(c"LazyCompileDispatcher: enqueued job for ".as_ptr(), rt::va!());
                ShortPrint__IO_FILE_ptr::<1>(shared_info.internal_op_deref_const_a21ff().base.base, *stdout.p());
                PrintF(c"\n".as_ptr(), rt::va!());
            }
            vector_Job_ptr::__Cr_push_back_T_7444b(&raw mut (*this).pending_background_jobs_, job);
            Self::NotifyAddedBackgroundJob(this, &raw const lock);
        }
        // This is not in NotifyAddedBackgroundJob to avoid being inside the mutex.
        let this_2 = (*this).job_handle_.op_arrow();
        ((**(this_2 as *const *const JobHandle_vtable)).NotifyConcurrencyIncrease)(this_2);
    }

    /// Returns true if there is a pending job registered for the given function.
    pub unsafe fn IsEnqueued(this: *const Self, shared: DirectHandle<SharedFunctionInfo>) -> bool {
        if !SharedFunctionInfo::HasUncompiledData(
            shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate((*this).isolate_),
        ) {
            return false;
        }
        let job: *mut LazyCompileDispatcher_Job = std::ptr::null_mut::<LazyCompileDispatcher_Job>();
        let data = SharedFunctionInfo::uncompiled_data(
            shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate((*this).isolate_),
        );
        let mut data_with_job = internal_Tagged_c3d49::<UncompiledDataWithPreparseDataAndJob, Tagged_HeapObject>::new();
        if TryCast_f8ee(data, &raw mut data_with_job) {
            return !(UncompiledDataWithPreparseDataAndJob::job(data_with_job.op_arrow())
                as *mut LazyCompileDispatcher_Job)
                .is_null();
        }
        let mut data_without_preparse_with_job =
            internal_Tagged_c3d49::<UncompiledDataWithoutPreparseDataWithJob, Tagged_HeapObject>::new();
        if TryCast_212a(data, &raw mut data_without_preparse_with_job) {
            return !(UncompiledDataWithoutPreparseDataWithJob::job(data_without_preparse_with_job.op_arrow())
                as *mut LazyCompileDispatcher_Job)
                .is_null();
        }
        !job.is_null()
    }

    pub unsafe fn WaitForJobIfRunningOnBackground(
        this: *mut Self,
        job: *mut LazyCompileDispatcher_Job,
        lock: *const LockGuard<Mutex>,
    ) {
        if !LazyCompileDispatcher_Job::is_running_on_background(job) {
            if __atomic_base_i32_0::to_State(&raw const (*job).state.base)
                == lazy_compile_dispatcher_job_state::kPending
            {
                // TODO(leszeks): Remove from pending jobs without walking the whole
                // vector.
                vector_Job_ptr::__Cr_erase_T_T_dadc1(
                    &raw mut (*this).pending_background_jobs_,
                    __wrap_iter::<*const *mut LazyCompileDispatcher_Job>::new_T_56(
                        remove::<LazyCompileDispatcher_Job>(
                            vector_Job_ptr::begin(&raw mut (*this).pending_background_jobs_),
                            vector_Job_ptr::end(&raw mut (*this).pending_background_jobs_),
                            &raw const job,
                        ),
                    ),
                    __wrap_iter::<*const *mut LazyCompileDispatcher_Job>::new_T_56(vector_Job_ptr::end(
                        &raw mut (*this).pending_background_jobs_,
                    )),
                );
                __Cr_atomic_d82f7::<i32, __atomic_base_i32_0>::op_assign(
                    &raw mut (*job).state,
                    lazy_compile_dispatcher_job_state::kPendingToRunOnForeground,
                );
                Self::NotifyRemovedBackgroundJob(this, lock);
            } else {
                // TODO(leszeks): Remove from finalizable jobs without walking the whole
                // vector.
                vector_Job_ptr::__Cr_erase_T_T_dadc1(
                    &raw mut (*this).finalizable_jobs_,
                    __wrap_iter::<*const *mut LazyCompileDispatcher_Job>::new_T_56(
                        remove::<LazyCompileDispatcher_Job>(
                            vector_Job_ptr::begin(&raw mut (*this).finalizable_jobs_),
                            vector_Job_ptr::end(&raw mut (*this).finalizable_jobs_),
                            &raw const job,
                        ),
                    ),
                    __wrap_iter::<*const *mut LazyCompileDispatcher_Job>::new_T_56(vector_Job_ptr::end(
                        &raw mut (*this).finalizable_jobs_,
                    )),
                );
                __Cr_atomic_d82f7::<i32, __atomic_base_i32_0>::op_assign(
                    &raw mut (*job).state,
                    lazy_compile_dispatcher_job_state::kFinalizingNow,
                );
            }
            return;
        }
        (*this).main_thread_blocking_on_job_ = job;
        while !(*this).main_thread_blocking_on_job_.is_null() {
            ConditionVariable::Wait(&raw mut (*this).main_thread_blocking_signal_, &raw mut (*this).mutex_);
        }
        // TODO(leszeks): Remove from finalizable jobs without walking the whole
        // vector.
        vector_Job_ptr::__Cr_erase_T_T_dadc1(
            &raw mut (*this).finalizable_jobs_,
            __wrap_iter::<*const *mut LazyCompileDispatcher_Job>::new_T_56(remove::<LazyCompileDispatcher_Job>(
                vector_Job_ptr::begin(&raw mut (*this).finalizable_jobs_),
                vector_Job_ptr::end(&raw mut (*this).finalizable_jobs_),
                &raw const job,
            )),
            __wrap_iter::<*const *mut LazyCompileDispatcher_Job>::new_T_56(vector_Job_ptr::end(
                &raw mut (*this).finalizable_jobs_,
            )),
        );
        __Cr_atomic_d82f7::<i32, __atomic_base_i32_0>::op_assign(
            &raw mut (*job).state,
            lazy_compile_dispatcher_job_state::kFinalizingNow,
        );
    }

    /// Blocks until the given function is compiled (and does so as fast as
    /// possible). Returns true if the compile job was successful.
    pub unsafe fn FinishNow(this: *mut Self, function: DirectHandle<SharedFunctionInfo>) -> bool {
        if (*this).trace_compiler_dispatcher_ {
            PrintF(c"LazyCompileDispatcher: finishing ".as_ptr(), rt::va!());
            ShortPrint__IO_FILE_ptr::<1>(function.internal_op_deref_const_6bcd5().base.base, *stdout.p());
            PrintF(c" now\n".as_ptr(), rt::va!());
        }
        let job: *mut LazyCompileDispatcher_Job;
        {
            let mut lock = LockGuard::<Mutex>::new(&raw mut (*this).mutex_);
            let _lock = rt::guard(&raw mut lock);
            job = Self::GetJobFor(this, function, &raw const lock);
            Self::WaitForJobIfRunningOnBackground(this, job, &raw const lock);
        }
        if __atomic_base_i32_0::to_State(&raw const (*job).state.base)
            == lazy_compile_dispatcher_job_state::kPendingToRunOnForeground
        {
            BackgroundCompileTask::RunOnMainThread((*job).task.op_arrow(), (*this).isolate_);
            __Cr_atomic_d82f7::<i32, __atomic_base_i32_0>::op_assign(
                &raw mut (*job).state,
                lazy_compile_dispatcher_job_state::kFinalizingNow,
            );
        }
        let success =
            Compiler::FinalizeBackgroundCompileTask((*job).task.get(), (*this).isolate_, Compiler::KEEP_EXCEPTION);
        __Cr_atomic_d82f7::<i32, __atomic_base_i32_0>::op_assign(
            &raw mut (*job).state,
            lazy_compile_dispatcher_job_state::kFinalized,
        );
        Self::DeleteJob(this, job);
        // Opportunistically finalize all other jobs for a maximum time of
        // kMaxOpportunisticFinalizeTimeMs.
        let deadline_in_seconds: f64 = ((**((*this).platform_ as *const *const Platform_vtable))
            .MonotonicallyIncreasingTime)((*this).platform_)
            + kMaxOpportunisticFinalizeTimeMs as f64 / 1000.0;
        while deadline_in_seconds
            > ((**((*this).platform_ as *const *const Platform_vtable)).MonotonicallyIncreasingTime)((*this).platform_)
        {
            if !Self::FinalizeSingleJob(this) {
                break;
            }
        }
        success
    }

    /// Aborts compilation job for the given function.
    pub unsafe fn AbortJob(this: *mut Self, shared_info: DirectHandle<SharedFunctionInfo>) {
        if (*this).trace_compiler_dispatcher_ {
            PrintF(c"LazyCompileDispatcher: aborting job for ".as_ptr(), rt::va!());
            ShortPrint__IO_FILE_ptr::<1>(shared_info.internal_op_deref_const_6bcd5().base.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        let mut lock = LockGuard::<Mutex>::new(&raw mut (*this).mutex_);
        let _lock = rt::guard(&raw mut lock);
        let job = Self::GetJobFor(this, shared_info, &raw const lock);
        if LazyCompileDispatcher_Job::is_running_on_background(job) {
            // Job is currently running on the background thread, wait until it's done
            // and remove job then.
            __Cr_atomic_d82f7::<i32, __atomic_base_i32_0>::op_assign(
                &raw mut (*job).state,
                lazy_compile_dispatcher_job_state::kAbortRequested,
            );
        } else {
            if __atomic_base_i32_0::to_State(&raw const (*job).state.base)
                == lazy_compile_dispatcher_job_state::kPending
            {
                vector_Job_ptr::__Cr_erase_T_T_dadc1(
                    &raw mut (*this).pending_background_jobs_,
                    __wrap_iter::<*const *mut LazyCompileDispatcher_Job>::new_T_56(
                        remove::<LazyCompileDispatcher_Job>(
                            vector_Job_ptr::begin(&raw mut (*this).pending_background_jobs_),
                            vector_Job_ptr::end(&raw mut (*this).pending_background_jobs_),
                            &raw const job,
                        ),
                    ),
                    __wrap_iter::<*const *mut LazyCompileDispatcher_Job>::new_T_56(vector_Job_ptr::end(
                        &raw mut (*this).pending_background_jobs_,
                    )),
                );
                __Cr_atomic_d82f7::<i32, __atomic_base_i32_0>::op_assign(
                    &raw mut (*job).state,
                    lazy_compile_dispatcher_job_state::kAbortingNow,
                );
                Self::NotifyRemovedBackgroundJob(this, &raw const lock);
            } else if __atomic_base_i32_0::to_State(&raw const (*job).state.base)
                == lazy_compile_dispatcher_job_state::kReadyToFinalize
            {
                vector_Job_ptr::__Cr_erase_T_T_dadc1(
                    &raw mut (*this).finalizable_jobs_,
                    __wrap_iter::<*const *mut LazyCompileDispatcher_Job>::new_T_56(
                        remove::<LazyCompileDispatcher_Job>(
                            vector_Job_ptr::begin(&raw mut (*this).finalizable_jobs_),
                            vector_Job_ptr::end(&raw mut (*this).finalizable_jobs_),
                            &raw const job,
                        ),
                    ),
                    __wrap_iter::<*const *mut LazyCompileDispatcher_Job>::new_T_56(vector_Job_ptr::end(
                        &raw mut (*this).finalizable_jobs_,
                    )),
                );
                __Cr_atomic_d82f7::<i32, __atomic_base_i32_0>::op_assign(
                    &raw mut (*job).state,
                    lazy_compile_dispatcher_job_state::kAbortingNow,
                );
            } else {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            __Cr_atomic_d82f7::<i32, __atomic_base_i32_0>::op_assign(
                &raw mut (*job).state,
                lazy_compile_dispatcher_job_state::kFinalized,
            );
            Self::DeleteJob_MutexGuard_ref(this, job, &raw const lock);
        }
    }

    /// Aborts all jobs, blocking until all jobs are aborted.
    pub unsafe fn AbortAll(this: *mut Self) {
        CancelableTaskManager::TryAbortAll((*this).idle_task_manager_.op_arrow());
        let this_1 = (*this).job_handle_.op_arrow();
        ((**(this_1 as *const *const JobHandle_vtable)).Cancel)(this_1);
        {
            let mut lock = LockGuard::<Mutex>::new(&raw mut (*this).mutex_);
            let _lock = rt::guard(&raw mut lock);
            for job in rt::values(
                vector_Job_ptr::begin(&raw mut (*this).pending_background_jobs_).__i_,
                vector_Job_ptr::end(&raw mut (*this).pending_background_jobs_).__i_,
            ) {
                __Cr_atomic_d82f7::<i32, __atomic_base_i32_0>::op_assign(
                    &raw mut (*job).state,
                    lazy_compile_dispatcher_job_state::kFinalized,
                );
                Self::DeleteJob_MutexGuard_ref(this, job, &raw const lock);
            }
            vector_Job_ptr::__Cr_clear_b473f(&raw mut (*this).pending_background_jobs_);
            for job in rt::values(
                vector_Job_ptr::begin(&raw mut (*this).finalizable_jobs_).__i_,
                vector_Job_ptr::end(&raw mut (*this).finalizable_jobs_).__i_,
            ) {
                __Cr_atomic_d82f7::<i32, __atomic_base_i32_0>::op_assign(
                    &raw mut (*job).state,
                    lazy_compile_dispatcher_job_state::kFinalized,
                );
                Self::DeleteJob_MutexGuard_ref(this, job, &raw const lock);
            }
            vector_Job_ptr::__Cr_clear_b473f(&raw mut (*this).finalizable_jobs_);
            for job in rt::values(
                vector_Job_ptr::begin(&raw mut (*this).jobs_to_dispose_).__i_,
                vector_Job_ptr::end(&raw mut (*this).jobs_to_dispose_).__i_,
            ) {
                if !job.is_null() {
                    LazyCompileDispatcher_Job::dtor(job);
                    rt::operator_delete(job as *mut rt::c_void);
                }
            }
            vector_Job_ptr::__Cr_clear_b473f(&raw mut (*this).jobs_to_dispose_);
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(
                &raw mut (*this).num_jobs_for_background_,
                0,
            );
        }
        CancelableTaskManager::CancelAndWait((*this).idle_task_manager_.op_arrow());
    }

    pub unsafe fn GetJobFor(
        this: *const Self,
        shared: DirectHandle<SharedFunctionInfo>,
        p2: *const LockGuard<Mutex>,
    ) -> *mut LazyCompileDispatcher_Job {
        if !SharedFunctionInfo::HasUncompiledData(
            shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate((*this).isolate_),
        ) {
            return std::ptr::null_mut::<LazyCompileDispatcher_Job>();
        }
        let data = SharedFunctionInfo::uncompiled_data(
            shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate((*this).isolate_),
        );
        let mut data_with_job = internal_Tagged_c3d49::<UncompiledDataWithPreparseDataAndJob, Tagged_HeapObject>::new();
        if TryCast_f8ee(data, &raw mut data_with_job) {
            let job_address = UncompiledDataWithPreparseDataAndJob::job(data_with_job.op_arrow());
            let _cmp = CmpNEImpl_usize_usize(job_address, kNullAddress);
            rt::check!(_cmp, V8_Fatal, c"job_address != kNullAddress");
            return job_address as *mut LazyCompileDispatcher_Job;
        }
        let mut data_without_preparse_with_job =
            internal_Tagged_c3d49::<UncompiledDataWithoutPreparseDataWithJob, Tagged_HeapObject>::new();
        if TryCast_212a(data, &raw mut data_without_preparse_with_job) {
            let job_address = UncompiledDataWithoutPreparseDataWithJob::job(data_without_preparse_with_job.op_arrow());
            let _cmp = CmpNEImpl_usize_usize(job_address, kNullAddress);
            rt::check!(_cmp, V8_Fatal, c"job_address != kNullAddress");
            return UncompiledDataWithoutPreparseDataWithJob::job(data_without_preparse_with_job.op_arrow())
                as *mut LazyCompileDispatcher_Job;
        }
        std::ptr::null_mut::<LazyCompileDispatcher_Job>()
    }

    pub unsafe fn ScheduleIdleTaskFromAnyThread(this: *mut Self, p1: *const LockGuard<Mutex>) {
        let this_1 = (*this).taskrunner_.op_arrow();
        if !((**(this_1 as *const *const TaskRunner_vtable)).IdleTasksEnabled)(this_1) {
            return;
        }
        if (*this).idle_task_scheduled_ {
            return;
        }
        (*this).idle_task_scheduled_ = true;
        // TODO(leszeks): Using a full task manager for a single cancellable task is
        // overkill, we could probably do the cancelling ourselves.
        {
            rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, f64>);
            rt::temp!(t_3, unique_ptr_CancelableIdleTask);
            TaskRunner::PostIdleTask(
                (*this).taskrunner_.op_arrow(),
                unique_ptr_IdleTask::new_991d({
                    *t_3.p() = MakeCancelableIdleTask_CancelableTaskManager_ptr((*this).idle_task_manager_.get(), {
                        __Cr_function_703b7::<*const __policy_storage, f64>::__Cr_ctor_Lambda_void_Lambda_647_deda5(
                            t_2.p(),
                            LazyCompileDispatcher_ScheduleIdleTaskFromAnyThread_Lambda { this_: this },
                        );
                        t_2.live()
                    });
                    t_3.live()
                }),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c243b.p() }),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcher_ScheduleIdleTaskFromAnyThread_Lambda {
    pub this_: *mut LazyCompileDispatcher,
}

impl LazyCompileDispatcher_ScheduleIdleTaskFromAnyThread_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, deadline_in_seconds: f64) {
        LazyCompileDispatcher::DoIdleWork((*this).this_, deadline_in_seconds);
    }
}

impl LazyCompileDispatcher {
    pub unsafe fn DoBackgroundWork(this: *mut Self, delegate: *mut JobDelegate) {
        rt::local!(isolate, LocalIsolate);
        LocalIsolate::ctor(
            isolate,
            (*this).isolate_,
            thread_kind::kBackground,
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _isolate = rt::guard(isolate);
        let _unparked_scope = rt::scoped(UnparkedScope::new_LocalIsolate_ptr(isolate));
        rt::local!(handle_scope, LocalHandleScope);
        LocalHandleScope::ctor_LocalIsolate_ptr(handle_scope, isolate);
        let _handle_scope = rt::guard(handle_scope);
        rt::local!(reusable_state, ReusableUnoptimizedCompileState);
        ReusableUnoptimizedCompileState::ctor_LocalIsolate_ptr(reusable_state, isolate);
        let _reusable_state = rt::guard(reusable_state);
        loop {
            // Return immediately on yield, avoiding the second loop.
            if ((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate) {
                return;
            }
            let job: *mut LazyCompileDispatcher_Job;
            {
                let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
                if vector_Job_ptr::empty(&raw const (*this).pending_background_jobs_) {
                    break;
                }
                job = *vector_Job_ptr::back(&raw mut (*this).pending_background_jobs_);
                vector_Job_ptr::__Cr_pop_back_a6347(&raw mut (*this).pending_background_jobs_);
                __Cr_atomic_d82f7::<i32, __atomic_base_i32_0>::op_assign(
                    &raw mut (*job).state,
                    lazy_compile_dispatcher_job_state::kRunning,
                );
            }
            if AtomicValue::<bool>::base_Value_const_7b11a(&raw const (*this).block_for_testing_) {
                AtomicValue::<bool>::SetValue_bool(&raw mut (*this).block_for_testing_, false);
                Semaphore::Wait(&raw mut (*this).semaphore_for_testing_);
            }
            if (*this).trace_compiler_dispatcher_ {
                PrintF(c"LazyCompileDispatcher: doing background work\n".as_ptr(), rt::va!());
            }
            BackgroundCompileTask::Run_LocalIsolate_ptr((*job).task.op_arrow(), isolate, reusable_state);
            {
                let mut lock = LockGuard::<Mutex>::new(&raw mut (*this).mutex_);
                let _lock_2 = rt::guard(&raw mut lock);
                if __atomic_base_i32_0::to_State(&raw const (*job).state.base)
                    == lazy_compile_dispatcher_job_state::kRunning
                {
                    __Cr_atomic_d82f7::<i32, __atomic_base_i32_0>::op_assign(
                        &raw mut (*job).state,
                        lazy_compile_dispatcher_job_state::kReadyToFinalize,
                    );
                    // Schedule an idle task to finalize the compilation on the main thread
                    // if the job has a shared function info registered.
                } else {
                    __Cr_atomic_d82f7::<i32, __atomic_base_i32_0>::op_assign(
                        &raw mut (*job).state,
                        lazy_compile_dispatcher_job_state::kAborted,
                    );
                }
                vector_Job_ptr::__Cr_push_back_T_7444b(&raw mut (*this).finalizable_jobs_, job);
                Self::NotifyRemovedBackgroundJob(this, &raw const lock);
                if (*this).main_thread_blocking_on_job_ == job {
                    (*this).main_thread_blocking_on_job_ = std::ptr::null_mut::<LazyCompileDispatcher_Job>();
                    ConditionVariable::NotifyOne(&raw mut (*this).main_thread_blocking_signal_);
                } else {
                    Self::ScheduleIdleTaskFromAnyThread(this, &raw const lock);
                }
            }
        }
        while !((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate) {
            let job: *mut LazyCompileDispatcher_Job;
            {
                let _lock_3 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
                if vector_Job_ptr::empty(&raw const (*this).jobs_to_dispose_) {
                    break;
                }
                job = *vector_Job_ptr::back(&raw mut (*this).jobs_to_dispose_);
                vector_Job_ptr::__Cr_pop_back_a6347(&raw mut (*this).jobs_to_dispose_);
                if vector_Job_ptr::empty(&raw const (*this).jobs_to_dispose_) {
                    __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_dec_i32_5636d(
                        &raw mut (*this).num_jobs_for_background_.base,
                        0,
                    );
                }
            }
            if !job.is_null() {
                LazyCompileDispatcher_Job::dtor(job);
                rt::operator_delete(job as *mut rt::c_void);
            }
        }
        // Don't touch |this| anymore after this point, as it might have been
        // deleted.
    }

    pub unsafe fn PopSingleFinalizeJob(this: *mut Self) -> *mut LazyCompileDispatcher_Job {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if vector_Job_ptr::empty(&raw const (*this).finalizable_jobs_) {
            return std::ptr::null_mut::<LazyCompileDispatcher_Job>();
        }
        let job = *vector_Job_ptr::back(&raw mut (*this).finalizable_jobs_);
        vector_Job_ptr::__Cr_pop_back_a6347(&raw mut (*this).finalizable_jobs_);
        if __atomic_base_i32_0::to_State(&raw const (*job).state.base)
            == lazy_compile_dispatcher_job_state::kReadyToFinalize
        {
            __Cr_atomic_d82f7::<i32, __atomic_base_i32_0>::op_assign(
                &raw mut (*job).state,
                lazy_compile_dispatcher_job_state::kFinalizingNow,
            );
        } else {
            __Cr_atomic_d82f7::<i32, __atomic_base_i32_0>::op_assign(
                &raw mut (*job).state,
                lazy_compile_dispatcher_job_state::kAbortingNow,
            );
        }
        job
    }

    pub unsafe fn FinalizeSingleJob(this: *mut Self) -> bool {
        let job = Self::PopSingleFinalizeJob(this);
        if job.is_null() {
            return false;
        }
        if (*this).trace_compiler_dispatcher_ {
            PrintF(c"LazyCompileDispatcher: idle finalizing job\n".as_ptr(), rt::va!());
        }
        if __atomic_base_i32_0::to_State(&raw const (*job).state.base)
            == lazy_compile_dispatcher_job_state::kFinalizingNow
        {
            let _scope = rt::scoped(HandleScope::new((*this).isolate_));
            Compiler::FinalizeBackgroundCompileTask((*job).task.get(), (*this).isolate_, Compiler::CLEAR_EXCEPTION);
        }
        __Cr_atomic_d82f7::<i32, __atomic_base_i32_0>::op_assign(
            &raw mut (*job).state,
            lazy_compile_dispatcher_job_state::kFinalized,
        );
        Self::DeleteJob(this, job);
        true
    }

    pub unsafe fn DoIdleWork(this: *mut Self, deadline_in_seconds: f64) {
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            (*this).idle_task_scheduled_ = false;
        }
        if (*this).trace_compiler_dispatcher_ {
            PrintF(
                c"LazyCompileDispatcher: received %0.1lfms of idle time\n".as_ptr(),
                rt::va!(
                    (deadline_in_seconds
                        - ((**((*this).platform_ as *const *const Platform_vtable)).MonotonicallyIncreasingTime)(
                            (*this).platform_
                        ))
                        * TimeConstants::kMillisecondsPerSecond as f64
                ),
            );
        }
        while deadline_in_seconds
            > ((**((*this).platform_ as *const *const Platform_vtable)).MonotonicallyIncreasingTime)((*this).platform_)
        {
            // Find a job which is pending finalization and has a shared function info
            let there_was_a_job = Self::FinalizeSingleJob(this);
            if !there_was_a_job {
                return;
            }
        }
        // We didn't return above so there still might be jobs to finalize.
        {
            let mut lock = LockGuard::<Mutex>::new(&raw mut (*this).mutex_);
            let _lock_2 = rt::guard(&raw mut lock);
            Self::ScheduleIdleTaskFromAnyThread(this, &raw const lock);
        }
    }

    /// DeleteJob without the mutex held.
    pub unsafe fn DeleteJob(this: *mut Self, job: *mut LazyCompileDispatcher_Job) {
        let mut lock = LockGuard::<Mutex>::new(&raw mut (*this).mutex_);
        let _lock = rt::guard(&raw mut lock);
        Self::DeleteJob_MutexGuard_ref(this, job, &raw const lock);
    }

    /// DeleteJob with the mutex already held.
    pub unsafe fn DeleteJob_MutexGuard_ref(
        this: *mut Self,
        job: *mut LazyCompileDispatcher_Job,
        p2: *const LockGuard<Mutex>,
    ) {
        LazyCompileDispatcher_Job::ClearFromUncompiledData(job);
        vector_Job_ptr::__Cr_push_back_T_7444b(&raw mut (*this).jobs_to_dispose_, job);
        if vector_Job_ptr::size(&raw const (*this).jobs_to_dispose_) == 1 {
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*this).num_jobs_for_background_.base,
                0,
            );
        }
    }
}

/// The LazyCompileDispatcher uses a combination of idle tasks and background
/// tasks to parse and compile lazily parsed functions.
///
/// As both parsing and compilation currently requires a preparation and
/// finalization step that happens on the main thread, every task has to be
/// advanced during idle time first. Depending on the properties of the task, it
/// can then be parsed or compiled on either background threads, or during idle
/// time. Last, it has to be finalized during idle time again.
///
/// LazyCompileDispatcher::jobs_ maintains the list of all
/// LazyCompilerDispatcherJobs the LazyCompileDispatcher knows about.
///
/// LazyCompileDispatcher::pending_background_jobs_ contains the set of
/// LazyCompilerDispatcherJobs that can be processed on a background thread.
///
/// LazyCompileDispatcher::running_background_jobs_ contains the set of
/// LazyCompilerDispatcherJobs that are currently being processed on a background
/// thread.
///
/// LazyCompileDispatcher::DoIdleWork tries to advance as many jobs out of jobs_
/// as possible during idle time. If a job can't be advanced, but is suitable for
/// background processing, it fires off background threads.
///
/// LazyCompileDispatcher::DoBackgroundWork advances one of the pending jobs,
/// and then spins of another idle task to potentially do the final step on the
/// main thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcher {
    pub isolate_: *mut Isolate,
    pub worker_thread_runtime_call_stats_: *mut WorkerThreadRuntimeCallStats,
    pub background_compile_timer_: *mut TimedHistogram,
    pub taskrunner_: shared_ptr<TaskRunner, *mut TaskRunner>,
    pub platform_: *mut Platform,
    pub max_stack_size_: usize,
    pub job_handle_: unique_ptr_JobHandle,
    /// Copy of v8_flags.trace_compiler_dispatcher to allow for access from any
    /// thread.
    pub trace_compiler_dispatcher_: bool,
    pub idle_task_manager_: unique_ptr_CancelableTaskManager,
    /// The following members can be accessed from any thread. Methods need to hold
    /// the mutex |mutex_| while accessing them.
    pub mutex_: Mutex,
    /// True if an idle task is scheduled to be run.
    pub idle_task_scheduled_: bool,
    /// The set of jobs that can be run on a background thread.
    pub pending_background_jobs_: vector_Job_ptr,
    /// The set of jobs that can be finalized on the main thread.
    pub finalizable_jobs_: vector_Job_ptr,
    /// The total number of jobs ready to execute on background, both those pending
    /// and those currently running.
    pub num_jobs_for_background_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// A queue of jobs to delete on the background thread(s). Jobs in this queue
    /// are considered dead as far as the rest of the system is concerned, so they
    /// won't be pointed to by any SharedFunctionInfo and won't be in the all_jobs
    /// set above.
    pub jobs_to_dispose_: vector_Job_ptr,
    /// If not nullptr, then the main thread waits for the task processing
    /// this job, and blocks on the ConditionVariable main_thread_blocking_signal_.
    pub main_thread_blocking_on_job_: *mut LazyCompileDispatcher_Job,
    pub main_thread_blocking_signal_: ConditionVariable,
    /// Test support.
    pub block_for_testing_: AtomicValue<bool>,
    pub semaphore_for_testing_: Semaphore,
}

impl rt::Destroy for LazyCompileDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut LazyCompileDispatcher) { LazyCompileDispatcher::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcher_Job {
    /// The task that this Job will run.
    pub task: unique_ptr_BackgroundCompileTask,
    /// The UncompiledData object of the function being compiled by this Job. The
    /// UncompiledData stores a trusted pointer to this Job, which can be used
    /// for a reverse lookup from function to Job. The Job has a reference to the
    /// UncompiledData so that it can clear the Job pointer when the Job is
    /// destroyed.
    pub owning_uncompiled_data: MaybeHandle_0424,
    /// The state is atomic to allow unsynchronized reads from the main thread
    /// and background threads (e.g., in VerifyBackgroundTaskCount).
    /// Transitions that involve moving the job between queues (e.g., adding to
    /// pending_background_jobs_) must still be performed while holding the
    /// dispatcher's mutex_ to ensure the queues and state remain in sync for
    /// consistency checks.
    pub state: __Cr_atomic_d82f7<i32, __atomic_base_i32_0>,
}

pub type LazyCompileDispatcher_Job_State = i32;
pub mod lazy_compile_dispatcher_job_state {
    // Background thread states (Enqueue + DoBackgroundWork)
    // ---

    /// In the pending task queue.
    pub const kPending: i32 = 0;
    /// Currently running on a background thread.
    pub const kRunning: i32 = 1;
    /// ... but we want to drop the result.
    pub const kAbortRequested: i32 = 2;
    /// In the finalizable task queue.
    pub const kReadyToFinalize: i32 = 3;
    pub const kAborted: i32 = 4;
    // Main thread states (FinishNow and FinalizeSingleJob)
    // ---

    /// Popped off the pending task queue.
    pub const kPendingToRunOnForeground: i32 = 5;
    /// Popped off the finalizable task queue.
    pub const kFinalizingNow: i32 = 6;
    /// ... and we want to abort
    pub const kAbortingNow: i32 = 7;
    /// Finished finalizing, ready for deletion.
    pub const kFinalized: i32 = 8;
}

impl LazyCompileDispatcher_Job {
    #[inline]
    pub unsafe fn is_running_on_background(this: *const Self) -> bool {
        let s = __atomic_base_i32_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).state.base,
            memory_order_relaxed,
        );
        s == lazy_compile_dispatcher_job_state::kRunning || s == lazy_compile_dispatcher_job_state::kAbortRequested
    }
}

impl LazyCompileDispatcher {
    #[inline]
    pub unsafe fn NotifyAddedBackgroundJob(this: *mut Self, lock: *const LockGuard<Mutex>) {
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_inc_284ff(&raw mut (*this).num_jobs_for_background_.base);
    }

    #[inline]
    pub unsafe fn NotifyRemovedBackgroundJob(this: *mut Self, lock: *const LockGuard<Mutex>) {
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_dec_c1eef(&raw mut (*this).num_jobs_for_background_.base);
    }
}
