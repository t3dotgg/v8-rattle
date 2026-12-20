// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler-dispatcher/lazy-compile-dispatcher.cc, src/compiler-dispatcher/lazy-compile-dispatcher.h

use crate::imports::stdout;
use crate::include::v8_isolate;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_maybe::Destroy;
use crate::include::v8_platform::{IdleTask, JobDelegate, JobHandle, JobTask, Platform, TaskPriority, TaskRunner};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::remove;
use crate::lib::atomic::{
    AtomicBaseTrue, AtomicJobState, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::functional::{__policy_storage, function};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{allocator, default_delete, make_unique, shared_ptr, unique_ptr};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_11_VALUE, SOURCE_LOCATION_IMPL_352_VALUE, source_location};
use crate::lib::type_traits::CallWithArgs;
use crate::lib::vector::vector;
use crate::src::base::atomic_utils::{AtomicValue, AtomicValueCastHelper};
use crate::src::base::logging::{cmp_ne_impl_usize, unreachable, v8_fatal};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{PreventNonDefaultParameters, Stack};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeConstants;
use crate::src::codegen::compiler::{BackgroundCompileTask, ClearExceptionFlag, Compiler};
use crate::src::common::globals::{HeapObjectReferenceType, ThreadKind};
use crate::src::copies::lib::memory::make_unique_background_compile_task_2;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::{MaybeHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::logging::counters::{Counters, TimedHistogram};
use crate::src::logging::runtime_call_stats::WorkerThreadRuntimeCallStats;
use crate::src::objects::casting::{try_cast_tagged, try_cast_tagged_union};
use crate::src::objects::objects::{
    CastTraitsUncompiledDataWithPreparseData, CastTraitsUncompiledDataWithPreparseDataAndJob,
    CastTraitsUncompiledDataWithoutPreparseData, CastTraitsUncompiledDataWithoutPreparseDataWithJob, WriteBarrierMode,
};
use crate::src::objects::shared_function_info::{
    PreparseData, SharedFunctionInfo, UncompiledData, UncompiledDataWithPreparseData,
    UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseData, UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::objects::tagged_impl::short_print;
use crate::src::objects::union::Union;
use crate::src::parsing::parse_info::ReusableUnoptimizedCompileState;
use crate::src::parsing::scanner::Utf16CharacterStream;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::tasks::cancelable_task::{CancelableIdleTask, CancelableTaskManager};
use crate::src::tasks::task_utils::make_cancelable_idle_task_cancelable_task_manager;
use crate::src::utils::utils::print_f;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::check;

/// The LazyCompileDispatcher uses a combination of idle tasks and background
/// tasks to parse and compile lazily parsed functions.
///
/// As both parsing and compilation currently requires a preparation and
/// finalization step that happens on the main thread, every task has to be
/// advanced during idle time first. Depending on the properties of the task, it
/// can then be parsed or compiled on either background threads, or during idle
/// time. Last, it has to be finalized during idle time again.
///
/// LazyCompileDispatcher::jobs maintains the list of all
/// LazyCompilerDispatcherJobs the LazyCompileDispatcher knows about.
///
/// LazyCompileDispatcher::pending_background_jobs contains the set of
/// LazyCompilerDispatcherJobs that can be processed on a background thread.
///
/// LazyCompileDispatcher::running_background_jobs contains the set of
/// LazyCompilerDispatcherJobs that are currently being processed on a background
/// thread.
///
/// LazyCompileDispatcher::do_idle_work tries to advance as many jobs out of jobs
/// as possible during idle time. If a job can't be advanced, but is suitable for
/// background processing, it fires off background threads.
///
/// LazyCompileDispatcher::do_background_work advances one of the pending jobs,
/// and then spins of another idle task to potentially do the final step on the
/// main thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcher {
    pub isolate: *mut Isolate,
    pub worker_thread_runtime_call_stats: *mut WorkerThreadRuntimeCallStats,
    pub background_compile_timer: *mut TimedHistogram,
    pub taskrunner: shared_ptr<TaskRunner>,
    pub platform: *mut Platform,
    pub max_stack_size: usize,
    pub job_handle: unique_ptr<JobHandle, default_delete<JobHandle>>,
    /// Copy of v8_flags.trace_compiler_dispatcher to allow for access from any
    /// thread.
    pub trace_compiler_dispatcher: bool,
    pub idle_task_manager: unique_ptr<CancelableTaskManager, default_delete<CancelableTaskManager>>,
    /// The following members can be accessed from any thread. Methods need to hold
    /// the mutex |mutex| while accessing them.
    pub mutex: Mutex,
    /// True if an idle task is scheduled to be run.
    pub idle_task_scheduled: bool,
    /// The set of jobs that can be run on a background thread.
    pub pending_background_jobs: vector<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>,
    /// The set of jobs that can be finalized on the main thread.
    pub finalizable_jobs: vector<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>,
    /// The total number of jobs ready to execute on background, both those pending
    /// and those currently running.
    pub num_jobs_for_background: atomic<usize, AtomicBaseTrue<usize>>,
    /// A queue of jobs to delete on the background thread(s). Jobs in this queue
    /// are considered dead as far as the rest of the system is concerned, so they
    /// won't be pointed to by any SharedFunctionInfo and won't be in the all_jobs
    /// set above.
    pub jobs_to_dispose: vector<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>,
    /// If not nullptr, then the main thread waits for the task processing
    /// this job, and blocks on the ConditionVariable main_thread_blocking_signal.
    pub main_thread_blocking_on_job: *mut LazyCompileDispatcherJob,
    pub main_thread_blocking_signal: ConditionVariable,
    /// Test support.
    pub block_for_testing: AtomicValue<bool>,
    pub semaphore_for_testing: Semaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherJob {
    /// The task that this Job will run.
    pub task: unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>,
    /// The UncompiledData object of the function being compiled by this Job. The
    /// UncompiledData stores a trusted pointer to this Job, which can be used
    /// for a reverse lookup from function to Job. The Job has a reference to the
    /// UncompiledData so that it can clear the Job pointer when the Job is
    /// destroyed.
    pub owning_uncompiled_data:
        MaybeHandle<Union<UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob>>,
    /// The state is atomic to allow unsynchronized reads from the main thread
    /// and background threads (e.g., in VerifyBackgroundTaskCount).
    /// Transitions that involve moving the job between queues (e.g., adding to
    /// pending_background_jobs) must still be performed while holding the
    /// dispatcher's mutex to ensure the queues and state remain in sync for
    /// consistency checks.
    pub state: AtomicJobState,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JobState {
    // Background thread states (Enqueue + do_background_work)
    // ---
    /// In the pending task queue.
    Pending,
    /// Currently running on a background thread.
    Running,
    /// ... but we want to drop the result.
    AbortRequested,
    /// In the finalizable task queue.
    ReadyToFinalize,
    Aborted,
    // Main thread states (finish_now and finalize_single_job)
    // ---
    /// Popped off the pending task queue.
    PendingToRunOnForeground,
    /// Popped off the finalizable task queue.
    FinalizingNow,
    /// ... and we want to abort
    AbortingNow,
    /// Finished finalizing, ready for deletion.
    Finalized,
}

impl LazyCompileDispatcherJob {
    #[inline]
    pub unsafe fn is_running_on_background(this: *const Self) -> bool {
        let s = __atomic_base::<JobState, __cxx_atomic_base_impl<JobState>>::load(
            &raw const (*this).state.base,
            MEMORY_ORDER_RELAXED,
        );
        matches!(s, JobState::Running | JobState::AbortRequested)
    }
}

impl LazyCompileDispatcher {
    #[inline]
    pub unsafe fn notify_added_background_job(this: *mut Self, lock: *const MutexGuard) {
        AtomicBaseTrue::<usize>::inc(&raw mut (*this).num_jobs_for_background.base);
    }

    #[inline]
    pub unsafe fn notify_removed_background_job(this: *mut Self, lock: *const MutexGuard) {
        AtomicBaseTrue::<usize>::dec(&raw mut (*this).num_jobs_for_background.base);
    }
}

impl rt::Destroy for LazyCompileDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut LazyCompileDispatcher) { LazyCompileDispatcher::destroy(this) }
}

/// The maximum amount of time we should allow a single function's finish_now to
/// spend opportunistically finalizing other finalizable jobs.
pub const MAX_OPPORTUNISTIC_FINALIZE_TIME_MS: i32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherJobTask {
    pub base: JobTask,
    pub lazy_compile_dispatcher: *mut LazyCompileDispatcher,
}

impl LazyCompileDispatcherJobTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const LazyCompileDispatcherJobTaskVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JobTask::destroy(this as *mut JobTask); }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(LazyCompileDispatcherJobTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl LazyCompileDispatcherJobTask {
    #[inline]
    pub unsafe fn new(lazy_compile_dispatcher: *mut LazyCompileDispatcher) -> Self {
        let mut this = Self { base: JobTask::new(), lazy_compile_dispatcher };
        this.base.vptr = rt::table!(LAZY_COMPILE_DISPATCHER_JOB_TASK_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        LazyCompileDispatcher::do_background_work((*this).lazy_compile_dispatcher, delegate);
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        let n = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*(*this).lazy_compile_dispatcher).num_jobs_for_background.base.base,
            MEMORY_ORDER_RELAXED,
        );
        if V8_FLAGS.lazy_compile_dispatcher_max_threads.to_u32() == 0 {
            return n;
        }
        n.min(V8_FLAGS.lazy_compile_dispatcher_max_threads.to_u32() as usize)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherJobTaskVtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherJobTask),
    pub delete: unsafe fn(*mut LazyCompileDispatcherJobTask),
    pub run: unsafe fn(*mut LazyCompileDispatcherJobTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const LazyCompileDispatcherJobTask, usize) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static LAZY_COMPILE_DISPATCHER_JOB_TASK_VTABLE: rt::Const<(rt::VTable<LazyCompileDispatcherJobTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LazyCompileDispatcherJobTaskVtable {
            destroy: LazyCompileDispatcherJobTask::destroy,
            delete: |p0| unsafe {
                LazyCompileDispatcherJobTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: LazyCompileDispatcherJobTask::run,
            get_max_concurrency: LazyCompileDispatcherJobTask::get_max_concurrency,
        },
    },));

impl LazyCompileDispatcherJob {
    pub unsafe fn construct(
        this: *mut Self,
        mut task_arg: unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>,
        isolate: *mut LocalIsolate,
        shared_info: DirectHandle<SharedFunctionInfo>,
    ) {
        let _task_arg = rt::guard(&raw mut task_arg);
        (*this).task =
            unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::new_move(&raw mut task_arg);
        (*this).owning_uncompiled_data =
            MaybeHandle::<Union<UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob>>::new();
        (*this).state = AtomicJobState::from_d(JobState::Pending);
        // If the SharedFunctionInfo's UncompiledData has a job slot, then write
        // into it. Otherwise, allocate a new UncompiledData with a job slot, and
        // then write into that. Since we have two optional slots (preparse data and
        // job), this gets a little messy.
        let job_address = this as usize;
        let uncompiled_data = SharedFunctionInfo::uncompiled_data(
            shared_info.arrow().arrow().arrow(),
            IsolateForSandbox::new::<LocalIsolate>(isolate),
        );
        let mut data_with_job = <Tagged<UncompiledDataWithPreparseDataAndJob>>::new();
        if try_cast_tagged::<
            UncompiledData,
            TaggedHeapObject,
            Tagged<UncompiledDataWithPreparseDataAndJob>,
            UncompiledDataWithPreparseDataAndJob,
            CastTraitsUncompiledDataWithPreparseDataAndJob,
            (),
        >(uncompiled_data, &raw mut data_with_job)
        {
            UncompiledDataWithPreparseDataAndJob::set_job(data_with_job.arrow(), job_address);
            (*this).owning_uncompiled_data = MaybeHandle::<
                Union<UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob>,
            >::from_handle::<UncompiledDataWithPreparseDataAndJob>(
                BackgroundCompileTask::new_persistent_handle::<UncompiledDataWithPreparseDataAndJob>(
                    (*this).task.arrow(),
                    data_with_job,
                ),
            );
        } else {
            let mut data_without_preparse_with_job = <Tagged<UncompiledDataWithoutPreparseDataWithJob>>::new();
            if try_cast_tagged::<
                UncompiledData,
                TaggedHeapObject,
                Tagged<UncompiledDataWithoutPreparseDataWithJob>,
                UncompiledDataWithoutPreparseDataWithJob,
                CastTraitsUncompiledDataWithoutPreparseDataWithJob,
                (),
            >(uncompiled_data, &raw mut data_without_preparse_with_job)
            {
                UncompiledDataWithoutPreparseDataWithJob::set_job(data_without_preparse_with_job.arrow(), job_address);
                (*this).owning_uncompiled_data = MaybeHandle::<
                    Union<UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob>,
                >::from_handle::<UncompiledDataWithoutPreparseDataWithJob>(
                    BackgroundCompileTask::new_persistent_handle::<UncompiledDataWithoutPreparseDataWithJob>(
                        (*this).task.arrow(),
                        data_without_preparse_with_job,
                    ),
                );
            } else {
                let mut data_with_preparse = <Tagged<UncompiledDataWithPreparseData>>::new();
                if try_cast_tagged::<
                    UncompiledData,
                    TaggedHeapObject,
                    Tagged<UncompiledDataWithPreparseData>,
                    UncompiledDataWithPreparseData,
                    CastTraitsUncompiledDataWithPreparseData,
                    (),
                >(uncompiled_data, &raw mut data_with_preparse)
                {
                    let inferred_name = Handle::<String>::with_object_local_isolate(
                        UncompiledData::inferred_name(data_with_preparse.arrow() as *const UncompiledData),
                        isolate,
                    );
                    let preparse_data = Handle::<PreparseData>::with_object_local_isolate(
                        UncompiledDataWithPreparseData::preparse_data(data_with_preparse.arrow()),
                        isolate,
                    );
                    let new_uncompiled_data =
                        FactoryBase::<LocalFactory>::new_uncompiled_data_with_preparse_data_and_job::<LocalIsolate>(
                            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                            DirectHandle::<String>::from_handle(inferred_name),
                            UncompiledData::start_position(data_with_preparse.arrow() as *const UncompiledData),
                            UncompiledData::end_position(data_with_preparse.arrow() as *const UncompiledData),
                            DirectHandle::<PreparseData>::from_handle(preparse_data),
                        );
                    UncompiledDataWithPreparseDataAndJob::set_job(
                        new_uncompiled_data.arrow().arrow().arrow(),
                        job_address,
                    );
                    SharedFunctionInfo::set_uncompiled_data(
                        shared_info.arrow().arrow().arrow(),
                        <Tagged<UncompiledData>>::from_tagged::<UncompiledDataWithPreparseDataAndJob>(
                            new_uncompiled_data.deref(),
                        ),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    (*this).owning_uncompiled_data = MaybeHandle::<
                        Union<UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob>,
                    >::from_handle::<UncompiledDataWithPreparseDataAndJob>(
                        BackgroundCompileTask::new_persistent_handle::<UncompiledDataWithPreparseDataAndJob>(
                            (*this).task.arrow(),
                            new_uncompiled_data.deref(),
                        ),
                    );
                } else {
                    let mut data_without_preparse = <Tagged<UncompiledDataWithoutPreparseData>>::new();
                    if try_cast_tagged::<
                        UncompiledData,
                        TaggedHeapObject,
                        Tagged<UncompiledDataWithoutPreparseData>,
                        UncompiledDataWithoutPreparseData,
                        CastTraitsUncompiledDataWithoutPreparseData,
                        (),
                    >(uncompiled_data, &raw mut data_without_preparse)
                    {
                        let inferred_name = Handle::<String>::with_object_local_isolate(
                            UncompiledData::inferred_name(data_without_preparse.arrow() as *const UncompiledData),
                            isolate,
                        );
                        let new_uncompiled_data =
                            FactoryBase::<LocalFactory>::new_uncompiled_data_without_preparse_data_with_job::<
                                LocalIsolate,
                            >(
                                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                                DirectHandle::<String>::from_handle(inferred_name),
                                UncompiledData::start_position(data_without_preparse.arrow() as *const UncompiledData),
                                UncompiledData::end_position(data_without_preparse.arrow() as *const UncompiledData),
                            );
                        UncompiledDataWithoutPreparseDataWithJob::set_job(
                            new_uncompiled_data.arrow().arrow().arrow(),
                            job_address,
                        );
                        SharedFunctionInfo::set_uncompiled_data(
                            shared_info.arrow().arrow().arrow(),
                            <Tagged<UncompiledData>>::from_tagged::<UncompiledDataWithoutPreparseDataWithJob>(
                                new_uncompiled_data.deref(),
                            ),
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                        (*this).owning_uncompiled_data = MaybeHandle::<
                            Union<UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob>,
                        >::from_handle::<UncompiledDataWithoutPreparseDataWithJob>(
                            BackgroundCompileTask::new_persistent_handle::<UncompiledDataWithoutPreparseDataWithJob>(
                                (*this).task.arrow(),
                                new_uncompiled_data.deref(),
                            ),
                        );
                    } else {
                        unreachable!();
                    }
                }
            }
        }
    }

    pub unsafe fn clear_from_uncompiled_data(this: *mut Self) {
        let mut data = Handle::<Union<UncompiledDataWithoutPreparseDataWithJob, UncompiledDataWithPreparseData>>::new();
        if !(*this)
            .owning_uncompiled_data
            .to_handle_2::<Union<UncompiledDataWithoutPreparseDataWithJob, UncompiledDataWithPreparseData>>(
                &raw mut data,
            )
        {
            return;
        }
        let mut data_with_job = <Tagged<UncompiledDataWithPreparseDataAndJob>>::new();
        if try_cast_tagged_union::<
            Union<UncompiledDataWithoutPreparseDataWithJob, UncompiledDataWithPreparseData>,
            TaggedHeapObject,
            Tagged<UncompiledDataWithPreparseDataAndJob>,
            UncompiledDataWithPreparseDataAndJob,
            CastTraitsUncompiledDataWithPreparseDataAndJob,
            (),
        >(data.deref_3(), &raw mut data_with_job)
        {
            UncompiledDataWithPreparseDataAndJob::set_job(data_with_job.arrow(), NULL_ADDRESS);
        } else {
            let mut data_without_preparse_with_job = <Tagged<UncompiledDataWithoutPreparseDataWithJob>>::new();
            if try_cast_tagged_union::<
                Union<UncompiledDataWithoutPreparseDataWithJob, UncompiledDataWithPreparseData>,
                TaggedHeapObject,
                Tagged<UncompiledDataWithoutPreparseDataWithJob>,
                UncompiledDataWithoutPreparseDataWithJob,
                CastTraitsUncompiledDataWithoutPreparseDataWithJob,
                (),
            >(data.deref_3(), &raw mut data_without_preparse_with_job)
            {
                UncompiledDataWithoutPreparseDataWithJob::set_job(data_without_preparse_with_job.arrow(), NULL_ADDRESS);
            } else {
                unreachable!();
            }
        }
        (*this).owning_uncompiled_data = MaybeHandle::<
            Union<UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob>,
        >::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
    }

    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::destroy_2::<()>(
            &raw mut (*this).task,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl LazyCompileDispatcher {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, platform: *mut Platform, max_stack_size: usize) {
        (*this).isolate = isolate;
        (*this).worker_thread_runtime_call_stats =
            Counters::worker_thread_runtime_call_stats(Isolate::counters(isolate));
        (*this).background_compile_timer = Counters::compile_function_on_background(Isolate::counters(isolate));
        (*this).taskrunner = Platform::get_foreground_task_runner(platform, isolate as *mut v8_isolate::Isolate);
        (*this).platform = platform;
        (*this).max_stack_size = max_stack_size;
        (*this).job_handle = unique_ptr::<JobHandle, default_delete<JobHandle>>::new();
        (*this).trace_compiler_dispatcher = V8_FLAGS.trace_compiler_dispatcher.to_bool();
        let p = rt::operator_new(size_of::<CancelableTaskManager>()) as *mut CancelableTaskManager;
        CancelableTaskManager::construct(p);
        (*this).idle_task_manager =
            unique_ptr::<CancelableTaskManager, default_delete<CancelableTaskManager>>::with_p(p);
        Mutex::construct(&raw mut (*this).mutex);
        (*this).idle_task_scheduled = false;
        (*this).pending_background_jobs =
            vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::new();
        (*this).finalizable_jobs =
            vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::new();
        (*this).num_jobs_for_background = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
        (*this).jobs_to_dispose =
            vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::new();
        (*this).main_thread_blocking_on_job = std::ptr::null_mut::<LazyCompileDispatcherJob>();
        ConditionVariable::construct(&raw mut (*this).main_thread_blocking_signal);
        (*this).block_for_testing = AtomicValue::<bool>::new::<AtomicValueCastHelper<bool>>(false);
        Semaphore::construct(&raw mut (*this).semaphore_for_testing, 0);
        unique_ptr::<JobHandle, default_delete<JobHandle>>::assign_move::<(), (), ()>(
            &raw mut (*this).job_handle,
            &mut rt::scoped(Platform::post_job(
                (*this).platform,
                TaskPriority::UserVisible,
                unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<
                    unique_ptr<LazyCompileDispatcherJobTask, default_delete<LazyCompileDispatcherJobTask>>,
                    LazyCompileDispatcherJobTask,
                >(
                    &mut rt::scoped(make_unique::<
                        LazyCompileDispatcherJobTask,
                        unique_ptr<LazyCompileDispatcherJobTask, default_delete<LazyCompileDispatcherJobTask>>,
                    >(LazyCompileDispatcherJobTask::new(this)))
                    .0,
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_352_VALUE.p() }),
            ))
            .0,
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        // abort_all must be called before LazyCompileDispatcher is destroyed.
        check!(!JobHandle::is_valid((*this).job_handle.arrow()), c"!job_handle_->IsValid()");
        Semaphore::destroy(&raw mut (*this).semaphore_for_testing);
        ConditionVariable::destroy(&raw mut (*this).main_thread_blocking_signal);
        vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::destroy(
            &raw mut (*this).jobs_to_dispose,
        );
        vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::destroy(
            &raw mut (*this).finalizable_jobs,
        );
        vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::destroy(
            &raw mut (*this).pending_background_jobs,
        );
        Mutex::destroy(&raw mut (*this).mutex);
        unique_ptr::<CancelableTaskManager, default_delete<CancelableTaskManager>>::destroy_2::<()>(
            &raw mut (*this).idle_task_manager,
        );
        unique_ptr::<JobHandle, default_delete<JobHandle>>::destroy::<(), (), ()>(&raw mut (*this).job_handle);
        <shared_ptr<TaskRunner>>::destroy(&raw mut (*this).taskrunner);
    }
}

rt::forward!(LazyCompileDispatcher as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl LazyCompileDispatcher {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn enqueue(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        shared_info: Handle<SharedFunctionInfo>,
        mut character_stream: unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    ) {
        let _character_stream = rt::guard(&raw mut character_stream);
        let job = rt::operator_new(size_of::<LazyCompileDispatcherJob>()) as *mut LazyCompileDispatcherJob;
        LazyCompileDispatcherJob::construct(
            job,
            make_unique_background_compile_task_2(
                (*this).isolate,
                shared_info,
                &raw mut character_stream,
                &raw mut (*this).worker_thread_runtime_call_stats,
                &raw mut (*this).background_compile_timer,
                &mut ((*this).max_stack_size as i32),
            ),
            isolate,
            DirectHandle::<SharedFunctionInfo>::from_handle(shared_info),
        );
        // Post a background worker task to perform the compilation on the worker
        // thread.
        {
            rt::scoped!(MutexGuard, lock = MutexGuard::new(&raw mut (*this).mutex));
            if (*this).trace_compiler_dispatcher {
                print_f(c"LazyCompileDispatcher: enqueued job for ".as_ptr(), rt::va!());
                short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(shared_info.deref().base.base, *stdout.p());
                print_f(c"\n".as_ptr(), rt::va!());
            }
            vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::push_back_copy(
                &raw mut (*this).pending_background_jobs,
                job,
            );
            Self::notify_added_background_job(this, &raw const lock);
        }
        // This is not in notify_added_background_job to avoid being inside the mutex.
        JobHandle::notify_concurrency_increase((*this).job_handle.arrow());
    }

    /// Returns true if there is a pending job registered for the given function.
    pub unsafe fn is_enqueued(this: *const Self, shared: DirectHandle<SharedFunctionInfo>) -> bool {
        if !SharedFunctionInfo::has_uncompiled_data(
            shared.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>((*this).isolate),
        ) {
            return false;
        }
        let job: *mut LazyCompileDispatcherJob = std::ptr::null_mut::<LazyCompileDispatcherJob>();
        let data = SharedFunctionInfo::uncompiled_data(
            shared.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>((*this).isolate),
        );
        let mut data_with_job = <Tagged<UncompiledDataWithPreparseDataAndJob>>::new();
        if try_cast_tagged::<
            UncompiledData,
            TaggedHeapObject,
            Tagged<UncompiledDataWithPreparseDataAndJob>,
            UncompiledDataWithPreparseDataAndJob,
            CastTraitsUncompiledDataWithPreparseDataAndJob,
            (),
        >(data, &raw mut data_with_job)
        {
            return !(UncompiledDataWithPreparseDataAndJob::job(data_with_job.arrow())
                as *mut LazyCompileDispatcherJob)
                .is_null();
        }
        let mut data_without_preparse_with_job = <Tagged<UncompiledDataWithoutPreparseDataWithJob>>::new();
        if try_cast_tagged::<
            UncompiledData,
            TaggedHeapObject,
            Tagged<UncompiledDataWithoutPreparseDataWithJob>,
            UncompiledDataWithoutPreparseDataWithJob,
            CastTraitsUncompiledDataWithoutPreparseDataWithJob,
            (),
        >(data, &raw mut data_without_preparse_with_job)
        {
            return !(UncompiledDataWithoutPreparseDataWithJob::job(data_without_preparse_with_job.arrow())
                as *mut LazyCompileDispatcherJob)
                .is_null();
        }
        !job.is_null()
    }

    pub unsafe fn wait_for_job_if_running_on_background(
        this: *mut Self,
        job: *mut LazyCompileDispatcherJob,
        lock: *const MutexGuard,
    ) {
        if !LazyCompileDispatcherJob::is_running_on_background(job) {
            if matches!(
                __atomic_base::<JobState, __cxx_atomic_base_impl<JobState>>::to_job_state(&raw const (*job).state.base),
                JobState::Pending
            ) {
                // TODO(leszeks): Remove from pending jobs without walking the whole
                // vector.
                vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::erase_wrap_iter(
                    &raw mut (*this).pending_background_jobs,
                    __wrap_iter::<*const *mut LazyCompileDispatcherJob>::from_ptr(remove::<LazyCompileDispatcherJob>(
                        vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::begin_mut(
                            &raw mut (*this).pending_background_jobs,
                        ),
                        vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::end_mut(
                            &raw mut (*this).pending_background_jobs,
                        ),
                        &raw const job,
                    )),
                    __wrap_iter::<*const *mut LazyCompileDispatcherJob>::from_ptr(vector::<
                        *mut LazyCompileDispatcherJob,
                        allocator<*mut LazyCompileDispatcherJob>,
                    >::end_mut(
                        &raw mut (*this).pending_background_jobs,
                    )),
                );
                AtomicJobState::assign(&raw mut (*job).state, JobState::PendingToRunOnForeground);
                Self::notify_removed_background_job(this, lock);
            } else {
                // TODO(leszeks): Remove from finalizable jobs without walking the whole
                // vector.
                vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::erase_wrap_iter(
                    &raw mut (*this).finalizable_jobs,
                    __wrap_iter::<*const *mut LazyCompileDispatcherJob>::from_ptr(remove::<LazyCompileDispatcherJob>(
                        vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::begin_mut(
                            &raw mut (*this).finalizable_jobs,
                        ),
                        vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::end_mut(
                            &raw mut (*this).finalizable_jobs,
                        ),
                        &raw const job,
                    )),
                    __wrap_iter::<*const *mut LazyCompileDispatcherJob>::from_ptr(vector::<
                        *mut LazyCompileDispatcherJob,
                        allocator<*mut LazyCompileDispatcherJob>,
                    >::end_mut(
                        &raw mut (*this).finalizable_jobs
                    )),
                );
                AtomicJobState::assign(&raw mut (*job).state, JobState::FinalizingNow);
            }
            return;
        }
        (*this).main_thread_blocking_on_job = job;
        while !(*this).main_thread_blocking_on_job.is_null() {
            ConditionVariable::wait(&raw mut (*this).main_thread_blocking_signal, &raw mut (*this).mutex);
        }
        // TODO(leszeks): Remove from finalizable jobs without walking the whole
        // vector.
        vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::erase_wrap_iter(
            &raw mut (*this).finalizable_jobs,
            __wrap_iter::<*const *mut LazyCompileDispatcherJob>::from_ptr(remove::<LazyCompileDispatcherJob>(
                vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::begin_mut(
                    &raw mut (*this).finalizable_jobs,
                ),
                vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::end_mut(
                    &raw mut (*this).finalizable_jobs,
                ),
                &raw const job,
            )),
            __wrap_iter::<*const *mut LazyCompileDispatcherJob>::from_ptr(vector::<
                *mut LazyCompileDispatcherJob,
                allocator<*mut LazyCompileDispatcherJob>,
            >::end_mut(
                &raw mut (*this).finalizable_jobs
            )),
        );
        AtomicJobState::assign(&raw mut (*job).state, JobState::FinalizingNow);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Blocks until the given function is compiled (and does so as fast as
    /// possible). Returns true if the compile job was successful.
    pub unsafe fn finish_now(this: *mut Self, function: DirectHandle<SharedFunctionInfo>) -> bool {
        if (*this).trace_compiler_dispatcher {
            print_f(c"LazyCompileDispatcher: finishing ".as_ptr(), rt::va!());
            short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(function.deref().base.base, *stdout.p());
            print_f(c" now\n".as_ptr(), rt::va!());
        }
        let job: *mut LazyCompileDispatcherJob;
        {
            rt::scoped!(MutexGuard, lock = MutexGuard::new(&raw mut (*this).mutex));
            job = Self::get_job_for(this, function, &raw const lock);
            Self::wait_for_job_if_running_on_background(this, job, &raw const lock);
        }
        if matches!(
            __atomic_base::<JobState, __cxx_atomic_base_impl<JobState>>::to_job_state(&raw const (*job).state.base),
            JobState::PendingToRunOnForeground
        ) {
            BackgroundCompileTask::run_on_main_thread((*job).task.arrow(), (*this).isolate);
            AtomicJobState::assign(&raw mut (*job).state, JobState::FinalizingNow);
        }
        let success = Compiler::finalize_background_compile_task(
            (*job).task.get(),
            (*this).isolate,
            ClearExceptionFlag::KEEP_EXCEPTION,
        );
        AtomicJobState::assign(&raw mut (*job).state, JobState::Finalized);
        Self::delete_job(this, job);
        // Opportunistically finalize all other jobs for a maximum time of
        // MAX_OPPORTUNISTIC_FINALIZE_TIME_MS.
        let deadline_in_seconds = Platform::monotonically_increasing_time((*this).platform)
            + MAX_OPPORTUNISTIC_FINALIZE_TIME_MS as f64 / 1000.0;
        while deadline_in_seconds > Platform::monotonically_increasing_time((*this).platform) {
            if !Self::finalize_single_job(this) {
                break;
            }
        }
        success
    }

    /// Aborts compilation job for the given function.
    pub unsafe fn abort_job(this: *mut Self, shared_info: DirectHandle<SharedFunctionInfo>) {
        if (*this).trace_compiler_dispatcher {
            print_f(c"LazyCompileDispatcher: aborting job for ".as_ptr(), rt::va!());
            short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(shared_info.deref().base.base, *stdout.p());
            print_f(c"\n".as_ptr(), rt::va!());
        }
        rt::scoped!(MutexGuard, lock = MutexGuard::new(&raw mut (*this).mutex));
        let job = Self::get_job_for(this, shared_info, &raw const lock);
        if LazyCompileDispatcherJob::is_running_on_background(job) {
            // Job is currently running on the background thread, wait until it's done
            // and remove job then.
            AtomicJobState::assign(&raw mut (*job).state, JobState::AbortRequested);
        } else {
            if matches!(
                __atomic_base::<JobState, __cxx_atomic_base_impl<JobState>>::to_job_state(&raw const (*job).state.base),
                JobState::Pending
            ) {
                vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::erase_wrap_iter(
                    &raw mut (*this).pending_background_jobs,
                    __wrap_iter::<*const *mut LazyCompileDispatcherJob>::from_ptr(remove::<LazyCompileDispatcherJob>(
                        vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::begin_mut(
                            &raw mut (*this).pending_background_jobs,
                        ),
                        vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::end_mut(
                            &raw mut (*this).pending_background_jobs,
                        ),
                        &raw const job,
                    )),
                    __wrap_iter::<*const *mut LazyCompileDispatcherJob>::from_ptr(vector::<
                        *mut LazyCompileDispatcherJob,
                        allocator<*mut LazyCompileDispatcherJob>,
                    >::end_mut(
                        &raw mut (*this).pending_background_jobs,
                    )),
                );
                AtomicJobState::assign(&raw mut (*job).state, JobState::AbortingNow);
                Self::notify_removed_background_job(this, &raw const lock);
            } else if matches!(
                __atomic_base::<JobState, __cxx_atomic_base_impl<JobState>>::to_job_state(&raw const (*job).state.base),
                JobState::ReadyToFinalize
            ) {
                vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::erase_wrap_iter(
                    &raw mut (*this).finalizable_jobs,
                    __wrap_iter::<*const *mut LazyCompileDispatcherJob>::from_ptr(remove::<LazyCompileDispatcherJob>(
                        vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::begin_mut(
                            &raw mut (*this).finalizable_jobs,
                        ),
                        vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::end_mut(
                            &raw mut (*this).finalizable_jobs,
                        ),
                        &raw const job,
                    )),
                    __wrap_iter::<*const *mut LazyCompileDispatcherJob>::from_ptr(vector::<
                        *mut LazyCompileDispatcherJob,
                        allocator<*mut LazyCompileDispatcherJob>,
                    >::end_mut(
                        &raw mut (*this).finalizable_jobs
                    )),
                );
                AtomicJobState::assign(&raw mut (*job).state, JobState::AbortingNow);
            } else {
                unreachable!();
            }
            AtomicJobState::assign(&raw mut (*job).state, JobState::Finalized);
            Self::delete_job_with_mutex_guard(this, job, &raw const lock);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Aborts all jobs, blocking until all jobs are aborted.
    pub unsafe fn abort_all(this: *mut Self) {
        CancelableTaskManager::try_abort_all((*this).idle_task_manager.arrow());
        JobHandle::cancel((*this).job_handle.arrow());
        {
            rt::scoped!(MutexGuard, lock = MutexGuard::new(&raw mut (*this).mutex));
            for job in rt::values(
                vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::begin_mut(
                    &raw mut (*this).pending_background_jobs,
                )
                .__i,
                vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::end_mut(
                    &raw mut (*this).pending_background_jobs,
                )
                .__i,
            ) {
                AtomicJobState::assign(&raw mut (*job).state, JobState::Finalized);
                Self::delete_job_with_mutex_guard(this, job, &raw const lock);
            }
            vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::clear(
                &raw mut (*this).pending_background_jobs,
            );
            for job in rt::values(
                vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::begin_mut(
                    &raw mut (*this).finalizable_jobs,
                )
                .__i,
                vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::end_mut(
                    &raw mut (*this).finalizable_jobs,
                )
                .__i,
            ) {
                AtomicJobState::assign(&raw mut (*job).state, JobState::Finalized);
                Self::delete_job_with_mutex_guard(this, job, &raw const lock);
            }
            vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::clear(
                &raw mut (*this).finalizable_jobs,
            );
            for job in rt::values(
                vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::begin_mut(
                    &raw mut (*this).jobs_to_dispose,
                )
                .__i,
                vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::end_mut(
                    &raw mut (*this).jobs_to_dispose,
                )
                .__i,
            ) {
                if !job.is_null() {
                    LazyCompileDispatcherJob::destroy(job);
                    rt::operator_delete(job as *mut rt::c_void);
                }
            }
            vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::clear(
                &raw mut (*this).jobs_to_dispose,
            );
            atomic::<usize, AtomicBaseTrue<usize>>::assign(&raw mut (*this).num_jobs_for_background, 0);
        }
        CancelableTaskManager::cancel_and_wait((*this).idle_task_manager.arrow());
    }

    pub unsafe fn get_job_for(
        this: *const Self,
        shared: DirectHandle<SharedFunctionInfo>,
        p2: *const MutexGuard,
    ) -> *mut LazyCompileDispatcherJob {
        if !SharedFunctionInfo::has_uncompiled_data(
            shared.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>((*this).isolate),
        ) {
            return std::ptr::null_mut::<LazyCompileDispatcherJob>();
        }
        let data = SharedFunctionInfo::uncompiled_data(
            shared.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>((*this).isolate),
        );
        let mut data_with_job = <Tagged<UncompiledDataWithPreparseDataAndJob>>::new();
        if try_cast_tagged::<
            UncompiledData,
            TaggedHeapObject,
            Tagged<UncompiledDataWithPreparseDataAndJob>,
            UncompiledDataWithPreparseDataAndJob,
            CastTraitsUncompiledDataWithPreparseDataAndJob,
            (),
        >(data, &raw mut data_with_job)
        {
            let job_address = UncompiledDataWithPreparseDataAndJob::job(data_with_job.arrow());
            let _cmp = cmp_ne_impl_usize(job_address, NULL_ADDRESS);
            rt::check!(_cmp, v8_fatal, c"job_address != kNullAddress");
            return job_address as *mut LazyCompileDispatcherJob;
        }
        let mut data_without_preparse_with_job = <Tagged<UncompiledDataWithoutPreparseDataWithJob>>::new();
        if try_cast_tagged::<
            UncompiledData,
            TaggedHeapObject,
            Tagged<UncompiledDataWithoutPreparseDataWithJob>,
            UncompiledDataWithoutPreparseDataWithJob,
            CastTraitsUncompiledDataWithoutPreparseDataWithJob,
            (),
        >(data, &raw mut data_without_preparse_with_job)
        {
            let job_address = UncompiledDataWithoutPreparseDataWithJob::job(data_without_preparse_with_job.arrow());
            let _cmp = cmp_ne_impl_usize(job_address, NULL_ADDRESS);
            rt::check!(_cmp, v8_fatal, c"job_address != kNullAddress");
            return UncompiledDataWithoutPreparseDataWithJob::job(data_without_preparse_with_job.arrow())
                as *mut LazyCompileDispatcherJob;
        }
        std::ptr::null_mut::<LazyCompileDispatcherJob>()
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn schedule_idle_task_from_any_thread(this: *mut Self, p1: *const MutexGuard) {
        if !TaskRunner::idle_tasks_enabled((*this).taskrunner.arrow()) {
            return;
        }
        if (*this).idle_task_scheduled {
            return;
        }
        (*this).idle_task_scheduled = true;
        // TODO(leszeks): Using a full task manager for a single cancellable task is
        // overkill, we could probably do the cancelling ourselves.
        {
            rt::temp!(t, function<*const __policy_storage, f64>);
            rt::temp!(t_2, unique_ptr<CancelableIdleTask, default_delete<CancelableIdleTask>>);
            TaskRunner::post_idle_task(
                (*this).taskrunner.arrow(),
                unique_ptr::<IdleTask, default_delete<IdleTask>>::from_unique_ptr_cancelable_idle_task({
                    *t_2.p() = make_cancelable_idle_task_cancelable_task_manager((*this).idle_task_manager.get(), {
                        function::<*const __policy_storage, f64>::construct::<ScheduleIdleTaskFromAnyThreadClosure>(
                            t.p(),
                            ScheduleIdleTaskFromAnyThreadClosure { this_: this },
                        );
                        t.live()
                    });
                    t_2.live()
                }),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_11_VALUE.p() }),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleIdleTaskFromAnyThreadClosure {
    pub this_: *mut LazyCompileDispatcher,
}

impl ScheduleIdleTaskFromAnyThreadClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, deadline_in_seconds: f64) {
        LazyCompileDispatcher::do_idle_work((*this).this_, deadline_in_seconds);
    }
}

rt::forward!(ScheduleIdleTaskFromAnyThreadClosure as CallWithArgs<f64, ()>: call(this: *const Self, deadline_in_seconds: f64) = Self::call);

impl LazyCompileDispatcher {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn do_background_work(this: *mut Self, delegate: *mut JobDelegate) {
        rt::object!(
            isolate = LocalIsolate::construct(
                (*this).isolate,
                ThreadKind::Background,
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::new(isolate));
        rt::object!(handle_scope = LocalHandleScope::construct(isolate));
        rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct_from_local_isolate(isolate));
        loop {
            // Return immediately on yield, avoiding the second loop.
            if JobDelegate::should_yield(delegate) {
                return;
            }
            let job: *mut LazyCompileDispatcherJob;
            {
                let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
                if vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::empty(
                    &raw const (*this).pending_background_jobs,
                ) {
                    break;
                }
                job = *vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::back_mut(
                    &raw mut (*this).pending_background_jobs,
                );
                vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::pop_back(
                    &raw mut (*this).pending_background_jobs,
                );
                AtomicJobState::assign(&raw mut (*job).state, JobState::Running);
            }
            if AtomicValue::<bool>::value_2(&raw const (*this).block_for_testing) {
                AtomicValue::<bool>::set_value::<AtomicValueCastHelper<bool>>(
                    &raw mut (*this).block_for_testing,
                    false,
                );
                Semaphore::wait(&raw mut (*this).semaphore_for_testing);
            }
            if (*this).trace_compiler_dispatcher {
                print_f(c"LazyCompileDispatcher: doing background work\n".as_ptr(), rt::va!());
            }
            BackgroundCompileTask::run_with_isolate((*job).task.arrow(), isolate, reusable_state);
            {
                rt::scoped!(MutexGuard, lock = MutexGuard::new(&raw mut (*this).mutex));
                if matches!(
                    __atomic_base::<JobState, __cxx_atomic_base_impl<JobState>>::to_job_state(
                        &raw const (*job).state.base
                    ),
                    JobState::Running
                ) {
                    AtomicJobState::assign(&raw mut (*job).state, JobState::ReadyToFinalize);
                    // Schedule an idle task to finalize the compilation on the main thread
                    // if the job has a shared function info registered.
                } else {
                    AtomicJobState::assign(&raw mut (*job).state, JobState::Aborted);
                }
                vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::push_back_copy(
                    &raw mut (*this).finalizable_jobs,
                    job,
                );
                Self::notify_removed_background_job(this, &raw const lock);
                if (*this).main_thread_blocking_on_job == job {
                    (*this).main_thread_blocking_on_job = std::ptr::null_mut::<LazyCompileDispatcherJob>();
                    ConditionVariable::notify_one(&raw mut (*this).main_thread_blocking_signal);
                } else {
                    Self::schedule_idle_task_from_any_thread(this, &raw const lock);
                }
            }
        }
        while !JobDelegate::should_yield(delegate) {
            let job: *mut LazyCompileDispatcherJob;
            {
                let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
                if vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::empty(
                    &raw const (*this).jobs_to_dispose,
                ) {
                    break;
                }
                job = *vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::back_mut(
                    &raw mut (*this).jobs_to_dispose,
                );
                vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::pop_back(
                    &raw mut (*this).jobs_to_dispose,
                );
                if vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::empty(
                    &raw const (*this).jobs_to_dispose,
                ) {
                    AtomicBaseTrue::<usize>::post_dec(&raw mut (*this).num_jobs_for_background.base, 0);
                }
            }
            if !job.is_null() {
                LazyCompileDispatcherJob::destroy(job);
                rt::operator_delete(job as *mut rt::c_void);
            }
        }
        // Don't touch |this| anymore after this point, as it might have been
        // deleted.
    }

    pub unsafe fn pop_single_finalize_job(this: *mut Self) -> *mut LazyCompileDispatcherJob {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::empty(
            &raw const (*this).finalizable_jobs,
        ) {
            return std::ptr::null_mut::<LazyCompileDispatcherJob>();
        }
        let job = *vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::back_mut(
            &raw mut (*this).finalizable_jobs,
        );
        vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::pop_back(
            &raw mut (*this).finalizable_jobs,
        );
        if matches!(
            __atomic_base::<JobState, __cxx_atomic_base_impl<JobState>>::to_job_state(&raw const (*job).state.base),
            JobState::ReadyToFinalize
        ) {
            AtomicJobState::assign(&raw mut (*job).state, JobState::FinalizingNow);
        } else {
            AtomicJobState::assign(&raw mut (*job).state, JobState::AbortingNow);
        }
        job
    }

    pub unsafe fn finalize_single_job(this: *mut Self) -> bool {
        let job = Self::pop_single_finalize_job(this);
        if job.is_null() {
            return false;
        }
        if (*this).trace_compiler_dispatcher {
            print_f(c"LazyCompileDispatcher: idle finalizing job\n".as_ptr(), rt::va!());
        }
        if matches!(
            __atomic_base::<JobState, __cxx_atomic_base_impl<JobState>>::to_job_state(&raw const (*job).state.base),
            JobState::FinalizingNow
        ) {
            let _scope = rt::scoped(HandleScope::new((*this).isolate));
            Compiler::finalize_background_compile_task(
                (*job).task.get(),
                (*this).isolate,
                ClearExceptionFlag::CLEAR_EXCEPTION,
            );
        }
        AtomicJobState::assign(&raw mut (*job).state, JobState::Finalized);
        Self::delete_job(this, job);
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn do_idle_work(this: *mut Self, deadline_in_seconds: f64) {
        {
            let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            (*this).idle_task_scheduled = false;
        }
        if (*this).trace_compiler_dispatcher {
            print_f(
                c"LazyCompileDispatcher: received %0.1lfms of idle time\n".as_ptr(),
                rt::va!(
                    (deadline_in_seconds - Platform::monotonically_increasing_time((*this).platform))
                        * TimeConstants::MILLISECONDS_PER_SECOND as f64
                ),
            );
        }
        while deadline_in_seconds > Platform::monotonically_increasing_time((*this).platform) {
            // Find a job which is pending finalization and has a shared function info
            let there_was_a_job = Self::finalize_single_job(this);
            if !there_was_a_job {
                return;
            }
        }
        // We didn't return above so there still might be jobs to finalize.
        {
            rt::scoped!(MutexGuard, lock = MutexGuard::new(&raw mut (*this).mutex));
            Self::schedule_idle_task_from_any_thread(this, &raw const lock);
        }
    }

    /// delete_job without the mutex held.
    pub unsafe fn delete_job(this: *mut Self, job: *mut LazyCompileDispatcherJob) {
        rt::scoped!(MutexGuard, lock = MutexGuard::new(&raw mut (*this).mutex));
        Self::delete_job_with_mutex_guard(this, job, &raw const lock);
    }

    /// delete_job with the mutex already held.
    pub unsafe fn delete_job_with_mutex_guard(
        this: *mut Self,
        job: *mut LazyCompileDispatcherJob,
        p2: *const MutexGuard,
    ) {
        LazyCompileDispatcherJob::clear_from_uncompiled_data(job);
        vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::push_back_copy(
            &raw mut (*this).jobs_to_dispose,
            job,
        );
        if vector::<*mut LazyCompileDispatcherJob, allocator<*mut LazyCompileDispatcherJob>>::size(
            &raw const (*this).jobs_to_dispose,
        ) == 1
        {
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*this).num_jobs_for_background.base, 0);
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/compiler_dispatcher/lazy_compile_dispatcher.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
