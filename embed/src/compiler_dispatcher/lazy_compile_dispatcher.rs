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
    (*p0).destroy()
}

unsafe extern "C" fn lazy_compile_dispatcher_job_task_vtable_delete(p0: *mut LazyCompileDispatcherJobTask) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn lazy_compile_dispatcher_job_task_vtable_run(
    p0: *mut LazyCompileDispatcherJobTask,
    p1: *mut JobDelegate,
) {
    (*p0).run(Ptr::new(p1))
}

unsafe extern "C" fn lazy_compile_dispatcher_job_task_vtable_get_max_concurrency(
    p0: *const LazyCompileDispatcherJobTask,
    p1: usize,
) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static LAZY_COMPILE_DISPATCHER_JOB_TASK_VTABLE: rt::Const<(rt::VTable<LazyCompileDispatcherJobTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LazyCompileDispatcherJobTaskVtable {
            destroy: lazy_compile_dispatcher_job_task_vtable_destroy,
            delete: lazy_compile_dispatcher_job_task_vtable_delete,
            run: lazy_compile_dispatcher_job_task_vtable_run,
            get_max_concurrency: lazy_compile_dispatcher_job_task_vtable_get_max_concurrency,
        },
    },));

impl LazyCompileDispatcher {
    pub unsafe fn destroy(&self) {
        // abort_all must be called before LazyCompileDispatcher is destroyed.
        let object = self.job_handle.arrow();
        rt::check!(
            !((*object.cast::<Ptr<JobHandleVtable>>()).is_valid)(object.raw()),
            v8_fatal,
            c"!job_handle_->IsValid()"
        );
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
        let object = self.job_handle.arrow();
        ((*object.cast::<Ptr<JobHandleVtable>>()).notify_concurrency_increase)(object.raw());
    }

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
        self.delete_job(job);
        // Opportunistically finalize all other jobs for a maximum time of
        // MAX_OPPORTUNISTIC_FINALIZE_TIME_MS.
        let deadline_in_seconds: f64 =
            ((*self.platform.cast::<Ptr<PlatformVtable>>()).monotonically_increasing_time)(self.platform.raw())
                + MAX_OPPORTUNISTIC_FINALIZE_TIME_MS as f64 / 1000.0;
        while deadline_in_seconds
            > ((*self.platform.cast::<Ptr<PlatformVtable>>()).monotonically_increasing_time)(self.platform.raw())
        {
            if !self.finalize_single_job() {
                break;
            }
        }
        success
    }

    /// Aborts all jobs, blocking until all jobs are aborted.
    pub unsafe fn abort_all(&self) {
        self.idle_task_manager.try_abort_all();
        let object = self.job_handle.arrow();
        ((*object.cast::<Ptr<JobHandleVtable>>()).cancel)(object.raw());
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
            self.num_jobs_for_background.assign(0);
        }
        self.idle_task_manager.cancel_and_wait();
    }

    pub unsafe fn schedule_idle_task_from_any_thread(&self, p1: Ptr<MutexGuard>) {
        let object = self.taskrunner.arrow();
        if !((*object.cast::<Ptr<TaskRunnerVtable>>()).idle_tasks_enabled)(object.raw()) {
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
            if ((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw()) {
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
        while !((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw()) {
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

    pub unsafe fn do_idle_work(&self, deadline_in_seconds: f64) {
        {
            let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
            self.m().idle_task_scheduled = false;
        }
        if self.trace_compiler_dispatcher {
            printf(
                c"LazyCompileDispatcher: received %0.1lfms of idle time\n".p(),
                rt::va!(
                    (deadline_in_seconds
                        - ((*self.platform.cast::<Ptr<PlatformVtable>>()).monotonically_increasing_time)(
                            self.platform.raw()
                        ))
                        * TimeConstants::MILLISECONDS_PER_SECOND as f64
                ),
            );
        }
        while deadline_in_seconds
            > ((*self.platform.cast::<Ptr<PlatformVtable>>()).monotonically_increasing_time)(self.platform.raw())
        {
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
}
