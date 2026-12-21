// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler-dispatcher/optimizing-compile-dispatcher.cc, src/compiler-dispatcher/optimizing-compile-dispatcher.h

use std::ptr;
use crate::imports::stdout;
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, TaskPriority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{
    UnwrapIterImplFalse, find_if_turbofan_compilation_job, iter_swap_deque_iterator, sort_with_comp_2,
};
use crate::lib::deque::{__deque_iterator, deque, eq};
use crate::lib::memory::{allocator, default_delete, make_unique, unique_ptr};
use crate::lib::optional::optional_3;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_125_VALUE, source_location};
use crate::lib::vector::{VectorTurbofanCompilationJob, erase_if_2, vector};
use crate::src::base::logging::{check, check_eq, v8_fatal};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{OS, PreventNonDefaultParameters, Stack, default_current_frame_address};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::unique_array::UniqueArray;
use crate::src::codegen::compiler::{CompilationJobStatus, Compiler, TurbofanCompilationJob};
use crate::src::common::globals::{BlockingBehavior, ThreadKind};
use crate::src::copies::lib::deque::erase_if;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::init::v8::V8;
use crate::src::logging::log::{TimerEventRecompileConcurrent, TimerEventScope};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::tagged_impl::short_print;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::{BytecodeOffset, printf};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::base::thread_id::ThreadId};

/// Align the structure to the cache line size to prevent false sharing. While a
/// task state is owned by a single thread, all tasks states are kept in a vector
/// in OptimizingCompileDispatcher::task_states.
#[repr(C, align(64))]
#[derive(Clone, Copy)]
pub struct OptimizingCompileTaskState {
    pub isolate: Ptr<Isolate>,
    pub job: Ptr<TurbofanCompilationJob>,
    /// Whether the task destroys a finished job of {isolate}. {job} is null then,
    /// since there is nothing to cancel.
    pub is_destroying: bool,
}

/// Circular queue of incoming recompilation tasks (including OSR).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileInputQueue {
    pub queue: deque<Ptr<TurbofanCompilationJob>>,
    pub capacity: usize,
    /// Finished jobs that are owned by this queue.
    pub destruction_queue: vector<Ptr<TurbofanCompilationJob>, allocator<Ptr<TurbofanCompilationJob>>>,
    pub mutex: Mutex,
    pub task_finished: ConditionVariable,
}

impl OptimizingCompileInputQueue {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.task_finished.destroy();
        self.mutex.destroy();
        self.destruction_queue.destroy();
        self.queue.destroy::<64, 64>();
    }

    #[inline]
    pub unsafe fn is_available(&self) -> bool {
        let _access = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.queue.size() < self.capacity
    }

    #[inline]
    pub unsafe fn construct(&self, capacity: i32) {
        self.m().queue = deque::<Ptr<TurbofanCompilationJob>>::new();
        self.m().capacity = capacity as usize;
        self.m().destruction_queue =
            vector::<Ptr<TurbofanCompilationJob>, allocator<Ptr<TurbofanCompilationJob>>>::new();
        self.mutex.construct();
        self.task_finished.construct();
    }
}

/// This class runs compile tasks in a thread pool. Threads grab new work from
/// the input_queue defined in this class. Once a task is done, it will be
/// enqueued into an isolate-local output queue. This class is
/// not specific to a particular isolate and may be shared across multiple
/// isolates in the future.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileTaskExecutor {
    pub input_queue: OptimizingCompileInputQueue,
    /// Copy of v8_flags.concurrent_recompilation_delay that will be used from the
    /// background thread.
    ///
    /// Since flags might get modified while the background thread is running, it
    /// is not safe to access them directly.
    pub recompilation_delay: i32,
    pub job_handle: unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub task_states: UniqueArray<OptimizingCompileTaskState>,
    /// Used to avoid creating the JobHandle twice.
    pub is_initialized: bool,
}

impl OptimizingCompileTaskExecutor {
    pub const TASK_PRIORITY: TaskPriority = TaskPriority::UserVisible;

    pub const EFFICIENCY_TASK_PRIORITY: TaskPriority = TaskPriority::BestEffort;
}

impl rt::Destroy for OptimizingCompileTaskExecutor {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptimizingCompileTaskExecutor) { OptimizingCompileTaskExecutor::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileOutputQueue {
    /// Queue of recompilation tasks ready to be installed.
    pub queue: deque<Ptr<TurbofanCompilationJob>>,
    /// Used for job based recompilation which has multiple producers on
    /// different threads.
    pub mutex: Mutex,
}

impl OptimizingCompileOutputQueue {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().queue = deque::<Ptr<TurbofanCompilationJob>>::new();
        self.mutex.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.mutex.destroy();
        self.queue.destroy::<64, 64>();
    }
}

/// OptimizingCompileDispatcher is an isolate-specific class to enqueue Turbofan
/// compilation jobs and retrieve results.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileDispatcher {
    pub isolate: Ptr<Isolate>,
    pub task_executor: Ptr<OptimizingCompileTaskExecutor>,
    pub output_queue: OptimizingCompileOutputQueue,
    pub finalize: bool,
}

impl OptimizingCompileDispatcher {
    /// Returns true if there is space available in the input queue.
    #[inline]
    pub unsafe fn is_queue_available(&self) -> bool { self.input_queue().is_available() }

    #[inline]
    pub unsafe fn enabled() -> bool { V8_FLAGS.concurrent_recompilation.to_value() }

    /// Whether to finalize and thus install the optimized code.  Defaults to true.
    /// Only set to false for testing (where finalization is then manually
    /// requested using %finalize_optimization) and when compiling embedded builtins
    /// concurrently. For the latter, builtins are installed manually using
    /// install_generated_builtins().
    #[inline]
    pub unsafe fn finalize(&self) -> bool { self.finalize }

    #[inline]
    pub unsafe fn set_finalize(&self, finalize: bool) {
        check!(!self.has_jobs(), c"!HasJobs()");
        self.m().finalize = finalize;
    }

    #[inline]
    pub unsafe fn input_queue(&self) -> Ptr<OptimizingCompileInputQueue> { self.task_executor.input_queue.p() }
}

impl rt::Destroy for OptimizingCompileDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptimizingCompileDispatcher) { OptimizingCompileDispatcher::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileTaskExecutorCompileTask {
    pub base: JobTask,
    pub task_executor: Ptr<OptimizingCompileTaskExecutor>,
}

rt::derives!(OptimizingCompileTaskExecutorCompileTask, base: JobTask);

impl OptimizingCompileTaskExecutorCompileTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<OptimizingCompileTaskExecutorCompileTaskVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { JobTask::destroy(self); }

    #[inline]
    pub unsafe fn new(task_executor: Ptr<OptimizingCompileTaskExecutor>) -> Self {
        let mut this = Self { base: JobTask::new(), task_executor };
        this.vptr = Ptr::new(rt::table!(OPTIMIZING_COMPILE_TASK_EXECUTOR_COMPILE_TASK_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        // DCHECK_LT(delegate->get_task_id(), task_executor->task_states.size());
        let task_state = self.task_executor.task_states.index(delegate.get_task_id() as usize);
        let mut should_yield = delegate.should_yield();
        while !should_yield {
            // Finished jobs go first. To destroy one takes a small part of the time
            // that a compilation does, and it holds all of its memory until then.
            if self.task_executor.destroy_next_job(task_state) {
                should_yield = delegate.should_yield();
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
                rt::dcheck!(local_isolate.heap_mut().is_parked());
                loop {
                    self.task_executor.run_compilation_job(task_state, isolate, local_isolate, job);
                    should_yield = delegate.should_yield();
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
        rt::dcheck!(task_state.isolate.is_null());
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        let num_tasks = self.task_executor.input_queue.number_of_useful_tasks().wrapping_add(worker_count);
        num_tasks.min(self.task_executor.task_states.size())
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileTaskExecutorCompileTaskVtable {
    pub destroy: unsafe fn(*mut OptimizingCompileTaskExecutorCompileTask),
    pub delete: unsafe fn(*mut OptimizingCompileTaskExecutorCompileTask),
    pub run: unsafe fn(*mut OptimizingCompileTaskExecutorCompileTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const OptimizingCompileTaskExecutorCompileTask, usize) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static OPTIMIZING_COMPILE_TASK_EXECUTOR_COMPILE_TASK_VTABLE: rt::Const<(
    rt::VTable<OptimizingCompileTaskExecutorCompileTaskVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OptimizingCompileTaskExecutorCompileTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
    },
},));

impl OptimizingCompileTaskExecutor {
    pub unsafe fn construct(&self) {
        self.input_queue.construct(V8_FLAGS.concurrent_recompilation_queue_length.to_value());
        self.m().recompilation_delay = V8_FLAGS.concurrent_recompilation_delay.to_value();
        self.m().job_handle = unique_ptr::<JobHandle, default_delete<JobHandle>>::new();
        self.m().task_states = UniqueArray::<OptimizingCompileTaskState>::new();
        self.m().is_initialized = false;
    }

    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.input_queue.number_of_useful_tasks() == 0);
        // DCHECK(!job_handle);
        self.task_states.destroy();
        self.job_handle.destroy::<(), (), (), ()>();
        self.input_queue.destroy();
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Creates Job with post_job.
    pub unsafe fn ensure_started(&self) {
        if self.is_initialized {
            return;
        }
        self.m().is_initialized = true;
        if V8_FLAGS.concurrent_recompilation.to_value() || V8_FLAGS.concurrent_builtin_generation.to_value() {
            let max_tasks: i32 = if V8_FLAGS.concurrent_turbofan_max_threads.to_value() == 0 {
                V8::get_current_platform().number_of_worker_threads()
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

    #[cfg(not(feature = "libv8.so"))]
    /// Destroys the Job. Invoked after the last isolate in the IsolateGroup tears
    /// down.
    pub unsafe fn stop(&self) {
        if self.job_handle.to_bool() {
            // DCHECK(job_handle->is_valid());
            // Cancel all running tasks.
            self.job_handle.cancel();
            self.job_handle.reset::<(), (), (), ()>(Ptr::null());
        }
        self.m().is_initialized = false;
    }

    /// Gets the next job from the input queue.
    pub unsafe fn next_input(&self, task_state: Ptr<OptimizingCompileTaskState>) -> Ptr<TurbofanCompilationJob> {
        self.input_queue.dequeue(task_state)
    }

    /// Gets the next job from the input queue but only if the job is also for the
    /// same isolate as in the given `OptimizingCompileTaskState`.
    pub unsafe fn next_input_if_isolate_matches(
        &self,
        task_state: Ptr<OptimizingCompileTaskState>,
    ) -> Ptr<TurbofanCompilationJob> {
        self.input_queue.dequeue_if_isolate_matches(task_state)
    }

    /// Invokes and runs Turbofan for this particular job.
    pub unsafe fn run_compilation_job(
        &self,
        task_state: Ptr<OptimizingCompileTaskState>,
        isolate: Ptr<Isolate>,
        local_isolate: Ptr<LocalIsolate>,
        job: Ptr<TurbofanCompilationJob>,
    ) {
        rt::object!(timer = TimerEventScope::<TimerEventRecompileConcurrent>::construct(isolate));
        if self.recompilation_delay != 0 {
            OS::sleep(TimeDelta::from_milliseconds(self.recompilation_delay as isize));
        }
        // The function may have already been optimized by OSR.  Simply continue.
        job.execute_job(local_isolate.runtime_call_stats(), local_isolate);
        // Prevent an unused-variable error.
        // Remove the job first from task_state before adding it to the output queue.
        // As soon as the job is in the output queue it could be deleted any moment.
        self.reset_job(task_state);
        isolate.optimizing_compile_dispatcher().queue_finished_job(job);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Takes ownership of a job that the main thread is done with, and destroys
    /// it on a background thread.
    pub unsafe fn destroy_job_on_background(
        &self,
        mut job: unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
    ) {
        let _job = rt::guard(job.p());
        job.dyn_dispose_on_main_thread();
        self.input_queue.enqueue_for_destruction(unique_ptr::new_move(job.p()));
        self.job_handle.notify_concurrency_increase();
    }

    /// Destroys one of these jobs. Returns false if there is none.
    pub unsafe fn destroy_next_job(&self, task_state: Ptr<OptimizingCompileTaskState>) -> bool {
        rt::scoped!(unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>, job = self.input_queue.dequeue_for_destruction(task_state));
        if !job.to_bool() {
            return false;
        }
        job.reset::<(), (), (), ()>(Ptr::null());
        self.clear_task_state(task_state);
        true
    }

    /// Returns true when one of the currently running compilation tasks is
    /// operating on the given isolate. If the return value is false, the caller
    /// can also assume that no LocalHeap/LocalIsolate exists for the isolate
    /// anymore as well.
    pub unsafe fn is_task_running_for_isolate(&self, isolate: Ptr<Isolate>) -> bool {
        for task_state in rt::each(self.task_states.begin(), self.task_states.end()) {
            if task_state.isolate == isolate {
                return true;
            }
        }
        false
    }

    /// Returns true if there exists a currently running or queued compilation job
    /// for this isolate..
    pub unsafe fn has_compilation_jobs_for_isolate(&self, isolate: Ptr<Isolate>) -> bool {
        let _guard = rt::scoped(MutexGuard::from_mutex(self.input_queue.mutex.p()));
        if self.input_queue.has_job_for_isolate(isolate) {
            return true;
        }
        for task_state in rt::each(self.task_states.begin(), self.task_states.end()) {
            if task_state.isolate == isolate && !task_state.is_destroying {
                return true;
            }
        }
        false
    }

    /// Clears the state for a task/thread once it is done with a job. This mainly
    /// clears the current isolate for this task. Only invoke this after the
    /// LocalHeap/LocalIsolate for this thread was destroyed as well.
    pub unsafe fn clear_task_state(&self, task_state: Ptr<OptimizingCompileTaskState>) {
        let _guard = rt::scoped(MutexGuard::from_mutex(self.input_queue.mutex.p()));
        rt::dcheck!(!task_state.isolate.is_null());
        task_state.m().isolate = Ptr::null();
        task_state.m().is_destroying = false;
        rt::dcheck!(task_state.job.is_null());
        self.input_queue.task_finished.notify_all();
    }

    pub unsafe fn reset_job(&self, task_state: Ptr<OptimizingCompileTaskState>) {
        let _guard = rt::scoped(MutexGuard::from_mutex(self.input_queue.mutex.p()));
        rt::dcheck!(!task_state.isolate.is_null());
        rt::dcheck!(!task_state.job.is_null());
        task_state.m().job = Ptr::null();
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Tries to append a new compilation job to the input queue. This may fail if
    /// the input queue was already full.
    pub unsafe fn try_queue_for_optimization(
        &self,
        job: Ptr<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>,
    ) -> bool {
        let isolate = job.isolate();
        rt::dcheck!(!isolate.is_null());
        if self.input_queue.enqueue(job) {
            if self.job_handle.dyn_update_priority_enabled() {
                self.job_handle.dyn_update_priority(if isolate.efficiency_mode_enabled() {
                    Self::EFFICIENCY_TASK_PRIORITY
                } else {
                    Self::TASK_PRIORITY
                });
            }
            self.job_handle.notify_concurrency_increase();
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

    /// Waits until all running and queued compilation jobs for this isolate are
    /// done.
    pub unsafe fn wait_until_compilation_jobs_done_for_isolate(&self, isolate: Ptr<Isolate>) {
        // Once we have ensured that no task is working on the given isolate, we also
        // know that there are no more LocalHeaps for this isolate from CompileTask.
        // This is because CompileTask::Run() only updates the isolate once the
        // LocalIsolate/LocalHeap for it was destroyed.
        let _guard = rt::scoped(MutexGuard::new(self.input_queue.mutex.p()));
        while self.input_queue.has_job_for_isolate(isolate) || self.is_task_running_for_isolate(isolate) {
            self.input_queue.task_finished.wait(self.input_queue.mutex.p());
        }
    }

    /// Cancels all running compilation jobs for this isolate and then waits until
    /// they stop running.
    pub unsafe fn cancel_compilation_jobs_for_isolate(&self, isolate: Ptr<Isolate>) {
        let _guard = rt::scoped(MutexGuard::new(self.input_queue.mutex.p()));
        rt::dcheck!(!self.input_queue.has_job_for_isolate(isolate));
        for task_state in rt::each(self.task_states.begin(), self.task_states.end()) {
            if task_state.isolate == isolate && !task_state.job.is_null() {
                task_state.job.cancel();
            }
        }
    }
}

impl OptimizingCompileDispatcher {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, task_executor: Ptr<OptimizingCompileTaskExecutor>) {
        self.m().isolate = isolate;
        self.m().task_executor = task_executor;
        self.output_queue.construct();
        self.m().finalize = true;
    }

    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.output_queue.size() == 0);
        self.output_queue.destroy();
    }

    pub unsafe fn queue_finished_job(&self, job: Ptr<TurbofanCompilationJob>) {
        rt::dcheck!(self.isolate == job.isolate());
        self.output_queue.enqueue(job);
        if self.finalize() {
            self.isolate.stack_guard().request_install_code();
        }
    }

    pub unsafe fn flush_output_queue(&self) {
        loop {
            rt::scoped!(unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>, job = self.output_queue.dequeue());
            if !job.to_bool() {
                break;
            }
            Compiler::dispose_turbofan_compilation_job(self.isolate, job.get());
        }
    }

    pub unsafe fn finish_tear_down(&self) {
        self.task_executor.wait_until_compilation_jobs_done_for_isolate(self.isolate);
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        self.flush_output_queue();
    }

    pub unsafe fn flush_input_queue(&self) { self.input_queue().flush_jobs_for_isolate(self.isolate); }

    /// Waits until all running and queued compilation jobs have finished.
    pub unsafe fn wait_until_compilation_jobs_done(&self) {
        self.isolate
            .main_thread_local_isolate()
            .execute_main_thread_while_parked(WaitUntilCompilationJobsDoneClosure { this_: self.p() });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WaitUntilCompilationJobsDoneClosure {
    pub this_: Ptr<OptimizingCompileDispatcher>,
}

impl WaitUntilCompilationJobsDoneClosure {
    #[inline]
    pub unsafe fn call(&self) {
        self.this_.task_executor.wait_until_compilation_jobs_done_for_isolate(self.this_.isolate);
    }
}

impl OptimizingCompileDispatcher {
    pub unsafe fn flush_queues(&self, blocking_behavior: BlockingBehavior) {
        self.flush_input_queue();
        self.task_executor.cancel_compilation_jobs_for_isolate(self.isolate);
        if matches!(blocking_behavior, BlockingBehavior::Block) {
            self.wait_until_compilation_jobs_done();
        }
        self.flush_output_queue();
    }

    /// Flushes input and output queue for compilation jobs. If blocking behavior
    /// is used, it will also wait until the running compilation jobs are done
    /// before flushing the output queue.
    pub unsafe fn flush(&self, blocking_behavior: BlockingBehavior) {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        self.flush_queues(blocking_behavior);
        if V8_FLAGS.trace_concurrent_recompilation.to_value() {
            printf(
                c"  ** Flushed concurrent recompilation queues. (mode: %s)\n".p(),
                rt::va!(if matches!(blocking_behavior, BlockingBehavior::Block) {
                    c"blocking".p()
                } else {
                    c"non blocking".p()
                }),
            );
        }
    }

    pub unsafe fn start_tear_down(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        self.flush_input_queue();
        self.task_executor.cancel_compilation_jobs_for_isolate(self.isolate);
    }

    pub unsafe fn install_optimized_functions(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        loop {
            rt::scoped!(unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>, job = self.output_queue.dequeue());
            if !job.to_bool() {
                break;
            }
            self.finalize_job(job.get());
            // Destroying the job takes about as long as finalizing it.
            self.task_executor.destroy_job_on_background(unique_ptr::new_move(job.p()));
        }
    }

    /// Installs the code of a finished job, or throws it away.
    pub unsafe fn finalize_job(&self, job: Ptr<TurbofanCompilationJob>) {
        let info = job.compilation_info();
        let function = <DirectHandle<JSFunction>>::with_object(info.closure().deref(), self.isolate);
        // If another racing task has already finished compiling and installing the
        // requested code kind on the function, throw out the current job.
        if !info.is_osr()
            && function.has_available_code_kind(IsolateForSandbox::from_isolate(self.isolate), info.code_kind())
        {
            if V8_FLAGS.trace_concurrent_recompilation.to_value() {
                printf(c"  ** Aborting compilation for ".p(), rt::va!());
                short_print(function.deref().base.base, *stdout.p());
                printf(c" as it has already been optimized.\n".p(), rt::va!());
            }
            Compiler::dispose_turbofan_compilation_job(self.isolate, job);
            return;
        }
        // Discard code compiled for a discarded native context without
        // finalization.
        if function.native_context().is_detached() {
            Compiler::dispose_turbofan_compilation_job(self.isolate, job);
            return;
        }
        Compiler::finalize_turbofan_compilation_job(job, self.isolate);
    }

    pub unsafe fn install_optimized_functions_if_ready(
        &self,
        function: DirectHandle<JSFunction>,
        osr_offset: optional_3<BytecodeOffset>,
    ) {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        if self.output_queue.is_job_ready(function, osr_offset) {
            self.install_optimized_functions();
        }
    }

    /// Install generated builtins in the output queue in contiguous finalization
    /// order, starting with installed_count. Returns the finalization order of the
    /// last job that was finalized.
    pub unsafe fn install_generated_builtins(&self, installed_count: i32) -> i32 {
        self.output_queue.install_generated_builtins(self.isolate, installed_count)
    }

    /// This method must be called on the main thread.
    pub unsafe fn has_jobs(&self) -> bool {
        rt::dcheck!(ThreadId::current().eq(self.isolate.thread_id()));
        if self.task_executor.has_compilation_jobs_for_isolate(self.isolate) {
            return true;
        }
        !self.output_queue.empty()
    }

    /// Tries to append the compilation job to the input queue. Takes ownership of
    /// |job| if successful. Fails if the input queue is already full.
    pub unsafe fn try_queue_for_optimization(
        &self,
        job: Ptr<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>,
    ) -> bool {
        self.task_executor.try_queue_for_optimization(job)
    }

    pub unsafe fn prioritize(&self, function: Tagged<SharedFunctionInfo>) {
        self.input_queue().prioritize(self.isolate, function);
    }
}

impl OptimizingCompileInputQueue {
    pub unsafe fn prioritize(&self, isolate: Ptr<Isolate>, function: Tagged<SharedFunctionInfo>) {
        // Ensure that we only run this method on the main thread. This makes sure
        // that we never dereference handles during a safepoint.
        rt::dcheck!(isolate.thread_id().eq(ThreadId::current()));
        let _access = rt::scoped(MutexGuard::new(self.mutex.p()));
        let it = find_if_turbofan_compilation_job(
            self.queue.begin_mut::<64>(),
            self.queue.end_mut::<64>(),
            move |job: Ptr<TurbofanCompilationJob>| -> bool {
                // Early bailout to avoid dereferencing handles from other
                // isolates. The other isolate could be in a safepoint/GC
                // and dereferencing the handle is therefore invalid.
                if job.isolate() != isolate {
                    return false;
                }
                job.compilation_info().shared_info().deref().base.base.eq(function.base.base)
            },
        );
        if !eq(it, self.queue.end_mut::<64>()) {
            let first_for_isolate = find_if_turbofan_compilation_job(
                self.queue.begin_mut::<64>(),
                self.queue.end_mut::<64>(),
                move |job: Ptr<TurbofanCompilationJob>| job.isolate() == isolate,
            );
            // DCHECK_NE(first_for_isolate, queue.end());
            iter_swap_deque_iterator(it, first_for_isolate);
        }
    }

    pub unsafe fn flush_jobs_for_isolate(&self, isolate: Ptr<Isolate>) {
        // Destructing a Turbofan job may end up back in this queue via scheduling
        // APIs. We use `to_delete` to ensure that jobs are deleted outside of the
        // `mutex` lock.
        rt::scoped!(VectorTurbofanCompilationJob, to_delete = VectorTurbofanCompilationJob::new());
        let _access = rt::scoped(MutexGuard::new(self.mutex.p()));
        erase_if(self.queue.p(), {
            let to_delete = to_delete.p();
            move |mut job: Ptr<TurbofanCompilationJob>| -> bool {
                if job.isolate() != isolate {
                    return false;
                }
                Compiler::dispose_turbofan_compilation_job(isolate, job);
                to_delete.emplace_back_with_arg_3::<Ptr<Ptr<TurbofanCompilationJob>>, _>(job.p());
                true
            }
        });
        let to_delete = to_delete.p();
        erase_if_2(self.destruction_queue.p(), move |mut job: Ptr<TurbofanCompilationJob>| -> bool {
            if job.isolate() != isolate {
                return false;
            }
            to_delete.emplace_back_with_arg_3::<Ptr<Ptr<TurbofanCompilationJob>>, _>(job.p());
            true
        });
    }

    /// Doesn't count jobs that only wait for their destruction.
    pub unsafe fn has_job_for_isolate(&self, isolate: Ptr<Isolate>) -> bool {
        !eq(
            find_if_turbofan_compilation_job(
                self.queue.begin_mut::<64>(),
                self.queue.end_mut::<64>(),
                move |job: Ptr<TurbofanCompilationJob>| job.isolate() == isolate,
            ),
            self.queue.end_mut::<64>(),
        )
    }

    pub unsafe fn dequeue(&self, task_state: Ptr<OptimizingCompileTaskState>) -> Ptr<TurbofanCompilationJob> {
        let _access = rt::scoped(MutexGuard::new(self.mutex.p()));
        rt::dcheck!(task_state.isolate.is_null());
        if self.queue.empty() {
            return Ptr::null();
        }
        let job = *self.queue.front::<64>();
        self.queue.pop_front_2::<64>();
        rt::dcheck!(!job.is_null());
        task_state.m().isolate = job.isolate();
        task_state.m().job = job;
        job
    }

    pub unsafe fn dequeue_if_isolate_matches(
        &self,
        task_state: Ptr<OptimizingCompileTaskState>,
    ) -> Ptr<TurbofanCompilationJob> {
        let _access = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.queue.empty() || !self.destruction_queue.empty() {
            return Ptr::null();
        }
        let job = *self.queue.front::<64>();
        rt::dcheck!(!job.is_null());
        if job.isolate() != task_state.isolate {
            return Ptr::null();
        }
        rt::dcheck!(task_state.job.is_null());
        task_state.m().job = job;
        self.queue.pop_front_2::<64>();
        job
    }

    pub unsafe fn enqueue(
        &self,
        job: Ptr<unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>>,
    ) -> bool {
        let _access = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.queue.size() < self.capacity {
            self.queue.push_back_move::<64>(Ptr::to(&mut job.release()));
            true
        } else {
            false
        }
    }

    pub unsafe fn enqueue_for_destruction(
        &self,
        mut job: unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
    ) {
        let _job = rt::guard(job.p());
        let _access = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.destruction_queue.push_back_move(job.release());
    }

    pub unsafe fn dequeue_for_destruction(
        &self,
        task_state: Ptr<OptimizingCompileTaskState>,
    ) -> unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>> {
        let _access = rt::scoped(MutexGuard::new(self.mutex.p()));
        rt::dcheck!(task_state.isolate.is_null());
        if self.destruction_queue.empty() {
            return unique_ptr::new();
        }
        let mut job = unique_ptr::<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>::with_ptr(
            *self.destruction_queue.back_mut(),
        );
        let _job = rt::guard(job.p());
        self.destruction_queue.pop_back();
        task_state.m().isolate = job.isolate();
        task_state.m().is_destroying = true;
        core::mem::forget(_job);
        job
    }

    /// The number of additional tasks that would find something to do.
    pub unsafe fn number_of_useful_tasks(&self) -> usize {
        let _access = rt::scoped(MutexGuard::new(self.mutex.p()));
        // One task is enough to destroy all jobs.
        self.queue.size().wrapping_add(if self.destruction_queue.empty() { 0i32 } else { 1i32 } as usize)
    }
}

impl OptimizingCompileOutputQueue {
    pub unsafe fn enqueue(&self, job: Ptr<TurbofanCompilationJob>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.queue.push_back_copy::<64>(job.p());
    }

    pub unsafe fn dequeue(&self) -> unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.queue.empty() {
            return unique_ptr::new();
        }
        let mut job = unique_ptr::<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>::with_ptr(
            *self.queue.front::<64>(),
        );
        let _job = rt::guard(job.p());
        self.queue.pop_front_2::<64>();
        core::mem::forget(_job);
        job
    }

    pub unsafe fn is_job_ready(
        &self,
        function: DirectHandle<JSFunction>,
        osr_offset: optional_3<BytecodeOffset>,
    ) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let it = self.queue.begin_mut::<64>();
        while !eq(it, self.queue.end_mut::<64>()) {
            let job = *it.deref();
            let info = job.compilation_info();
            if info.closure().deref().base.base.eq(function.deref().base.base) {
                if !osr_offset.to_bool() || (info.is_osr() && info.osr_offset().eq(*osr_offset.deref_mut_2())) {
                    return true;
                }
            }
            it.inc::<64>();
        }
        false
    }

    pub unsafe fn size(&self) -> usize { self.queue.size() }

    pub unsafe fn empty(&self) -> bool { self.queue.empty() }

    pub unsafe fn install_generated_builtins(&self, isolate: Ptr<Isolate>, mut installed_count: i32) -> i32 {
        // Builtin generation needs to be deterministic, meaning heap allocations must
        // happen in a deterministic order. To ensure determinism with concurrent
        // compilation, only finalize contiguous builtins in ascending order of their
        // finalization order, which is set at job creation time.

        check!(isolate.is_generating_embedded_builtins(), c"isolate->IsGeneratingEmbeddedBuiltins()");
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        sort_with_comp_2::<
            _,
            Ptr<TurbofanCompilationJob>,
            __deque_iterator<Ptr<TurbofanCompilationJob>>,
            UnwrapIterImplFalse<__deque_iterator<Ptr<TurbofanCompilationJob>>>,
        >(
            self.queue.begin_mut::<64>(),
            self.queue.end_mut::<64>(),
            |job1: Ptr<TurbofanCompilationJob>, job2: Ptr<TurbofanCompilationJob>| {
                job1.dyn_finalize_order() < job2.dyn_finalize_order()
            },
        );
        while !self.queue.empty() {
            let current = (*self.queue.front::<64>()).dyn_finalize_order();
            check_eq!(installed_count, current, c"installed_count == current");
            rt::scoped!(unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>, job = unique_ptr::<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>::with_ptr(*self.queue.front::<64>()));
            self.queue.pop_front_2::<64>();
            let _cmp = matches!(job.finalize_job(isolate), CompilationJobStatus::SUCCEEDED);
            rt::check!(_cmp, v8_fatal, c"CompilationJob::SUCCEEDED == job->FinalizeJob(isolate)");
            installed_count = current.wrapping_add(1);
        }
        installed_count
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/compiler_dispatcher/optimizing_compile_dispatcher.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
