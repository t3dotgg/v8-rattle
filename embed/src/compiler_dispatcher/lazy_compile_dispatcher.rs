// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler-dispatcher/lazy-compile-dispatcher.cc, src/compiler-dispatcher/lazy-compile-dispatcher.h
// What libv8.so has in another form than src/compiler_dispatcher/lazy_compile_dispatcher.rs, or alone.

use super::*;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable, PlatformVtable, TaskRunnerVtable};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherJobTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut LazyCompileDispatcherJobTask),
    pub delete: unsafe extern "C" fn(*mut LazyCompileDispatcherJobTask),
    pub run: unsafe extern "C" fn(*mut LazyCompileDispatcherJobTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const LazyCompileDispatcherJobTask, usize) -> usize,
}

unsafe extern "C" fn lazy_compile_dispatcher_job_task_vtable_destroy(p0: *mut LazyCompileDispatcherJobTask) {
    LazyCompileDispatcherJobTask::destroy(p0)
}

unsafe extern "C" fn lazy_compile_dispatcher_job_task_vtable_delete(p0: *mut LazyCompileDispatcherJobTask) {
    LazyCompileDispatcherJobTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn lazy_compile_dispatcher_job_task_vtable_run(
    p0: *mut LazyCompileDispatcherJobTask,
    p1: *mut JobDelegate,
) {
    LazyCompileDispatcherJobTask::run(p0, p1)
}

unsafe extern "C" fn lazy_compile_dispatcher_job_task_vtable_get_max_concurrency(
    p0: *const LazyCompileDispatcherJobTask,
    p1: usize,
) -> usize {
    LazyCompileDispatcherJobTask::get_max_concurrency(p0, p1)
}

pub static LAZY_COMPILE_DISPATCHER_JOB_TASK_VTABLE: rt::Const<(rt::VTable<LazyCompileDispatcherJobTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LazyCompileDispatcherJobTaskVtable {
            destroy: lazy_compile_dispatcher_job_task_vtable_destroy,
            delete: lazy_compile_dispatcher_job_task_vtable_delete,
            run: lazy_compile_dispatcher_job_task_vtable_run,
            get_max_concurrency: lazy_compile_dispatcher_job_task_vtable_get_max_concurrency,
        },
    },));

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
        unique_ptr::<JobHandle, default_delete<JobHandle>>::assign_move_job_handle(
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
        let object = (*this).job_handle.arrow();
        rt::check!(
            !((**(object as *const *const JobHandleVtable)).is_valid)(object),
            v8_fatal,
            c"!job_handle_->IsValid()"
        );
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
        unique_ptr::<JobHandle, default_delete<JobHandle>>::destroy_job_handle(&raw mut (*this).job_handle);
        <shared_ptr<TaskRunner>>::destroy(&raw mut (*this).taskrunner);
    }
}

impl LazyCompileDispatcher {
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
        let object = (*this).job_handle.arrow();
        ((**(object as *const *const JobHandleVtable)).notify_concurrency_increase)(object);
    }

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
        let deadline_in_seconds: f64 = ((**((*this).platform as *const *const PlatformVtable))
            .monotonically_increasing_time)((*this).platform)
            + MAX_OPPORTUNISTIC_FINALIZE_TIME_MS as f64 / 1000.0;
        while deadline_in_seconds
            > ((**((*this).platform as *const *const PlatformVtable)).monotonically_increasing_time)((*this).platform)
        {
            if !Self::finalize_single_job(this) {
                break;
            }
        }
        success
    }

    /// Aborts all jobs, blocking until all jobs are aborted.
    pub unsafe fn abort_all(this: *mut Self) {
        CancelableTaskManager::try_abort_all((*this).idle_task_manager.arrow());
        let object = (*this).job_handle.arrow();
        ((**(object as *const *const JobHandleVtable)).cancel)(object);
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

    pub unsafe fn schedule_idle_task_from_any_thread(this: *mut Self, p1: *const MutexGuard) {
        let object = (*this).taskrunner.arrow();
        if !((**(object as *const *const TaskRunnerVtable)).idle_tasks_enabled)(object) {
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

impl LazyCompileDispatcher {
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
            if ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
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
        while !((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate) {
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

    pub unsafe fn do_idle_work(this: *mut Self, deadline_in_seconds: f64) {
        {
            let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            (*this).idle_task_scheduled = false;
        }
        if (*this).trace_compiler_dispatcher {
            print_f(
                c"LazyCompileDispatcher: received %0.1lfms of idle time\n".as_ptr(),
                rt::va!(
                    (deadline_in_seconds
                        - ((**((*this).platform as *const *const PlatformVtable)).monotonically_increasing_time)(
                            (*this).platform
                        ))
                        * TimeConstants::MILLISECONDS_PER_SECOND as f64
                ),
            );
        }
        while deadline_in_seconds
            > ((**((*this).platform as *const *const PlatformVtable)).monotonically_increasing_time)((*this).platform)
        {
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
}
