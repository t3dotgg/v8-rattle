// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler-dispatcher/optimizing-compile-dispatcher.cc, src/compiler-dispatcher/optimizing-compile-dispatcher.h
// What libv8.so has in another form than src/compiler_dispatcher/optimizing_compile_dispatcher.rs, or alone.

use super::*;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable, PlatformVtable};

impl OptimizingCompileTaskExecutorCompileTask {
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        let task_state = self
            .task_executor
            .task_states
            .index(((*delegate.cast::<Ptr<JobDelegateVtable>>()).get_task_id)(delegate.raw()) as usize);
        let mut should_yield: bool = ((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw());
        while !should_yield {
            // Finished jobs go first. To destroy one takes a small part of the time
            // that a compilation does, and it holds all of its memory until then.
            if self.task_executor.destroy_next_job(task_state) {
                should_yield = ((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw());
                continue;
            }
            // next_input() sets the isolate for task_state to job->isolate() while
            // holding the lock.
            let mut job = self.task_executor.next_input(task_state);
            if job.is_null() {
                break;
            }
            let isolate = job.isolate();
            {
                // Note that LocalIsolate's lifetime is shorter than the isolate value
                // in task_state which is only cleared after this LocalIsolate instance
                // was destroyed.
                rt::object!(
                    local_isolate = LocalIsolate::construct(
                        isolate,
                        ThreadKind::Background,
                        Stack::get_current_frame_address(
                            rt::zeroed!(PreventNonDefaultParameters),
                            default_current_frame_address!()
                        )
                    )
                );
                loop {
                    self.task_executor.run_compilation_job(task_state, isolate, local_isolate, job);
                    should_yield = ((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw());
                    if should_yield {
                        break;
                    }
                    // Reuse the LocalIsolate if the next worklist item has the same
                    // isolate, and no finished job waits to be destroyed.
                    job = self.task_executor.next_input_if_isolate_matches(task_state);
                    if job.is_null() {
                        break;
                    }
                }
            }
            // Reset the isolate in the task state to nullptr. Only do this after the
            // LocalIsolate was destroyed. This invariant is used by
            // WaitUntilTasksStoppedForIsolate() to ensure all tasks are stopped for
            // an isolate.
            self.task_executor.clear_task_state(task_state);
        }
        // Here we are allowed to read the isolate without holding a lock because
        // only this thread here will ever change this field and the main thread
        // will only ever read it.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileTaskExecutorCompileTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut OptimizingCompileTaskExecutorCompileTask),
    pub delete: unsafe extern "C" fn(*mut OptimizingCompileTaskExecutorCompileTask),
    pub run: unsafe extern "C" fn(*mut OptimizingCompileTaskExecutorCompileTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const OptimizingCompileTaskExecutorCompileTask, usize) -> usize,
}

unsafe extern "C" fn optimizing_compile_task_executor_compile_task_vtable_destroy(
    p0: *mut OptimizingCompileTaskExecutorCompileTask,
) {
    (*p0).destroy()
}

unsafe extern "C" fn optimizing_compile_task_executor_compile_task_vtable_delete(
    p0: *mut OptimizingCompileTaskExecutorCompileTask,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn optimizing_compile_task_executor_compile_task_vtable_run(
    p0: *mut OptimizingCompileTaskExecutorCompileTask,
    p1: *mut JobDelegate,
) {
    (*p0).run(Ptr::new(p1))
}

unsafe extern "C" fn optimizing_compile_task_executor_compile_task_vtable_get_max_concurrency(
    p0: *const OptimizingCompileTaskExecutorCompileTask,
    p1: usize,
) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static OPTIMIZING_COMPILE_TASK_EXECUTOR_COMPILE_TASK_VTABLE: rt::Const<(
    rt::VTable<OptimizingCompileTaskExecutorCompileTaskVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OptimizingCompileTaskExecutorCompileTaskVtable {
        destroy: optimizing_compile_task_executor_compile_task_vtable_destroy,
        delete: optimizing_compile_task_executor_compile_task_vtable_delete,
        run: optimizing_compile_task_executor_compile_task_vtable_run,
        get_max_concurrency: optimizing_compile_task_executor_compile_task_vtable_get_max_concurrency,
    },
},));

impl OptimizingCompileTaskExecutor {
    /// Creates Job with post_job.
    pub unsafe fn ensure_started(&self) {
        if self.is_initialized {
            return;
        }
        self.m().is_initialized = true;
        if V8_FLAGS.concurrent_recompilation.to_value() || V8_FLAGS.concurrent_builtin_generation.to_value() {
            let max_tasks: i32 = if V8_FLAGS.concurrent_turbofan_max_threads.to_value() == 0 {
                let object = V8::get_current_platform();
                ((*object.cast::<Ptr<PlatformVtable>>()).number_of_worker_threads)(object.raw())
            } else {
                V8_FLAGS.concurrent_turbofan_max_threads.to_value() as i32
            };
            {
                rt::object!(
                    t = UniqueArray::<OptimizingCompileTaskState>::make_optimizing_compile_task_state(
                        max_tasks as usize
                    )
                );
                self.task_states.assign(t);
            }
            self.job_handle.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(
                    V8::get_current_platform().post_job(
                        Self::TASK_PRIORITY,
                        unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(Ptr::to(
                            &mut rt::scoped(make_unique::<
                                _,
                                unique_ptr<
                                    OptimizingCompileTaskExecutorCompileTask,
                                    default_delete<OptimizingCompileTaskExecutorCompileTask>,
                                >,
                            >(
                                OptimizingCompileTaskExecutorCompileTask::new(self.p())
                            ))
                            .0,
                        )),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_125_VALUE.p() }),
                    ),
                )
                .0,
            ));
        }
    }

    /// Destroys the Job. Invoked after the last isolate in the IsolateGroup tears
    /// down.
    pub unsafe fn stop(&self) {
        if self.job_handle.to_bool() {
            // Cancel all running tasks.
            let object = self.job_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).cancel)(object.raw());
            self.job_handle.reset::<(), (), (), ()>(Ptr::null());
        }
        self.m().is_initialized = false;
    }

    /// Takes ownership of a job that the main thread is done with, and destroys
    /// it on a background thread.
    pub unsafe fn destroy_job_on_background(
        &self,
        mut job: unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
    ) {
        let _job = rt::guard(job.p());
        job.dyn_dispose_on_main_thread();
        self.input_queue.enqueue_for_destruction(unique_ptr::new_move(job.p()));
        let object = self.job_handle.arrow();
        ((*object.cast::<Ptr<JobHandleVtable>>()).notify_concurrency_increase)(object.raw());
    }

    /// Tries to append a new compilation job to the input queue. This may fail if
    /// the input queue was already full.
    pub unsafe fn try_queue_for_optimization(
        &self,
        job: Ptr<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>,
    ) -> bool {
        let isolate = job.isolate();
        if self.input_queue.enqueue(job) {
            let object = self.job_handle.arrow();
            if ((*object.cast::<Ptr<JobHandleVtable>>()).update_priority_enabled)(object.raw()) {
                let object_2 = self.job_handle.arrow();
                ((*object_2.cast::<Ptr<JobHandleVtable>>()).update_priority)(
                    object_2.raw(),
                    if isolate.efficiency_mode_enabled() { Self::EFFICIENCY_TASK_PRIORITY } else { Self::TASK_PRIORITY }
                        as u8,
                );
            }
            let object_2 = self.job_handle.arrow();
            ((*object_2.cast::<Ptr<JobHandleVtable>>()).notify_concurrency_increase)(object_2.raw());
            true
        } else {
            if V8_FLAGS.trace_concurrent_recompilation.to_value() {
                let info = job.compilation_info();
                let function = <DirectHandle<JSFunction>>::with_object(info.closure().deref(), isolate);
                printf(c"  ** Failed to enqueue a job for".p(), rt::va!());
                short_print(function.deref().base.base, *stdout.p());
                printf(c"\n".p(), rt::va!());
            }
            false
        }
    }
}
