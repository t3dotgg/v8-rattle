// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/default-platform.cc, src/libplatform/default-platform.h

use crate::include::libplatform::v8_tracing;
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, MessageLoopBehavior, PriorityMode};
use crate::include::libplatform::v8_tracing::TraceBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, IdleTaskVtable, PageAllocator, Platform, TaskPriority, TaskRunner,
    TaskVtable, ThreadIsolatedAllocator, TracingController,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::map::{MapDefaultForegroundTaskRunner, __map_iterator, eq, ne};
use crate::lib::memory::{
    UniquePtrDefaultJobHandle, UniquePtrDefaultPlatform, UniquePtrIdleTask, UniquePtrJobHandle, UniquePtrJobTask,
    UniquePtrPageAllocator, UniquePtrPageAllocator_2, UniquePtrPlatform, UniquePtrScopedBlockingCall,
    UniquePtrScopedBoostablePriority, UniquePtrTask, UniquePtrTracingController, make_shared_0, make_shared_0_2,
    make_shared_3, make_unique_2, make_unique_with_args_move_2, shared_ptr,
};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_112_VALUE, SOURCE_LOCATION_IMPL_791_VALUE, source_location};
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_address_space::PartitionAddressSpace;
use crate::lib::tree::{TreeIteratorDefaultForegroundTaskRunner, __tree_node};
use crate::lib::utility::{PairIsolatePtr, make_pair_move};
use crate::opaque::ValueTypeDefaultForegroundTaskRunner;
use crate::src::base::page_allocator;
use crate::src::base::debug::stack_trace::StackTrace;
use crate::src::base::debug::stack_trace_posix::{disable_signal_stack_dump, enable_in_process_stack_dumping};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{OS, ThreadPriority};
use crate::src::base::platform::time::{TimeConstants, TimeTicks};
use crate::src::base::sys_info::SysInfo;
use crate::src::copies::lib::memory::{make_unique_default_platform_i32, make_unique_default_platform_i32_ref};
use crate::src::libplatform::default_foreground_task_runner::{DefaultForegroundTaskRunner, RunTaskScope};
use crate::src::libplatform::default_job::{DefaultJobHandle, DefaultJobState};
use crate::src::libplatform::default_thread_isolated_allocator::DefaultThreadIsolatedAllocator;
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunner;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatform {
    pub base: Platform,
    pub lock: Mutex,
    pub thread_pool_size: i32,
    pub idle_task_support: IdleTaskSupport,
    pub worker_threads_task_runners:
        [shared_ptr<DefaultWorkerThreadsTaskRunner>; (TaskPriority::MaxPriority as i32 + 1) as usize],
    pub foreground_task_runner_map: MapDefaultForegroundTaskRunner,
    pub tracing_controller: UniquePtrTracingController,
    pub page_allocator: UniquePtrPageAllocator,
    pub thread_isolated_allocator: DefaultThreadIsolatedAllocator,
    pub priority_mode: PriorityMode,
    pub time_function_for_testing: Option<unsafe fn() -> f64>,
}

impl DefaultPlatform {
    #[inline]
    pub unsafe fn priority_from_index(this: *const Self, i: i32) -> ThreadPriority {
        if matches!((*this).priority_mode, PriorityMode::DontApply) {
            return ThreadPriority::Default;
        }
        match TaskPriority::task_priority(i as u8) {
            TaskPriority::UserBlocking => ThreadPriority::UserBlocking,
            TaskPriority::UserVisible => ThreadPriority::UserVisible,
            TaskPriority::BestEffort => ThreadPriority::BestEffort,
        }
    }

    #[inline]
    pub unsafe fn priority_to_index(this: *const Self, priority: TaskPriority) -> i32 {
        if matches!((*this).priority_mode, PriorityMode::DontApply) {
            return 0;
        }
        priority as i32
    }

    #[inline]
    pub unsafe fn num_worker_runners(this: *const Self) -> i32 {
        Self::priority_to_index(this, TaskPriority::MaxPriority).wrapping_add(1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformVtable {
    pub destroy: unsafe fn(*mut DefaultPlatform),
    pub delete: unsafe fn(*mut DefaultPlatform),
    pub get_page_allocator: unsafe fn(*mut DefaultPlatform) -> *mut PageAllocator,
    pub get_thread_isolated_allocator: unsafe fn(*mut DefaultPlatform) -> *mut ThreadIsolatedAllocator,
    pub get_zero_segment_size: unsafe fn(*mut DefaultPlatform) -> usize,
    pub on_critical_memory_pressure: unsafe fn(*mut DefaultPlatform),
    pub number_of_worker_threads: unsafe fn(*mut DefaultPlatform) -> i32,
    pub get_foreground_task_runner: unsafe fn(*mut DefaultPlatform, *mut Isolate, u8) -> shared_ptr<TaskRunner>,
    pub idle_tasks_enabled: unsafe fn(*mut DefaultPlatform, *mut Isolate) -> bool,
    pub create_boostable_priority_scope: unsafe fn(*mut DefaultPlatform) -> UniquePtrScopedBoostablePriority,
    pub create_blocking_scope: unsafe fn(*mut DefaultPlatform, i32) -> UniquePtrScopedBlockingCall,
    pub monotonically_increasing_time: unsafe fn(*mut DefaultPlatform) -> f64,
    pub current_clock_time_milliseconds: unsafe fn(*mut DefaultPlatform) -> isize,
    pub current_clock_time_millis: unsafe fn(*mut DefaultPlatform) -> f64,
    pub current_clock_time_milliseconds_high_resolution: unsafe fn(*mut DefaultPlatform) -> f64,
    pub get_stack_trace_printer: unsafe fn(*mut DefaultPlatform) -> Option<unsafe fn()>,
    pub get_tracing_controller: unsafe fn(*mut DefaultPlatform) -> *mut TracingController,
    pub dump_without_crashing: unsafe fn(*mut DefaultPlatform),
    pub get_high_allocation_throughput_observer:
        unsafe fn(*mut DefaultPlatform) -> *mut HighAllocationThroughputObserver,
    pub create_job_impl: unsafe fn(*mut DefaultPlatform, u8, usize, *const SourceLocation) -> UniquePtrJobHandle,
    pub post_task_on_worker_thread_impl: unsafe fn(*mut DefaultPlatform, u8, usize, *const SourceLocation),
    pub post_delayed_task_on_worker_thread_impl: unsafe fn(*mut DefaultPlatform, u8, usize, f64, *const SourceLocation),
}

impl rt::Destroy for DefaultPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefaultPlatform) { DefaultPlatform::destroy(this) }
}

pub static DEFAULT_PLATFORM_VTABLE: rt::Const<(rt::VTable<DefaultPlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPlatformVtable {
        destroy: DefaultPlatform::destroy,
        delete: |p0| unsafe {
            DefaultPlatform::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_page_allocator: DefaultPlatform::get_page_allocator,
        get_thread_isolated_allocator: DefaultPlatform::get_thread_isolated_allocator,
        get_zero_segment_size: DefaultPlatform::get_zero_segment_size,
        on_critical_memory_pressure: |p0| unsafe { Platform::on_critical_memory_pressure(p0 as *mut Platform) },
        number_of_worker_threads: DefaultPlatform::number_of_worker_threads,
        get_foreground_task_runner: |p0, p1, p2| unsafe {
            DefaultPlatform::get_foreground_task_runner(p0, p1, TaskPriority::task_priority(p2))
        },
        idle_tasks_enabled: DefaultPlatform::idle_tasks_enabled,
        create_boostable_priority_scope: |p0| unsafe { Platform::create_boostable_priority_scope(p0 as *mut Platform) },
        create_blocking_scope: |p0, p1| unsafe {
            Platform::create_blocking_scope(p0 as *mut Platform, BlockingType::blocking_type(p1))
        },
        monotonically_increasing_time: DefaultPlatform::monotonically_increasing_time,
        current_clock_time_milliseconds: |p0| unsafe { Platform::current_clock_time_milliseconds(p0 as *mut Platform) },
        current_clock_time_millis: DefaultPlatform::current_clock_time_millis,
        current_clock_time_milliseconds_high_resolution: |p0| unsafe {
            Platform::current_clock_time_milliseconds_high_resolution(p0 as *mut Platform)
        },
        get_stack_trace_printer: DefaultPlatform::get_stack_trace_printer,
        get_tracing_controller: DefaultPlatform::get_tracing_controller,
        dump_without_crashing: |p0| unsafe { Platform::dump_without_crashing(p0 as *mut Platform) },
        get_high_allocation_throughput_observer: |p0| unsafe {
            Platform::get_high_allocation_throughput_observer(p0 as *mut Platform)
        },
        create_job_impl: |p0, p1, p2, p3| unsafe {
            DefaultPlatform::create_job_impl(p0, TaskPriority::task_priority(p1), rt::same_bytes(p2), p3)
        },
        post_task_on_worker_thread_impl: |p0, p1, p2, p3| unsafe {
            DefaultPlatform::post_task_on_worker_thread_impl(
                p0,
                TaskPriority::task_priority(p1),
                rt::same_bytes(p2),
                p3,
            )
        },
        post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| unsafe {
            DefaultPlatform::post_delayed_task_on_worker_thread_impl(
                p0,
                TaskPriority::task_priority(p1),
                rt::same_bytes(p2),
                p3,
                p4,
            )
        },
    },
},));

pub unsafe fn print_stack_trace() {
    rt::object!(trace = StackTrace::construct());
    StackTrace::print(trace);
    // Avoid dumping duplicate stack trace on abort signal.
    disable_signal_stack_dump();
}

pub const MAX_THREAD_POOL_SIZE: i32 = 16;

pub unsafe fn get_actual_thread_pool_size(mut thread_pool_size: i32) -> i32 {
    if thread_pool_size < 1 {
        thread_pool_size = SysInfo::number_of_processors().wrapping_sub(1);
    }
    thread_pool_size.min(MAX_THREAD_POOL_SIZE).max(1)
}

pub unsafe fn new_default_platform(
    mut thread_pool_size: i32,
    idle_task_support: IdleTaskSupport,
    in_process_stack_dumping: InProcessStackDumping,
    mut tracing_controller: UniquePtrTracingController,
    mut priority_mode: PriorityMode,
) -> UniquePtrPlatform {
    let _tracing_controller = rt::guard(&raw mut tracing_controller);
    if matches!(in_process_stack_dumping, InProcessStackDumping::Enabled) {
        enable_in_process_stack_dumping();
    }
    thread_pool_size = get_actual_thread_pool_size(thread_pool_size);
    rt::scoped!(
        UniquePtrDefaultPlatform,
        platform = make_unique_default_platform_i32_ref(
            thread_pool_size,
            idle_task_support,
            &raw mut tracing_controller,
            &raw mut priority_mode
        )
    );
    UniquePtrPlatform::from_unique_ptr::<UniquePtrDefaultPlatform, DefaultPlatform>(&raw mut platform)
}

pub unsafe fn new_single_threaded_default_platform(
    idle_task_support: IdleTaskSupport,
    in_process_stack_dumping: InProcessStackDumping,
    mut tracing_controller: UniquePtrTracingController,
) -> UniquePtrPlatform {
    let _tracing_controller = rt::guard(&raw mut tracing_controller);
    if matches!(in_process_stack_dumping, InProcessStackDumping::Enabled) {
        enable_in_process_stack_dumping();
    }
    rt::scoped!(
        UniquePtrDefaultPlatform,
        platform = make_unique_default_platform_i32(0, idle_task_support, &raw mut tracing_controller)
    );
    UniquePtrPlatform::from_unique_ptr::<UniquePtrDefaultPlatform, DefaultPlatform>(&raw mut platform)
}

pub unsafe fn new_default_job_handle(
    platform: *mut Platform,
    mut priority: TaskPriority,
    mut job_task: UniquePtrJobTask,
    mut num_worker_threads: usize,
) -> UniquePtrJobHandle {
    let _job_task = rt::guard(&raw mut job_task);
    UniquePtrJobHandle::from_unique_ptr::<UniquePtrDefaultJobHandle, DefaultJobHandle>(
        &mut rt::scoped(make_unique_with_args_move_2::<shared_ptr<DefaultJobState>, DefaultJobHandle>(
            &mut rt::scoped(make_shared_3::<
                *mut Platform,
                *mut UniquePtrJobTask,
                *mut TaskPriority,
                *mut usize,
                DefaultJobState,
                *mut Platform,
                UniquePtrJobTask,
                *mut TaskPriority,
                *mut usize,
            >(platform, &raw mut job_task, &raw mut priority, &raw mut num_worker_threads))
            .0,
        ))
        .0,
    )
}

pub unsafe fn pump_message_loop(platform: *mut Platform, isolate: *mut Isolate, behavior: MessageLoopBehavior) -> bool {
    DefaultPlatform::pump_message_loop(platform as *mut DefaultPlatform, isolate, behavior)
}

pub unsafe fn run_idle_tasks(platform: *mut Platform, isolate: *mut Isolate, idle_time_in_seconds: f64) {
    DefaultPlatform::run_idle_tasks(platform as *mut DefaultPlatform, isolate, idle_time_in_seconds);
}

pub unsafe fn notify_isolate_shutdown(platform: *mut Platform, isolate: *mut Isolate) {
    DefaultPlatform::notify_isolate_shutdown(platform as *mut DefaultPlatform, isolate);
}

impl DefaultPlatform {
    pub unsafe fn construct(
        this: *mut Self,
        thread_pool_size: i32,
        idle_task_support: IdleTaskSupport,
        mut tracing_controller: UniquePtrTracingController,
        priority_mode: PriorityMode,
    ) {
        let _tracing_controller = rt::guard(&raw mut tracing_controller);
        *(this as *mut Platform) = Platform::new();
        (*this).base.vptr = &raw const DEFAULT_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
        Mutex::construct(&raw mut (*this).lock);
        (*this).thread_pool_size = thread_pool_size;
        (*this).idle_task_support = idle_task_support;
        (*this).worker_threads_task_runners = [
            <shared_ptr<DefaultWorkerThreadsTaskRunner>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            <shared_ptr<DefaultWorkerThreadsTaskRunner>>::new(),
            <shared_ptr<DefaultWorkerThreadsTaskRunner>>::new(),
        ];
        MapDefaultForegroundTaskRunner::construct(&raw mut (*this).foreground_task_runner_map);
        (*this).tracing_controller = UniquePtrTracingController::new_move(&raw mut tracing_controller);
        (*this).page_allocator = {
            UniquePtrPageAllocator::from_unique_ptr::<UniquePtrPageAllocator_2, page_allocator::PageAllocator>(
                &mut rt::scoped(make_unique_2::<page_allocator::PageAllocator>()).0,
            )
        };
        DefaultThreadIsolatedAllocator::construct(&raw mut (*this).thread_isolated_allocator);
        (*this).priority_mode = priority_mode;
        (*this).time_function_for_testing = None;
        if !(*this).tracing_controller.to_bool() {
            let controller =
                rt::operator_new(size_of::<v8_tracing::TracingController>()) as *mut v8_tracing::TracingController;
            v8_tracing::TracingController::construct(controller);
            v8_tracing::TracingController::initialize(controller, std::ptr::null_mut::<TraceBuffer>());
            UniquePtrTracingController::reset_tracing_controller(
                &raw mut (*this).tracing_controller,
                controller as *mut TracingController,
            );
        }
        if (*this).thread_pool_size > 0 {
            Self::ensure_background_task_runner_initialized(this);
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const DEFAULT_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock));
            if (*this).worker_threads_task_runners[0].to_bool() {
                let mut i: i32 = 0;
                while i < Self::num_worker_runners(this) {
                    DefaultWorkerThreadsTaskRunner::terminate(
                        (*(&raw mut (*this).worker_threads_task_runners
                            as *mut shared_ptr<DefaultWorkerThreadsTaskRunner>)
                            .offset(i as isize))
                        .arrow(),
                    );
                    i += 1;
                }
            }
            let mut begin = MapDefaultForegroundTaskRunner::begin(&raw mut (*this).foreground_task_runner_map);
            let end = MapDefaultForegroundTaskRunner::end(&raw mut (*this).foreground_task_runner_map);
            while ne::<
                *mut Isolate,
                shared_ptr<DefaultForegroundTaskRunner>,
                __tree_node<ValueTypeDefaultForegroundTaskRunner, PairIsolatePtr>,
            >(begin, end)
            {
                let it = __map_iterator::<TreeIteratorDefaultForegroundTaskRunner>::deref(&raw const begin)
                    as *const PairIsolatePtr;
                DefaultForegroundTaskRunner::terminate((*it).second.arrow());
                __map_iterator::<TreeIteratorDefaultForegroundTaskRunner>::inc(&raw mut begin);
            }
        }
        DefaultThreadIsolatedAllocator::destroy(&raw mut (*this).thread_isolated_allocator);
        UniquePtrPageAllocator::destroy::<(), (), ()>(&raw mut (*this).page_allocator);
        UniquePtrTracingController::destroy::<(), (), ()>(&raw mut (*this).tracing_controller);
        MapDefaultForegroundTaskRunner::destroy::<__tree_node<ValueTypeDefaultForegroundTaskRunner, PairIsolatePtr>, ()>(
            &raw mut (*this).foreground_task_runner_map,
        );
        rt::destroy_array(
            &raw mut (*this).worker_threads_task_runners as *mut shared_ptr<DefaultWorkerThreadsTaskRunner>,
            rt::len(&raw const (*this).worker_threads_task_runners),
        );
        Mutex::destroy(&raw mut (*this).lock);
        Platform::destroy(this as *mut Platform);
    }
}

pub unsafe fn default_time_function() -> f64 {
    TimeTicks::now().base.to_internal_value() as f64 / TimeConstants::MICROSECONDS_PER_SECOND as f64
}

impl DefaultPlatform {
    pub unsafe fn ensure_background_task_runner_initialized(this: *mut Self) {
        let mut i: i32 = 0;
        while i < Self::num_worker_runners(this) {
            <shared_ptr<DefaultWorkerThreadsTaskRunner>>::assign_move(
                (&raw mut (*this).worker_threads_task_runners as *mut shared_ptr<DefaultWorkerThreadsTaskRunner>)
                    .offset(i as isize),
                &mut rt::scoped(make_shared_0::<
                    i32,
                    Option<unsafe fn() -> f64>,
                    ThreadPriority,
                    DefaultWorkerThreadsTaskRunner,
                    *const i32,
                    Option<unsafe fn() -> f64>,
                    ThreadPriority,
                >(
                    (*this).thread_pool_size,
                    if (*this).time_function_for_testing.is_some() {
                        (*this).time_function_for_testing
                    } else {
                        Some(default_time_function)
                    },
                    Self::priority_from_index(this, i),
                ))
                .0,
            );
            i += 1;
        }
    }

    pub unsafe fn set_time_function_for_testing(this: *mut Self, time_function: Option<unsafe fn() -> f64>) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock));
        (*this).time_function_for_testing = time_function;
        // The time function has to be right after the construction of the platform.
    }

    pub unsafe fn pump_message_loop(
        this: *mut Self,
        isolate: *mut Isolate,
        wait_for_work: MessageLoopBehavior,
    ) -> bool {
        let failed_result = matches!(wait_for_work, MessageLoopBehavior::WaitForWork);
        rt::scoped!(
            shared_ptr<DefaultForegroundTaskRunner>,
            task_runner = <shared_ptr<DefaultForegroundTaskRunner>>::new()
        );
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock));
            let it =
                MapDefaultForegroundTaskRunner::find(&raw mut (*this).foreground_task_runner_map, &raw const isolate);
            if eq::<
                *mut Isolate,
                shared_ptr<DefaultForegroundTaskRunner>,
                __tree_node<ValueTypeDefaultForegroundTaskRunner, PairIsolatePtr>,
            >(it, MapDefaultForegroundTaskRunner::end(&raw mut (*this).foreground_task_runner_map))
            {
                return failed_result;
            }
            <shared_ptr<DefaultForegroundTaskRunner>>::assign(
                &raw mut task_runner,
                (*__map_iterator::<TreeIteratorDefaultForegroundTaskRunner>::arrow(&raw const it)).second,
            );
        }
        rt::scoped!(
            UniquePtrTask,
            task = DefaultForegroundTaskRunner::pop_task_from_queue(task_runner.arrow(), wait_for_work)
        );
        if !task.to_bool() {
            return failed_result;
        }
        rt::object!(scope = RunTaskScope::construct(<shared_ptr<DefaultForegroundTaskRunner>>::new_copy(task_runner)));
        let object = task.arrow();
        ((**(object as *const *const TaskVtable)).run)(object);
        true
    }

    pub unsafe fn run_idle_tasks(this: *mut Self, isolate: *mut Isolate, idle_time_in_seconds: f64) {
        rt::scoped!(
            shared_ptr<DefaultForegroundTaskRunner>,
            task_runner = <shared_ptr<DefaultForegroundTaskRunner>>::new()
        );
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock));
            if eq::<
                *mut Isolate,
                shared_ptr<DefaultForegroundTaskRunner>,
                __tree_node<ValueTypeDefaultForegroundTaskRunner, PairIsolatePtr>,
            >(
                MapDefaultForegroundTaskRunner::find(&raw mut (*this).foreground_task_runner_map, &raw const isolate),
                MapDefaultForegroundTaskRunner::end(&raw mut (*this).foreground_task_runner_map),
            ) {
                return;
            }
            <shared_ptr<DefaultForegroundTaskRunner>>::assign(
                &raw mut task_runner,
                *MapDefaultForegroundTaskRunner::index(&raw mut (*this).foreground_task_runner_map, &raw const isolate),
            );
        }
        let deadline_in_seconds: f64 = Self::monotonically_increasing_time(this) + idle_time_in_seconds;
        while deadline_in_seconds > Self::monotonically_increasing_time(this) {
            rt::scoped!(
                UniquePtrIdleTask,
                task = DefaultForegroundTaskRunner::pop_task_from_idle_queue(task_runner.arrow())
            );
            if !task.to_bool() {
                return;
            }
            rt::object!(
                scope = RunTaskScope::construct(<shared_ptr<DefaultForegroundTaskRunner>>::new_copy(task_runner))
            );
            let object = task.arrow();
            ((**(object as *const *const IdleTaskVtable)).run)(object, deadline_in_seconds);
        }
    }

    pub unsafe fn get_foreground_task_runner(
        this: *mut Self,
        isolate: *mut Isolate,
        priority: TaskPriority,
    ) -> shared_ptr<TaskRunner> {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock));
        if eq::<
            *mut Isolate,
            shared_ptr<DefaultForegroundTaskRunner>,
            __tree_node<ValueTypeDefaultForegroundTaskRunner, PairIsolatePtr>,
        >(
            MapDefaultForegroundTaskRunner::find(&raw mut (*this).foreground_task_runner_map, &raw const isolate),
            MapDefaultForegroundTaskRunner::end(&raw mut (*this).foreground_task_runner_map),
        ) {
            {
                rt::temp!(t, shared_ptr<DefaultForegroundTaskRunner>);
                rt::temp!(t_2, PairIsolatePtr);
                *t.p() = make_shared_0_2::<
                    IdleTaskSupport,
                    Option<unsafe fn() -> f64>,
                    DefaultForegroundTaskRunner,
                    *mut IdleTaskSupport,
                    Option<unsafe fn() -> f64>,
                >(
                    (*this).idle_task_support,
                    if (*this).time_function_for_testing.is_some() {
                        (*this).time_function_for_testing
                    } else {
                        Some(default_time_function)
                    },
                );
                let a = t.live();
                *t_2.p() = make_pair_move::<*mut Isolate, shared_ptr<DefaultForegroundTaskRunner>>(isolate, a);
                MapDefaultForegroundTaskRunner::insert(&raw mut (*this).foreground_task_runner_map, t_2.live());
            }
        }
        <shared_ptr<TaskRunner>>::from_shared_ptr::<DefaultForegroundTaskRunner>(
            *MapDefaultForegroundTaskRunner::index(&raw mut (*this).foreground_task_runner_map, &raw const isolate),
        )
    }

    pub unsafe fn post_task_on_worker_thread_impl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: UniquePtrTask,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        // If this DCHECK fires, then this means that either
        // - V8 is running without the --single-threaded flag but the platform was
        //   created as a single-threaded platform or
        // - some component in V8 is ignoring --single-threaded and posting a
        //   background task.
        let index = Self::priority_to_index(this, priority);
        TaskRunner::post_task(
            (*(&raw mut (*this).worker_threads_task_runners as *mut shared_ptr<DefaultWorkerThreadsTaskRunner>)
                .offset(index as isize))
            .arrow() as *mut TaskRunner,
            UniquePtrTask::new_move(&raw mut task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_791_VALUE.p() }),
        );
    }

    pub unsafe fn post_delayed_task_on_worker_thread_impl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: UniquePtrTask,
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
        TaskRunner::post_delayed_task(
            (*(&raw mut (*this).worker_threads_task_runners as *mut shared_ptr<DefaultWorkerThreadsTaskRunner>)
                .offset(index as isize))
            .arrow() as *mut TaskRunner,
            UniquePtrTask::new_move(&raw mut task),
            delay_in_seconds,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_112_VALUE.p() }),
        );
    }

    pub unsafe fn idle_tasks_enabled(this: *mut Self, isolate: *mut Isolate) -> bool {
        matches!((*this).idle_task_support, IdleTaskSupport::Enabled)
    }

    pub unsafe fn create_job_impl(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: UniquePtrJobTask,
        location: *const SourceLocation,
    ) -> UniquePtrJobHandle {
        let _job_task = rt::guard(&raw mut job_task);
        let mut num_worker_threads = Self::number_of_worker_threads(this) as usize;
        if matches!(priority, TaskPriority::BestEffort) && num_worker_threads > 2 {
            num_worker_threads = 2;
        }
        new_default_job_handle(
            this as *mut Platform,
            priority,
            UniquePtrJobTask::new_move(&raw mut job_task),
            num_worker_threads,
        )
    }

    pub unsafe fn monotonically_increasing_time(this: *mut Self) -> f64 {
        if (*this).time_function_for_testing.is_some() {
            return rt::known((*this).time_function_for_testing)();
        }
        default_time_function()
    }

    pub unsafe fn current_clock_time_millis(this: *mut Self) -> f64 { OS::time_current_millis() }

    pub unsafe fn get_tracing_controller(this: *mut Self) -> *mut TracingController { (*this).tracing_controller.get() }

    pub unsafe fn set_tracing_controller(this: *mut Self, mut tracing_controller: UniquePtrTracingController) {
        let _tracing_controller = rt::guard(&raw mut tracing_controller);
        UniquePtrTracingController::assign_move::<(), ()>(
            &raw mut (*this).tracing_controller,
            &raw mut tracing_controller,
        );
    }

    /// v8::Platform implementation.
    pub unsafe fn number_of_worker_threads(this: *mut Self) -> i32 { (*this).thread_pool_size }

    pub unsafe fn get_stack_trace_printer(this: *mut Self) -> Option<unsafe fn()> { Some(print_stack_trace) }

    pub unsafe fn get_page_allocator(this: *mut Self) -> *mut PageAllocator { (*this).page_allocator.get() }

    pub unsafe fn get_thread_isolated_allocator(this: *mut Self) -> *mut ThreadIsolatedAllocator {
        if DefaultThreadIsolatedAllocator::valid(&raw const (*this).thread_isolated_allocator) {
            return &raw mut (*this).thread_isolated_allocator as *mut ThreadIsolatedAllocator;
        }
        std::ptr::null_mut::<ThreadIsolatedAllocator>()
    }

    pub unsafe fn get_zero_segment_size(this: *mut Self) -> usize { PartitionAddressSpace::get_zero_segment_size() }

    pub unsafe fn notify_isolate_shutdown(this: *mut Self, isolate: *mut Isolate) {
        rt::scoped!(
            shared_ptr<DefaultForegroundTaskRunner>,
            taskrunner = <shared_ptr<DefaultForegroundTaskRunner>>::new()
        );
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock));
            let it =
                MapDefaultForegroundTaskRunner::find(&raw mut (*this).foreground_task_runner_map, &raw const isolate);
            if ne::<
                *mut Isolate,
                shared_ptr<DefaultForegroundTaskRunner>,
                __tree_node<ValueTypeDefaultForegroundTaskRunner, PairIsolatePtr>,
            >(it, MapDefaultForegroundTaskRunner::end(&raw mut (*this).foreground_task_runner_map))
            {
                <shared_ptr<DefaultForegroundTaskRunner>>::assign(
                    &raw mut taskrunner,
                    (*__map_iterator::<TreeIteratorDefaultForegroundTaskRunner>::arrow(&raw const it)).second,
                );
                MapDefaultForegroundTaskRunner::erase_tree_iterator_value_type___tree_iterator___map_iterator(
                    &raw mut (*this).foreground_task_runner_map,
                    it,
                );
            }
        }
        DefaultForegroundTaskRunner::terminate(taskrunner.arrow());
    }
}
