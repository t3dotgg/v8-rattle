// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler-dispatcher/lazy-compile-dispatcher.cc, src/compiler-dispatcher/lazy-compile-dispatcher.h

use crate::imports::stdout;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_platform::{IdleTask, JobDelegate, JobHandle, JobTask, Platform, TaskPriority, TaskRunner};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::remove;
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicJobState, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::functional::{__policy_storage, function};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{allocator, default_delete, make_unique, shared_ptr, unique_ptr};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_123_VALUE, SOURCE_LOCATION_IMPL_164_VALUE, source_location};
use crate::lib::vector::vector;
use crate::src::base::atomic_utils::{AtomicValue, AtomicValueCastHelper};
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{PreventNonDefaultParameters, Stack, default_current_frame_address};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeConstants;
use crate::src::codegen::compiler::{BackgroundCompileTask, ClearExceptionFlag, Compiler};
use crate::src::common::globals::ThreadKind;
use crate::src::copies::lib::memory::make_unique_with_args_background_compile_task;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::{MaybeHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::logging::counters::TimedHistogram;
use crate::src::logging::runtime_call_stats::WorkerThreadRuntimeCallStats;
use crate::src::objects::casting::{try_cast_tagged, try_cast_tagged_union};
use crate::src::objects::objects::{
    CastTraitsUncompiledDataWithPreparseData, CastTraitsUncompiledDataWithPreparseDataAndJob,
    CastTraitsUncompiledDataWithoutPreparseData, CastTraitsUncompiledDataWithoutPreparseDataWithJob, WriteBarrierMode,
};
use crate::src::objects::shared_function_info::{
    SharedFunctionInfo, UncompiledDataWithPreparseData, UncompiledDataWithPreparseDataAndJob,
    UncompiledDataWithoutPreparseData, UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::tagged::Tagged;
use crate::src::objects::tagged_impl::short_print;
use crate::src::objects::union::Union;
use crate::src::parsing::parse_info::ReusableUnoptimizedCompileState;
use crate::src::parsing::scanner::Utf16CharacterStream;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::tasks::cancelable_task::CancelableTaskManager;
use crate::src::tasks::task_utils::make_cancelable_idle_task_cancelable_task_manager;
use crate::src::utils::utils::printf;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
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
    pub isolate: Ptr<Isolate>,
    pub worker_thread_runtime_call_stats: Ptr<WorkerThreadRuntimeCallStats>,
    pub background_compile_timer: Ptr<TimedHistogram>,
    pub taskrunner: shared_ptr<TaskRunner>,
    pub platform: Ptr<Platform>,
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
    pub pending_background_jobs: vector<Ptr<LazyCompileDispatcherJob>, allocator<Ptr<LazyCompileDispatcherJob>>>,
    /// The set of jobs that can be finalized on the main thread.
    pub finalizable_jobs: vector<Ptr<LazyCompileDispatcherJob>, allocator<Ptr<LazyCompileDispatcherJob>>>,
    /// The total number of jobs ready to execute on background, both those pending
    /// and those currently running.
    pub num_jobs_for_background: atomic<usize, __atomic_base<usize>>,
    /// A queue of jobs to delete on the background thread(s). Jobs in this queue
    /// are considered dead as far as the rest of the system is concerned, so they
    /// won't be pointed to by any SharedFunctionInfo and won't be in the all_jobs
    /// set above.
    pub jobs_to_dispose: vector<Ptr<LazyCompileDispatcherJob>, allocator<Ptr<LazyCompileDispatcherJob>>>,
    /// If not nullptr, then the main thread waits for the task processing
    /// this job, and blocks on the ConditionVariable main_thread_blocking_signal.
    pub main_thread_blocking_on_job: Ptr<LazyCompileDispatcherJob>,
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
    pub unsafe fn is_running_on_background(&self) -> bool {
        let s = AtomicBaseFalse::<JobState, __cxx_atomic_base_impl<JobState>>::load(&self.state, MEMORY_ORDER_RELAXED);
        matches!(s, JobState::Running | JobState::AbortRequested)
    }
}

impl LazyCompileDispatcher {
    #[inline]
    pub unsafe fn notify_added_background_job(&self, lock: Ptr<MutexGuard>) { self.num_jobs_for_background.inc(); }

    #[inline]
    pub unsafe fn notify_removed_background_job(&self, lock: Ptr<MutexGuard>) { self.num_jobs_for_background.dec(); }
}

impl rt::Destroy for LazyCompileDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut LazyCompileDispatcher) { LazyCompileDispatcher::destroy(&*this) }
}

/// The maximum amount of time we should allow a single function's finish_now to
/// spend opportunistically finalizing other finalizable jobs.
pub const MAX_OPPORTUNISTIC_FINALIZE_TIME_MS: i32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherJobTask {
    pub base: JobTask,
    pub lazy_compile_dispatcher: Ptr<LazyCompileDispatcher>,
}

rt::derives!(LazyCompileDispatcherJobTask, base: JobTask);

impl LazyCompileDispatcherJobTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<LazyCompileDispatcherJobTaskVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { JobTask::destroy(self); }

    #[inline]
    pub unsafe fn new(lazy_compile_dispatcher: Ptr<LazyCompileDispatcher>) -> Self {
        let mut this = Self { base: JobTask::new(), lazy_compile_dispatcher };
        this.vptr = Ptr::new(rt::table!(LAZY_COMPILE_DISPATCHER_JOB_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) { self.lazy_compile_dispatcher.do_background_work(delegate); }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        let n = self.lazy_compile_dispatcher.num_jobs_for_background.load(MEMORY_ORDER_RELAXED);
        if V8_FLAGS.lazy_compile_dispatcher_max_threads.to_value() == 0 {
            return n;
        }
        n.min(V8_FLAGS.lazy_compile_dispatcher_max_threads.to_value() as usize)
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
        type_info: ptr::null(),
        slots: LazyCompileDispatcherJobTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
            get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
        },
    },));

impl LazyCompileDispatcherJob {
    pub unsafe fn construct(
        &self,
        mut task_arg: unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>>,
        isolate: Ptr<LocalIsolate>,
        shared_info: DirectHandle<SharedFunctionInfo>,
    ) {
        let _task_arg = rt::guard(task_arg.p());
        self.m().task = unique_ptr::new_move(task_arg.p());
        self.m().owning_uncompiled_data =
            MaybeHandle::<Union<UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob>>::new();
        self.m().state = AtomicJobState::from_value(JobState::Pending);
        // If the SharedFunctionInfo's UncompiledData has a job slot, then write
        // into it. Otherwise, allocate a new UncompiledData with a job slot, and
        // then write into that. Since we have two optional slots (preparse data and
        // job), this gets a little messy.
        let job_address = self.p().raw() as usize;
        let uncompiled_data = shared_info.uncompiled_data(IsolateForSandbox::from_local_isolate(isolate));
        let mut data_with_job = <Tagged<UncompiledDataWithPreparseDataAndJob>>::new();
        if try_cast_tagged::<
            UncompiledDataWithPreparseDataAndJob,
            _,
            _,
            _,
            CastTraitsUncompiledDataWithPreparseDataAndJob,
            _,
        >(uncompiled_data, data_with_job.p())
        {
            data_with_job.set_job(job_address);
            self.m().owning_uncompiled_data = MaybeHandle::<
                Union<UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob>,
            >::from_handle(self.task.new_persistent_handle(data_with_job));
        } else {
            let mut data_without_preparse_with_job = <Tagged<UncompiledDataWithoutPreparseDataWithJob>>::new();
            if try_cast_tagged::<
                UncompiledDataWithoutPreparseDataWithJob,
                _,
                _,
                _,
                CastTraitsUncompiledDataWithoutPreparseDataWithJob,
                _,
            >(uncompiled_data, data_without_preparse_with_job.p())
            {
                data_without_preparse_with_job.set_job(job_address);
                self.m().owning_uncompiled_data = MaybeHandle::<
                    Union<UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob>,
                >::from_handle(
                    self.task.new_persistent_handle(data_without_preparse_with_job)
                );
            } else {
                let mut data_with_preparse = <Tagged<UncompiledDataWithPreparseData>>::new();
                if try_cast_tagged::<UncompiledDataWithPreparseData, _, _, _, CastTraitsUncompiledDataWithPreparseData, _>(
                    uncompiled_data,
                    data_with_preparse.p(),
                ) {
                    let inferred_name =
                        Handle_2::with_object_local_isolate(data_with_preparse.inferred_name(), isolate);
                    let preparse_data =
                        Handle_2::with_object_local_isolate(data_with_preparse.preparse_data(), isolate);
                    let new_uncompiled_data =
                        isolate.factory().new_uncompiled_data_with_preparse_data_and_job::<LocalIsolate>(
                            DirectHandle::from_handle(inferred_name),
                            data_with_preparse.start_position(),
                            data_with_preparse.end_position(),
                            DirectHandle::from_handle(preparse_data),
                        );
                    new_uncompiled_data.set_job(job_address);
                    shared_info.set_uncompiled_data(
                        Tagged::from_tagged(new_uncompiled_data.deref()),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    self.m().owning_uncompiled_data = MaybeHandle::<
                        Union<UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob>,
                    >::from_handle(
                        self.task.new_persistent_handle(new_uncompiled_data.deref())
                    );
                } else {
                    let mut data_without_preparse = <Tagged<UncompiledDataWithoutPreparseData>>::new();
                    if try_cast_tagged::<
                        UncompiledDataWithoutPreparseData,
                        _,
                        _,
                        _,
                        CastTraitsUncompiledDataWithoutPreparseData,
                        _,
                    >(uncompiled_data, data_without_preparse.p())
                    {
                        let inferred_name =
                            Handle_2::with_object_local_isolate(data_without_preparse.inferred_name(), isolate);
                        let new_uncompiled_data =
                            isolate.factory().new_uncompiled_data_without_preparse_data_with_job::<LocalIsolate>(
                                DirectHandle::from_handle(inferred_name),
                                data_without_preparse.start_position(),
                                data_without_preparse.end_position(),
                            );
                        new_uncompiled_data.set_job(job_address);
                        shared_info.set_uncompiled_data(
                            Tagged::from_tagged(new_uncompiled_data.deref()),
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                        self.m().owning_uncompiled_data = MaybeHandle::<
                            Union<UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob>,
                        >::from_handle(
                            self.task.new_persistent_handle(new_uncompiled_data.deref()),
                        );
                    } else {
                        unreachable!();
                    }
                }
            }
        }
        rt::dcheck!(!self.owning_uncompiled_data.base.is_null());
    }

    pub unsafe fn clear_from_uncompiled_data(&self) {
        let mut data = Handle::<Union<UncompiledDataWithoutPreparseDataWithJob, UncompiledDataWithPreparseData>>::new();
        if !self.owning_uncompiled_data.to_handle_3::<_, Handle<
            Union<UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob>,
        >>(data.p())
        {
            return;
        }
        let mut data_with_job = <Tagged<UncompiledDataWithPreparseDataAndJob>>::new();
        if try_cast_tagged_union::<
            UncompiledDataWithPreparseDataAndJob,
            _,
            _,
            _,
            CastTraitsUncompiledDataWithPreparseDataAndJob,
            _,
        >(data.deref_2(), data_with_job.p())
        {
            data_with_job.set_job(NULL_ADDRESS);
        } else {
            let mut data_without_preparse_with_job = <Tagged<UncompiledDataWithoutPreparseDataWithJob>>::new();
            if try_cast_tagged_union::<
                UncompiledDataWithoutPreparseDataWithJob,
                _,
                _,
                _,
                CastTraitsUncompiledDataWithoutPreparseDataWithJob,
                _,
            >(data.deref_2(), data_without_preparse_with_job.p())
            {
                data_without_preparse_with_job.set_job(NULL_ADDRESS);
            } else {
                unreachable!();
            }
        }
        self.m().owning_uncompiled_data = MaybeHandle::<
            Union<UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseDataWithJob>,
        >::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
    }

    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.owning_uncompiled_data.base.is_null());
        self.task.destroy::<(), (), (), ()>();
    }
}

impl LazyCompileDispatcher {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, platform: Ptr<Platform>, max_stack_size: usize) {
        self.m().isolate = isolate;
        self.m().worker_thread_runtime_call_stats = isolate.counters().worker_thread_runtime_call_stats();
        self.m().background_compile_timer = isolate.counters().compile_function_on_background();
        self.m().taskrunner = platform.get_foreground_task_runner(isolate.cast());
        self.m().platform = platform;
        self.m().max_stack_size = max_stack_size;
        self.m().job_handle = unique_ptr::<JobHandle, default_delete<JobHandle>>::new();
        self.m().trace_compiler_dispatcher = V8_FLAGS.trace_compiler_dispatcher.to_value();
        let p = rt::operator_new(size_of::<CancelableTaskManager>()).cast::<CancelableTaskManager>();
        p.construct();
        self.m().idle_task_manager =
            unique_ptr::<CancelableTaskManager, default_delete<CancelableTaskManager>>::with_ptr(p);
        self.mutex.construct();
        self.m().idle_task_scheduled = false;
        self.m().pending_background_jobs =
            vector::<Ptr<LazyCompileDispatcherJob>, allocator<Ptr<LazyCompileDispatcherJob>>>::new();
        self.m().finalizable_jobs =
            vector::<Ptr<LazyCompileDispatcherJob>, allocator<Ptr<LazyCompileDispatcherJob>>>::new();
        self.m().num_jobs_for_background = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().jobs_to_dispose =
            vector::<Ptr<LazyCompileDispatcherJob>, allocator<Ptr<LazyCompileDispatcherJob>>>::new();
        self.m().main_thread_blocking_on_job = Ptr::null();
        self.main_thread_blocking_signal.construct();
        self.m().block_for_testing = AtomicValue::new::<AtomicValueCastHelper<bool>>(false);
        self.semaphore_for_testing.construct(0);
        self.job_handle.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(
                self.platform.post_job(
                    TaskPriority::UserVisible,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(Ptr::to(
                        &mut rt::scoped(make_unique::<
                            _,
                            unique_ptr<LazyCompileDispatcherJobTask, default_delete<LazyCompileDispatcherJobTask>>,
                        >(LazyCompileDispatcherJobTask::new(self.p())))
                        .0,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_123_VALUE.p() }),
                ),
            )
            .0,
        ));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(&self) {
        // abort_all must be called before LazyCompileDispatcher is destroyed.
        check!(!self.job_handle.is_valid(), c"!job_handle_->IsValid()");
        self.semaphore_for_testing.destroy();
        self.main_thread_blocking_signal.destroy();
        self.jobs_to_dispose.destroy();
        self.finalizable_jobs.destroy();
        self.pending_background_jobs.destroy();
        self.mutex.destroy();
        self.idle_task_manager.destroy::<(), (), (), ()>();
        self.job_handle.destroy::<(), (), (), ()>();
        self.taskrunner.destroy();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn enqueue(
        &self,
        isolate: Ptr<LocalIsolate>,
        shared_info: Handle_2<SharedFunctionInfo>,
        mut character_stream: unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    ) {
        let _character_stream = rt::guard(character_stream.p());
        let job = rt::operator_new(size_of::<LazyCompileDispatcherJob>()).cast::<LazyCompileDispatcherJob>();
        job.construct(
            make_unique_with_args_background_compile_task(
                self.isolate,
                shared_info,
                character_stream.p(),
                self.worker_thread_runtime_call_stats.p(),
                self.background_compile_timer.p(),
                Ptr::to(&mut (self.max_stack_size as i32)),
            ),
            isolate,
            DirectHandle::from_handle(shared_info),
        );
        // Post a background worker task to perform the compilation on the worker
        // thread.
        {
            rt::scoped!(MutexGuard, lock = MutexGuard::new(self.mutex.p()));
            if self.trace_compiler_dispatcher {
                printf(c"LazyCompileDispatcher: enqueued job for ".p(), rt::va!());
                short_print(shared_info.deref().base.base, *stdout.p());
                printf(c"\n".p(), rt::va!());
            }
            self.pending_background_jobs.push_back_copy(job);
            self.notify_added_background_job(lock.p());
        }
        // This is not in notify_added_background_job to avoid being inside the mutex.
        self.job_handle.notify_concurrency_increase();
    }

    /// Returns true if there is a pending job registered for the given function.
    pub unsafe fn is_enqueued(&self, shared: DirectHandle<SharedFunctionInfo>) -> bool {
        if !shared.has_uncompiled_data(IsolateForSandbox::from_isolate(self.isolate)) {
            return false;
        }
        let job: Ptr<LazyCompileDispatcherJob> = Ptr::null();
        let data = shared.uncompiled_data(IsolateForSandbox::from_isolate(self.isolate));
        let mut data_with_job = <Tagged<UncompiledDataWithPreparseDataAndJob>>::new();
        if try_cast_tagged::<
            UncompiledDataWithPreparseDataAndJob,
            _,
            _,
            _,
            CastTraitsUncompiledDataWithPreparseDataAndJob,
            _,
        >(data, data_with_job.p())
        {
            return !Ptr::new(data_with_job.job() as *mut LazyCompileDispatcherJob).is_null();
        }
        let mut data_without_preparse_with_job = <Tagged<UncompiledDataWithoutPreparseDataWithJob>>::new();
        if try_cast_tagged::<
            UncompiledDataWithoutPreparseDataWithJob,
            _,
            _,
            _,
            CastTraitsUncompiledDataWithoutPreparseDataWithJob,
            _,
        >(data, data_without_preparse_with_job.p())
        {
            return !Ptr::new(data_without_preparse_with_job.job() as *mut LazyCompileDispatcherJob).is_null();
        }
        !job.is_null()
    }

    pub unsafe fn wait_for_job_if_running_on_background(
        &self,
        job: Ptr<LazyCompileDispatcherJob>,
        lock: Ptr<MutexGuard>,
    ) {
        if !job.is_running_on_background() {
            if matches!(
                AtomicBaseFalse::<JobState, __cxx_atomic_base_impl<JobState>>::to_value(&job.state),
                JobState::Pending
            ) {
                // DCHECK_EQ(std::count(pending_background_jobs.begin(), pending_background_jobs.end(), job), 1);
                // TODO(leszeks): Remove from pending jobs without walking the whole
                // vector.
                self.pending_background_jobs.erase_wrap_iter(
                    __wrap_iter::from_ptr(remove(
                        self.pending_background_jobs.begin_mut(),
                        self.pending_background_jobs.end_mut(),
                        job.p(),
                    )),
                    __wrap_iter::from_ptr(self.pending_background_jobs.end_mut()),
                );
                job.state.assign(JobState::PendingToRunOnForeground);
                self.notify_removed_background_job(lock);
            } else {
                // DCHECK_EQ(job->state, Job::State::ReadyToFinalize);
                // DCHECK_EQ(std::count(finalizable_jobs.begin(), finalizable_jobs.end(), job), 1);
                // TODO(leszeks): Remove from finalizable jobs without walking the whole
                // vector.
                self.finalizable_jobs.erase_wrap_iter(
                    __wrap_iter::from_ptr(remove(
                        self.finalizable_jobs.begin_mut(),
                        self.finalizable_jobs.end_mut(),
                        job.p(),
                    )),
                    __wrap_iter::from_ptr(self.finalizable_jobs.end_mut()),
                );
                job.state.assign(JobState::FinalizingNow);
            }
            return;
        }
        rt::dcheck!(self.main_thread_blocking_on_job.is_null());
        self.m().main_thread_blocking_on_job = job;
        while !self.main_thread_blocking_on_job.is_null() {
            self.main_thread_blocking_signal.wait(self.mutex.p());
        }
        // DCHECK_EQ(job->state, Job::State::ReadyToFinalize);
        // DCHECK_EQ(std::count(finalizable_jobs.begin(), finalizable_jobs.end(), job), 1);
        // TODO(leszeks): Remove from finalizable jobs without walking the whole
        // vector.
        self.finalizable_jobs.erase_wrap_iter(
            __wrap_iter::from_ptr(remove(self.finalizable_jobs.begin_mut(), self.finalizable_jobs.end_mut(), job.p())),
            __wrap_iter::from_ptr(self.finalizable_jobs.end_mut()),
        );
        job.state.assign(JobState::FinalizingNow);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Blocks until the given function is compiled (and does so as fast as
    /// possible). Returns true if the compile job was successful.
    pub unsafe fn finish_now(&self, function: DirectHandle<SharedFunctionInfo>) -> bool {
        if self.trace_compiler_dispatcher {
            printf(c"LazyCompileDispatcher: finishing ".p(), rt::va!());
            short_print(function.deref().base.base, *stdout.p());
            printf(c" now\n".p(), rt::va!());
        }
        let job: Ptr<LazyCompileDispatcherJob>;
        {
            rt::scoped!(MutexGuard, lock = MutexGuard::new(self.mutex.p()));
            job = self.get_job_for(function, lock.p());
            self.wait_for_job_if_running_on_background(job, lock.p());
        }
        if matches!(
            AtomicBaseFalse::<JobState, __cxx_atomic_base_impl<JobState>>::to_value(&job.state),
            JobState::PendingToRunOnForeground
        ) {
            job.task.run_on_main_thread(self.isolate);
            job.state.assign(JobState::FinalizingNow);
        }
        let success = Compiler::finalize_background_compile_task(
            job.task.get(),
            self.isolate,
            ClearExceptionFlag::KEEP_EXCEPTION,
        );
        job.state.assign(JobState::Finalized);
        rt::dcheck!(success != self.isolate.has_exception());
        self.delete_job(job);
        // Opportunistically finalize all other jobs for a maximum time of
        // MAX_OPPORTUNISTIC_FINALIZE_TIME_MS.
        let deadline_in_seconds =
            self.platform.monotonically_increasing_time() + MAX_OPPORTUNISTIC_FINALIZE_TIME_MS as f64 / 1000.0;
        while deadline_in_seconds > self.platform.monotonically_increasing_time() {
            if !self.finalize_single_job() {
                break;
            }
        }
        success
    }

    /// Aborts compilation job for the given function.
    pub unsafe fn abort_job(&self, shared_info: DirectHandle<SharedFunctionInfo>) {
        if self.trace_compiler_dispatcher {
            printf(c"LazyCompileDispatcher: aborting job for ".p(), rt::va!());
            short_print(shared_info.deref().base.base, *stdout.p());
            printf(c"\n".p(), rt::va!());
        }
        rt::scoped!(MutexGuard, lock = MutexGuard::new(self.mutex.p()));
        let job = self.get_job_for(shared_info, lock.p());
        if job.is_running_on_background() {
            // Job is currently running on the background thread, wait until it's done
            // and remove job then.
            job.state.assign(JobState::AbortRequested);
        } else {
            if matches!(
                AtomicBaseFalse::<JobState, __cxx_atomic_base_impl<JobState>>::to_value(&job.state),
                JobState::Pending
            ) {
                // DCHECK_EQ(std::count(pending_background_jobs.begin(), pending_background_jobs.end(), job), 1);
                self.pending_background_jobs.erase_wrap_iter(
                    __wrap_iter::from_ptr(remove(
                        self.pending_background_jobs.begin_mut(),
                        self.pending_background_jobs.end_mut(),
                        job.p(),
                    )),
                    __wrap_iter::from_ptr(self.pending_background_jobs.end_mut()),
                );
                job.state.assign(JobState::AbortingNow);
                self.notify_removed_background_job(lock.p());
            } else if matches!(
                AtomicBaseFalse::<JobState, __cxx_atomic_base_impl<JobState>>::to_value(&job.state),
                JobState::ReadyToFinalize
            ) {
                // DCHECK_EQ(std::count(finalizable_jobs.begin(), finalizable_jobs.end(), job), 1);
                self.finalizable_jobs.erase_wrap_iter(
                    __wrap_iter::from_ptr(remove(
                        self.finalizable_jobs.begin_mut(),
                        self.finalizable_jobs.end_mut(),
                        job.p(),
                    )),
                    __wrap_iter::from_ptr(self.finalizable_jobs.end_mut()),
                );
                job.state.assign(JobState::AbortingNow);
            } else {
                unreachable!();
            }
            job.state.assign(JobState::Finalized);
            self.delete_job_with_mutex_guard(job, lock.p());
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Aborts all jobs, blocking until all jobs are aborted.
    pub unsafe fn abort_all(&self) {
        self.idle_task_manager.try_abort_all();
        self.job_handle.cancel();
        {
            rt::scoped!(MutexGuard, lock = MutexGuard::new(self.mutex.p()));
            for job in
                rt::values(self.pending_background_jobs.begin_mut().__i, self.pending_background_jobs.end_mut().__i)
            {
                job.state.assign(JobState::Finalized);
                self.delete_job_with_mutex_guard(job, lock.p());
            }
            self.pending_background_jobs.clear();
            for job in rt::values(self.finalizable_jobs.begin_mut().__i, self.finalizable_jobs.end_mut().__i) {
                job.state.assign(JobState::Finalized);
                self.delete_job_with_mutex_guard(job, lock.p());
            }
            self.finalizable_jobs.clear();
            for job in rt::values(self.jobs_to_dispose.begin_mut().__i, self.jobs_to_dispose.end_mut().__i) {
                if !job.is_null() {
                    job.destroy();
                    rt::operator_delete(job.cast::<rt::c_void>());
                }
            }
            self.jobs_to_dispose.clear();
            // DCHECK_EQ(all_jobs.size(), 0);
            self.num_jobs_for_background.assign(0);
        }
        self.idle_task_manager.cancel_and_wait();
    }

    pub unsafe fn get_job_for(
        &self,
        shared: DirectHandle<SharedFunctionInfo>,
        p2: Ptr<MutexGuard>,
    ) -> Ptr<LazyCompileDispatcherJob> {
        if !shared.has_uncompiled_data(IsolateForSandbox::from_isolate(self.isolate)) {
            return Ptr::null();
        }
        let data = shared.uncompiled_data(IsolateForSandbox::from_isolate(self.isolate));
        let mut data_with_job = <Tagged<UncompiledDataWithPreparseDataAndJob>>::new();
        if try_cast_tagged::<
            UncompiledDataWithPreparseDataAndJob,
            _,
            _,
            _,
            CastTraitsUncompiledDataWithPreparseDataAndJob,
            _,
        >(data, data_with_job.p())
        {
            let job_address = data_with_job.job();
            let _cmp = job_address != NULL_ADDRESS;
            rt::check!(_cmp, v8_fatal, c"job_address != kNullAddress");
            return Ptr::new(job_address as *mut LazyCompileDispatcherJob);
        }
        let mut data_without_preparse_with_job = <Tagged<UncompiledDataWithoutPreparseDataWithJob>>::new();
        if try_cast_tagged::<
            UncompiledDataWithoutPreparseDataWithJob,
            _,
            _,
            _,
            CastTraitsUncompiledDataWithoutPreparseDataWithJob,
            _,
        >(data, data_without_preparse_with_job.p())
        {
            let job_address = data_without_preparse_with_job.job();
            let _cmp = job_address != NULL_ADDRESS;
            rt::check!(_cmp, v8_fatal, c"job_address != kNullAddress");
            return Ptr::new(data_without_preparse_with_job.job() as *mut LazyCompileDispatcherJob);
        }
        Ptr::null()
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn schedule_idle_task_from_any_thread(&self, p1: Ptr<MutexGuard>) {
        if !self.taskrunner.idle_tasks_enabled() {
            return;
        }
        if self.idle_task_scheduled {
            return;
        }
        self.m().idle_task_scheduled = true;
        // TODO(leszeks): Using a full task manager for a single cancellable task is
        // overkill, we could probably do the cancelling ourselves.
        self.taskrunner.post_idle_task(
            unique_ptr::<IdleTask, default_delete<IdleTask>>::from_unique_ptr_cancelable_idle_task(Ptr::to(
                &mut rt::scoped(make_cancelable_idle_task_cancelable_task_manager(
                    self.idle_task_manager.get(),
                    Ptr::to(
                        &mut rt::scoped::<function<*const __policy_storage, f64>>(rt::function!(
                            move |deadline_in_seconds: f64| {
                                self.do_idle_work(deadline_in_seconds);
                            }
                        ))
                        .0,
                    ),
                ))
                .0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_164_VALUE.p() }),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn do_background_work(&self, delegate: Ptr<JobDelegate>) {
        rt::object!(
            isolate = LocalIsolate::construct(
                self.isolate,
                ThreadKind::Background,
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::new(isolate));
        rt::object!(handle_scope = LocalHandleScope::construct(isolate));
        rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct_from_local_isolate(isolate));
        loop {
            // Return immediately on yield, avoiding the second loop.
            if delegate.should_yield() {
                return;
            }
            let job: Ptr<LazyCompileDispatcherJob>;
            {
                let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
                if self.pending_background_jobs.empty() {
                    break;
                }
                job = *self.pending_background_jobs.back_mut();
                self.pending_background_jobs.pop_back();
                // DCHECK_EQ(job->state, Job::State::Pending);
                job.state.assign(JobState::Running);
            }
            if self.block_for_testing.value_2() {
                self.block_for_testing.set_value::<AtomicValueCastHelper<bool>>(false);
                self.semaphore_for_testing.wait();
            }
            if self.trace_compiler_dispatcher {
                printf(c"LazyCompileDispatcher: doing background work\n".p(), rt::va!());
            }
            job.task.run_with_isolate(isolate, reusable_state);
            rt::scoped!(MutexGuard, lock = MutexGuard::new(self.mutex.p()));
            if matches!(
                AtomicBaseFalse::<JobState, __cxx_atomic_base_impl<JobState>>::to_value(&job.state),
                JobState::Running
            ) {
                job.state.assign(JobState::ReadyToFinalize);
                // Schedule an idle task to finalize the compilation on the main thread
                // if the job has a shared function info registered.
            } else {
                // DCHECK_EQ(job->state, Job::State::AbortRequested);
                job.state.assign(JobState::Aborted);
            }
            self.finalizable_jobs.push_back_copy(job);
            self.notify_removed_background_job(lock.p());
            if self.main_thread_blocking_on_job == job {
                self.m().main_thread_blocking_on_job = Ptr::null();
                self.main_thread_blocking_signal.notify_one();
            } else {
                self.schedule_idle_task_from_any_thread(lock.p());
            }
        }
        while !delegate.should_yield() {
            let job: Ptr<LazyCompileDispatcherJob>;
            {
                let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
                if self.jobs_to_dispose.empty() {
                    break;
                }
                job = *self.jobs_to_dispose.back_mut();
                self.jobs_to_dispose.pop_back();
                if self.jobs_to_dispose.empty() {
                    self.num_jobs_for_background.post_dec(0);
                }
            }
            if !job.is_null() {
                job.destroy();
                rt::operator_delete(job.cast::<rt::c_void>());
            }
        }
        // Don't touch |this| anymore after this point, as it might have been
        // deleted.
    }

    pub unsafe fn pop_single_finalize_job(&self) -> Ptr<LazyCompileDispatcherJob> {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.finalizable_jobs.empty() {
            return Ptr::null();
        }
        let job = *self.finalizable_jobs.back_mut();
        self.finalizable_jobs.pop_back();
        // DCHECK(job->state == Job::State::ReadyToFinalize || job->state == Job::State::Aborted);
        if matches!(
            AtomicBaseFalse::<JobState, __cxx_atomic_base_impl<JobState>>::to_value(&job.state),
            JobState::ReadyToFinalize
        ) {
            job.state.assign(JobState::FinalizingNow);
        } else {
            // DCHECK_EQ(job->state, Job::State::Aborted);
            job.state.assign(JobState::AbortingNow);
        }
        job
    }

    pub unsafe fn finalize_single_job(&self) -> bool {
        let job = self.pop_single_finalize_job();
        if job.is_null() {
            return false;
        }
        if self.trace_compiler_dispatcher {
            printf(c"LazyCompileDispatcher: idle finalizing job\n".p(), rt::va!());
        }
        if matches!(
            AtomicBaseFalse::<JobState, __cxx_atomic_base_impl<JobState>>::to_value(&job.state),
            JobState::FinalizingNow
        ) {
            let _scope = rt::scoped(HandleScope::new(self.isolate));
            Compiler::finalize_background_compile_task(
                job.task.get(),
                self.isolate,
                ClearExceptionFlag::CLEAR_EXCEPTION,
            );
            // DCHECK_EQ(job->state, Job::State::AbortingNow);
        }
        job.state.assign(JobState::Finalized);
        self.delete_job(job);
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn do_idle_work(&self, deadline_in_seconds: f64) {
        {
            let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
            self.m().idle_task_scheduled = false;
        }
        if self.trace_compiler_dispatcher {
            printf(
                c"LazyCompileDispatcher: received %0.1lfms of idle time\n".p(),
                rt::va!(
                    (deadline_in_seconds - self.platform.monotonically_increasing_time())
                        * TimeConstants::MILLISECONDS_PER_SECOND as f64
                ),
            );
        }
        while deadline_in_seconds > self.platform.monotonically_increasing_time() {
            // Find a job which is pending finalization and has a shared function info
            let there_was_a_job = self.finalize_single_job();
            if !there_was_a_job {
                return;
            }
        }
        // We didn't return above so there still might be jobs to finalize.
        rt::scoped!(MutexGuard, lock = MutexGuard::new(self.mutex.p()));
        self.schedule_idle_task_from_any_thread(lock.p());
    }

    /// delete_job without the mutex held.
    pub unsafe fn delete_job(&self, job: Ptr<LazyCompileDispatcherJob>) {
        rt::scoped!(MutexGuard, lock = MutexGuard::new(self.mutex.p()));
        self.delete_job_with_mutex_guard(job, lock.p());
    }

    /// delete_job with the mutex already held.
    pub unsafe fn delete_job_with_mutex_guard(&self, job: Ptr<LazyCompileDispatcherJob>, p2: Ptr<MutexGuard>) {
        // DCHECK(job->state == Job::State::Finalized);
        job.clear_from_uncompiled_data();
        self.jobs_to_dispose.push_back_copy(job);
        if self.jobs_to_dispose.size() == 1 {
            self.num_jobs_for_background.post_inc(0);
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/compiler_dispatcher/lazy_compile_dispatcher.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
