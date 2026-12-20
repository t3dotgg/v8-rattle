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
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        let task_state = <UniqueArray<OptimizingCompileTaskState>>::index(
            &raw const (*(*this).task_executor).task_states,
            ((**(delegate as *const *const JobDelegateVtable)).get_task_id)(delegate) as usize,
        );
        let mut should_yield: bool = ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate);
        while !should_yield {
            // next_input() sets the isolate for task_state to job->isolate() while
            // holding the lock.
            let mut job = OptimizingCompileTaskExecutor::next_input((*this).task_executor, task_state);
            if job.is_null() {
                break;
            }
            let isolate = TurbofanCompilationJob::isolate(job);
            {
                // Note that LocalIsolate's lifetime is shorter than the isolate value
                // in task_state which is only cleared after this LocalIsolate instance
                // was destroyed.
                rt::object!(
                    local_isolate = LocalIsolate::construct(
                        isolate,
                        ThreadKind::Background,
                        Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
                    )
                );
                loop {
                    OptimizingCompileTaskExecutor::run_compilation_job(
                        (*this).task_executor,
                        task_state,
                        isolate,
                        local_isolate,
                        job,
                    );
                    should_yield = ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate);
                    if should_yield {
                        break;
                    }
                    // Reuse the LocalIsolate if the next worklist item has the same
                    // isolate.
                    job =
                        OptimizingCompileTaskExecutor::next_input_if_isolate_matches((*this).task_executor, task_state);
                    if job.is_null() {
                        break;
                    }
                }
            }
            // Reset the isolate in the task state to nullptr. Only do this after the
            // LocalIsolate was destroyed. This invariant is used by
            // WaitUntilTasksStoppedForIsolate() to ensure all tasks are stopped for
            // an isolate.
            OptimizingCompileTaskExecutor::clear_task_state((*this).task_executor, task_state);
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
    OptimizingCompileTaskExecutorCompileTask::destroy(p0)
}

unsafe extern "C" fn optimizing_compile_task_executor_compile_task_vtable_delete(
    p0: *mut OptimizingCompileTaskExecutorCompileTask,
) {
    OptimizingCompileTaskExecutorCompileTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn optimizing_compile_task_executor_compile_task_vtable_run(
    p0: *mut OptimizingCompileTaskExecutorCompileTask,
    p1: *mut JobDelegate,
) {
    OptimizingCompileTaskExecutorCompileTask::run(p0, p1)
}

unsafe extern "C" fn optimizing_compile_task_executor_compile_task_vtable_get_max_concurrency(
    p0: *const OptimizingCompileTaskExecutorCompileTask,
    p1: usize,
) -> usize {
    OptimizingCompileTaskExecutorCompileTask::get_max_concurrency(p0, p1)
}

pub static OPTIMIZING_COMPILE_TASK_EXECUTOR_COMPILE_TASK_VTABLE: rt::Const<(
    rt::VTable<OptimizingCompileTaskExecutorCompileTaskVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OptimizingCompileTaskExecutorCompileTaskVtable {
        destroy: optimizing_compile_task_executor_compile_task_vtable_destroy,
        delete: optimizing_compile_task_executor_compile_task_vtable_delete,
        run: optimizing_compile_task_executor_compile_task_vtable_run,
        get_max_concurrency: optimizing_compile_task_executor_compile_task_vtable_get_max_concurrency,
    },
},));

impl OptimizingCompileTaskExecutor {
    pub unsafe fn destroy(this: *mut Self) {
        <UniqueArray<OptimizingCompileTaskState>>::destroy_optimizing_compile_task_state(&raw mut (*this).task_states);
        unique_ptr::<JobHandle, default_delete<JobHandle>>::destroy_job_handle(&raw mut (*this).job_handle);
        OptimizingCompileInputQueue::destroy(&raw mut (*this).input_queue);
    }
}

impl OptimizingCompileTaskExecutor {
    /// Creates Job with post_job.
    pub unsafe fn ensure_started(this: *mut Self) {
        if (*this).is_initialized {
            return;
        }
        (*this).is_initialized = true;
        if V8_FLAGS.concurrent_recompilation.to_bool() || V8_FLAGS.concurrent_builtin_generation.to_bool() {
            let max_tasks: i32 = if V8_FLAGS.concurrent_turbofan_max_threads.to_u32() == 0 {
                let object = V8::get_current_platform();
                ((**(object as *const *const PlatformVtable)).number_of_worker_threads)(object)
            } else {
                V8_FLAGS.concurrent_turbofan_max_threads.to_u32() as i32
            };
            {
                rt::temp!(t, UniqueArray<OptimizingCompileTaskState>);
                <UniqueArray<OptimizingCompileTaskState>>::make_optimizing_compile_task_state(
                    t.p(),
                    max_tasks as usize,
                );
                <UniqueArray<OptimizingCompileTaskState>>::assign_optimizing_compile_task_state(
                    &raw mut (*this).task_states,
                    t.live(),
                );
            }
            unique_ptr::<JobHandle, default_delete<JobHandle>>::assign_move_job_handle(
                &raw mut (*this).job_handle,
                &mut rt::scoped(Platform::post_job(
                    V8::get_current_platform(),
                    Self::TASK_PRIORITY,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<
                        unique_ptr<
                            OptimizingCompileTaskExecutorCompileTask,
                            default_delete<OptimizingCompileTaskExecutorCompileTask>,
                        >,
                        OptimizingCompileTaskExecutorCompileTask,
                    >(
                        &mut rt::scoped(make_unique::<
                            OptimizingCompileTaskExecutorCompileTask,
                            unique_ptr<
                                OptimizingCompileTaskExecutorCompileTask,
                                default_delete<OptimizingCompileTaskExecutorCompileTask>,
                            >,
                        >(OptimizingCompileTaskExecutorCompileTask::new(this)))
                        .0,
                    ),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_318_VALUE.p() }),
                ))
                .0,
            );
        }
    }

    /// Destroys the Job. Invoked after the last isolate in the IsolateGroup tears
    /// down.
    pub unsafe fn stop(this: *mut Self) {
        if (*this).job_handle.to_bool() {
            // Cancel all running tasks.
            let object = (*this).job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).cancel)(object);
            unique_ptr::<JobHandle, default_delete<JobHandle>>::reset_job_handle(
                &raw mut (*this).job_handle,
                std::ptr::null_mut::<JobHandle>(),
            );
        }
        (*this).is_initialized = false;
    }

    /// Tries to append a new compilation job to the input queue. This may fail if
    /// the input queue was already full.
    pub unsafe fn try_queue_for_optimization(
        this: *mut Self,
        job: *mut unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
    ) -> bool {
        let isolate = TurbofanCompilationJob::isolate((*job).arrow());
        if OptimizingCompileInputQueue::enqueue(&raw mut (*this).input_queue, job) {
            let object = (*this).job_handle.arrow() as *const JobHandle;
            if ((**(object as *const *const JobHandleVtable)).update_priority_enabled)(object) {
                let object_2 = (*this).job_handle.arrow();
                ((**(object_2 as *const *const JobHandleVtable)).update_priority)(
                    object_2,
                    if Isolate::efficiency_mode_enabled(isolate) {
                        Self::EFFICIENCY_TASK_PRIORITY
                    } else {
                        Self::TASK_PRIORITY
                    } as u8,
                );
            }
            let object_2 = (*this).job_handle.arrow();
            ((**(object_2 as *const *const JobHandleVtable)).notify_concurrency_increase)(object_2);
            true
        } else {
            if V8_FLAGS.trace_concurrent_recompilation.to_bool() {
                let info = TurbofanCompilationJob::compilation_info((*job).arrow());
                let function =
                    DirectHandle::<JSFunction>::with_object(OptimizedCompilationInfo::closure(info).deref(), isolate);
                print_f(c"  ** Failed to enqueue a job for".as_ptr(), rt::va!());
                short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(function.deref().base.base, *stdout.p());
                print_f(c"\n".as_ptr(), rt::va!());
            }
            false
        }
    }
}
