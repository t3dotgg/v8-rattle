// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler-dispatcher/optimizing-compile-dispatcher.cc, src/compiler-dispatcher/optimizing-compile-dispatcher.h

use crate::imports::stdout;
use crate::include::v8_platform::{
    JobDelegate, JobDelegate_vtable, JobHandle, JobHandle_vtable, JobTask, Platform, Platform_vtable, TaskPriority,
    task_priority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::find_if::{find_if_0d73, find_if_7878, find_if_c9a1};
use crate::lib::__algorithm::iter_swap::__Cr_iter_swap_T_T_23_054df;
use crate::lib::__algorithm::sort::sort_9c35;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, make_unique_T_712, unique_ptr_JobHandle, unique_ptr_TurbofanCompilationJob,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::vector_d191;
use crate::lib::deque::{__Cr_deque_04573, __Cr_op_eq_T_T_4611b, __deque_iterator_31f5};
use crate::lib::source_location::{__Cr_source_location___impl_value_fbb30, source_location};
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{OS, Stack, Stack_PreventNonDefaultParameters};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::unique_array::UniqueArray;
use crate::src::codegen::compiler::{
    CompilationJob, Compiler, OptimizedCompilationJob, TurbofanCompilationJob, TurbofanCompilationJob_vtable,
};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::{BlockingBehavior, blocking_behavior, thread_kind};
use crate::src::copies::lib::deque::erase_if_4146;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::init::v8::V8;
use crate::src::logging::log::{TimerEventRecompileConcurrent, TimerEventScope};
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::tagged_impl::ShortPrint__IO_FILE_ptr;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::{BytecodeOffset, PrintF};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileTaskExecutor_CompileTask {
    pub base: JobTask,
    pub task_executor_: *mut OptimizingCompileTaskExecutor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileTaskExecutor_CompileTask_vtable {
    pub destroy: unsafe fn(*mut OptimizingCompileTaskExecutor_CompileTask),
    pub delete: unsafe fn(*mut OptimizingCompileTaskExecutor_CompileTask),
    pub Run: unsafe fn(*mut OptimizingCompileTaskExecutor_CompileTask, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const OptimizingCompileTaskExecutor_CompileTask, usize) -> usize,
}

pub static OptimizingCompileTaskExecutor_CompileTask_VTABLE: rt::Const<(
    rt::VTable<OptimizingCompileTaskExecutor_CompileTask_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OptimizingCompileTaskExecutor_CompileTask_vtable {
        destroy: OptimizingCompileTaskExecutor_CompileTask::dtor,
        delete: |p0| unsafe {
            OptimizingCompileTaskExecutor_CompileTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: OptimizingCompileTaskExecutor_CompileTask::Run,
        GetMaxConcurrency: OptimizingCompileTaskExecutor_CompileTask::GetMaxConcurrency,
    },
},));

impl OptimizingCompileTaskExecutor_CompileTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JobTask::dtor(this as *mut JobTask); }

    #[inline]
    pub unsafe fn new(task_executor: *mut OptimizingCompileTaskExecutor) -> Self {
        let mut this = Self { base: JobTask::new(), task_executor_: task_executor };
        this.base.vptr = &raw const OptimizingCompileTaskExecutor_CompileTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        let task_state =
            UniqueArray::<OptimizingCompileTaskState, *mut OptimizingCompileTaskState>::base_op_index_usize_const_9276d(
                &raw const (*(*this).task_executor_).task_states_,
                ((**(delegate as *const *const JobDelegate_vtable)).GetTaskId)(delegate) as usize,
            );
        let mut should_yield: bool = ((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate);
        while !should_yield {
            // NextInput() sets the isolate for task_state to job->isolate() while
            // holding the lock.
            let mut job = OptimizingCompileTaskExecutor::NextInput((*this).task_executor_, task_state);
            if job.is_null() {
                break;
            }
            let isolate = TurbofanCompilationJob::isolate(job);
            {
                // Note that LocalIsolate's lifetime is shorter than the isolate value
                // in task_state which is only cleared after this LocalIsolate instance
                // was destroyed.
                rt::local!(local_isolate, LocalIsolate);
                LocalIsolate::ctor(
                    local_isolate,
                    isolate,
                    thread_kind::kBackground,
                    Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
                );
                let _local_isolate = rt::guard(local_isolate);
                loop {
                    OptimizingCompileTaskExecutor::RunCompilationJob(
                        (*this).task_executor_,
                        task_state,
                        isolate,
                        local_isolate,
                        job,
                    );
                    should_yield = ((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate);
                    if should_yield {
                        break;
                    }
                    // Reuse the LocalIsolate if the next worklist item has the same
                    // isolate.
                    job = OptimizingCompileTaskExecutor::NextInputIfIsolateMatches((*this).task_executor_, task_state);
                    if job.is_null() {
                        break;
                    }
                }
            }
            // Reset the isolate in the task state to nullptr. Only do this after the
            // LocalIsolate was destroyed. This invariant is used by
            // WaitUntilTasksStoppedForIsolate() to ensure all tasks are stopped for
            // an isolate.
            OptimizingCompileTaskExecutor::ClearTaskState((*this).task_executor_, task_state);
        }
        // Here we are allowed to read the isolate without holding a lock because
        // only this thread here will ever change this field and the main thread
        // will only ever read it.
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, worker_count: usize) -> usize {
        let num_tasks = OptimizingCompileInputQueue::Length(&raw mut (*(*this).task_executor_).input_queue_)
            .wrapping_add(worker_count);
        num_tasks.min(UniqueArray::<OptimizingCompileTaskState, *mut OptimizingCompileTaskState>::size(
            &raw const (*(*this).task_executor_).task_states_,
        ))
    }
}

impl OptimizingCompileTaskExecutor {
    pub unsafe fn ctor(this: *mut Self) {
        OptimizingCompileInputQueue::ctor(
            &raw mut (*this).input_queue_,
            (*v8_flags.p()).concurrent_recompilation_queue_length.to_i32(),
        );
        (*this).recompilation_delay_ = (*v8_flags.p()).concurrent_recompilation_delay.to_i32();
        (*this).job_handle_ = unique_ptr_JobHandle::new_157();
        (*this).task_states_ =
            UniqueArray::<OptimizingCompileTaskState, *mut OptimizingCompileTaskState>::base_new_491a7();
        (*this).is_initialized_ = false;
    }

    pub unsafe fn dtor(this: *mut Self) {
        UniqueArray::<OptimizingCompileTaskState, *mut OptimizingCompileTaskState>::base_dtor_f33b6(
            &raw mut (*this).task_states_,
        );
        unique_ptr_JobHandle::__Cr_dtor_1a1d1(&raw mut (*this).job_handle_);
        OptimizingCompileInputQueue::dtor(&raw mut (*this).input_queue_);
    }

    /// Creates Job with PostJob.
    pub unsafe fn EnsureStarted(this: *mut Self) {
        if (*this).is_initialized_ {
            return;
        }
        (*this).is_initialized_ = true;
        if (*v8_flags.p()).concurrent_recompilation.to_bool() || (*v8_flags.p()).concurrent_builtin_generation.to_bool()
        {
            let max_tasks: i32 = if (*v8_flags.p()).concurrent_turbofan_max_threads.to_u32() == 0 {
                let this_1 = V8::GetCurrentPlatform();
                ((**(this_1 as *const *const Platform_vtable)).NumberOfWorkerThreads)(this_1)
            } else {
                (*v8_flags.p()).concurrent_turbofan_max_threads.to_u32() as i32
            };
            {
                rt::temp!(t_2, UniqueArray<OptimizingCompileTaskState, *mut OptimizingCompileTaskState>);
                UniqueArray::<OptimizingCompileTaskState, *mut OptimizingCompileTaskState>::base_New_usize_c3aae(
                    t_2.p(),
                    max_tasks as usize,
                );
                UniqueArray::<OptimizingCompileTaskState, *mut OptimizingCompileTaskState>::op_assign_OptimizingCompileTaskState(&raw mut (*this).task_states_, t_2.live());
            }
            unique_ptr_JobHandle::op_assign_unique_ptr_JobHandle_ref(
                &raw mut (*this).job_handle_,
                &mut rt::scoped(Platform::PostJob(
                    V8::GetCurrentPlatform(),
                    Self::kTaskPriority,
                    __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<OptimizingCompileTaskExecutor_CompileTask>(
                        &mut rt::scoped(make_unique_T_712::<OptimizingCompileTaskExecutor_CompileTask>(
                            OptimizingCompileTaskExecutor_CompileTask::new(this),
                        ))
                        .0,
                    ),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fbb30.p() }),
                ))
                .0,
            );
        }
    }

    /// Destroys the Job. Invoked after the last isolate in the IsolateGroup tears
    /// down.
    pub unsafe fn Stop(this: *mut Self) {
        if (*this).job_handle_.to_bool() {
            // Cancel all running tasks.
            let this_1 = (*this).job_handle_.op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).Cancel)(this_1);
            unique_ptr_JobHandle::reset_JobHandle_ptr(&raw mut (*this).job_handle_, std::ptr::null_mut::<JobHandle>());
        }
        (*this).is_initialized_ = false;
    }

    /// Gets the next job from the input queue.
    pub unsafe fn NextInput(
        this: *mut Self,
        task_state: *mut OptimizingCompileTaskState,
    ) -> *mut TurbofanCompilationJob {
        OptimizingCompileInputQueue::Dequeue(&raw mut (*this).input_queue_, task_state)
    }

    /// Gets the next job from the input queue but only if the job is also for the
    /// same isolate as in the given `OptimizingCompileTaskState`.
    pub unsafe fn NextInputIfIsolateMatches(
        this: *mut Self,
        task_state: *mut OptimizingCompileTaskState,
    ) -> *mut TurbofanCompilationJob {
        OptimizingCompileInputQueue::DequeueIfIsolateMatches(&raw mut (*this).input_queue_, task_state)
    }

    /// Invokes and runs Turbofan for this particular job.
    pub unsafe fn RunCompilationJob(
        this: *mut Self,
        task_state: *mut OptimizingCompileTaskState,
        isolate: *mut Isolate,
        local_isolate: *mut LocalIsolate,
        job: *mut TurbofanCompilationJob,
    ) {
        rt::local!(timer, TimerEventScope<TimerEventRecompileConcurrent>);
        TimerEventScope::<TimerEventRecompileConcurrent>::internal_ctor_Isolate_ptr_73fce(timer, isolate);
        let _timer = rt::guard(timer);
        if (*this).recompilation_delay_ != 0 {
            OS::Sleep(TimeDelta::FromMilliseconds((*this).recompilation_delay_ as isize));
        }
        // The function may have already been optimized by OSR.  Simply continue.
        OptimizedCompilationJob::ExecuteJob(
            job as *mut OptimizedCompilationJob,
            LocalIsolate::runtime_call_stats(local_isolate),
            local_isolate,
        );
        // Prevent an unused-variable error.
        // Remove the job first from task_state before adding it to the output queue.
        // As soon as the job is in the output queue it could be deleted any moment.
        Self::ResetJob(this, task_state);
        OptimizingCompileDispatcher::QueueFinishedJob(Isolate::optimizing_compile_dispatcher(isolate), job);
    }

    /// Returns true when one of the currently running compilation tasks is
    /// operating on the given isolate. If the return value is false, the caller
    /// can also assume that no LocalHeap/LocalIsolate exists for the isolate
    /// anymore as well.
    pub unsafe fn IsTaskRunningForIsolate(this: *mut Self, isolate: *mut Isolate) -> bool {
        for task_state in rt::each(
            UniqueArray::<OptimizingCompileTaskState, *mut OptimizingCompileTaskState>::begin(
                &raw const (*this).task_states_,
            ),
            UniqueArray::<OptimizingCompileTaskState, *mut OptimizingCompileTaskState>::base_end_const_b725b(
                &raw const (*this).task_states_,
            ),
        ) {
            if (*task_state).isolate == isolate {
                return true;
            }
        }
        false
    }

    /// Returns true if there exists a currently running or queued compilation job
    /// for this isolate..
    pub unsafe fn HasCompilationJobsForIsolate(this: *mut Self, isolate: *mut Isolate) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new_Mutex_ref(&raw mut (*this).input_queue_.mutex_));
        OptimizingCompileInputQueue::HasJobForIsolate(&raw mut (*this).input_queue_, isolate)
            || Self::IsTaskRunningForIsolate(this, isolate)
    }

    /// Clears the state for a task/thread once it is done with a job. This mainly
    /// clears the current isolate for this task. Only invoke this after the
    /// LocalHeap/LocalIsolate for this thread was destroyed as well.
    pub unsafe fn ClearTaskState(this: *mut Self, task_state: *mut OptimizingCompileTaskState) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new_Mutex_ref(&raw mut (*this).input_queue_.mutex_));
        (*task_state).isolate = std::ptr::null_mut::<Isolate>();
        ConditionVariable::NotifyAll(&raw mut (*this).input_queue_.task_finished_);
    }

    pub unsafe fn ResetJob(this: *mut Self, task_state: *mut OptimizingCompileTaskState) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new_Mutex_ref(&raw mut (*this).input_queue_.mutex_));
        (*task_state).job = std::ptr::null_mut::<TurbofanCompilationJob>();
    }

    /// Tries to append a new compilation job to the input queue. This may fail if
    /// the input queue was already full.
    pub unsafe fn TryQueueForOptimization(this: *mut Self, job: *mut unique_ptr_TurbofanCompilationJob) -> bool {
        let isolate = TurbofanCompilationJob::isolate((*job).op_arrow());
        if OptimizingCompileInputQueue::Enqueue(&raw mut (*this).input_queue_, job) {
            let this_1 = (*this).job_handle_.op_arrow() as *const JobHandle;
            if ((**(this_1 as *const *const JobHandle_vtable)).UpdatePriorityEnabled)(this_1) {
                let this_2 = (*this).job_handle_.op_arrow();
                ((**(this_2 as *const *const JobHandle_vtable)).UpdatePriority)(
                    this_2,
                    if Isolate::EfficiencyModeEnabled(isolate) {
                        Self::kEfficiencyTaskPriority
                    } else {
                        Self::kTaskPriority
                    },
                );
            }
            let this_3 = (*this).job_handle_.op_arrow();
            ((**(this_3 as *const *const JobHandle_vtable)).NotifyConcurrencyIncrease)(this_3);
            true
        } else {
            if (*v8_flags.p()).trace_concurrent_recompilation.to_bool() {
                let info = TurbofanCompilationJob::compilation_info((*job).op_arrow());
                let function = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
                    OptimizedCompilationInfo::closure(info).internal_op_deref_const_a21ff(),
                    isolate,
                );
                PrintF(c"  ** Failed to enqueue a job for".as_ptr(), rt::va!());
                ShortPrint__IO_FILE_ptr::<1>(function.internal_op_deref_const_6bcd5().base.base, *stdout.p());
                PrintF(c"\n".as_ptr(), rt::va!());
            }
            false
        }
    }

    /// Waits until all running and queued compilation jobs for this isolate are
    /// done.
    pub unsafe fn WaitUntilCompilationJobsDoneForIsolate(this: *mut Self, isolate: *mut Isolate) {
        // Once we have ensured that no task is working on the given isolate, we also
        // know that there are no more LocalHeaps for this isolate from CompileTask.
        // This is because CompileTask::Run() only updates the isolate once the
        // LocalIsolate/LocalHeap for it was destroyed.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).input_queue_.mutex_));
        while OptimizingCompileInputQueue::HasJobForIsolate(&raw mut (*this).input_queue_, isolate)
            || Self::IsTaskRunningForIsolate(this, isolate)
        {
            ConditionVariable::Wait(&raw mut (*this).input_queue_.task_finished_, &raw mut (*this).input_queue_.mutex_);
        }
    }

    /// Cancels all running compilation jobs for this isolate and then waits until
    /// they stop running.
    pub unsafe fn CancelCompilationJobsForIsolate(this: *mut Self, isolate: *mut Isolate) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).input_queue_.mutex_));
        for task_state in rt::each(
            UniqueArray::<OptimizingCompileTaskState, *mut OptimizingCompileTaskState>::begin(
                &raw const (*this).task_states_,
            ),
            UniqueArray::<OptimizingCompileTaskState, *mut OptimizingCompileTaskState>::base_end_const_b725b(
                &raw const (*this).task_states_,
            ),
        ) {
            if (*task_state).isolate == isolate && !(*task_state).job.is_null() {
                TurbofanCompilationJob::Cancel((*task_state).job);
            }
        }
    }
}

impl OptimizingCompileDispatcher {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, task_executor: *mut OptimizingCompileTaskExecutor) {
        (*this).isolate_ = isolate;
        (*this).task_executor_ = task_executor;
        OptimizingCompileOutputQueue::ctor(&raw mut (*this).output_queue_);
        (*this).finalize_ = true;
    }

    pub unsafe fn dtor(this: *mut Self) { OptimizingCompileOutputQueue::dtor(&raw mut (*this).output_queue_); }

    pub unsafe fn QueueFinishedJob(this: *mut Self, job: *mut TurbofanCompilationJob) {
        OptimizingCompileOutputQueue::Enqueue(&raw mut (*this).output_queue_, job);
        if Self::finalize(this) {
            StackGuard::RequestInstallCode(Isolate::stack_guard((*this).isolate_));
        }
    }

    pub unsafe fn FlushOutputQueue(this: *mut Self) {
        loop {
            let mut job = OptimizingCompileOutputQueue::Dequeue(&raw mut (*this).output_queue_);
            let _job = rt::guard(&raw mut job);
            if !job.to_bool() {
                break;
            }
            Compiler::DisposeTurbofanCompilationJob((*this).isolate_, job.get());
        }
    }

    pub unsafe fn FinishTearDown(this: *mut Self) {
        OptimizingCompileTaskExecutor::WaitUntilCompilationJobsDoneForIsolate((*this).task_executor_, (*this).isolate_);
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        Self::FlushOutputQueue(this);
    }

    pub unsafe fn FlushInputQueue(this: *mut Self) {
        OptimizingCompileInputQueue::FlushJobsForIsolate(Self::input_queue(this), (*this).isolate_);
    }

    /// Waits until all running and queued compilation jobs have finished.
    pub unsafe fn WaitUntilCompilationJobsDone(this: *mut Self) {
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_a9cb3(
            Isolate::main_thread_local_isolate((*this).isolate_),
            OptimizingCompileDispatcher_WaitUntilCompilationJobsDone_Lambda { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileDispatcher_WaitUntilCompilationJobsDone_Lambda {
    pub this_: *mut OptimizingCompileDispatcher,
}

impl OptimizingCompileDispatcher_WaitUntilCompilationJobsDone_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        OptimizingCompileTaskExecutor::WaitUntilCompilationJobsDoneForIsolate(
            (*(*this).this_).task_executor_,
            (*(*this).this_).isolate_,
        );
    }
}

impl OptimizingCompileDispatcher {
    pub unsafe fn FlushQueues(this: *mut Self, blocking_behavior: BlockingBehavior) {
        Self::FlushInputQueue(this);
        OptimizingCompileTaskExecutor::CancelCompilationJobsForIsolate((*this).task_executor_, (*this).isolate_);
        if blocking_behavior == blocking_behavior::kBlock {
            Self::WaitUntilCompilationJobsDone(this);
        }
        Self::FlushOutputQueue(this);
    }

    /// Flushes input and output queue for compilation jobs. If blocking behavior
    /// is used, it will also wait until the running compilation jobs are done
    /// before flushing the output queue.
    pub unsafe fn Flush(this: *mut Self, blocking_behavior: BlockingBehavior) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        Self::FlushQueues(this, blocking_behavior);
        if (*v8_flags.p()).trace_concurrent_recompilation.to_bool() {
            PrintF(
                c"  ** Flushed concurrent recompilation queues. (mode: %s)\n".as_ptr(),
                rt::va!(if blocking_behavior == blocking_behavior::kBlock {
                    c"blocking".as_ptr()
                } else {
                    c"non blocking".as_ptr()
                }),
            );
        }
    }

    pub unsafe fn StartTearDown(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        Self::FlushInputQueue(this);
        OptimizingCompileTaskExecutor::CancelCompilationJobsForIsolate((*this).task_executor_, (*this).isolate_);
    }

    pub unsafe fn InstallOptimizedFunctions(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        loop {
            let mut job = OptimizingCompileOutputQueue::Dequeue(&raw mut (*this).output_queue_);
            let _job = rt::guard(&raw mut job);
            if !job.to_bool() {
                break;
            }
            let info = TurbofanCompilationJob::compilation_info(job.op_arrow());
            let function = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
                OptimizedCompilationInfo::closure(info).internal_op_deref_const_a21ff(),
                (*this).isolate_,
            );
            // If another racing task has already finished compiling and installing the
            // requested code kind on the function, throw out the current job.
            if !OptimizedCompilationInfo::is_osr(info)
                && JSFunction::HasAvailableCodeKind(
                    function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_Isolate((*this).isolate_),
                    OptimizedCompilationInfo::code_kind(info),
                )
            {
                if (*v8_flags.p()).trace_concurrent_recompilation.to_bool() {
                    PrintF(c"  ** Aborting compilation for ".as_ptr(), rt::va!());
                    ShortPrint__IO_FILE_ptr::<1>(function.internal_op_deref_const_6bcd5().base.base, *stdout.p());
                    PrintF(c" as it has already been optimized.\n".as_ptr(), rt::va!());
                }
                Compiler::DisposeTurbofanCompilationJob((*this).isolate_, job.get());
                continue;
            }
            // Discard code compiled for a discarded native context without
            // finalization.
            if NativeContext::IsDetached(
                JSFunction::native_context(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ) {
                Compiler::DisposeTurbofanCompilationJob((*this).isolate_, job.get());
                continue;
            }
            Compiler::FinalizeTurbofanCompilationJob(job.get(), (*this).isolate_);
        }
    }

    pub unsafe fn InstallOptimizedFunctionsIfReady(
        this: *mut Self,
        function: DirectHandle<JSFunction>,
        osr_offset: __Cr_optional_15d95<BytecodeOffset>,
    ) {
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        if OptimizingCompileOutputQueue::IsJobReady(&raw mut (*this).output_queue_, function, osr_offset) {
            Self::InstallOptimizedFunctions(this);
        }
    }

    /// Install generated builtins in the output queue in contiguous finalization
    /// order, starting with installed_count. Returns the finalization order of the
    /// last job that was finalized.
    pub unsafe fn InstallGeneratedBuiltins(this: *mut Self, installed_count: i32) -> i32 {
        OptimizingCompileOutputQueue::InstallGeneratedBuiltins(
            &raw mut (*this).output_queue_,
            (*this).isolate_,
            installed_count,
        )
    }

    /// This method must be called on the main thread.
    pub unsafe fn HasJobs(this: *mut Self) -> bool {
        if OptimizingCompileTaskExecutor::HasCompilationJobsForIsolate((*this).task_executor_, (*this).isolate_) {
            return true;
        }
        !OptimizingCompileOutputQueue::empty(&raw const (*this).output_queue_)
    }

    /// Tries to append the compilation job to the input queue. Takes ownership of
    /// |job| if successful. Fails if the input queue is already full.
    pub unsafe fn TryQueueForOptimization(this: *mut Self, job: *mut unique_ptr_TurbofanCompilationJob) -> bool {
        OptimizingCompileTaskExecutor::TryQueueForOptimization((*this).task_executor_, job)
    }

    pub unsafe fn Prioritize(this: *mut Self, function: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>) {
        OptimizingCompileInputQueue::Prioritize(Self::input_queue(this), (*this).isolate_, function);
    }
}

impl OptimizingCompileInputQueue {
    pub unsafe fn Prioritize(
        this: *mut Self,
        isolate: *mut Isolate,
        function: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        // Ensure that we only run this method on the main thread. This makes sure
        // that we never dereference handles during a safepoint.
        let _access = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let it = find_if_0d73(
            __Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_begin_a401d::<64>(&raw mut (*this).queue_),
            __Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_end_062c3::<64>(&raw mut (*this).queue_),
            OptimizingCompileInputQueue_Prioritize_Lambda_397 { isolate, function },
        );
        if !__Cr_op_eq_T_T_4611b::<*mut TurbofanCompilationJob>(
            it,
            __Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_end_062c3::<64>(&raw mut (*this).queue_),
        ) {
            let first_for_isolate = find_if_c9a1(
                __Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_begin_a401d::<64>(&raw mut (*this).queue_),
                __Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_end_062c3::<64>(&raw mut (*this).queue_),
                OptimizingCompileInputQueue_Prioritize_Lambda_407 { isolate },
            );
            __Cr_iter_swap_T_T_23_054df::<TurbofanCompilationJob>(it, first_for_isolate);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileInputQueue_Prioritize_Lambda_397 {
    pub isolate: *mut Isolate,
    pub function: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
}

impl OptimizingCompileInputQueue_Prioritize_Lambda_397 {
    #[inline]
    pub unsafe fn call(this: *const Self, job: *mut TurbofanCompilationJob) -> bool {
        // Early bailout to avoid dereferencing handles from other
        // isolates. The other isolate could be in a safepoint/GC
        // and dereferencing the handle is therefore invalid.
        if TurbofanCompilationJob::isolate(job) != (*this).isolate {
            return false;
        }
        OptimizedCompilationInfo::shared_info(TurbofanCompilationJob::compilation_info(job))
            .internal_op_deref_const_a21ff()
            .base
            .base
            .op_eq::<1>((*this).function.base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileInputQueue_Prioritize_Lambda_407 {
    pub isolate: *mut Isolate,
}

impl OptimizingCompileInputQueue_Prioritize_Lambda_407 {
    #[inline]
    pub unsafe fn call(this: *const Self, job: *mut TurbofanCompilationJob) -> bool {
        TurbofanCompilationJob::isolate(job) == (*this).isolate
    }
}

impl OptimizingCompileInputQueue {
    pub unsafe fn FlushJobsForIsolate(this: *mut Self, isolate: *mut Isolate) {
        // Destructing a Turbofan job may end up back in this queue via scheduling
        // APIs. We use `to_delete` to ensure that jobs are deleted outside of the
        // `mutex_` lock.
        let mut to_delete = vector_d191::new();
        let _to_delete = rt::guard(&raw mut to_delete);
        {
            let _access = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            erase_if_4146(
                &raw mut (*this).queue_,
                OptimizingCompileInputQueue_FlushJobsForIsolate_Lambda { isolate, to_delete: &raw mut to_delete },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileInputQueue_FlushJobsForIsolate_Lambda {
    pub isolate: *mut Isolate,
    pub to_delete: *mut vector_d191,
}

impl OptimizingCompileInputQueue_FlushJobsForIsolate_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mut job: *mut TurbofanCompilationJob) -> bool {
        if TurbofanCompilationJob::isolate(job) != (*this).isolate {
            return false;
        }
        Compiler::DisposeTurbofanCompilationJob((*this).isolate, job);
        vector_d191::__Cr_emplace_back_T_1091_d12f9((*this).to_delete, &raw mut job);
        true
    }
}

impl OptimizingCompileInputQueue {
    pub unsafe fn HasJobForIsolate(this: *mut Self, isolate: *mut Isolate) -> bool {
        !__Cr_op_eq_T_T_4611b::<*mut TurbofanCompilationJob>(
            find_if_7878(
                __Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_begin_a401d::<64>(&raw mut (*this).queue_),
                __Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_end_062c3::<64>(&raw mut (*this).queue_),
                OptimizingCompileInputQueue_HasJobForIsolate_Lambda { isolate },
            ),
            __Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_end_062c3::<64>(&raw mut (*this).queue_),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileInputQueue_HasJobForIsolate_Lambda {
    pub isolate: *mut Isolate,
}

impl OptimizingCompileInputQueue_HasJobForIsolate_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, job: *mut TurbofanCompilationJob) -> bool {
        TurbofanCompilationJob::isolate(job) == (*this).isolate
    }
}

impl OptimizingCompileInputQueue {
    pub unsafe fn Dequeue(this: *mut Self, task_state: *mut OptimizingCompileTaskState) -> *mut TurbofanCompilationJob {
        let _access = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if __Cr_deque_04573::<*mut TurbofanCompilationJob>::empty(&raw const (*this).queue_) {
            return std::ptr::null_mut::<TurbofanCompilationJob>();
        }
        let job = *__Cr_deque_04573::<*mut TurbofanCompilationJob>::front::<64>(&raw mut (*this).queue_);
        __Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_pop_front_def4d::<64>(&raw mut (*this).queue_);
        (*task_state).isolate = TurbofanCompilationJob::isolate(job);
        (*task_state).job = job;
        job
    }

    pub unsafe fn DequeueIfIsolateMatches(
        this: *mut Self,
        task_state: *mut OptimizingCompileTaskState,
    ) -> *mut TurbofanCompilationJob {
        let _access = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if __Cr_deque_04573::<*mut TurbofanCompilationJob>::empty(&raw const (*this).queue_) {
            return std::ptr::null_mut::<TurbofanCompilationJob>();
        }
        let job = *__Cr_deque_04573::<*mut TurbofanCompilationJob>::front::<64>(&raw mut (*this).queue_);
        if TurbofanCompilationJob::isolate(job) != (*task_state).isolate {
            return std::ptr::null_mut::<TurbofanCompilationJob>();
        }
        (*task_state).job = job;
        __Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_pop_front_def4d::<64>(&raw mut (*this).queue_);
        job
    }

    pub unsafe fn Enqueue(this: *mut Self, job: *mut unique_ptr_TurbofanCompilationJob) -> bool {
        let _access = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if __Cr_deque_04573::<*mut TurbofanCompilationJob>::size(&raw const (*this).queue_) < (*this).capacity_ {
            __Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_push_back_T_c3cdb::<64>(
                &raw mut (*this).queue_,
                &mut unique_ptr_TurbofanCompilationJob::release(job),
            );
            true
        } else {
            false
        }
    }
}

impl OptimizingCompileOutputQueue {
    pub unsafe fn Enqueue(this: *mut Self, job: *mut TurbofanCompilationJob) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        __Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_push_back_T_8d4f9::<64>(
            &raw mut (*this).queue_,
            &raw const job,
        );
    }

    pub unsafe fn Dequeue(this: *mut Self) -> unique_ptr_TurbofanCompilationJob {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if __Cr_deque_04573::<*mut TurbofanCompilationJob>::empty(&raw const (*this).queue_) {
            return unique_ptr_TurbofanCompilationJob::new_157();
        }
        let mut job = unique_ptr_TurbofanCompilationJob::new_165(
            *__Cr_deque_04573::<*mut TurbofanCompilationJob>::front::<64>(&raw mut (*this).queue_),
        );
        let _job = rt::guard(&raw mut job);
        __Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_pop_front_def4d::<64>(&raw mut (*this).queue_);
        core::mem::forget(_job);
        job
    }

    pub unsafe fn IsJobReady(
        this: *mut Self,
        function: DirectHandle<JSFunction>,
        mut osr_offset: __Cr_optional_15d95<BytecodeOffset>,
    ) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let mut it = __Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_begin_a401d::<64>(&raw mut (*this).queue_);
        while !__Cr_op_eq_T_T_4611b::<*mut TurbofanCompilationJob>(
            it,
            __Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_end_062c3::<64>(&raw mut (*this).queue_),
        ) {
            let job = *it.op_deref();
            let info = TurbofanCompilationJob::compilation_info(job);
            if OptimizedCompilationInfo::closure(info)
                .internal_op_deref_const_a21ff()
                .base
                .base
                .op_eq::<1>(function.internal_op_deref_const_6bcd5().base.base)
            {
                if !osr_offset.__Cr_to_bool_const_b2e93()
                    || (OptimizedCompilationInfo::is_osr(info)
                        && OptimizedCompilationInfo::osr_offset(info)
                            .op_eq(*__Cr_optional_15d95::<BytecodeOffset>::__Cr_op_deref_67575(&raw mut osr_offset)))
                {
                    return true;
                }
            }
            __deque_iterator_31f5::__Cr_op_inc_f0405::<64>(&raw mut it);
        }
        false
    }

    pub unsafe fn size(this: *const Self) -> usize {
        __Cr_deque_04573::<*mut TurbofanCompilationJob>::size(&raw const (*this).queue_)
    }

    pub unsafe fn empty(this: *const Self) -> bool {
        __Cr_deque_04573::<*mut TurbofanCompilationJob>::empty(&raw const (*this).queue_)
    }

    pub unsafe fn InstallGeneratedBuiltins(this: *mut Self, isolate: *mut Isolate, mut installed_count: i32) -> i32 {
        // Builtin generation needs to be deterministic, meaning heap allocations must
        // happen in a deterministic order. To ensure determinism with concurrent
        // compilation, only finalize contiguous builtins in ascending order of their
        // finalization order, which is set at job creation time.

        rt::check!(
            Isolate::IsGeneratingEmbeddedBuiltins(isolate),
            V8_Fatal,
            c"isolate->IsGeneratingEmbeddedBuiltins()"
        );
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        sort_9c35(
            __Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_begin_a401d::<64>(&raw mut (*this).queue_),
            __Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_end_062c3::<64>(&raw mut (*this).queue_),
            OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda { _empty: 0 },
        );
        while !__Cr_deque_04573::<*mut TurbofanCompilationJob>::empty(&raw const (*this).queue_) {
            let this_1 = *__Cr_deque_04573::<*mut TurbofanCompilationJob>::front::<64>(&raw mut (*this).queue_)
                as *const TurbofanCompilationJob;
            let current: i32 = ((**(this_1 as *const *const TurbofanCompilationJob_vtable)).FinalizeOrder)(this_1);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(installed_count, current);
            rt::check!(_cmp, V8_Fatal, c"installed_count == current");
            let mut job = unique_ptr_TurbofanCompilationJob::new_165(
                *__Cr_deque_04573::<*mut TurbofanCompilationJob>::front::<64>(&raw mut (*this).queue_),
            );
            let _job = rt::guard(&raw mut job);
            __Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_pop_front_def4d::<64>(&raw mut (*this).queue_);
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                CompilationJob::SUCCEEDED,
                OptimizedCompilationJob::FinalizeJob(job.op_arrow() as *mut OptimizedCompilationJob, isolate),
            );
            rt::check!(_cmp, V8_Fatal, c"CompilationJob::SUCCEEDED == job->FinalizeJob(isolate)");
            installed_count = current.wrapping_add(1);
        }
        installed_count
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda {
    pub _empty: u8,
}

impl OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        job1: *const TurbofanCompilationJob,
        job2: *const TurbofanCompilationJob,
    ) -> bool {
        ((**(job1 as *const *const TurbofanCompilationJob_vtable)).FinalizeOrder)(job1)
            < ((**(job2 as *const *const TurbofanCompilationJob_vtable)).FinalizeOrder)(job2)
    }
}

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
    pub queue_: __Cr_deque_04573<*mut TurbofanCompilationJob>,
    pub capacity_: usize,
    pub mutex_: Mutex,
    pub task_finished_: ConditionVariable,
}

impl OptimizingCompileInputQueue {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConditionVariable::dtor(&raw mut (*this).task_finished_);
        Mutex::dtor(&raw mut (*this).mutex_);
        __Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_dtor_9932f::<64, 64>(&raw mut (*this).queue_);
    }

    #[inline]
    pub unsafe fn IsAvailable(this: *mut Self) -> bool {
        let _access = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        __Cr_deque_04573::<*mut TurbofanCompilationJob>::size(&raw const (*this).queue_) < (*this).capacity_
    }

    #[inline]
    pub unsafe fn Length(this: *mut Self) -> usize {
        let _access_queue = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        __Cr_deque_04573::<*mut TurbofanCompilationJob>::size(&raw const (*this).queue_)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, capacity: i32) {
        (*this).queue_ = __Cr_deque_04573::<*mut TurbofanCompilationJob>::new();
        (*this).capacity_ = capacity as usize;
        Mutex::ctor(&raw mut (*this).mutex_);
        ConditionVariable::ctor(&raw mut (*this).task_finished_);
    }
}

/// This class runs compile tasks in a thread pool. Threads grab new work from
/// the input_queue_ defined in this class. Once a task is done, it will be
/// enqueued into an isolate-local output queue. This class is
/// not specific to a particular isolate and may be shared across multiple
/// isolates in the future.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileTaskExecutor {
    pub input_queue_: OptimizingCompileInputQueue,
    /// Copy of v8_flags.concurrent_recompilation_delay that will be used from the
    /// background thread.
    ///
    /// Since flags might get modified while the background thread is running, it
    /// is not safe to access them directly.
    pub recompilation_delay_: i32,
    pub job_handle_: unique_ptr_JobHandle,
    pub task_states_: UniqueArray<OptimizingCompileTaskState, *mut OptimizingCompileTaskState>,
    /// Used to avoid creating the JobHandle twice.
    pub is_initialized_: bool,
}

impl rt::Destroy for OptimizingCompileTaskExecutor {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptimizingCompileTaskExecutor) { OptimizingCompileTaskExecutor::dtor(this) }
}

impl OptimizingCompileTaskExecutor {
    pub const kTaskPriority: TaskPriority = task_priority::kUserVisible;

    pub const kEfficiencyTaskPriority: TaskPriority = task_priority::kBestEffort;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileOutputQueue {
    /// Queue of recompilation tasks ready to be installed.
    pub queue_: __Cr_deque_04573<*mut TurbofanCompilationJob>,
    /// Used for job based recompilation which has multiple producers on
    /// different threads.
    pub mutex_: Mutex,
}

impl OptimizingCompileOutputQueue {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).queue_ = __Cr_deque_04573::<*mut TurbofanCompilationJob>::new();
        Mutex::ctor(&raw mut (*this).mutex_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).mutex_);
        __Cr_deque_04573::<*mut TurbofanCompilationJob>::__Cr_dtor_9932f::<64, 64>(&raw mut (*this).queue_);
    }
}

/// OptimizingCompileDispatcher is an isolate-specific class to enqueue Turbofan
/// compilation jobs and retrieve results.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileDispatcher {
    pub isolate_: *mut Isolate,
    pub task_executor_: *mut OptimizingCompileTaskExecutor,
    pub output_queue_: OptimizingCompileOutputQueue,
    pub finalize_: bool,
}

impl rt::Destroy for OptimizingCompileDispatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptimizingCompileDispatcher) { OptimizingCompileDispatcher::dtor(this) }
}

impl OptimizingCompileDispatcher {
    /// Returns true if there is space available in the input queue.
    #[inline]
    pub unsafe fn IsQueueAvailable(this: *mut Self) -> bool {
        OptimizingCompileInputQueue::IsAvailable(Self::input_queue(this))
    }

    #[inline]
    pub unsafe fn Enabled() -> bool { (*v8_flags.p()).concurrent_recompilation.to_bool() }

    /// Whether to finalize and thus install the optimized code.  Defaults to true.
    /// Only set to false for testing (where finalization is then manually
    /// requested using %FinalizeOptimization) and when compiling embedded builtins
    /// concurrently. For the latter, builtins are installed manually using
    /// InstallGeneratedBuiltins().
    #[inline]
    pub unsafe fn finalize(this: *const Self) -> bool { (*this).finalize_ }

    #[inline]
    pub unsafe fn set_finalize(this: *mut Self, finalize: bool) {
        rt::check!(!Self::HasJobs(this), V8_Fatal, c"!HasJobs()");
        (*this).finalize_ = finalize;
    }

    #[inline]
    pub unsafe fn input_queue(this: *mut Self) -> *mut OptimizingCompileInputQueue {
        &raw mut (*(*this).task_executor_).input_queue_
    }
}
