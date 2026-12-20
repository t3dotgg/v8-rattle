// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/default-platform.cc, src/libplatform/default-platform.h

use crate::include::libplatform::libplatform::{
    IdleTaskSupport, InProcessStackDumping, MessageLoopBehavior, PriorityMode, idle_task_support,
    in_process_stack_dumping, message_loop_behavior, priority_mode,
};
use crate::include::libplatform::v8_tracing::{TraceBuffer, TracingController};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, IdleTask_vtable, Platform, TaskPriority, TaskRunner, Task_vtable,
    ThreadIsolatedAllocator, task_priority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, __Cr_unique_ptr_PageAllocator_3c9d7, __Cr_unique_ptr_Platform_41566,
    __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_TracingController_f7ec3, unique_ptr_JobHandle,
    unique_ptr_ScopedBlockingCall, unique_ptr_ScopedBoostablePriority,
};
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_iterator_5bfd};
use crate::lib::__utility::pair::pair_Isolate_ptr_3e0a;
use crate::lib::map::{__Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_c0603, __map_iterator, map_Isolate_ptr_b792};
use crate::lib::source_location::{
    __Cr_source_location___impl_value_2bb6f, __Cr_source_location___impl_value_eec5f, source_location,
};
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_address_space::PartitionAddressSpace;
use crate::opaque::__value_type_Isolate_ptr_b0c6;
use crate::src::base::debug::stack_trace::StackTrace;
use crate::src::base::debug::stack_trace_posix::{DisableSignalStackDump, EnableInProcessStackDumping};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::page_allocator::PageAllocator;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{OS, Thread_Priority, thread_priority};
use crate::src::base::platform::time::{TimeConstants, TimeTicks};
use crate::src::base::sys_info::SysInfo;
use crate::src::copies::lib::__memory::shared_ptr::{make_shared_5b27, make_shared_DefaultJobState_0a29, make_shared_a8b2};
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_DefaultJobHandle_09ce, make_unique_DefaultPlatform_09e8, make_unique_DefaultPlatform_e7f2,
    make_unique_PageAllocator_0,
};
use crate::src::copies::lib::__utility::pair::make_pair_Isolate_ptr_ref_ecac;
use crate::src::libplatform::default_foreground_task_runner::{
    DefaultForegroundTaskRunner, DefaultForegroundTaskRunner_RunTaskScope,
};
use crate::src::libplatform::default_job::DefaultJobHandle;
use crate::src::libplatform::default_thread_isolated_allocator::DefaultThreadIsolatedAllocator;
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunner;

pub unsafe fn PrintStackTrace() {
    rt::local!(trace, StackTrace);
    StackTrace::ctor(trace);
    let _trace = rt::guard(trace);
    StackTrace::Print(trace);
    // Avoid dumping duplicate stack trace on abort signal.
    DisableSignalStackDump();
}

pub const kMaxThreadPoolSize: i32 = 16;

pub unsafe fn GetActualThreadPoolSize(mut thread_pool_size: i32) -> i32 {
    if thread_pool_size < 1 {
        thread_pool_size = SysInfo::NumberOfProcessors().wrapping_sub(1);
    }
    thread_pool_size.min(kMaxThreadPoolSize).max(1)
}

pub unsafe fn NewDefaultPlatform(
    mut thread_pool_size: i32,
    idle_task_support: IdleTaskSupport,
    in_process_stack_dumping: InProcessStackDumping,
    mut tracing_controller: __Cr_unique_ptr_TracingController_f7ec3,
    mut priority_mode: PriorityMode,
) -> __Cr_unique_ptr_Platform_41566 {
    let _tracing_controller = rt::guard(&raw mut tracing_controller);
    if in_process_stack_dumping == in_process_stack_dumping::kEnabled {
        EnableInProcessStackDumping();
    }
    thread_pool_size = GetActualThreadPoolSize(thread_pool_size);
    let mut platform = make_unique_DefaultPlatform_09e8(
        thread_pool_size,
        idle_task_support,
        &raw mut tracing_controller,
        &raw mut priority_mode,
    );
    let _platform = rt::guard(&raw mut platform);
    __Cr_unique_ptr_Platform_41566::__Cr_new_T_192_5224d::<DefaultPlatform>(&raw mut platform)
}

pub unsafe fn NewSingleThreadedDefaultPlatform(
    idle_task_support: IdleTaskSupport,
    in_process_stack_dumping: InProcessStackDumping,
    mut tracing_controller: __Cr_unique_ptr_TracingController_f7ec3,
) -> __Cr_unique_ptr_Platform_41566 {
    let _tracing_controller = rt::guard(&raw mut tracing_controller);
    if in_process_stack_dumping == in_process_stack_dumping::kEnabled {
        EnableInProcessStackDumping();
    }
    let mut platform = make_unique_DefaultPlatform_e7f2(0, idle_task_support, &raw mut tracing_controller);
    let _platform = rt::guard(&raw mut platform);
    __Cr_unique_ptr_Platform_41566::__Cr_new_T_192_5224d::<DefaultPlatform>(&raw mut platform)
}

pub unsafe fn NewDefaultJobHandle(
    platform: *mut Platform,
    mut priority: TaskPriority,
    mut job_task: __Cr_unique_ptr_JobTask_1a2db,
    mut num_worker_threads: usize,
) -> unique_ptr_JobHandle {
    let _job_task = rt::guard(&raw mut job_task);
    unique_ptr_JobHandle::__Cr_new_T_192_5224d::<DefaultJobHandle>(
        &mut rt::scoped(make_unique_DefaultJobHandle_09ce(
            &mut rt::scoped(make_shared_DefaultJobState_0a29(
                platform,
                &raw mut job_task,
                &raw mut priority,
                &raw mut num_worker_threads,
            ))
            .0,
        ))
        .0,
    )
}

pub unsafe fn PumpMessageLoop(platform: *mut Platform, isolate: *mut Isolate, behavior: MessageLoopBehavior) -> bool {
    DefaultPlatform::PumpMessageLoop(platform as *mut DefaultPlatform, isolate, behavior)
}

pub unsafe fn RunIdleTasks(platform: *mut Platform, isolate: *mut Isolate, idle_time_in_seconds: f64) {
    DefaultPlatform::RunIdleTasks(platform as *mut DefaultPlatform, isolate, idle_time_in_seconds);
}

pub unsafe fn NotifyIsolateShutdown(platform: *mut Platform, isolate: *mut Isolate) {
    DefaultPlatform::NotifyIsolateShutdown(platform as *mut DefaultPlatform, isolate);
}

impl DefaultPlatform {
    pub unsafe fn ctor(
        this: *mut Self,
        thread_pool_size: i32,
        idle_task_support: IdleTaskSupport,
        mut tracing_controller: __Cr_unique_ptr_TracingController_f7ec3,
        priority_mode: PriorityMode,
    ) {
        let _tracing_controller = rt::guard(&raw mut tracing_controller);
        *(this as *mut Platform) = Platform::new();
        (*this).base.vptr = &raw const DefaultPlatform_VTABLE.0.0.slots as *const rt::Table;
        Mutex::ctor(&raw mut (*this).lock_);
        (*this).thread_pool_size_ = thread_pool_size;
        (*this).idle_task_support_ = idle_task_support;
        (*this).worker_threads_task_runners_ = [shared_ptr::<DefaultWorkerThreadsTaskRunner, *mut DefaultWorkerThreadsTaskRunner>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<rt::c_void>()), shared_ptr::<DefaultWorkerThreadsTaskRunner, *mut DefaultWorkerThreadsTaskRunner>::__Cr_new_2f63b(), shared_ptr::<DefaultWorkerThreadsTaskRunner, *mut DefaultWorkerThreadsTaskRunner>::__Cr_new_2f63b()];
        map_Isolate_ptr_b792::ctor(&raw mut (*this).foreground_task_runner_map_);
        (*this).tracing_controller_ = __Cr_unique_ptr_TracingController_f7ec3::new(&raw mut tracing_controller);
        (*this).page_allocator_ = {
            __Cr_unique_ptr_PageAllocator_3c9d7::__Cr_new_T_192_5224d::<PageAllocator>(
                &mut rt::scoped(make_unique_PageAllocator_0()).0,
            )
        };
        DefaultThreadIsolatedAllocator::ctor(&raw mut (*this).thread_isolated_allocator_);
        (*this).priority_mode_ = priority_mode;
        (*this).time_function_for_testing_ = None;
        if !(*this).tracing_controller_.to_bool() {
            let controller = rt::operator_new(size_of::<TracingController>()) as *mut TracingController;
            TracingController::ctor(controller);
            TracingController::Initialize(controller, std::ptr::null_mut::<TraceBuffer>());
            __Cr_unique_ptr_TracingController_f7ec3::__Cr_reset_TracingController_ptr_ac03b(
                &raw mut (*this).tracing_controller_,
                controller as *mut crate::include::v8_platform::TracingController,
            );
        }
        if (*this).thread_pool_size_ > 0 {
            Self::EnsureBackgroundTaskRunnerInitialized(this);
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const DefaultPlatform_VTABLE.0.0.slots as *const rt::Table;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
            if (*this).worker_threads_task_runners_[0].__Cr_to_bool_const_8afed() {
                let mut i: i32 = 0;
                while i < Self::num_worker_runners(this) {
                    DefaultWorkerThreadsTaskRunner::Terminate(
                        (*(&raw mut (*this).worker_threads_task_runners_
                            as *mut shared_ptr<DefaultWorkerThreadsTaskRunner, *mut DefaultWorkerThreadsTaskRunner>)
                            .offset(i as isize))
                        .op_arrow(),
                    );
                    i = i.wrapping_add(1);
                }
            }
            let mut begin_1 = map_Isolate_ptr_b792::begin::<
                __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>,
            >(&raw mut (*this).foreground_task_runner_map_);
            let end_1 = map_Isolate_ptr_b792::end::<
                __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>,
            >(&raw mut (*this).foreground_task_runner_map_);
            while __Cr_op_ne_T_T_c0603::<
                *mut Isolate,
                shared_ptr<DefaultForegroundTaskRunner, *mut DefaultForegroundTaskRunner>,
                __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>,
            >(begin_1, end_1)
            {
                let it = __map_iterator::<__tree_iterator_5bfd>::__Cr_op_deref_const_c8ca7(&raw const begin_1)
                    as *const pair_Isolate_ptr_3e0a;
                DefaultForegroundTaskRunner::Terminate((*it).second.op_arrow());
                __map_iterator::<__tree_iterator_5bfd>::op_inc(&raw mut begin_1);
            }
        }
        DefaultThreadIsolatedAllocator::dtor(&raw mut (*this).thread_isolated_allocator_);
        __Cr_unique_ptr_PageAllocator_3c9d7::__Cr_dtor_f77a7(&raw mut (*this).page_allocator_);
        __Cr_unique_ptr_TracingController_f7ec3::__Cr_dtor_d35c7(&raw mut (*this).tracing_controller_);
        map_Isolate_ptr_b792::__Cr_dtor_9b77b(&raw mut (*this).foreground_task_runner_map_);
        rt::destroy_array(
            &raw mut (*this).worker_threads_task_runners_
                as *mut shared_ptr<DefaultWorkerThreadsTaskRunner, *mut DefaultWorkerThreadsTaskRunner>,
            rt::len(&raw const (*this).worker_threads_task_runners_),
        );
        Mutex::dtor(&raw mut (*this).lock_);
        Platform::dtor(this as *mut Platform);
    }
}

pub unsafe fn DefaultTimeFunction() -> f64 {
    TimeTicks::Now().base.ToInternalValue() as f64 / TimeConstants::kMicrosecondsPerSecond as f64
}

impl DefaultPlatform {
    pub unsafe fn EnsureBackgroundTaskRunnerInitialized(this: *mut Self) {
        let mut i: i32 = 0;
        while i < Self::num_worker_runners(this) {
            shared_ptr::<DefaultWorkerThreadsTaskRunner, *mut DefaultWorkerThreadsTaskRunner>::__Cr_op_assign_T_9eac1(
                (&raw mut (*this).worker_threads_task_runners_
                    as *mut shared_ptr<DefaultWorkerThreadsTaskRunner, *mut DefaultWorkerThreadsTaskRunner>)
                    .offset(i as isize),
                &mut rt::scoped(make_shared_a8b2(
                    (*this).thread_pool_size_,
                    if (*this).time_function_for_testing_.is_some() {
                        (*this).time_function_for_testing_
                    } else {
                        Some(DefaultTimeFunction)
                    },
                    Self::priority_from_index(this, i),
                ))
                .0,
            );
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn SetTimeFunctionForTesting(this: *mut Self, time_function: Option<unsafe fn() -> f64>) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
        (*this).time_function_for_testing_ = time_function;
        // The time function has to be right after the construction of the platform.
    }

    pub unsafe fn PumpMessageLoop(this: *mut Self, isolate: *mut Isolate, wait_for_work: MessageLoopBehavior) -> bool {
        let failed_result = wait_for_work == message_loop_behavior::kWaitForWork;
        let mut task_runner =
            shared_ptr::<DefaultForegroundTaskRunner, *mut DefaultForegroundTaskRunner>::__Cr_new_2f63b();
        let _task_runner = rt::guard(&raw mut task_runner);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
            let it = map_Isolate_ptr_b792::__Cr_find_T_395df(
                &raw mut (*this).foreground_task_runner_map_,
                &raw const isolate,
            );
            if __Cr_op_eq_T_T_414b9::<
                *mut Isolate,
                shared_ptr<DefaultForegroundTaskRunner, *mut DefaultForegroundTaskRunner>,
                __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>,
            >(
                it,
                map_Isolate_ptr_b792::end::<__Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>>(
                    &raw mut (*this).foreground_task_runner_map_,
                ),
            ) {
                return failed_result;
            }
            shared_ptr::<DefaultForegroundTaskRunner, *mut DefaultForegroundTaskRunner>::__Cr_op_assign_T_ad9e7(
                &raw mut task_runner,
                (*__map_iterator::<__tree_iterator_5bfd>::__Cr_op_arrow_const_f7497(&raw const it)).second,
            );
        }
        let mut task = DefaultForegroundTaskRunner::PopTaskFromQueue(task_runner.op_arrow(), wait_for_work);
        let _task = rt::guard(&raw mut task);
        if !task.to_bool() {
            return failed_result;
        }
        rt::local!(scope, DefaultForegroundTaskRunner_RunTaskScope);
        DefaultForegroundTaskRunner_RunTaskScope::ctor(
            scope,
            shared_ptr::<DefaultForegroundTaskRunner, *mut DefaultForegroundTaskRunner>::__Cr_new_T_d58d3(task_runner),
        );
        let _scope = rt::guard(scope);
        let this_1 = task.op_arrow();
        ((**(this_1 as *const *const Task_vtable)).Run)(this_1);
        true
    }

    pub unsafe fn RunIdleTasks(this: *mut Self, isolate: *mut Isolate, idle_time_in_seconds: f64) {
        let mut task_runner =
            shared_ptr::<DefaultForegroundTaskRunner, *mut DefaultForegroundTaskRunner>::__Cr_new_2f63b();
        let _task_runner = rt::guard(&raw mut task_runner);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
            if __Cr_op_eq_T_T_414b9::<
                *mut Isolate,
                shared_ptr<DefaultForegroundTaskRunner, *mut DefaultForegroundTaskRunner>,
                __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>,
            >(
                map_Isolate_ptr_b792::__Cr_find_T_395df(
                    &raw mut (*this).foreground_task_runner_map_,
                    &raw const isolate,
                ),
                map_Isolate_ptr_b792::end::<__Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>>(
                    &raw mut (*this).foreground_task_runner_map_,
                ),
            ) {
                return;
            }
            shared_ptr::<DefaultForegroundTaskRunner, *mut DefaultForegroundTaskRunner>::__Cr_op_assign_T_ad9e7(
                &raw mut task_runner,
                *map_Isolate_ptr_b792::__Cr_op_index_Isolate_ptr_ref_03bcf(
                    &raw mut (*this).foreground_task_runner_map_,
                    &raw const isolate,
                ),
            );
        }
        let deadline_in_seconds: f64 = Self::MonotonicallyIncreasingTime(this) + idle_time_in_seconds;
        while deadline_in_seconds > Self::MonotonicallyIncreasingTime(this) {
            let mut task = DefaultForegroundTaskRunner::PopTaskFromIdleQueue(task_runner.op_arrow());
            let _task = rt::guard(&raw mut task);
            if !task.to_bool() {
                return;
            }
            rt::local!(scope, DefaultForegroundTaskRunner_RunTaskScope);
            DefaultForegroundTaskRunner_RunTaskScope::ctor(
                scope,
                shared_ptr::<DefaultForegroundTaskRunner, *mut DefaultForegroundTaskRunner>::__Cr_new_T_d58d3(
                    task_runner,
                ),
            );
            let _scope = rt::guard(scope);
            let this_1 = task.op_arrow();
            ((**(this_1 as *const *const IdleTask_vtable)).Run)(this_1, deadline_in_seconds);
        }
    }

    pub unsafe fn GetForegroundTaskRunner(
        this: *mut Self,
        isolate: *mut Isolate,
        priority: TaskPriority,
    ) -> shared_ptr<TaskRunner, *mut TaskRunner> {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
        if __Cr_op_eq_T_T_414b9::<
            *mut Isolate,
            shared_ptr<DefaultForegroundTaskRunner, *mut DefaultForegroundTaskRunner>,
            __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>,
        >(
            map_Isolate_ptr_b792::__Cr_find_T_395df(&raw mut (*this).foreground_task_runner_map_, &raw const isolate),
            map_Isolate_ptr_b792::end::<__Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>>(
                &raw mut (*this).foreground_task_runner_map_,
            ),
        ) {
            {
                rt::temp!(t_3, shared_ptr<DefaultForegroundTaskRunner, *mut DefaultForegroundTaskRunner>);
                rt::temp!(t_4, pair_Isolate_ptr_3e0a);
                *t_3.p() = make_shared_5b27(
                    (*this).idle_task_support_,
                    if (*this).time_function_for_testing_.is_some() {
                        (*this).time_function_for_testing_
                    } else {
                        Some(DefaultTimeFunction)
                    },
                );
                let a_2 = t_3.live();
                *t_4.p() = make_pair_Isolate_ptr_ref_ecac(isolate, a_2);
                map_Isolate_ptr_b792::insert_3221(&raw mut (*this).foreground_task_runner_map_, t_4.live());
            }
        }
        shared_ptr::<TaskRunner, *mut TaskRunner>::__Cr_new_T_407_d4e4d::<DefaultForegroundTaskRunner>(
            *map_Isolate_ptr_b792::__Cr_op_index_Isolate_ptr_ref_03bcf(
                &raw mut (*this).foreground_task_runner_map_,
                &raw const isolate,
            ),
        )
    }

    pub unsafe fn PostTaskOnWorkerThreadImpl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: __Cr_unique_ptr_Task_abff1,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        // If this DCHECK fires, then this means that either
        // - V8 is running without the --single-threaded flag but the platform was
        //   created as a single-threaded platform or
        // - some component in V8 is ignoring --single-threaded and posting a
        //   background task.
        let index = Self::priority_to_index(this, priority);
        TaskRunner::PostTask(
            (*(&raw mut (*this).worker_threads_task_runners_
                as *mut shared_ptr<DefaultWorkerThreadsTaskRunner, *mut DefaultWorkerThreadsTaskRunner>)
                .offset(index as isize))
            .op_arrow() as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_eec5f.p() }),
        );
    }

    pub unsafe fn PostDelayedTaskOnWorkerThreadImpl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        // If this DCHECK fires, then this means that either
        // - V8 is running without the --single-threaded flag but
        //   but the platform was created as a single-threaded platform.
        // - or some component in V8 is ignoring --single-threaded
        //   and posting a background task.
        let index = Self::priority_to_index(this, priority);
        TaskRunner::PostDelayedTask(
            (*(&raw mut (*this).worker_threads_task_runners_
                as *mut shared_ptr<DefaultWorkerThreadsTaskRunner, *mut DefaultWorkerThreadsTaskRunner>)
                .offset(index as isize))
            .op_arrow() as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            delay_in_seconds,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2bb6f.p() }),
        );
    }

    pub unsafe fn IdleTasksEnabled(this: *mut Self, isolate: *mut Isolate) -> bool {
        (*this).idle_task_support_ == idle_task_support::kEnabled
    }

    pub unsafe fn CreateJobImpl(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: __Cr_unique_ptr_JobTask_1a2db,
        location: *const SourceLocation,
    ) -> unique_ptr_JobHandle {
        let _job_task = rt::guard(&raw mut job_task);
        let mut num_worker_threads = Self::NumberOfWorkerThreads(this) as usize;
        if priority == task_priority::kBestEffort && num_worker_threads > 2 {
            num_worker_threads = 2;
        }
        NewDefaultJobHandle(
            this as *mut Platform,
            priority,
            __Cr_unique_ptr_JobTask_1a2db::new(&raw mut job_task),
            num_worker_threads,
        )
    }

    pub unsafe fn MonotonicallyIncreasingTime(this: *mut Self) -> f64 {
        if (*this).time_function_for_testing_.is_some() {
            return rt::known((*this).time_function_for_testing_)();
        }
        DefaultTimeFunction()
    }

    pub unsafe fn CurrentClockTimeMillis(this: *mut Self) -> f64 { OS::TimeCurrentMillis() }

    pub unsafe fn GetTracingController(this: *mut Self) -> *mut crate::include::v8_platform::TracingController {
        (*this).tracing_controller_.get()
    }

    pub unsafe fn SetTracingController(
        this: *mut Self,
        mut tracing_controller: __Cr_unique_ptr_TracingController_f7ec3,
    ) {
        let _tracing_controller = rt::guard(&raw mut tracing_controller);
        __Cr_unique_ptr_TracingController_f7ec3::__Cr_op_assign_unique_ptr_TracingController_ref_49e81(
            &raw mut (*this).tracing_controller_,
            &raw mut tracing_controller,
        );
    }

    /// v8::Platform implementation.
    pub unsafe fn NumberOfWorkerThreads(this: *mut Self) -> i32 { (*this).thread_pool_size_ }

    pub unsafe fn GetStackTracePrinter(this: *mut Self) -> Option<unsafe fn()> { Some(PrintStackTrace) }

    pub unsafe fn GetPageAllocator(this: *mut Self) -> *mut crate::include::v8_platform::PageAllocator {
        (*this).page_allocator_.get()
    }

    pub unsafe fn GetThreadIsolatedAllocator(this: *mut Self) -> *mut ThreadIsolatedAllocator {
        if DefaultThreadIsolatedAllocator::Valid(&raw const (*this).thread_isolated_allocator_) {
            return &raw mut (*this).thread_isolated_allocator_ as *mut ThreadIsolatedAllocator;
        }
        std::ptr::null_mut::<ThreadIsolatedAllocator>()
    }

    pub unsafe fn GetZeroSegmentSize(this: *mut Self) -> usize { PartitionAddressSpace::GetZeroSegmentSize() }

    pub unsafe fn NotifyIsolateShutdown(this: *mut Self, isolate: *mut Isolate) {
        let mut taskrunner =
            shared_ptr::<DefaultForegroundTaskRunner, *mut DefaultForegroundTaskRunner>::__Cr_new_2f63b();
        let _taskrunner = rt::guard(&raw mut taskrunner);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
            let it = map_Isolate_ptr_b792::__Cr_find_T_395df(
                &raw mut (*this).foreground_task_runner_map_,
                &raw const isolate,
            );
            if __Cr_op_ne_T_T_c0603::<
                *mut Isolate,
                shared_ptr<DefaultForegroundTaskRunner, *mut DefaultForegroundTaskRunner>,
                __Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>,
            >(
                it,
                map_Isolate_ptr_b792::end::<__Cr___tree_node_c55ed<__value_type_Isolate_ptr_b0c6, pair_Isolate_ptr_3e0a>>(
                    &raw mut (*this).foreground_task_runner_map_,
                ),
            ) {
                shared_ptr::<DefaultForegroundTaskRunner, *mut DefaultForegroundTaskRunner>::__Cr_op_assign_T_ad9e7(
                    &raw mut taskrunner,
                    (*__map_iterator::<__tree_iterator_5bfd>::__Cr_op_arrow_const_f7497(&raw const it)).second,
                );
                map_Isolate_ptr_b792::erase___map_iterator_d297(&raw mut (*this).foreground_task_runner_map_, it);
            }
        }
        DefaultForegroundTaskRunner::Terminate(taskrunner.op_arrow());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatform {
    pub base: Platform,
    pub lock_: Mutex,
    pub thread_pool_size_: i32,
    pub idle_task_support_: IdleTaskSupport,
    pub worker_threads_task_runners_: [shared_ptr<DefaultWorkerThreadsTaskRunner, *mut DefaultWorkerThreadsTaskRunner>;
        (task_priority::kMaxPriority as i32 + 1) as usize],
    pub foreground_task_runner_map_: map_Isolate_ptr_b792,
    pub tracing_controller_: __Cr_unique_ptr_TracingController_f7ec3,
    pub page_allocator_: __Cr_unique_ptr_PageAllocator_3c9d7,
    pub thread_isolated_allocator_: DefaultThreadIsolatedAllocator,
    pub priority_mode_: PriorityMode,
    pub time_function_for_testing_: Option<unsafe fn() -> f64>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatform_vtable {
    pub destroy: unsafe fn(*mut DefaultPlatform),
    pub delete: unsafe fn(*mut DefaultPlatform),
    pub GetPageAllocator: unsafe fn(*mut DefaultPlatform) -> *mut crate::include::v8_platform::PageAllocator,
    pub GetThreadIsolatedAllocator: unsafe fn(*mut DefaultPlatform) -> *mut ThreadIsolatedAllocator,
    pub GetZeroSegmentSize: unsafe fn(*mut DefaultPlatform) -> usize,
    pub OnCriticalMemoryPressure: unsafe fn(*mut DefaultPlatform),
    pub NumberOfWorkerThreads: unsafe fn(*mut DefaultPlatform) -> i32,
    pub GetForegroundTaskRunner:
        unsafe fn(*mut DefaultPlatform, *mut Isolate, TaskPriority) -> shared_ptr<TaskRunner, *mut TaskRunner>,
    pub IdleTasksEnabled: unsafe fn(*mut DefaultPlatform, *mut Isolate) -> bool,
    pub CreateBoostablePriorityScope: unsafe fn(*mut DefaultPlatform) -> unique_ptr_ScopedBoostablePriority,
    pub CreateBlockingScope: unsafe fn(*mut DefaultPlatform, BlockingType) -> unique_ptr_ScopedBlockingCall,
    pub MonotonicallyIncreasingTime: unsafe fn(*mut DefaultPlatform) -> f64,
    pub CurrentClockTimeMilliseconds: unsafe fn(*mut DefaultPlatform) -> isize,
    pub CurrentClockTimeMillis: unsafe fn(*mut DefaultPlatform) -> f64,
    pub CurrentClockTimeMillisecondsHighResolution: unsafe fn(*mut DefaultPlatform) -> f64,
    pub GetStackTracePrinter: unsafe fn(*mut DefaultPlatform) -> Option<unsafe fn()>,
    pub GetTracingController: unsafe fn(*mut DefaultPlatform) -> *mut crate::include::v8_platform::TracingController,
    pub DumpWithoutCrashing: unsafe fn(*mut DefaultPlatform),
    pub GetHighAllocationThroughputObserver: unsafe fn(*mut DefaultPlatform) -> *mut HighAllocationThroughputObserver,
    pub CreateJobImpl:
        unsafe fn(*mut DefaultPlatform, TaskPriority, usize, *const SourceLocation) -> unique_ptr_JobHandle,
    pub PostTaskOnWorkerThreadImpl: unsafe fn(*mut DefaultPlatform, TaskPriority, usize, *const SourceLocation),
    pub PostDelayedTaskOnWorkerThreadImpl:
        unsafe fn(*mut DefaultPlatform, TaskPriority, usize, f64, *const SourceLocation),
}

impl rt::Destroy for DefaultPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefaultPlatform) { DefaultPlatform::dtor(this) }
}

pub static DefaultPlatform_VTABLE: rt::Const<(rt::VTable<DefaultPlatform_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPlatform_vtable {
        destroy: DefaultPlatform::dtor,
        delete: |p0| unsafe {
            DefaultPlatform::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetPageAllocator: DefaultPlatform::GetPageAllocator,
        GetThreadIsolatedAllocator: DefaultPlatform::GetThreadIsolatedAllocator,
        GetZeroSegmentSize: DefaultPlatform::GetZeroSegmentSize,
        OnCriticalMemoryPressure: |p0| unsafe { Platform::OnCriticalMemoryPressure(p0 as *mut Platform) },
        NumberOfWorkerThreads: DefaultPlatform::NumberOfWorkerThreads,
        GetForegroundTaskRunner: DefaultPlatform::GetForegroundTaskRunner,
        IdleTasksEnabled: DefaultPlatform::IdleTasksEnabled,
        CreateBoostablePriorityScope: |p0| unsafe { Platform::CreateBoostablePriorityScope(p0 as *mut Platform) },
        CreateBlockingScope: |p0, p1| unsafe { Platform::CreateBlockingScope(p0 as *mut Platform, p1) },
        MonotonicallyIncreasingTime: DefaultPlatform::MonotonicallyIncreasingTime,
        CurrentClockTimeMilliseconds: |p0| unsafe { Platform::CurrentClockTimeMilliseconds(p0 as *mut Platform) },
        CurrentClockTimeMillis: DefaultPlatform::CurrentClockTimeMillis,
        CurrentClockTimeMillisecondsHighResolution: |p0| unsafe {
            Platform::CurrentClockTimeMillisecondsHighResolution(p0 as *mut Platform)
        },
        GetStackTracePrinter: DefaultPlatform::GetStackTracePrinter,
        GetTracingController: DefaultPlatform::GetTracingController,
        DumpWithoutCrashing: |p0| unsafe { Platform::DumpWithoutCrashing(p0 as *mut Platform) },
        GetHighAllocationThroughputObserver: |p0| unsafe {
            Platform::GetHighAllocationThroughputObserver(p0 as *mut Platform)
        },
        CreateJobImpl: |p0, p1, p2, p3| unsafe { DefaultPlatform::CreateJobImpl(p0, p1, rt::same_bytes(p2), p3) },
        PostTaskOnWorkerThreadImpl: |p0, p1, p2, p3| unsafe {
            DefaultPlatform::PostTaskOnWorkerThreadImpl(p0, p1, rt::same_bytes(p2), p3)
        },
        PostDelayedTaskOnWorkerThreadImpl: |p0, p1, p2, p3, p4| unsafe {
            DefaultPlatform::PostDelayedTaskOnWorkerThreadImpl(p0, p1, rt::same_bytes(p2), p3, p4)
        },
    },
},));

impl DefaultPlatform {
    #[inline]
    pub unsafe fn priority_from_index(this: *const Self, i: i32) -> Thread_Priority {
        if (*this).priority_mode_ == priority_mode::kDontApply {
            return thread_priority::kDefault;
        }
        match i as TaskPriority {
            task_priority::kUserBlocking => return thread_priority::kUserBlocking,
            task_priority::kUserVisible => return thread_priority::kUserVisible,
            task_priority::kBestEffort => return thread_priority::kBestEffort,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn priority_to_index(this: *const Self, priority: TaskPriority) -> i32 {
        if (*this).priority_mode_ == priority_mode::kDontApply {
            return 0;
        }
        priority as i32
    }

    #[inline]
    pub unsafe fn num_worker_runners(this: *const Self) -> i32 {
        Self::priority_to_index(this, task_priority::kMaxPriority).wrapping_add(1)
    }
}
