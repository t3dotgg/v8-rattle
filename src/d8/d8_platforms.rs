// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/d8/d8-platforms.cc, src/d8/d8-platforms.h

use std::ptr;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, IdleTask, JobDelegate, JobHandle, JobTask, PageAllocator, Platform,
    ScopedBlockingCall, ScopedBoostablePriority, Task, TaskPriority, TaskRunner, ThreadIsolatedAllocator,
    TracingController,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::memory::{
    NewWithNativeModule, NewWithTask, default_delete, make_shared_with_2_args, make_unique_with_args_2,
    make_unique_with_args_move, shared_ptr, unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_address_space::PartitionAddressSpace;
use crate::lib::unordered_map::{UnorderedMapDelayedTaskRunner, eq};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::{TimeConstants, TimeDelta};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::d8::copies::lib::memory::{make_unique_with_args_0, make_unique_with_args_isize};
use crate::src::d8::copies::lib::source_location::SOURCE_LOCATION_IMPL_VALUE;
use crate::src::libplatform::default_platform::new_default_job_handle;
use rt::{Place as _, Ptr, Text as _};

/// We use the task queue of {PROCESS_GLOBAL_PREDICTABLE_PLATFORM_WORKER_TASK_QUEUE}
/// for worker tasks of the {PredictablePlatform}. At the moment, {nullptr} is a
/// valid value for the isolate. If this ever changes, we either have to allocate
/// a core isolate, or refactor the implementation of worker tasks in the
/// {PredictablePlatform}.
pub static PROCESS_GLOBAL_PREDICTABLE_PLATFORM_WORKER_TASK_QUEUE: rt::Const<Ptr<Isolate>> = rt::Const::new(Ptr::null());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PredictablePlatform {
    pub base: Platform,
    pub synthetic_time: atomic<usize, __atomic_base<usize>>,
    pub platform: unique_ptr<Platform, default_delete<Platform>>,
}

rt::derives!(PredictablePlatform, base: Platform);

impl PredictablePlatform {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PredictablePlatformVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.platform.destroy::<(), (), (), ()>();
        Platform::destroy(self);
    }

    #[inline]
    pub unsafe fn new(mut platform: unique_ptr<Platform, default_delete<Platform>>) -> Self {
        let _platform = rt::guard(platform.p());
        let mut this = Self {
            base: Platform::new(),
            synthetic_time: atomic::from_value(0),
            platform: unique_ptr::new_move(platform.p()),
        };
        this.vptr = Ptr::new(rt::table!(PREDICTABLE_PLATFORM_VTABLE));
        // DCHECK_NOT_NULL(platform);
        this
    }

    #[inline]
    pub unsafe fn get_page_allocator(&self) -> Ptr<PageAllocator> { self.platform.dyn_get_page_allocator() }

    #[inline]
    pub unsafe fn on_critical_memory_pressure(&self) { self.platform.dyn_on_critical_memory_pressure(); }

    #[inline]
    pub unsafe fn get_foreground_task_runner(
        &self,
        isolate: Ptr<Isolate>,
        priority: TaskPriority,
    ) -> shared_ptr<TaskRunner> {
        self.platform.get_foreground_task_runner_with_priority(isolate, priority)
    }

    #[inline]
    pub unsafe fn number_of_worker_threads(&self) -> i32 {
        // The predictable platform executes everything on the main thread, but we
        // still pretend to have the default number of worker threads to not
        // unnecessarily change behaviour of the platform.
        self.platform.number_of_worker_threads()
    }

    #[inline]
    pub unsafe fn post_task_on_worker_thread_impl(
        &self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        // We post worker tasks on the foreground task runner of the
        // {PROCESS_GLOBAL_PREDICTABLE_PLATFORM_WORKER_TASK_QUEUE} isolate. The task
        // queue of the {PROCESS_GLOBAL_PREDICTABLE_PLATFORM_WORKER_TASK_QUEUE} isolate
        // is then executed on the main thread to achieve predictable behavior.
        //
        // In this context here it is okay to call {get_foreground_task_runner} from a
        // background thread. The reason is that code is executed sequentially with
        // the PredictablePlatform, and that the {DefaultPlatform} does not access
        // the isolate but only uses it as the key in a HashMap.
        rt::scoped(self.platform.get_foreground_task_runner_with_priority(
            *PROCESS_GLOBAL_PREDICTABLE_PLATFORM_WORKER_TASK_QUEUE.p(),
            priority,
        ))
        .0
        .post_task(
            unique_ptr::new_move(task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn post_delayed_task_on_worker_thread_impl(
        &self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        // Never run delayed tasks.
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(&self, isolate: Ptr<Isolate>) -> bool { false }

    #[inline]
    pub unsafe fn create_job_impl(
        &self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
        location: Ptr<SourceLocation>,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(job_task.p());
        // Do not call {platform->post_job} here, as this would create a job that
        // posts tasks directly to the underlying default platform.
        new_default_job_handle(
            self.p().cast(),
            priority,
            unique_ptr::new_move(job_task.p()),
            self.number_of_worker_threads() as usize,
        )
    }

    #[inline]
    pub unsafe fn monotonically_increasing_time(&self) -> f64 {
        // In predictable mode, there should be no (observable) concurrency, but we
        // still run some tests that explicitly specify '--predictable' in the
        // '--isolates' variant, where several threads run the same test in
        // different isolates. To avoid TSan issues in that scenario we use atomic
        // increments here.
        let synthetic_time = self.synthetic_time.fetch_add(1, MEMORY_ORDER_RELAXED);
        1e-5 * synthetic_time as f64
    }

    #[inline]
    pub unsafe fn current_clock_time_millis(&self) -> f64 {
        self.monotonically_increasing_time() * TimeConstants::MILLISECONDS_PER_SECOND as f64
    }

    #[inline]
    pub unsafe fn get_tracing_controller(&self) -> Ptr<TracingController> { self.platform.get_tracing_controller() }

    #[inline]
    pub unsafe fn get_thread_isolated_allocator(&self) -> Ptr<ThreadIsolatedAllocator> {
        self.platform.dyn_get_thread_isolated_allocator()
    }

    #[inline]
    pub unsafe fn get_zero_segment_size(&self) -> usize { PartitionAddressSpace::get_zero_segment_size() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PredictablePlatformVtable {
    pub destroy: unsafe fn(*mut PredictablePlatform),
    pub delete: unsafe fn(*mut PredictablePlatform),
    pub get_page_allocator: unsafe fn(*mut PredictablePlatform) -> *mut PageAllocator,
    pub get_thread_isolated_allocator: unsafe fn(*mut PredictablePlatform) -> *mut ThreadIsolatedAllocator,
    pub get_zero_segment_size: unsafe fn(*mut PredictablePlatform) -> usize,
    pub on_critical_memory_pressure: unsafe fn(*mut PredictablePlatform),
    pub number_of_worker_threads: unsafe fn(*mut PredictablePlatform) -> i32,
    pub get_foreground_task_runner: unsafe fn(*mut PredictablePlatform, *mut Isolate, u8) -> shared_ptr<TaskRunner>,
    pub idle_tasks_enabled: unsafe fn(*mut PredictablePlatform, *mut Isolate) -> bool,
    pub create_boostable_priority_scope:
        unsafe fn(
            *mut PredictablePlatform,
        ) -> unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>,
    pub create_blocking_scope:
        unsafe fn(*mut PredictablePlatform, i32) -> unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>>,
    pub monotonically_increasing_time: unsafe fn(*mut PredictablePlatform) -> f64,
    pub current_clock_time_milliseconds: unsafe fn(*mut PredictablePlatform) -> isize,
    pub current_clock_time_millis: unsafe fn(*mut PredictablePlatform) -> f64,
    pub current_clock_time_milliseconds_high_resolution: unsafe fn(*mut PredictablePlatform) -> f64,
    pub get_stack_trace_printer: unsafe fn(*mut PredictablePlatform) -> Option<unsafe fn()>,
    pub get_tracing_controller: unsafe fn(*mut PredictablePlatform) -> *mut TracingController,
    pub dump_without_crashing: unsafe fn(*mut PredictablePlatform),
    pub get_high_allocation_throughput_observer:
        unsafe fn(*mut PredictablePlatform) -> *mut HighAllocationThroughputObserver,
    pub create_job_impl: unsafe fn(
        *mut PredictablePlatform,
        u8,
        usize,
        *const SourceLocation,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub post_task_on_worker_thread_impl: unsafe fn(*mut PredictablePlatform, u8, usize, *const SourceLocation),
    pub post_delayed_task_on_worker_thread_impl:
        unsafe fn(*mut PredictablePlatform, u8, usize, f64, *const SourceLocation),
}

pub static PREDICTABLE_PLATFORM_VTABLE: rt::Const<(rt::VTable<PredictablePlatformVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PredictablePlatformVtable {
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
            on_critical_memory_pressure: |p0| unsafe { (*p0).on_critical_memory_pressure() },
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
            get_stack_trace_printer: |p0| unsafe { Ptr::new(p0 as *mut Platform).get_stack_trace_printer() },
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

rt::forward!(PredictablePlatform as NewWithNativeModule<unique_ptr<Platform, default_delete<Platform>>>: new(platform: unique_ptr<Platform, default_delete<Platform>>) -> Self = Self::new);

/// Returns a predictable v8::Platform implementation.
/// Worker threads are disabled, idle tasks are disallowed, and the time reported
/// by {monotonically_increasing_time} is deterministic.
pub unsafe fn make_predictable_platform(
    mut platform: unique_ptr<Platform, default_delete<Platform>>,
) -> unique_ptr<Platform, default_delete<Platform>> {
    let _platform = rt::guard(platform.p());
    unique_ptr::<Platform, default_delete<Platform>>::from_unique_ptr(Ptr::to(
        &mut rt::scoped(make_unique_with_args_2::<PredictablePlatform, _, _>(platform.p())).0,
    ))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedTasksPlatform {
    pub base: Platform,
    pub platform: unique_ptr<Platform, default_delete<Platform>>,
    /// The Mutex protects the RNG, which is used by foreground and background
    /// threads, and the {delayed_task_runners} map might be accessed concurrently
    /// by the shared_ptr destructor.
    pub mutex: Mutex,
    pub rng: RandomNumberGenerator,
    pub delayed_task_runners: UnorderedMapDelayedTaskRunner,
}

rt::derives!(DelayedTasksPlatform, base: Platform);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedTaskRunner {
    pub base: TaskRunner,
    pub task_runner: shared_ptr<TaskRunner>,
    pub platform: Ptr<DelayedTasksPlatform>,
}

rt::derives!(DelayedTaskRunner, base: TaskRunner);

impl DelayedTaskRunner {
    #[inline]
    pub unsafe fn new(mut task_runner: shared_ptr<TaskRunner>, platform: Ptr<DelayedTasksPlatform>) -> Self {
        let _task_runner = rt::guard(task_runner.p());
        let mut this = Self { base: TaskRunner::new(), task_runner: shared_ptr::new_copy(task_runner), platform };
        this.vptr = Ptr::new(rt::table!(DELAYED_TASK_RUNNER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        {
            let original_runner = self.task_runner.get();
            let _lock_guard = rt::scoped(MutexGuard::new(self.platform.mutex.p()));
            let delayed_task_runners = self.platform.delayed_task_runners.p();
            // The strong reference count drops to zero before this destructor
            // acquires {platform->mutex}. In that window, a concurrent call to
            // {get_foreground_task_runner} for the same {original_runner} may have
            // already created a new {DelayedTaskRunner} (and possibly also destroyed
            // it). Only erase the map entry if it still exists and is expired.
            let it = delayed_task_runners.find_mut_3(original_runner.p());
            if !eq(it, delayed_task_runners.end_mut()) && it.second.expired() {
                delayed_task_runners.erase(it);
            }
        }
        self.task_runner.destroy();
        TaskRunner::destroy(self);
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(&self) -> bool { self.task_runner.idle_tasks_enabled() }

    #[inline]
    pub unsafe fn non_nestable_tasks_enabled(&self) -> bool { self.task_runner.dyn_non_nestable_tasks_enabled() }

    #[inline]
    pub unsafe fn non_nestable_delayed_tasks_enabled(&self) -> bool {
        self.task_runner.dyn_non_nestable_delayed_tasks_enabled()
    }

    #[inline]
    pub unsafe fn post_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.task_runner.post_task(self.platform.make_delayed_task(unique_ptr::new_move(task.p())), *location);
    }

    #[inline]
    pub unsafe fn post_non_nestable_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.task_runner
            .post_non_nestable_task(self.platform.make_delayed_task(unique_ptr::new_move(task.p())), *location);
    }

    #[inline]
    pub unsafe fn post_delayed_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.task_runner.post_delayed_task(
            self.platform.make_delayed_task(unique_ptr::new_move(task.p())),
            delay_in_seconds,
            *location,
        );
    }

    #[inline]
    pub unsafe fn post_non_nestable_delayed_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.task_runner.post_non_nestable_delayed_task(
            self.platform.make_delayed_task(unique_ptr::new_move(task.p())),
            delay_in_seconds,
            *location,
        );
    }

    #[inline]
    pub unsafe fn post_idle_task_impl(
        &self,
        mut task: unique_ptr<IdleTask, default_delete<IdleTask>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.task_runner
            .post_idle_task(self.platform.make_delayed_idle_task(unique_ptr::new_move(task.p())), *location);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedTaskRunnerVtable {
    pub idle_tasks_enabled: unsafe fn(*mut DelayedTaskRunner) -> bool,
    pub non_nestable_tasks_enabled: unsafe fn(*const DelayedTaskRunner) -> bool,
    pub non_nestable_delayed_tasks_enabled: unsafe fn(*const DelayedTaskRunner) -> bool,
    pub destroy: unsafe fn(*mut DelayedTaskRunner),
    pub delete: unsafe fn(*mut DelayedTaskRunner),
    pub post_task_impl: unsafe fn(*mut DelayedTaskRunner, usize, *const SourceLocation),
    pub post_non_nestable_task_impl: unsafe fn(*mut DelayedTaskRunner, usize, *const SourceLocation),
    pub post_delayed_task_impl: unsafe fn(*mut DelayedTaskRunner, usize, f64, *const SourceLocation),
    pub post_non_nestable_delayed_task_impl: unsafe fn(*mut DelayedTaskRunner, usize, f64, *const SourceLocation),
    pub post_idle_task_impl: unsafe fn(*mut DelayedTaskRunner, usize, *const SourceLocation),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedTask {
    pub base: Task,
    pub task: unique_ptr<Task, default_delete<Task>>,
    pub delay_ms: i32,
}

rt::derives!(DelayedTask, base: Task);

impl DelayedTask {
    #[inline]
    pub unsafe fn new(mut task: unique_ptr<Task, default_delete<Task>>, delay_ms: i32) -> Self {
        let _task = rt::guard(task.p());
        let mut this = Self { base: Task::new(), task: unique_ptr::new_move(task.p()), delay_ms };
        this.vptr = Ptr::new(rt::table!(DELAYED_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run(&self) {
        OS::sleep(TimeDelta::from_microseconds(self.delay_ms as isize));
        self.task.run();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedTaskVtable {
    pub destroy: unsafe fn(*mut DelayedTask),
    pub delete: unsafe fn(*mut DelayedTask),
    pub run: unsafe fn(*mut DelayedTask),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedIdleTask {
    pub base: IdleTask,
    pub task: unique_ptr<IdleTask, default_delete<IdleTask>>,
    pub delay_ms: i32,
}

rt::derives!(DelayedIdleTask, base: IdleTask);

impl DelayedIdleTask {
    #[inline]
    pub unsafe fn new(mut task: unique_ptr<IdleTask, default_delete<IdleTask>>, delay_ms: i32) -> Self {
        let _task = rt::guard(task.p());
        let mut this = Self { base: IdleTask::new(), task: unique_ptr::new_move(task.p()), delay_ms };
        this.vptr = Ptr::new(rt::table!(DELAYED_IDLE_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run(&self, deadline_in_seconds: f64) {
        OS::sleep(TimeDelta::from_microseconds(self.delay_ms as isize));
        self.task.run(deadline_in_seconds);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedIdleTaskVtable {
    pub destroy: unsafe fn(*mut DelayedIdleTask),
    pub delete: unsafe fn(*mut DelayedIdleTask),
    pub run: unsafe fn(*mut DelayedIdleTask, f64),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedJob {
    pub base: JobTask,
    pub job_task: unique_ptr<JobTask, default_delete<JobTask>>,
    pub delay_ms: i32,
}

rt::derives!(DelayedJob, base: JobTask);

impl DelayedJob {
    #[inline]
    pub unsafe fn new(mut job_task: unique_ptr<JobTask, default_delete<JobTask>>, delay_ms: i32) -> Self {
        let _job_task = rt::guard(job_task.p());
        let mut this = Self { base: JobTask::new(), job_task: unique_ptr::new_move(job_task.p()), delay_ms };
        this.vptr = Ptr::new(rt::table!(DELAYED_JOB_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        // If this job is being executed via worker tasks (as e.g. the
        // {DefaultJobHandle} implementation does it), the worker task would
        // already include a delay. In order to not depend on that, we add our own
        // delay here anyway.
        OS::sleep(TimeDelta::from_microseconds(self.delay_ms as isize));
        self.job_task.run(delegate);
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        self.job_task.get_max_concurrency(worker_count)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedJobVtable {
    pub destroy: unsafe fn(*mut DelayedJob),
    pub delete: unsafe fn(*mut DelayedJob),
    pub run: unsafe fn(*mut DelayedJob, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const DelayedJob, usize) -> usize,
}

impl DelayedTasksPlatform {
    #[inline]
    pub unsafe fn construct(&self, mut platform: unique_ptr<Platform, default_delete<Platform>>) {
        let _platform = rt::guard(platform.p());
        *self.p().cast::<Platform>().m() = Platform::new();
        self.m().vptr = Ptr::new(rt::table!(DELAYED_TASKS_PLATFORM_VTABLE));
        self.m().platform = unique_ptr::new_move(platform.p());
        self.mutex.construct();
        self.rng.construct();
        self.m().delayed_task_runners = UnorderedMapDelayedTaskRunner::new();
        // DCHECK_NOT_NULL(platform);
    }

    #[inline]
    pub unsafe fn construct_with_random_seed(
        &self,
        mut platform: unique_ptr<Platform, default_delete<Platform>>,
        random_seed: isize,
    ) {
        let _platform = rt::guard(platform.p());
        *self.p().cast::<Platform>().m() = Platform::new();
        self.m().vptr = Ptr::new(rt::table!(DELAYED_TASKS_PLATFORM_VTABLE));
        self.m().platform = unique_ptr::new_move(platform.p());
        self.mutex.construct();
        self.rng.construct_with_seed(random_seed);
        self.m().delayed_task_runners = UnorderedMapDelayedTaskRunner::new();
        // DCHECK_NOT_NULL(platform);
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DelayedTasksPlatformVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        // When the platform shuts down, all task runners must be freed.
        // DCHECK_EQ(0, delayed_task_runners.size());
        self.delayed_task_runners.destroy();
        self.mutex.destroy();
        self.platform.destroy::<(), (), (), ()>();
        Platform::destroy(self);
    }

    #[inline]
    pub unsafe fn get_page_allocator(&self) -> Ptr<PageAllocator> { self.platform.dyn_get_page_allocator() }

    #[inline]
    pub unsafe fn on_critical_memory_pressure(&self) { self.platform.dyn_on_critical_memory_pressure(); }

    #[inline]
    pub unsafe fn get_foreground_task_runner(
        &self,
        isolate: Ptr<Isolate>,
        priority: TaskPriority,
    ) -> shared_ptr<TaskRunner> {
        rt::scoped!(
            shared_ptr<TaskRunner>,
            runner = self.platform.get_foreground_task_runner_with_priority(isolate, priority)
        );
        let _lock_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        // Check if we can re-materialize the weak ptr in our map.
        let weak_delayed_runner = self.delayed_task_runners.index(Ptr::to(&mut runner.get()));
        rt::scoped!(shared_ptr<DelayedTaskRunner>, delayed_runner = weak_delayed_runner.lock());
        if !delayed_runner.to_bool() {
            // Create a new {DelayedTaskRunner} and keep a weak reference in our map.
            delayed_runner.assign_move(Ptr::to(
                &mut rt::scoped(make_shared_with_2_args::<
                    DelayedTaskRunner,
                    Ptr<shared_ptr<TaskRunner>>,
                    Ptr<Self>,
                    _,
                    Ptr<Ptr<Self>>,
                >(runner, Ptr::to(&mut { self.p() })))
                .0,
            ));
            weak_delayed_runner.assign(delayed_runner);
        }
        shared_ptr::from_shared_ptr(delayed_runner.p())
    }

    #[inline]
    pub unsafe fn number_of_worker_threads(&self) -> i32 { self.platform.number_of_worker_threads() }

    #[inline]
    pub unsafe fn post_task_on_worker_thread_impl(
        &self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.platform.post_task_on_worker_thread(
            priority,
            self.make_delayed_task(unique_ptr::new_move(task.p())),
            *location,
        );
    }

    #[inline]
    pub unsafe fn post_delayed_task_on_worker_thread_impl(
        &self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.platform.post_delayed_task_on_worker_thread(
            priority,
            self.make_delayed_task(unique_ptr::new_move(task.p())),
            delay_in_seconds,
            *location,
        );
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(&self, isolate: Ptr<Isolate>) -> bool {
        self.platform.dyn_idle_tasks_enabled(isolate)
    }

    #[inline]
    pub unsafe fn create_job_impl(
        &self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
        location: Ptr<SourceLocation>,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(job_task.p());
        self.platform.create_job(priority, self.make_delayed_job(unique_ptr::new_move(job_task.p())), *location)
    }

    #[inline]
    pub unsafe fn monotonically_increasing_time(&self) -> f64 { self.platform.monotonically_increasing_time() }

    #[inline]
    pub unsafe fn current_clock_time_millis(&self) -> f64 { self.platform.current_clock_time_millis() }

    #[inline]
    pub unsafe fn get_tracing_controller(&self) -> Ptr<TracingController> { self.platform.get_tracing_controller() }

    #[inline]
    pub unsafe fn get_thread_isolated_allocator(&self) -> Ptr<ThreadIsolatedAllocator> {
        self.platform.dyn_get_thread_isolated_allocator()
    }

    #[inline]
    pub unsafe fn get_zero_segment_size(&self) -> usize { PartitionAddressSpace::get_zero_segment_size() }
}

pub static DELAYED_TASK_RUNNER_VTABLE: rt::Const<(rt::VTable<DelayedTaskRunnerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DelayedTaskRunnerVtable {
            idle_tasks_enabled: |p0| unsafe { (*p0).idle_tasks_enabled() },
            non_nestable_tasks_enabled: |p0| unsafe { (*p0).non_nestable_tasks_enabled() },
            non_nestable_delayed_tasks_enabled: |p0| unsafe { (*p0).non_nestable_delayed_tasks_enabled() },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            post_task_impl: |p0, p1, p2| unsafe { (*p0).post_task_impl(rt::same_bytes(p1), Ptr::new(p2)) },
            post_non_nestable_task_impl: |p0, p1, p2| unsafe {
                (*p0).post_non_nestable_task_impl(rt::same_bytes(p1), Ptr::new(p2))
            },
            post_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                (*p0).post_delayed_task_impl(rt::same_bytes(p1), p2, Ptr::new(p3))
            },
            post_non_nestable_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                (*p0).post_non_nestable_delayed_task_impl(rt::same_bytes(p1), p2, Ptr::new(p3))
            },
            post_idle_task_impl: |p0, p1, p2| unsafe { (*p0).post_idle_task_impl(rt::same_bytes(p1), Ptr::new(p2)) },
        },
    },));

impl DelayedTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DelayedTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.task.destroy::<(), (), (), ()>();
        Task::destroy(self);
    }
}

pub static DELAYED_TASK_VTABLE: rt::Const<(rt::VTable<DelayedTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DelayedTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
    },
},));

impl DelayedIdleTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DelayedIdleTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.task.destroy::<(), (), (), ()>();
        IdleTask::destroy(self);
    }
}

pub static DELAYED_IDLE_TASK_VTABLE: rt::Const<(rt::VTable<DelayedIdleTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DelayedIdleTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { (*p0).run(p1) },
    },
},));

impl DelayedJob {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DelayedJobVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.job_task.destroy::<(), (), (), ()>();
        JobTask::destroy(self);
    }
}

pub static DELAYED_JOB_VTABLE: rt::Const<(rt::VTable<DelayedJobVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DelayedJobVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
        get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
    },
},));

impl DelayedTasksPlatform {
    #[inline]
    pub unsafe fn get_random_delay_in_milliseconds(&self) -> i32 {
        let _lock_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let delay_fraction = self.rng.next_double();
        // Sleep up to 100ms (100000us). Square {delay_fraction} to shift
        // distribution towards shorter sleeps.
        rt::f64_to_i32(1e5 * (delay_fraction * delay_fraction))
    }

    #[inline]
    pub unsafe fn make_delayed_task(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
    ) -> unique_ptr<Task, default_delete<Task>> {
        let _task = rt::guard(task.p());
        unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_with_args_move::<DelayedTask, _, _, _>(
                task.p(),
                Ptr::to(&mut self.get_random_delay_in_milliseconds()),
            ))
            .0,
        ))
    }

    #[inline]
    pub unsafe fn make_delayed_idle_task(
        &self,
        mut task: unique_ptr<IdleTask, default_delete<IdleTask>>,
    ) -> unique_ptr<IdleTask, default_delete<IdleTask>> {
        let _task = rt::guard(task.p());
        unique_ptr::<IdleTask, default_delete<IdleTask>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_with_args_move::<DelayedIdleTask, _, _, _>(
                task.p(),
                Ptr::to(&mut self.get_random_delay_in_milliseconds()),
            ))
            .0,
        ))
    }

    #[inline]
    pub unsafe fn make_delayed_job(
        &self,
        mut task: unique_ptr<JobTask, default_delete<JobTask>>,
    ) -> unique_ptr<JobTask, default_delete<JobTask>> {
        let _task = rt::guard(task.p());
        unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_with_args_move::<DelayedJob, _, _, _>(
                task.p(),
                Ptr::to(&mut self.get_random_delay_in_milliseconds()),
            ))
            .0,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedTasksPlatformVtable {
    pub destroy: unsafe fn(*mut DelayedTasksPlatform),
    pub delete: unsafe fn(*mut DelayedTasksPlatform),
    pub get_page_allocator: unsafe fn(*mut DelayedTasksPlatform) -> *mut PageAllocator,
    pub get_thread_isolated_allocator: unsafe fn(*mut DelayedTasksPlatform) -> *mut ThreadIsolatedAllocator,
    pub get_zero_segment_size: unsafe fn(*mut DelayedTasksPlatform) -> usize,
    pub on_critical_memory_pressure: unsafe fn(*mut DelayedTasksPlatform),
    pub number_of_worker_threads: unsafe fn(*mut DelayedTasksPlatform) -> i32,
    pub get_foreground_task_runner: unsafe fn(*mut DelayedTasksPlatform, *mut Isolate, u8) -> shared_ptr<TaskRunner>,
    pub idle_tasks_enabled: unsafe fn(*mut DelayedTasksPlatform, *mut Isolate) -> bool,
    pub create_boostable_priority_scope:
        unsafe fn(
            *mut DelayedTasksPlatform,
        ) -> unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>,
    pub create_blocking_scope:
        unsafe fn(*mut DelayedTasksPlatform, i32) -> unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>>,
    pub monotonically_increasing_time: unsafe fn(*mut DelayedTasksPlatform) -> f64,
    pub current_clock_time_milliseconds: unsafe fn(*mut DelayedTasksPlatform) -> isize,
    pub current_clock_time_millis: unsafe fn(*mut DelayedTasksPlatform) -> f64,
    pub current_clock_time_milliseconds_high_resolution: unsafe fn(*mut DelayedTasksPlatform) -> f64,
    pub get_stack_trace_printer: unsafe fn(*mut DelayedTasksPlatform) -> Option<unsafe fn()>,
    pub get_tracing_controller: unsafe fn(*mut DelayedTasksPlatform) -> *mut TracingController,
    pub dump_without_crashing: unsafe fn(*mut DelayedTasksPlatform),
    pub get_high_allocation_throughput_observer:
        unsafe fn(*mut DelayedTasksPlatform) -> *mut HighAllocationThroughputObserver,
    pub create_job_impl: unsafe fn(
        *mut DelayedTasksPlatform,
        u8,
        usize,
        *const SourceLocation,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub post_task_on_worker_thread_impl: unsafe fn(*mut DelayedTasksPlatform, u8, usize, *const SourceLocation),
    pub post_delayed_task_on_worker_thread_impl:
        unsafe fn(*mut DelayedTasksPlatform, u8, usize, f64, *const SourceLocation),
}

pub static DELAYED_TASKS_PLATFORM_VTABLE: rt::Const<(rt::VTable<DelayedTasksPlatformVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DelayedTasksPlatformVtable {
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
            on_critical_memory_pressure: |p0| unsafe { (*p0).on_critical_memory_pressure() },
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
            get_stack_trace_printer: |p0| unsafe { Ptr::new(p0 as *mut Platform).get_stack_trace_printer() },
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

rt::forward!(DelayedTask as NewWithTask<unique_ptr<Task, default_delete<Task>>, i32>: new(task: unique_ptr<Task, default_delete<Task>>, delay_ms: i32) -> Self = Self::new);
rt::forward!(DelayedIdleTask as NewWithTask<unique_ptr<IdleTask, default_delete<IdleTask>>, i32>: new(task: unique_ptr<IdleTask, default_delete<IdleTask>>, delay_ms: i32) -> Self = Self::new);
rt::forward!(DelayedJob as NewWithTask<unique_ptr<JobTask, default_delete<JobTask>>, i32>: new(job_task: unique_ptr<JobTask, default_delete<JobTask>>, delay_ms: i32) -> Self = Self::new);

/// Returns a v8::Platform implementation which randomly delays tasks (both
/// foreground and background) for stress-testing different interleavings.
/// If {random_seed} is 0, a random seed is chosen.
pub unsafe fn make_delayed_tasks_platform(
    mut platform: unique_ptr<Platform, default_delete<Platform>>,
    mut random_seed: isize,
) -> unique_ptr<Platform, default_delete<Platform>> {
    let _platform = rt::guard(platform.p());
    if random_seed != 0 {
        return unique_ptr::<Platform, default_delete<Platform>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_with_args_isize(platform.p(), random_seed.p())).0,
        ));
    }
    unique_ptr::<Platform, default_delete<Platform>>::from_unique_ptr(Ptr::to(
        &mut rt::scoped(make_unique_with_args_0(platform.p())).0,
    ))
}
