// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler-dispatcher/optimizing-compile-dispatcher.cc, src/compiler-dispatcher/optimizing-compile-dispatcher.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::Construct;
use crate::experimental::redline::commands::minimize_command;
use crate::imports::stdout;
use crate::include::v8_platform::{
    JobDelegate, JobDelegateVtable, JobHandle, JobHandleVtable, JobTask, Platform, PlatformVtable, TaskPriority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{
    UnwrapIterImplFalse, find_if_turbofan_compilation_job, iter_swap_ptr___deque_iterator, sort_with_comp,
};
use crate::lib::deque::{DequeIteratorTurbofanCompilationJobPtrRef, deque, eq};
use crate::lib::memory::{
    UniquePtrCompileTask_2, UniquePtrJobHandle, UniquePtrJobTask, UniquePtrTurbofanCompilationJob, default_delete,
    make_unique,
};
use crate::lib::optional::optional;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_316_VALUE, source_location};
use crate::lib::vector::VectorTurbofanCompilationJob;
use crate::src::base::logging::{check, check_eq, v8_fatal};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{OS, PreventNonDefaultParameters, Stack};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::unique_array::UniqueArray;
use crate::src::codegen::compiler::{
    CompilationJobStatus, Compiler, OptimizedCompilationJob, TurbofanCompilationJob, TurbofanCompilationJobVtable,
};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::{BlockingBehavior, HeapObjectReferenceType, ThreadKind};
use crate::src::copies::base::logging::cmp_eq_impl_compilation_job_status;
use crate::src::copies::lib::deque::erase_if;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::init::v8::V8;
use crate::src::logging::log::{TimerEventRecompileConcurrent, TimerEventScope};
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::tagged_impl::short_print;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::{BytecodeOffset, print_f};

/// Align the structure to the cache line size to prevent false sharing. While a
/// task state is owned by a single thread, all tasks states are kept in a vector
/// in OptimizingCompileDispatcher::task_states.
#[repr(C, align(64))]
#[derive(Clone, Copy)]
pub struct OptimizingCompileTaskState {
    pub isolate: *mut Isolate,
    pub job: *mut TurbofanCompilationJob,
}

/// Circular queue of incoming recompilation tasks (including OSR).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileInputQueue {
    pub queue: deque<*mut TurbofanCompilationJob>,
    pub capacity: usize,
    pub mutex: Mutex,
    pub task_finished: ConditionVariable,
}

impl OptimizingCompileInputQueue {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConditionVariable::destroy(&raw mut (*this).task_finished);
        Mutex::destroy(&raw mut (*this).mutex);
        deque::<*mut TurbofanCompilationJob>::destroy::<64, 64>(&raw mut (*this).queue);
    }

    #[inline]
    pub unsafe fn is_available(this: *mut Self) -> bool {
        let _access = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        deque::<*mut TurbofanCompilationJob>::size(&raw const (*this).queue) < (*this).capacity
    }

    #[inline]
    pub unsafe fn length(this: *mut Self) -> usize {
        let _access_queue = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        deque::<*mut TurbofanCompilationJob>::size(&raw const (*this).queue)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, capacity: i32) {
        (*this).queue = deque::<*mut TurbofanCompilationJob>::new();
        (*this).capacity = capacity as usize;
        Mutex::construct(&raw mut (*this).mutex);
        ConditionVariable::construct(&raw mut (*this).task_finished);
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
    pub job_handle: UniquePtrJobHandle,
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
    unsafe fn destroy(this: *mut OptimizingCompileTaskExecutor) { OptimizingCompileTaskExecutor::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileOutputQueue {
    /// Queue of recompilation tasks ready to be installed.
    pub queue: deque<*mut TurbofanCompilationJob>,
    /// Used for job based recompilation which has multiple producers on
    /// different threads.
    pub mutex: Mutex,
}

impl OptimizingCompileOutputQueue {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).queue = deque::<*mut TurbofanCompilationJob>::new();
        Mutex::construct(&raw mut (*this).mutex);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Mutex::destroy(&raw mut (*this).mutex);
        deque::<*mut TurbofanCompilationJob>::destroy::<64, 64>(&raw mut (*this).queue);
    }
}

/// OptimizingCompileDispatcher is an isolate-specific class to enqueue Turbofan
/// compilation jobs and retrieve results.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileDispatcher {
    pub isolate: *mut Isolate,
    pub task_executor: *mut OptimizingCompileTaskExecutor,
    pub output_queue: OptimizingCompileOutputQueue,
    pub finalize: bool,
}

impl OptimizingCompileDispatcher {
    /// Returns true if there is space available in the input queue.
    #[inline]
    pub unsafe fn is_queue_available(this: *mut Self) -> bool {
        OptimizingCompileInputQueue::is_available(Self::input_queue(this))
    }

    #[inline]
    pub unsafe fn enabled() -> bool { (*V8_FLAGS.p()).concurrent_recompilation.to_bool() }

    /// Whether to finalize and thus install the optimized code.  Defaults to true.
    /// Only set to false for testing (where finalization is then manually
    /// requested using %finalize_optimization) and when compiling embedded builtins
    /// concurrently. For the latter, builtins are installed manually using
    /// install_generated_builtins().
    #[inline]
    pub unsafe fn finalize(this: *const Self) -> bool { (*this).finalize }

    #[inline]
    pub unsafe fn set_finalize(this: *mut Self, finalize: bool) {
        check!(!Self::has_jobs(this), c"!HasJobs()");
        (*this).finalize = finalize;
    }

    #[inline]
    pub unsafe fn input_queue(this: *mut Self) -> *mut OptimizingCompileInputQueue {
        &raw mut (*(*this).task_executor).input_queue
    }
}

impl rt::Destroy for OptimizingCompileDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptimizingCompileDispatcher) { OptimizingCompileDispatcher::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileTaskExecutorCompileTask {
    pub base: JobTask,
    pub task_executor: *mut OptimizingCompileTaskExecutor,
}

impl OptimizingCompileTaskExecutorCompileTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JobTask::destroy(this as *mut JobTask); }

    #[inline]
    pub unsafe fn new(task_executor: *mut OptimizingCompileTaskExecutor) -> Self {
        let mut this = Self { base: JobTask::new(), task_executor };
        this.base.vptr = &raw const OPTIMIZING_COMPILE_TASK_EXECUTOR_COMPILE_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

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

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        let num_tasks = OptimizingCompileInputQueue::length(&raw mut (*(*this).task_executor).input_queue)
            .wrapping_add(worker_count);
        num_tasks.min(<UniqueArray<OptimizingCompileTaskState>>::size(&raw const (*(*this).task_executor).task_states))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileTaskExecutorCompileTaskVtable {
    pub destroy: unsafe fn(*mut OptimizingCompileTaskExecutorCompileTask),
    pub delete: unsafe fn(*mut OptimizingCompileTaskExecutorCompileTask),
    pub run: unsafe fn(*mut OptimizingCompileTaskExecutorCompileTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const OptimizingCompileTaskExecutorCompileTask, usize) -> usize,
}

pub static OPTIMIZING_COMPILE_TASK_EXECUTOR_COMPILE_TASK_VTABLE: rt::Const<(
    rt::VTable<OptimizingCompileTaskExecutorCompileTaskVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OptimizingCompileTaskExecutorCompileTaskVtable {
        destroy: OptimizingCompileTaskExecutorCompileTask::destroy,
        delete: |p0| unsafe {
            OptimizingCompileTaskExecutorCompileTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: OptimizingCompileTaskExecutorCompileTask::run,
        get_max_concurrency: OptimizingCompileTaskExecutorCompileTask::get_max_concurrency,
    },
},));

impl OptimizingCompileTaskExecutor {
    pub unsafe fn construct(this: *mut Self) {
        OptimizingCompileInputQueue::construct(
            &raw mut (*this).input_queue,
            (*V8_FLAGS.p()).concurrent_recompilation_queue_length.to_i32(),
        );
        (*this).recompilation_delay = (*V8_FLAGS.p()).concurrent_recompilation_delay.to_i32();
        (*this).job_handle = UniquePtrJobHandle::new();
        (*this).task_states = <UniqueArray<OptimizingCompileTaskState>>::new();
        (*this).is_initialized = false;
    }
}

impl Construct for OptimizingCompileTaskExecutor {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { OptimizingCompileTaskExecutor::construct(this) }
}

impl OptimizingCompileTaskExecutor {
    pub unsafe fn destroy(this: *mut Self) {
        <UniqueArray<OptimizingCompileTaskState>>::destroy_optimizing_compile_task_state(&raw mut (*this).task_states);
        UniquePtrJobHandle::destroy::<(), (), ()>(&raw mut (*this).job_handle);
        OptimizingCompileInputQueue::destroy(&raw mut (*this).input_queue);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for OptimizingCompileTaskExecutor {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { OptimizingCompileTaskExecutor::destroy(this) }
}

impl OptimizingCompileTaskExecutor {
    /// Creates Job with post_job.
    pub unsafe fn ensure_started(this: *mut Self) {
        if (*this).is_initialized {
            return;
        }
        (*this).is_initialized = true;
        if (*V8_FLAGS.p()).concurrent_recompilation.to_bool() || (*V8_FLAGS.p()).concurrent_builtin_generation.to_bool()
        {
            let max_tasks: i32 = if (*V8_FLAGS.p()).concurrent_turbofan_max_threads.to_u32() == 0 {
                let object = V8::get_current_platform();
                ((**(object as *const *const PlatformVtable)).number_of_worker_threads)(object)
            } else {
                (*V8_FLAGS.p()).concurrent_turbofan_max_threads.to_u32() as i32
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
            UniquePtrJobHandle::assign_move::<(), ()>(&raw mut (*this).job_handle, &mut rt::scoped(Platform::post_job(V8::get_current_platform(), Self::TASK_PRIORITY, UniquePtrJobTask::from_unique_ptr::<UniquePtrCompileTask_2, OptimizingCompileTaskExecutorCompileTask>(&mut rt::scoped(make_unique::<OptimizingCompileTaskExecutorCompileTask>(OptimizingCompileTaskExecutorCompileTask::new(this))).0), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_316_VALUE.p() }))).0);
        }
    }

    /// Destroys the Job. Invoked after the last isolate in the IsolateGroup tears
    /// down.
    pub unsafe fn stop(this: *mut Self) {
        if (*this).job_handle.to_bool() {
            // Cancel all running tasks.
            let object = (*this).job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).cancel)(object);
            UniquePtrJobHandle::reset_job_handle(&raw mut (*this).job_handle, std::ptr::null_mut::<JobHandle>());
        }
        (*this).is_initialized = false;
    }

    /// Gets the next job from the input queue.
    pub unsafe fn next_input(
        this: *mut Self,
        task_state: *mut OptimizingCompileTaskState,
    ) -> *mut TurbofanCompilationJob {
        OptimizingCompileInputQueue::dequeue(&raw mut (*this).input_queue, task_state)
    }

    /// Gets the next job from the input queue but only if the job is also for the
    /// same isolate as in the given `OptimizingCompileTaskState`.
    pub unsafe fn next_input_if_isolate_matches(
        this: *mut Self,
        task_state: *mut OptimizingCompileTaskState,
    ) -> *mut TurbofanCompilationJob {
        OptimizingCompileInputQueue::dequeue_if_isolate_matches(&raw mut (*this).input_queue, task_state)
    }

    /// Invokes and runs Turbofan for this particular job.
    pub unsafe fn run_compilation_job(
        this: *mut Self,
        task_state: *mut OptimizingCompileTaskState,
        isolate: *mut Isolate,
        local_isolate: *mut LocalIsolate,
        job: *mut TurbofanCompilationJob,
    ) {
        rt::object!(timer = TimerEventScope::<TimerEventRecompileConcurrent>::construct(isolate));
        if (*this).recompilation_delay != 0 {
            OS::sleep(TimeDelta::from_milliseconds((*this).recompilation_delay as isize));
        }
        // The function may have already been optimized by OSR.  Simply continue.
        OptimizedCompilationJob::execute_job(
            job as *mut OptimizedCompilationJob,
            LocalIsolate::runtime_call_stats(local_isolate),
            local_isolate,
        );
        // Prevent an unused-variable error.
        // Remove the job first from task_state before adding it to the output queue.
        // As soon as the job is in the output queue it could be deleted any moment.
        Self::reset_job(this, task_state);
        OptimizingCompileDispatcher::queue_finished_job(Isolate::optimizing_compile_dispatcher(isolate), job);
    }

    /// Returns true when one of the currently running compilation tasks is
    /// operating on the given isolate. If the return value is false, the caller
    /// can also assume that no LocalHeap/LocalIsolate exists for the isolate
    /// anymore as well.
    pub unsafe fn is_task_running_for_isolate(this: *mut Self, isolate: *mut Isolate) -> bool {
        for task_state in rt::each(
            <UniqueArray<OptimizingCompileTaskState>>::begin(&raw const (*this).task_states),
            <UniqueArray<OptimizingCompileTaskState>>::end(&raw const (*this).task_states),
        ) {
            if (*task_state).isolate == isolate {
                return true;
            }
        }
        false
    }

    /// Returns true if there exists a currently running or queued compilation job
    /// for this isolate..
    pub unsafe fn has_compilation_jobs_for_isolate(this: *mut Self, isolate: *mut Isolate) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::from_mutex(&raw mut (*this).input_queue.mutex));
        OptimizingCompileInputQueue::has_job_for_isolate(&raw mut (*this).input_queue, isolate)
            || Self::is_task_running_for_isolate(this, isolate)
    }

    /// Clears the state for a task/thread once it is done with a job. This mainly
    /// clears the current isolate for this task. Only invoke this after the
    /// LocalHeap/LocalIsolate for this thread was destroyed as well.
    pub unsafe fn clear_task_state(this: *mut Self, task_state: *mut OptimizingCompileTaskState) {
        let _guard = rt::scoped(LockGuard::<Mutex>::from_mutex(&raw mut (*this).input_queue.mutex));
        (*task_state).isolate = std::ptr::null_mut::<Isolate>();
        ConditionVariable::notify_all(&raw mut (*this).input_queue.task_finished);
    }

    pub unsafe fn reset_job(this: *mut Self, task_state: *mut OptimizingCompileTaskState) {
        let _guard = rt::scoped(LockGuard::<Mutex>::from_mutex(&raw mut (*this).input_queue.mutex));
        (*task_state).job = std::ptr::null_mut::<TurbofanCompilationJob>();
    }

    /// Tries to append a new compilation job to the input queue. This may fail if
    /// the input queue was already full.
    pub unsafe fn try_queue_for_optimization(this: *mut Self, job: *mut UniquePtrTurbofanCompilationJob) -> bool {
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
            if (*V8_FLAGS.p()).trace_concurrent_recompilation.to_bool() {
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

    /// Waits until all running and queued compilation jobs for this isolate are
    /// done.
    pub unsafe fn wait_until_compilation_jobs_done_for_isolate(this: *mut Self, isolate: *mut Isolate) {
        // Once we have ensured that no task is working on the given isolate, we also
        // know that there are no more LocalHeaps for this isolate from CompileTask.
        // This is because CompileTask::Run() only updates the isolate once the
        // LocalIsolate/LocalHeap for it was destroyed.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).input_queue.mutex));
        while OptimizingCompileInputQueue::has_job_for_isolate(&raw mut (*this).input_queue, isolate)
            || Self::is_task_running_for_isolate(this, isolate)
        {
            ConditionVariable::wait(&raw mut (*this).input_queue.task_finished, &raw mut (*this).input_queue.mutex);
        }
    }

    /// Cancels all running compilation jobs for this isolate and then waits until
    /// they stop running.
    pub unsafe fn cancel_compilation_jobs_for_isolate(this: *mut Self, isolate: *mut Isolate) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).input_queue.mutex));
        for task_state in rt::each(
            <UniqueArray<OptimizingCompileTaskState>>::begin(&raw const (*this).task_states),
            <UniqueArray<OptimizingCompileTaskState>>::end(&raw const (*this).task_states),
        ) {
            if (*task_state).isolate == isolate && !(*task_state).job.is_null() {
                TurbofanCompilationJob::cancel((*task_state).job);
            }
        }
    }
}

impl OptimizingCompileDispatcher {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, task_executor: *mut OptimizingCompileTaskExecutor) {
        (*this).isolate = isolate;
        (*this).task_executor = task_executor;
        OptimizingCompileOutputQueue::construct(&raw mut (*this).output_queue);
        (*this).finalize = true;
    }

    pub unsafe fn destroy(this: *mut Self) { OptimizingCompileOutputQueue::destroy(&raw mut (*this).output_queue); }

    pub unsafe fn queue_finished_job(this: *mut Self, job: *mut TurbofanCompilationJob) {
        OptimizingCompileOutputQueue::enqueue(&raw mut (*this).output_queue, job);
        if Self::finalize(this) {
            StackGuard::request_install_code(Isolate::stack_guard((*this).isolate));
        }
    }

    pub unsafe fn flush_output_queue(this: *mut Self) {
        loop {
            rt::scoped!(
                UniquePtrTurbofanCompilationJob,
                job = OptimizingCompileOutputQueue::dequeue(&raw mut (*this).output_queue)
            );
            if !job.to_bool() {
                break;
            }
            Compiler::dispose_turbofan_compilation_job((*this).isolate, job.get());
        }
    }

    pub unsafe fn finish_tear_down(this: *mut Self) {
        OptimizingCompileTaskExecutor::wait_until_compilation_jobs_done_for_isolate(
            (*this).task_executor,
            (*this).isolate,
        );
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        Self::flush_output_queue(this);
    }

    pub unsafe fn flush_input_queue(this: *mut Self) {
        OptimizingCompileInputQueue::flush_jobs_for_isolate(Self::input_queue(this), (*this).isolate);
    }

    /// Waits until all running and queued compilation jobs have finished.
    pub unsafe fn wait_until_compilation_jobs_done(this: *mut Self) {
        LocalIsolate::execute_main_thread_while_parked::<WaitUntilCompilationJobsDoneClosure>(
            Isolate::main_thread_local_isolate((*this).isolate),
            WaitUntilCompilationJobsDoneClosure { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WaitUntilCompilationJobsDoneClosure {
    pub this_: *mut OptimizingCompileDispatcher,
}

impl WaitUntilCompilationJobsDoneClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        OptimizingCompileTaskExecutor::wait_until_compilation_jobs_done_for_isolate(
            (*(*this).this_).task_executor,
            (*(*this).this_).isolate,
        );
    }
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self);
}

impl Call_2 for WaitUntilCompilationJobsDoneClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { WaitUntilCompilationJobsDoneClosure::call(this) }
}

impl OptimizingCompileDispatcher {
    pub unsafe fn flush_queues(this: *mut Self, blocking_behavior: BlockingBehavior) {
        Self::flush_input_queue(this);
        OptimizingCompileTaskExecutor::cancel_compilation_jobs_for_isolate((*this).task_executor, (*this).isolate);
        if matches!(blocking_behavior, BlockingBehavior::Block) {
            Self::wait_until_compilation_jobs_done(this);
        }
        Self::flush_output_queue(this);
    }

    /// Flushes input and output queue for compilation jobs. If blocking behavior
    /// is used, it will also wait until the running compilation jobs are done
    /// before flushing the output queue.
    pub unsafe fn flush(this: *mut Self, blocking_behavior: BlockingBehavior) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        Self::flush_queues(this, blocking_behavior);
        if (*V8_FLAGS.p()).trace_concurrent_recompilation.to_bool() {
            print_f(
                c"  ** Flushed concurrent recompilation queues. (mode: %s)\n".as_ptr(),
                rt::va!(if matches!(blocking_behavior, BlockingBehavior::Block) {
                    c"blocking".as_ptr()
                } else {
                    c"non blocking".as_ptr()
                }),
            );
        }
    }

    pub unsafe fn start_tear_down(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        Self::flush_input_queue(this);
        OptimizingCompileTaskExecutor::cancel_compilation_jobs_for_isolate((*this).task_executor, (*this).isolate);
    }

    pub unsafe fn install_optimized_functions(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        loop {
            rt::scoped!(
                UniquePtrTurbofanCompilationJob,
                job = OptimizingCompileOutputQueue::dequeue(&raw mut (*this).output_queue)
            );
            if !job.to_bool() {
                break;
            }
            let info = TurbofanCompilationJob::compilation_info(job.arrow());
            let function = DirectHandle::<JSFunction>::with_object(
                OptimizedCompilationInfo::closure(info).deref(),
                (*this).isolate,
            );
            // If another racing task has already finished compiling and installing the
            // requested code kind on the function, throw out the current job.
            if !OptimizedCompilationInfo::is_osr(info)
                && JSFunction::has_available_code_kind(
                    function.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<Isolate>((*this).isolate),
                    OptimizedCompilationInfo::code_kind(info),
                )
            {
                if (*V8_FLAGS.p()).trace_concurrent_recompilation.to_bool() {
                    print_f(c"  ** Aborting compilation for ".as_ptr(), rt::va!());
                    short_print::<{ HeapObjectReferenceType::STRONG as i32 }>(function.deref().base.base, *stdout.p());
                    print_f(c" as it has already been optimized.\n".as_ptr(), rt::va!());
                }
                Compiler::dispose_turbofan_compilation_job((*this).isolate, job.get());
                continue;
            }
            // Discard code compiled for a discarded native context without
            // finalization.
            if NativeContext::is_detached(JSFunction::native_context(function.arrow().arrow().arrow()).arrow()) {
                Compiler::dispose_turbofan_compilation_job((*this).isolate, job.get());
                continue;
            }
            Compiler::finalize_turbofan_compilation_job(job.get(), (*this).isolate);
        }
    }

    pub unsafe fn install_optimized_functions_if_ready(
        this: *mut Self,
        function: DirectHandle<JSFunction>,
        osr_offset: optional<BytecodeOffset>,
    ) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        if OptimizingCompileOutputQueue::is_job_ready(&raw mut (*this).output_queue, function, osr_offset) {
            Self::install_optimized_functions(this);
        }
    }

    /// Install generated builtins in the output queue in contiguous finalization
    /// order, starting with installed_count. Returns the finalization order of the
    /// last job that was finalized.
    pub unsafe fn install_generated_builtins(this: *mut Self, installed_count: i32) -> i32 {
        OptimizingCompileOutputQueue::install_generated_builtins(
            &raw mut (*this).output_queue,
            (*this).isolate,
            installed_count,
        )
    }

    /// This method must be called on the main thread.
    pub unsafe fn has_jobs(this: *mut Self) -> bool {
        if OptimizingCompileTaskExecutor::has_compilation_jobs_for_isolate((*this).task_executor, (*this).isolate) {
            return true;
        }
        !OptimizingCompileOutputQueue::empty(&raw const (*this).output_queue)
    }

    /// Tries to append the compilation job to the input queue. Takes ownership of
    /// |job| if successful. Fails if the input queue is already full.
    pub unsafe fn try_queue_for_optimization(this: *mut Self, job: *mut UniquePtrTurbofanCompilationJob) -> bool {
        OptimizingCompileTaskExecutor::try_queue_for_optimization((*this).task_executor, job)
    }

    pub unsafe fn prioritize(this: *mut Self, function: Tagged<SharedFunctionInfo>) {
        OptimizingCompileInputQueue::prioritize(Self::input_queue(this), (*this).isolate, function);
    }
}

impl OptimizingCompileInputQueue {
    pub unsafe fn prioritize(this: *mut Self, isolate: *mut Isolate, function: Tagged<SharedFunctionInfo>) {
        // Ensure that we only run this method on the main thread. This makes sure
        // that we never dereference handles during a safepoint.
        let _access = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let it = find_if_turbofan_compilation_job::<OptimizingCompileInputQueuePrioritizeClosure_2>(
            deque::<*mut TurbofanCompilationJob>::begin::<64>(&raw mut (*this).queue),
            deque::<*mut TurbofanCompilationJob>::end::<64>(&raw mut (*this).queue),
            OptimizingCompileInputQueuePrioritizeClosure_2 { isolate, function },
        );
        if !eq::<*mut TurbofanCompilationJob>(
            it,
            deque::<*mut TurbofanCompilationJob>::end::<64>(&raw mut (*this).queue),
        ) {
            let first_for_isolate = find_if_turbofan_compilation_job::<OptimizingCompileInputQueuePrioritizeClosure>(
                deque::<*mut TurbofanCompilationJob>::begin::<64>(&raw mut (*this).queue),
                deque::<*mut TurbofanCompilationJob>::end::<64>(&raw mut (*this).queue),
                OptimizingCompileInputQueuePrioritizeClosure { isolate },
            );
            iter_swap_ptr___deque_iterator::<TurbofanCompilationJob>(it, first_for_isolate);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileInputQueuePrioritizeClosure_2 {
    pub isolate: *mut Isolate,
    pub function: Tagged<SharedFunctionInfo>,
}

impl OptimizingCompileInputQueuePrioritizeClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, job: *mut TurbofanCompilationJob) -> bool {
        // Early bailout to avoid dereferencing handles from other
        // isolates. The other isolate could be in a safepoint/GC
        // and dereferencing the handle is therefore invalid.
        if TurbofanCompilationJob::isolate(job) != (*this).isolate {
            return false;
        }
        OptimizedCompilationInfo::shared_info(TurbofanCompilationJob::compilation_info(job))
            .deref()
            .base
            .base
            .eq((*this).function.base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileInputQueuePrioritizeClosure {
    pub isolate: *mut Isolate,
}

impl OptimizingCompileInputQueuePrioritizeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, job: *mut TurbofanCompilationJob) -> bool {
        TurbofanCompilationJob::isolate(job) == (*this).isolate
    }
}

impl minimize_command::Call<*mut TurbofanCompilationJob, bool, 0, (), 0>
    for OptimizingCompileInputQueuePrioritizeClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, job: *mut TurbofanCompilationJob) -> bool {
        OptimizingCompileInputQueuePrioritizeClosure_2::call(this, job)
    }
}

impl minimize_command::Call<*mut TurbofanCompilationJob, bool, 0, (), 0>
    for OptimizingCompileInputQueuePrioritizeClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, job: *mut TurbofanCompilationJob) -> bool {
        OptimizingCompileInputQueuePrioritizeClosure::call(this, job)
    }
}

impl OptimizingCompileInputQueue {
    pub unsafe fn flush_jobs_for_isolate(this: *mut Self, isolate: *mut Isolate) {
        // Destructing a Turbofan job may end up back in this queue via scheduling
        // APIs. We use `to_delete` to ensure that jobs are deleted outside of the
        // `mutex` lock.
        rt::scoped!(VectorTurbofanCompilationJob, to_delete = VectorTurbofanCompilationJob::new());
        {
            let _access = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
            erase_if(&raw mut (*this).queue, FlushJobsForIsolateClosure { isolate, to_delete: &raw mut to_delete });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlushJobsForIsolateClosure {
    pub isolate: *mut Isolate,
    pub to_delete: *mut VectorTurbofanCompilationJob,
}

impl FlushJobsForIsolateClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut job: *mut TurbofanCompilationJob) -> bool {
        if TurbofanCompilationJob::isolate(job) != (*this).isolate {
            return false;
        }
        Compiler::dispose_turbofan_compilation_job((*this).isolate, job);
        VectorTurbofanCompilationJob::emplace_back_17::<
            TurbofanCompilationJob,
            default_delete<TurbofanCompilationJob>,
            (),
            (),
        >((*this).to_delete, &raw mut job);
        true
    }
}

impl minimize_command::Call<*mut TurbofanCompilationJob, bool, 0, (), 0> for FlushJobsForIsolateClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, job: *mut TurbofanCompilationJob) -> bool {
        FlushJobsForIsolateClosure::call(this, job)
    }
}

impl OptimizingCompileInputQueue {
    pub unsafe fn has_job_for_isolate(this: *mut Self, isolate: *mut Isolate) -> bool {
        !eq::<*mut TurbofanCompilationJob>(
            find_if_turbofan_compilation_job::<HasJobForIsolateClosure>(
                deque::<*mut TurbofanCompilationJob>::begin::<64>(&raw mut (*this).queue),
                deque::<*mut TurbofanCompilationJob>::end::<64>(&raw mut (*this).queue),
                HasJobForIsolateClosure { isolate },
            ),
            deque::<*mut TurbofanCompilationJob>::end::<64>(&raw mut (*this).queue),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasJobForIsolateClosure {
    pub isolate: *mut Isolate,
}

impl HasJobForIsolateClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, job: *mut TurbofanCompilationJob) -> bool {
        TurbofanCompilationJob::isolate(job) == (*this).isolate
    }
}

impl minimize_command::Call<*mut TurbofanCompilationJob, bool, 0, (), 0> for HasJobForIsolateClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, job: *mut TurbofanCompilationJob) -> bool {
        HasJobForIsolateClosure::call(this, job)
    }
}

impl OptimizingCompileInputQueue {
    pub unsafe fn dequeue(this: *mut Self, task_state: *mut OptimizingCompileTaskState) -> *mut TurbofanCompilationJob {
        let _access = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        if deque::<*mut TurbofanCompilationJob>::empty(&raw const (*this).queue) {
            return std::ptr::null_mut::<TurbofanCompilationJob>();
        }
        let job = *deque::<*mut TurbofanCompilationJob>::front::<64>(&raw mut (*this).queue);
        deque::<*mut TurbofanCompilationJob>::pop_front::<64>(&raw mut (*this).queue);
        (*task_state).isolate = TurbofanCompilationJob::isolate(job);
        (*task_state).job = job;
        job
    }

    pub unsafe fn dequeue_if_isolate_matches(
        this: *mut Self,
        task_state: *mut OptimizingCompileTaskState,
    ) -> *mut TurbofanCompilationJob {
        let _access = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        if deque::<*mut TurbofanCompilationJob>::empty(&raw const (*this).queue) {
            return std::ptr::null_mut::<TurbofanCompilationJob>();
        }
        let job = *deque::<*mut TurbofanCompilationJob>::front::<64>(&raw mut (*this).queue);
        if TurbofanCompilationJob::isolate(job) != (*task_state).isolate {
            return std::ptr::null_mut::<TurbofanCompilationJob>();
        }
        (*task_state).job = job;
        deque::<*mut TurbofanCompilationJob>::pop_front::<64>(&raw mut (*this).queue);
        job
    }

    pub unsafe fn enqueue(this: *mut Self, job: *mut UniquePtrTurbofanCompilationJob) -> bool {
        let _access = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        if deque::<*mut TurbofanCompilationJob>::size(&raw const (*this).queue) < (*this).capacity {
            deque::<*mut TurbofanCompilationJob>::push_back_move::<64>(
                &raw mut (*this).queue,
                &mut UniquePtrTurbofanCompilationJob::release(job),
            );
            true
        } else {
            false
        }
    }
}

impl OptimizingCompileOutputQueue {
    pub unsafe fn enqueue(this: *mut Self, job: *mut TurbofanCompilationJob) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        deque::<*mut TurbofanCompilationJob>::push_back::<64>(&raw mut (*this).queue, &raw const job);
    }

    pub unsafe fn dequeue(this: *mut Self) -> UniquePtrTurbofanCompilationJob {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        if deque::<*mut TurbofanCompilationJob>::empty(&raw const (*this).queue) {
            return UniquePtrTurbofanCompilationJob::new();
        }
        let mut job = UniquePtrTurbofanCompilationJob::with_p(*deque::<*mut TurbofanCompilationJob>::front::<64>(
            &raw mut (*this).queue,
        ));
        let _job = rt::guard(&raw mut job);
        deque::<*mut TurbofanCompilationJob>::pop_front::<64>(&raw mut (*this).queue);
        core::mem::forget(_job);
        job
    }

    pub unsafe fn is_job_ready(
        this: *mut Self,
        function: DirectHandle<JSFunction>,
        mut osr_offset: optional<BytecodeOffset>,
    ) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let mut it = deque::<*mut TurbofanCompilationJob>::begin::<64>(&raw mut (*this).queue);
        while !eq::<*mut TurbofanCompilationJob>(
            it,
            deque::<*mut TurbofanCompilationJob>::end::<64>(&raw mut (*this).queue),
        ) {
            let job = *it.deref();
            let info = TurbofanCompilationJob::compilation_info(job);
            if OptimizedCompilationInfo::closure(info).deref().base.base.eq(function.deref().base.base) {
                if !osr_offset.to_bool()
                    || (OptimizedCompilationInfo::is_osr(info)
                        && OptimizedCompilationInfo::osr_offset(info)
                            .eq(*optional::<BytecodeOffset>::deref_mut(&raw mut osr_offset)))
                {
                    return true;
                }
            }
            DequeIteratorTurbofanCompilationJobPtrRef::inc::<64>(&raw mut it);
        }
        false
    }

    pub unsafe fn size(this: *const Self) -> usize {
        deque::<*mut TurbofanCompilationJob>::size(&raw const (*this).queue)
    }

    pub unsafe fn empty(this: *const Self) -> bool {
        deque::<*mut TurbofanCompilationJob>::empty(&raw const (*this).queue)
    }

    pub unsafe fn install_generated_builtins(this: *mut Self, isolate: *mut Isolate, mut installed_count: i32) -> i32 {
        // Builtin generation needs to be deterministic, meaning heap allocations must
        // happen in a deterministic order. To ensure determinism with concurrent
        // compilation, only finalize contiguous builtins in ascending order of their
        // finalization order, which is set at job creation time.

        check!(Isolate::is_generating_embedded_builtins(isolate), c"isolate->IsGeneratingEmbeddedBuiltins()");
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        sort_with_comp::<
            DequeIteratorTurbofanCompilationJobPtrRef,
            InstallGeneratedBuiltinsClosure,
            DequeIteratorTurbofanCompilationJobPtrRef,
            (),
            UnwrapIterImplFalse<DequeIteratorTurbofanCompilationJobPtrRef>,
        >(
            deque::<*mut TurbofanCompilationJob>::begin::<64>(&raw mut (*this).queue),
            deque::<*mut TurbofanCompilationJob>::end::<64>(&raw mut (*this).queue),
            InstallGeneratedBuiltinsClosure { _empty: 0 },
        );
        while !deque::<*mut TurbofanCompilationJob>::empty(&raw const (*this).queue) {
            let object = *deque::<*mut TurbofanCompilationJob>::front::<64>(&raw mut (*this).queue)
                as *const TurbofanCompilationJob;
            let current: i32 = ((**(object as *const *const TurbofanCompilationJobVtable)).finalize_order)(object);
            check_eq!(installed_count, current, c"installed_count == current");
            rt::scoped!(
                UniquePtrTurbofanCompilationJob,
                job = UniquePtrTurbofanCompilationJob::with_p(*deque::<*mut TurbofanCompilationJob>::front::<64>(
                    &raw mut (*this).queue
                ))
            );
            deque::<*mut TurbofanCompilationJob>::pop_front::<64>(&raw mut (*this).queue);
            let _cmp = cmp_eq_impl_compilation_job_status(
                CompilationJobStatus::SUCCEEDED,
                OptimizedCompilationJob::finalize_job(job.arrow() as *mut OptimizedCompilationJob, isolate),
            );
            rt::check!(_cmp, v8_fatal, c"CompilationJob::SUCCEEDED == job->FinalizeJob(isolate)");
            installed_count = current.wrapping_add(1);
        }
        installed_count
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstallGeneratedBuiltinsClosure {
    pub _empty: u8,
}

impl InstallGeneratedBuiltinsClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        job1: *const TurbofanCompilationJob,
        job2: *const TurbofanCompilationJob,
    ) -> bool {
        ((**(job1 as *const *const TurbofanCompilationJobVtable)).finalize_order)(job1)
            < ((**(job2 as *const *const TurbofanCompilationJobVtable)).finalize_order)(job2)
    }
}

pub trait Call<T>: Sized {
    unsafe fn call(this: *const Self, a: *const T, b: *const T) -> bool;
}

impl Call<TurbofanCompilationJob> for InstallGeneratedBuiltinsClosure {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        job1: *const TurbofanCompilationJob,
        job2: *const TurbofanCompilationJob,
    ) -> bool {
        InstallGeneratedBuiltinsClosure::call(this, job1, job2)
    }
}
