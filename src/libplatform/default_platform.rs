// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/default-platform.cc, src/libplatform/default-platform.h

use crate::include::libplatform::v8_tracing;
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, MessageLoopBehavior, PriorityMode};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, IdleTask, JobHandle, JobTask, PageAllocator, Platform, Task,
    TaskPriority, TaskRunner, ThreadIsolatedAllocator, TracingController,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::map::{MapDefaultForegroundTaskRunner, eq, ne};
use crate::lib::memory::{
    default_delete, make_shared_2, make_shared_with_2_args, make_shared_with_4_args, shared_ptr, unique_ptr,
};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_528_VALUE, SOURCE_LOCATION_IMPL_800_VALUE, source_location};
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_address_space::PartitionAddressSpace;
use crate::lib::utility::{make_pair, pair};
use crate::src::base::debug::stack_trace::StackTrace;
use crate::src::base::debug::stack_trace_posix::{disable_signal_stack_dump, enable_in_process_stack_dumping};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{OS, ThreadPriority};
use crate::src::base::platform::time::{TimeConstants, TimeTicks};
use crate::src::base::sys_info::SysInfo;
use crate::src::copies::lib::memory::{
    make_unique_page_allocator, make_unique_with_args_default_job_handle, make_unique_with_args_default_platform,
    make_unique_with_args_default_platform_ref,
};
use crate::src::libplatform::default_foreground_task_runner::{DefaultForegroundTaskRunner, RunTaskScope};
use crate::src::libplatform::default_job::DefaultJobState;
use crate::src::libplatform::default_thread_isolated_allocator::DefaultThreadIsolatedAllocator;
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunner;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::{ScopedBlockingCall, ScopedBoostablePriority};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatform {
    pub base: Platform,
    pub lock: Mutex,
    pub thread_pool_size: i32,
    pub idle_task_support: IdleTaskSupport,
    pub worker_threads_task_runners:
        [shared_ptr<DefaultWorkerThreadsTaskRunner>; (TaskPriority::MAX_PRIORITY as i32 + 1) as usize],
    pub foreground_task_runner_map: MapDefaultForegroundTaskRunner,
    pub tracing_controller: unique_ptr<TracingController, default_delete<TracingController>>,
    pub page_allocator: unique_ptr<PageAllocator, default_delete<PageAllocator>>,
    pub thread_isolated_allocator: DefaultThreadIsolatedAllocator,
    pub priority_mode: PriorityMode,
    pub time_function_for_testing: Option<unsafe fn() -> f64>,
}

rt::derives!(DefaultPlatform, base: Platform);

impl DefaultPlatform {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_get_foreground_task_runner(
        &self,
        isolate: Ptr<Isolate>,
        priority: TaskPriority,
    ) -> shared_ptr<TaskRunner> {
        ((*self.p().cast::<Ptr<DefaultPlatformVtable>>()).get_foreground_task_runner)(
            self.p().raw(),
            isolate.raw(),
            priority as u8,
        )
    }

    #[inline]
    pub unsafe fn priority_from_index(&self, i: i32) -> ThreadPriority {
        if matches!(self.priority_mode, PriorityMode::DontApply) {
            return ThreadPriority::Default;
        }
        match TaskPriority::from_raw(i as u8) {
            TaskPriority::UserBlocking => ThreadPriority::UserBlocking,
            TaskPriority::UserVisible => ThreadPriority::UserVisible,
            TaskPriority::BestEffort => ThreadPriority::BestEffort,
        }
    }

    #[inline]
    pub unsafe fn priority_to_index(&self, priority: TaskPriority) -> i32 {
        if matches!(self.priority_mode, PriorityMode::DontApply) {
            return 0;
        }
        priority as i32
    }

    #[inline]
    pub unsafe fn num_worker_runners(&self) -> i32 {
        self.priority_to_index(TaskPriority::MAX_PRIORITY).wrapping_add(1)
    }
}

#[cfg(not(feature = "libv8.so"))]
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
    pub create_boostable_priority_scope:
        unsafe fn(*mut DefaultPlatform) -> unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>,
    pub create_blocking_scope:
        unsafe fn(*mut DefaultPlatform, i32) -> unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>>,
    pub monotonically_increasing_time: unsafe fn(*mut DefaultPlatform) -> f64,
    pub current_clock_time_milliseconds: unsafe fn(*mut DefaultPlatform) -> isize,
    pub current_clock_time_millis: unsafe fn(*mut DefaultPlatform) -> f64,
    pub current_clock_time_milliseconds_high_resolution: unsafe fn(*mut DefaultPlatform) -> f64,
    pub get_stack_trace_printer: unsafe fn(*mut DefaultPlatform) -> Option<unsafe fn()>,
    pub get_tracing_controller: unsafe fn(*mut DefaultPlatform) -> *mut TracingController,
    pub dump_without_crashing: unsafe fn(*mut DefaultPlatform),
    pub get_high_allocation_throughput_observer:
        unsafe fn(*mut DefaultPlatform) -> *mut HighAllocationThroughputObserver,
    pub create_job_impl: unsafe fn(
        *mut DefaultPlatform,
        u8,
        usize,
        *const SourceLocation,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub post_task_on_worker_thread_impl: unsafe fn(*mut DefaultPlatform, u8, usize, *const SourceLocation),
    pub post_delayed_task_on_worker_thread_impl: unsafe fn(*mut DefaultPlatform, u8, usize, f64, *const SourceLocation),
}

impl rt::Destroy for DefaultPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefaultPlatform) { DefaultPlatform::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
pub static DEFAULT_PLATFORM_VTABLE: rt::Const<(rt::VTable<DefaultPlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DefaultPlatformVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_page_allocator: |p0| unsafe {
            let p_ = (*p0).get_page_allocator();
            p_.raw()
        },
        get_thread_isolated_allocator: |p0| unsafe {
            let p_ = (*p0).get_thread_isolated_allocator();
            p_.raw()
        },
        get_zero_segment_size: |p0| unsafe { (*p0).get_zero_segment_size() },
        on_critical_memory_pressure: |p0| unsafe { Ptr::new(p0 as *mut Platform).on_critical_memory_pressure() },
        number_of_worker_threads: |p0| unsafe { (*p0).number_of_worker_threads() },
        get_foreground_task_runner: |p0, p1, p2| unsafe {
            (*p0).get_foreground_task_runner(Ptr::new(p1), TaskPriority::from_raw(p2))
        },
        idle_tasks_enabled: |p0, p1| unsafe { (*p0).idle_tasks_enabled(Ptr::new(p1)) },
        create_boostable_priority_scope: |p0| unsafe {
            Ptr::new(p0 as *mut Platform).create_boostable_priority_scope()
        },
        create_blocking_scope: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Platform).create_blocking_scope(BlockingType::from_raw(p1))
        },
        monotonically_increasing_time: |p0| unsafe { (*p0).monotonically_increasing_time() },
        current_clock_time_milliseconds: |p0| unsafe {
            Ptr::new(p0 as *mut Platform).current_clock_time_milliseconds()
        },
        current_clock_time_millis: |p0| unsafe { (*p0).current_clock_time_millis() },
        current_clock_time_milliseconds_high_resolution: |p0| unsafe {
            Ptr::new(p0 as *mut Platform).current_clock_time_milliseconds_high_resolution()
        },
        get_stack_trace_printer: |p0| unsafe { (*p0).get_stack_trace_printer() },
        get_tracing_controller: |p0| unsafe {
            let p_ = (*p0).get_tracing_controller();
            p_.raw()
        },
        dump_without_crashing: |p0| unsafe { Ptr::new(p0 as *mut Platform).dump_without_crashing() },
        get_high_allocation_throughput_observer: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Platform).get_high_allocation_throughput_observer();
            p_.raw()
        },
        create_job_impl: |p0, p1, p2, p3| unsafe {
            (*p0).create_job_impl(TaskPriority::from_raw(p1), rt::same_bytes(p2), Ptr::new(p3))
        },
        post_task_on_worker_thread_impl: |p0, p1, p2, p3| unsafe {
            (*p0).post_task_on_worker_thread_impl(TaskPriority::from_raw(p1), rt::same_bytes(p2), Ptr::new(p3))
        },
        post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| unsafe {
            (*p0).post_delayed_task_on_worker_thread_impl(
                TaskPriority::from_raw(p1),
                rt::same_bytes(p2),
                p3,
                Ptr::new(p4),
            )
        },
    },
},));

pub unsafe fn print_stack_trace() {
    rt::object!(trace = StackTrace::construct());
    trace.print();
    // Avoid dumping duplicate stack trace on abort signal.
    disable_signal_stack_dump();
}

pub const MAX_THREAD_POOL_SIZE: i32 = 16;

pub unsafe fn get_actual_thread_pool_size(mut thread_pool_size: i32) -> i32 {
    rt::dcheck!(thread_pool_size >= 0);
    if thread_pool_size < 1 {
        thread_pool_size = SysInfo::number_of_processors().wrapping_sub(1);
    }
    thread_pool_size.min(MAX_THREAD_POOL_SIZE).max(1)
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn new_default_platform(
    mut thread_pool_size: i32,
    idle_task_support: IdleTaskSupport,
    in_process_stack_dumping: InProcessStackDumping,
    mut tracing_controller: unique_ptr<TracingController, default_delete<TracingController>>,
    mut priority_mode: PriorityMode,
) -> unique_ptr<Platform, default_delete<Platform>> {
    let _tracing_controller = rt::guard(tracing_controller.p());
    if matches!(in_process_stack_dumping, InProcessStackDumping::Enabled) {
        enable_in_process_stack_dumping();
    }
    thread_pool_size = get_actual_thread_pool_size(thread_pool_size);
    rt::scoped!(unique_ptr<DefaultPlatform, default_delete<DefaultPlatform>>, platform = make_unique_with_args_default_platform_ref(thread_pool_size, idle_task_support, tracing_controller.p(), priority_mode.p()));
    unique_ptr::<Platform, default_delete<Platform>>::from_unique_ptr(platform.p())
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn new_single_threaded_default_platform(
    idle_task_support: IdleTaskSupport,
    in_process_stack_dumping: InProcessStackDumping,
    mut tracing_controller: unique_ptr<TracingController, default_delete<TracingController>>,
) -> unique_ptr<Platform, default_delete<Platform>> {
    let _tracing_controller = rt::guard(tracing_controller.p());
    if matches!(in_process_stack_dumping, InProcessStackDumping::Enabled) {
        enable_in_process_stack_dumping();
    }
    rt::scoped!(unique_ptr<DefaultPlatform, default_delete<DefaultPlatform>>, platform = make_unique_with_args_default_platform(0, idle_task_support, tracing_controller.p()));
    unique_ptr::<Platform, default_delete<Platform>>::from_unique_ptr(platform.p())
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn new_default_job_handle(
    platform: Ptr<Platform>,
    mut priority: TaskPriority,
    mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
    mut num_worker_threads: usize,
) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
    let _job_task = rt::guard(job_task.p());
    unique_ptr::<JobHandle, default_delete<JobHandle>>::from_unique_ptr(Ptr::to(
        &mut rt::scoped(make_unique_with_args_default_job_handle(Ptr::to(
            &mut rt::scoped(make_shared_2::<
                DefaultJobState,
                unique_ptr<JobTask, default_delete<JobTask>>,
                Ptr<TaskPriority>,
                Ptr<usize>,
                Platform,
                Ptr<unique_ptr<JobTask, default_delete<JobTask>>>,
                TaskPriority,
                Ptr<usize>,
                Ptr<Platform>,
            >(platform, job_task.p(), priority.p(), num_worker_threads.p()))
            .0,
        )))
        .0,
    ))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn pump_message_loop(platform: Ptr<Platform>, isolate: Ptr<Isolate>, behavior: MessageLoopBehavior) -> bool {
    platform.cast::<DefaultPlatform>().pump_message_loop(isolate, behavior)
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn run_idle_tasks(platform: Ptr<Platform>, isolate: Ptr<Isolate>, idle_time_in_seconds: f64) {
    platform.cast::<DefaultPlatform>().run_idle_tasks(isolate, idle_time_in_seconds);
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn notify_isolate_shutdown(platform: Ptr<Platform>, isolate: Ptr<Isolate>) {
    platform.cast::<DefaultPlatform>().notify_isolate_shutdown(isolate);
}

impl DefaultPlatform {
    pub unsafe fn construct(
        &self,
        thread_pool_size: i32,
        idle_task_support: IdleTaskSupport,
        mut tracing_controller: unique_ptr<TracingController, default_delete<TracingController>>,
        priority_mode: PriorityMode,
    ) {
        let _tracing_controller = rt::guard(tracing_controller.p());
        *self.p().cast::<Platform>().m() = Platform::new();
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_PLATFORM_VTABLE));
        self.lock.construct();
        self.m().thread_pool_size = thread_pool_size;
        self.m().idle_task_support = idle_task_support;
        self.m().worker_threads_task_runners = [
            <shared_ptr<DefaultWorkerThreadsTaskRunner>>::from_ptrrtcvoid(Ptr::null()),
            <shared_ptr<DefaultWorkerThreadsTaskRunner>>::new(),
            <shared_ptr<DefaultWorkerThreadsTaskRunner>>::new(),
        ];
        self.foreground_task_runner_map.construct();
        self.m().tracing_controller = unique_ptr::new_move(tracing_controller.p());
        self.m().page_allocator = {
            unique_ptr::<PageAllocator, default_delete<PageAllocator>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_page_allocator()).0,
            ))
        };
        self.thread_isolated_allocator.construct();
        self.m().priority_mode = priority_mode;
        self.m().time_function_for_testing = None;
        if !self.tracing_controller.to_bool() {
            let controller =
                rt::operator_new(size_of::<v8_tracing::TracingController>()).cast::<v8_tracing::TracingController>();
            controller.construct();
            controller.initialize(Ptr::null());
            self.tracing_controller.reset::<(), (), (), ()>(controller.cast());
        }
        if self.thread_pool_size > 0 {
            self.ensure_background_task_runner_initialized();
        }
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DefaultPlatformVtable>>()).delete)(self.p().raw()) }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_PLATFORM_VTABLE));
        {
            let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
            if self.worker_threads_task_runners[0].to_bool() {
                let mut i: i32 = 0;
                while i < self.num_worker_runners() {
                    self.worker_threads_task_runners
                        .p()
                        .cast::<shared_ptr<DefaultWorkerThreadsTaskRunner>>()
                        .offset(i as isize)
                        .terminate();
                    i += 1;
                }
            }
            let begin = self.foreground_task_runner_map.begin_mut();
            let end = self.foreground_task_runner_map.end_mut();
            while ne(begin, end) {
                let it = begin.deref();
                it.second.terminate();
                begin.inc();
            }
        }
        self.thread_isolated_allocator.destroy();
        self.page_allocator.destroy::<(), (), (), ()>();
        self.tracing_controller.destroy::<(), (), (), ()>();
        self.foreground_task_runner_map.destroy();
        rt::destroy_array(
            self.worker_threads_task_runners.p().cast::<shared_ptr<DefaultWorkerThreadsTaskRunner>>(),
            rt::len(self.worker_threads_task_runners.p()),
        );
        self.lock.destroy();
        Platform::destroy(self);
    }
}

pub unsafe fn default_time_function() -> f64 {
    TimeTicks::now().to_internal_value() as f64 / TimeConstants::MICROSECONDS_PER_SECOND as f64
}

impl DefaultPlatform {
    pub unsafe fn ensure_background_task_runner_initialized(&self) {
        // DCHECK_NULL(worker_threads_task_runners[0]);
        let thread_isolation_key: i32 =
            if self.thread_isolated_allocator.valid() { self.thread_isolated_allocator.pkey() } else { -1 };
        let mut i: i32 = 0;
        while i < self.num_worker_runners() {
            self.worker_threads_task_runners
                .p()
                .cast::<shared_ptr<DefaultWorkerThreadsTaskRunner>>()
                .offset(i as isize)
                .assign_move(Ptr::to(
                    &mut rt::scoped(make_shared_with_4_args::<
                        DefaultWorkerThreadsTaskRunner,
                        _,
                        _,
                        _,
                        _,
                        Option<unsafe fn() -> f64>,
                        _,
                        _,
                        _,
                    >(
                        self.thread_pool_size,
                        if self.time_function_for_testing.is_some() {
                            self.time_function_for_testing
                        } else {
                            Some(default_time_function)
                        },
                        self.priority_from_index(i),
                        thread_isolation_key,
                    ))
                    .0,
                ));
            i += 1;
        }
        // DCHECK_NOT_NULL(worker_threads_task_runners[0]);
    }

    pub unsafe fn set_time_function_for_testing(&self, time_function: Option<unsafe fn() -> f64>) {
        let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
        self.m().time_function_for_testing = time_function;
        // The time function has to be right after the construction of the platform.
        // DCHECK(foreground_task_runner_map.empty());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn pump_message_loop(&self, isolate: Ptr<Isolate>, wait_for_work: MessageLoopBehavior) -> bool {
        let failed_result = matches!(wait_for_work, MessageLoopBehavior::WaitForWork);
        rt::scoped!(
            shared_ptr<DefaultForegroundTaskRunner>,
            task_runner = <shared_ptr<DefaultForegroundTaskRunner>>::new()
        );
        {
            let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
            let it = self.foreground_task_runner_map.find_mut(isolate.p());
            if eq(it, self.foreground_task_runner_map.end_mut()) {
                return failed_result;
            }
            task_runner.assign(it.second);
        }
        rt::scoped!(unique_ptr<Task, default_delete<Task>>, task = task_runner.pop_task_from_queue(wait_for_work));
        if !task.to_bool() {
            return failed_result;
        }
        rt::object!(scope = RunTaskScope::construct(shared_ptr::new_copy(task_runner)));
        task.run();
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn run_idle_tasks(&self, isolate: Ptr<Isolate>, idle_time_in_seconds: f64) {
        rt::dcheck!(matches!(self.idle_task_support, IdleTaskSupport::Enabled));
        rt::scoped!(
            shared_ptr<DefaultForegroundTaskRunner>,
            task_runner = <shared_ptr<DefaultForegroundTaskRunner>>::new()
        );
        {
            let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
            if eq(self.foreground_task_runner_map.find_mut(isolate.p()), self.foreground_task_runner_map.end_mut()) {
                return;
            }
            task_runner.assign(*self.foreground_task_runner_map.index_copy(isolate.p()));
        }
        let deadline_in_seconds = self.monotonically_increasing_time() + idle_time_in_seconds;
        while deadline_in_seconds > self.monotonically_increasing_time() {
            rt::scoped!(unique_ptr<IdleTask, default_delete<IdleTask>>, task = task_runner.pop_task_from_idle_queue());
            if !task.to_bool() {
                return;
            }
            rt::object!(scope = RunTaskScope::construct(shared_ptr::new_copy(task_runner)));
            task.run(deadline_in_seconds);
        }
    }

    pub unsafe fn get_foreground_task_runner(
        &self,
        isolate: Ptr<Isolate>,
        priority: TaskPriority,
    ) -> shared_ptr<TaskRunner> {
        let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
        if eq(self.foreground_task_runner_map.find_mut(isolate.p()), self.foreground_task_runner_map.end_mut()) {
            rt::scoped!(
                shared_ptr<DefaultForegroundTaskRunner>,
                t = make_shared_with_2_args::<DefaultForegroundTaskRunner, _, _, _, Option<unsafe fn() -> f64>>(
                    self.idle_task_support,
                    if self.time_function_for_testing.is_some() {
                        self.time_function_for_testing
                    } else {
                        Some(default_time_function)
                    }
                )
            );
            rt::scoped!(
                pair<Ptr<Isolate>, shared_ptr<DefaultForegroundTaskRunner>>,
                t_2 = make_pair::<
                    Ptr<Ptr<Isolate>>,
                    shared_ptr<DefaultForegroundTaskRunner>,
                    _,
                    _,
                    Ptr<Isolate>,
                    shared_ptr<DefaultForegroundTaskRunner>,
                >(isolate, t.p())
            );
            self.foreground_task_runner_map.insert_pair(t_2.p());
        }
        shared_ptr::from_shared_ptr_copy(*self.foreground_task_runner_map.index_copy(isolate.p()))
    }

    pub unsafe fn post_task_on_worker_thread_impl(
        &self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        // If this DCHECK fires, then this means that either
        // - V8 is running without the --single-threaded flag but the platform was
        //   created as a single-threaded platform or
        // - some component in V8 is ignoring --single-threaded and posting a
        //   background task.
        let index = self.priority_to_index(priority);
        // DCHECK_NOT_NULL(worker_threads_task_runners[index]);
        self.worker_threads_task_runners
            .p()
            .cast::<shared_ptr<DefaultWorkerThreadsTaskRunner>>()
            .offset(index as isize)
            .post_task(
                unique_ptr::new_move(task.p()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_800_VALUE.p() }),
            );
    }

    pub unsafe fn post_delayed_task_on_worker_thread_impl(
        &self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        // If this DCHECK fires, then this means that either
        // - V8 is running without the --single-threaded flag but
        //   but the platform was created as a single-threaded platform.
        // - or some component in V8 is ignoring --single-threaded
        //   and posting a background task.
        let index = self.priority_to_index(priority);
        // DCHECK_NOT_NULL(worker_threads_task_runners[index]);
        self.worker_threads_task_runners
            .p()
            .cast::<shared_ptr<DefaultWorkerThreadsTaskRunner>>()
            .offset(index as isize)
            .post_delayed_task(
                unique_ptr::new_move(task.p()),
                delay_in_seconds,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_528_VALUE.p() }),
            );
    }

    pub unsafe fn idle_tasks_enabled(&self, isolate: Ptr<Isolate>) -> bool {
        matches!(self.idle_task_support, IdleTaskSupport::Enabled)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn create_job_impl(
        &self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
        location: Ptr<SourceLocation>,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(job_task.p());
        let mut num_worker_threads = self.number_of_worker_threads() as usize;
        if matches!(priority, TaskPriority::BestEffort) && num_worker_threads > 2 {
            num_worker_threads = 2;
        }
        new_default_job_handle(self.p().cast(), priority, unique_ptr::new_move(job_task.p()), num_worker_threads)
    }

    pub unsafe fn monotonically_increasing_time(&self) -> f64 {
        if self.time_function_for_testing.is_some() {
            return rt::known(self.time_function_for_testing)();
        }
        default_time_function()
    }

    pub unsafe fn current_clock_time_millis(&self) -> f64 { OS::time_current_millis() }

    pub unsafe fn get_tracing_controller(&self) -> Ptr<TracingController> { self.tracing_controller.get() }

    pub unsafe fn set_tracing_controller(
        &self,
        mut tracing_controller: unique_ptr<TracingController, default_delete<TracingController>>,
    ) {
        let _tracing_controller = rt::guard(tracing_controller.p());
        // DCHECK_NOT_NULL(tracing_controller.get());
        self.tracing_controller.assign_move::<(), (), ()>(tracing_controller.p());
    }

    /// v8::Platform implementation.
    pub unsafe fn number_of_worker_threads(&self) -> i32 { self.thread_pool_size }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_stack_trace_printer(&self) -> Option<unsafe fn()> { Some(print_stack_trace) }

    pub unsafe fn get_page_allocator(&self) -> Ptr<PageAllocator> { self.page_allocator.get() }

    pub unsafe fn get_thread_isolated_allocator(&self) -> Ptr<ThreadIsolatedAllocator> {
        if self.thread_isolated_allocator.valid() {
            return self.thread_isolated_allocator.p().cast();
        }
        Ptr::null()
    }

    pub unsafe fn get_zero_segment_size(&self) -> usize { PartitionAddressSpace::get_zero_segment_size() }

    pub unsafe fn notify_isolate_shutdown(&self, isolate: Ptr<Isolate>) {
        rt::scoped!(
            shared_ptr<DefaultForegroundTaskRunner>,
            taskrunner = <shared_ptr<DefaultForegroundTaskRunner>>::new()
        );
        {
            let _guard = rt::scoped(MutexGuard::new(self.lock.p()));
            let it = self.foreground_task_runner_map.find_mut(isolate.p());
            if ne(it, self.foreground_task_runner_map.end_mut()) {
                taskrunner.assign(it.second);
                self.foreground_task_runner_map.erase_tree_iterator(it);
            }
        }
        taskrunner.terminate();
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/libplatform/default_platform.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
