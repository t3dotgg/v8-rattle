// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/d8/d8-platforms.cc, src/d8/d8-platforms.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_maybe::Destroy;
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, IdleTask, JobDelegate, JobHandle, JobTask, PageAllocator, Platform,
    ScopedBlockingCall, ScopedBoostablePriority, Task, TaskPriority, TaskRunner, ThreadIsolatedAllocator,
    TracingController,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELAXED, atomic};
use crate::lib::memory::{
    ConstructWithImpl, Delete, NewWithNativeModule, NewWithTask, default_delete, make_shared_0_2,
    make_unique_with_args_2, make_unique_with_args_move_2, make_unique_with_args_move_3, shared_ptr, unique_ptr,
    weak_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_address_space::PartitionAddressSpace;
use crate::lib::unordered_map::{UnorderedMapDelayedTaskRunner, eq};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::{TimeConstants, TimeDelta};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::d8::copies::lib::memory::make_unique_args_delayed_tasks_platform;
use crate::src::d8::copies::lib::source_location::SOURCE_LOCATION_IMPL_2_VALUE;
use crate::src::libplatform::default_platform::new_default_job_handle;

/// We use the task queue of {PROCESS_GLOBAL_PREDICTABLE_PLATFORM_WORKER_TASK_QUEUE}
/// for worker tasks of the {PredictablePlatform}. At the moment, {nullptr} is a
/// valid value for the isolate. If this ever changes, we either have to allocate
/// a core isolate, or refactor the implementation of worker tasks in the
/// {PredictablePlatform}.
pub static PROCESS_GLOBAL_PREDICTABLE_PLATFORM_WORKER_TASK_QUEUE: rt::Const<*mut Isolate> =
    rt::Const::new(std::ptr::null_mut::<Isolate>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PredictablePlatform {
    pub base: Platform,
    pub synthetic_time: atomic<usize, AtomicBaseTrue<usize>>,
    pub platform: unique_ptr<Platform, default_delete<Platform>>,
}

impl PredictablePlatform {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const PredictablePlatformVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<Platform, default_delete<Platform>>::destroy::<(), (), ()>(&raw mut (*this).platform);
        Platform::destroy(this as *mut Platform);
    }
}

rt::forward!(PredictablePlatform as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl PredictablePlatform {
    #[inline]
    pub unsafe fn new(mut platform: unique_ptr<Platform, default_delete<Platform>>) -> Self {
        let _platform = rt::guard(&raw mut platform);
        let mut this = Self {
            base: Platform::new(),
            synthetic_time: atomic::<usize, AtomicBaseTrue<usize>>::from_d(0),
            platform: unique_ptr::<Platform, default_delete<Platform>>::new_move(&raw mut platform),
        };
        this.base.vptr = rt::table!(PREDICTABLE_PLATFORM_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn get_page_allocator(this: *mut Self) -> *mut PageAllocator {
        Platform::dyn_get_page_allocator((*this).platform.arrow())
    }

    #[inline]
    pub unsafe fn on_critical_memory_pressure(this: *mut Self) {
        Platform::dyn_on_critical_memory_pressure((*this).platform.arrow());
    }

    #[inline]
    pub unsafe fn get_foreground_task_runner(
        this: *mut Self,
        isolate: *mut Isolate,
        priority: TaskPriority,
    ) -> shared_ptr<TaskRunner> {
        Platform::get_foreground_task_runner_with_priority((*this).platform.arrow(), isolate, priority)
    }

    #[inline]
    pub unsafe fn number_of_worker_threads(this: *mut Self) -> i32 {
        // The predictable platform executes everything on the main thread, but we
        // still pretend to have the default number of worker threads to not
        // unnecessarily change behaviour of the platform.
        Platform::number_of_worker_threads((*this).platform.arrow())
    }

    #[inline]
    pub unsafe fn post_task_on_worker_thread_impl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        // We post worker tasks on the foreground task runner of the
        // {PROCESS_GLOBAL_PREDICTABLE_PLATFORM_WORKER_TASK_QUEUE} isolate. The task
        // queue of the {PROCESS_GLOBAL_PREDICTABLE_PLATFORM_WORKER_TASK_QUEUE} isolate
        // is then executed on the main thread to achieve predictable behavior.
        //
        // In this context here it is okay to call {get_foreground_task_runner} from a
        // background thread. The reason is that code is executed sequentially with
        // the PredictablePlatform, and that the {DefaultPlatform} does not access
        // the isolate but only uses it as the key in a HashMap.
        TaskRunner::post_task(
            rt::scoped(Platform::get_foreground_task_runner_with_priority(
                (*this).platform.arrow(),
                *PROCESS_GLOBAL_PREDICTABLE_PLATFORM_WORKER_TASK_QUEUE.p(),
                priority,
            ))
            .0
            .arrow(),
            unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn post_delayed_task_on_worker_thread_impl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        // Never run delayed tasks.
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(this: *mut Self, isolate: *mut Isolate) -> bool { false }

    #[inline]
    pub unsafe fn create_job_impl(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
        location: *const SourceLocation,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(&raw mut job_task);
        // Do not call {platform->post_job} here, as this would create a job that
        // posts tasks directly to the underlying default platform.
        new_default_job_handle(
            this as *mut Platform,
            priority,
            unique_ptr::<JobTask, default_delete<JobTask>>::new_move(&raw mut job_task),
            Self::number_of_worker_threads(this) as usize,
        )
    }

    #[inline]
    pub unsafe fn monotonically_increasing_time(this: *mut Self) -> f64 {
        // In predictable mode, there should be no (observable) concurrency, but we
        // still run some tests that explicitly specify '--predictable' in the
        // '--isolates' variant, where several threads run the same test in
        // different isolates. To avoid TSan issues in that scenario we use atomic
        // increments here.
        let synthetic_time =
            AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).synthetic_time.base, 1, MEMORY_ORDER_RELAXED);
        1e-5 * synthetic_time as f64
    }

    #[inline]
    pub unsafe fn current_clock_time_millis(this: *mut Self) -> f64 {
        Self::monotonically_increasing_time(this) * TimeConstants::MILLISECONDS_PER_SECOND as f64
    }

    #[inline]
    pub unsafe fn get_tracing_controller(this: *mut Self) -> *mut TracingController {
        Platform::get_tracing_controller((*this).platform.arrow())
    }

    #[inline]
    pub unsafe fn get_thread_isolated_allocator(this: *mut Self) -> *mut ThreadIsolatedAllocator {
        Platform::dyn_get_thread_isolated_allocator((*this).platform.arrow())
    }

    #[inline]
    pub unsafe fn get_zero_segment_size(this: *mut Self) -> usize { PartitionAddressSpace::get_zero_segment_size() }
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
        type_info: std::ptr::null(),
        slots: PredictablePlatformVtable {
            destroy: PredictablePlatform::destroy,
            delete: |p0| unsafe {
                PredictablePlatform::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_page_allocator: PredictablePlatform::get_page_allocator,
            get_thread_isolated_allocator: PredictablePlatform::get_thread_isolated_allocator,
            get_zero_segment_size: PredictablePlatform::get_zero_segment_size,
            on_critical_memory_pressure: PredictablePlatform::on_critical_memory_pressure,
            number_of_worker_threads: PredictablePlatform::number_of_worker_threads,
            get_foreground_task_runner: |p0, p1, p2| unsafe {
                PredictablePlatform::get_foreground_task_runner(p0, p1, TaskPriority::from_raw(p2))
            },
            idle_tasks_enabled: PredictablePlatform::idle_tasks_enabled,
            create_boostable_priority_scope: |p0| unsafe {
                Platform::create_boostable_priority_scope(p0 as *mut Platform)
            },
            create_blocking_scope: |p0, p1| unsafe {
                Platform::create_blocking_scope(p0 as *mut Platform, BlockingType::from_raw(p1))
            },
            monotonically_increasing_time: PredictablePlatform::monotonically_increasing_time,
            current_clock_time_milliseconds: |p0| unsafe {
                Platform::current_clock_time_milliseconds(p0 as *mut Platform)
            },
            current_clock_time_millis: PredictablePlatform::current_clock_time_millis,
            current_clock_time_milliseconds_high_resolution: |p0| unsafe {
                Platform::current_clock_time_milliseconds_high_resolution(p0 as *mut Platform)
            },
            get_stack_trace_printer: |p0| unsafe { Platform::get_stack_trace_printer(p0 as *mut Platform) },
            get_tracing_controller: PredictablePlatform::get_tracing_controller,
            dump_without_crashing: |p0| unsafe { Platform::dump_without_crashing(p0 as *mut Platform) },
            get_high_allocation_throughput_observer: |p0| unsafe {
                Platform::get_high_allocation_throughput_observer(p0 as *mut Platform)
            },
            create_job_impl: |p0, p1, p2, p3| unsafe {
                PredictablePlatform::create_job_impl(p0, TaskPriority::from_raw(p1), rt::same_bytes(p2), p3)
            },
            post_task_on_worker_thread_impl: |p0, p1, p2, p3| unsafe {
                PredictablePlatform::post_task_on_worker_thread_impl(
                    p0,
                    TaskPriority::from_raw(p1),
                    rt::same_bytes(p2),
                    p3,
                )
            },
            post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| unsafe {
                PredictablePlatform::post_delayed_task_on_worker_thread_impl(
                    p0,
                    TaskPriority::from_raw(p1),
                    rt::same_bytes(p2),
                    p3,
                    p4,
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
    let _platform = rt::guard(&raw mut platform);
    unique_ptr::<Platform, default_delete<Platform>>::from_unique_ptr::<
        unique_ptr<PredictablePlatform, default_delete<PredictablePlatform>>,
        PredictablePlatform,
    >(
        &mut rt::scoped(make_unique_with_args_2::<
            *mut unique_ptr<Platform, default_delete<Platform>>,
            PredictablePlatform,
            unique_ptr<Platform, default_delete<Platform>>,
        >(&raw mut platform))
        .0,
    )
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedTaskRunner {
    pub base: TaskRunner,
    pub task_runner: shared_ptr<TaskRunner>,
    pub platform: *mut DelayedTasksPlatform,
}

impl DelayedTaskRunner {
    #[inline]
    pub unsafe fn new(mut task_runner: shared_ptr<TaskRunner>, platform: *mut DelayedTasksPlatform) -> Self {
        let _task_runner = rt::guard(&raw mut task_runner);
        let mut this =
            Self { base: TaskRunner::new(), task_runner: <shared_ptr<TaskRunner>>::new_copy(task_runner), platform };
        this.base.vptr = rt::table!(DELAYED_TASK_RUNNER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        {
            let original_runner = (*this).task_runner.get();
            let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*(*this).platform).mutex));
            let delayed_task_runners = &raw mut (*(*this).platform).delayed_task_runners;
            // The strong reference count drops to zero before this destructor
            // acquires {platform->mutex}. In that window, a concurrent call to
            // {get_foreground_task_runner} for the same {original_runner} may have
            // already created a new {DelayedTaskRunner} (and possibly also destroyed
            // it). Only erase the map entry if it still exists and is expired.
            let it = UnorderedMapDelayedTaskRunner::find_mut_ptr(delayed_task_runners, &raw const original_runner);
            if !eq::<*mut TaskRunner, weak_ptr<Self>>(it, UnorderedMapDelayedTaskRunner::end_mut(delayed_task_runners))
                && (*it.arrow()).second.expired()
            {
                UnorderedMapDelayedTaskRunner::erase(delayed_task_runners, it);
            }
        }
        <shared_ptr<TaskRunner>>::destroy(&raw mut (*this).task_runner);
        TaskRunner::destroy(this as *mut TaskRunner);
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(this: *mut Self) -> bool {
        TaskRunner::idle_tasks_enabled((*this).task_runner.arrow())
    }

    #[inline]
    pub unsafe fn non_nestable_tasks_enabled(this: *const Self) -> bool {
        TaskRunner::dyn_non_nestable_tasks_enabled((*this).task_runner.arrow())
    }

    #[inline]
    pub unsafe fn non_nestable_delayed_tasks_enabled(this: *const Self) -> bool {
        TaskRunner::dyn_non_nestable_delayed_tasks_enabled((*this).task_runner.arrow())
    }

    #[inline]
    pub unsafe fn post_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::post_task(
            (*this).task_runner.arrow(),
            DelayedTasksPlatform::make_delayed_task(
                (*this).platform,
                unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
            ),
            *location,
        );
    }

    #[inline]
    pub unsafe fn post_non_nestable_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::post_non_nestable_task(
            (*this).task_runner.arrow(),
            DelayedTasksPlatform::make_delayed_task(
                (*this).platform,
                unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
            ),
            *location,
        );
    }

    #[inline]
    pub unsafe fn post_delayed_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::post_delayed_task(
            (*this).task_runner.arrow(),
            DelayedTasksPlatform::make_delayed_task(
                (*this).platform,
                unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
            ),
            delay_in_seconds,
            *location,
        );
    }

    #[inline]
    pub unsafe fn post_non_nestable_delayed_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::post_non_nestable_delayed_task(
            (*this).task_runner.arrow(),
            DelayedTasksPlatform::make_delayed_task(
                (*this).platform,
                unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
            ),
            delay_in_seconds,
            *location,
        );
    }

    #[inline]
    pub unsafe fn post_idle_task_impl(
        this: *mut Self,
        mut task: unique_ptr<IdleTask, default_delete<IdleTask>>,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::post_idle_task(
            (*this).task_runner.arrow(),
            DelayedTasksPlatform::make_delayed_idle_task(
                (*this).platform,
                unique_ptr::<IdleTask, default_delete<IdleTask>>::new_move(&raw mut task),
            ),
            *location,
        );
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

impl DelayedTask {
    #[inline]
    pub unsafe fn new(mut task: unique_ptr<Task, default_delete<Task>>, delay_ms: i32) -> Self {
        let _task = rt::guard(&raw mut task);
        let mut this = Self {
            base: Task::new(),
            task: unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
            delay_ms,
        };
        this.base.vptr = rt::table!(DELAYED_TASK_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        OS::sleep(TimeDelta::from_microseconds((*this).delay_ms as isize));
        Task::run((*this).task.arrow());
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

impl DelayedIdleTask {
    #[inline]
    pub unsafe fn new(mut task: unique_ptr<IdleTask, default_delete<IdleTask>>, delay_ms: i32) -> Self {
        let _task = rt::guard(&raw mut task);
        let mut this = Self {
            base: IdleTask::new(),
            task: unique_ptr::<IdleTask, default_delete<IdleTask>>::new_move(&raw mut task),
            delay_ms,
        };
        this.base.vptr = rt::table!(DELAYED_IDLE_TASK_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, deadline_in_seconds: f64) {
        OS::sleep(TimeDelta::from_microseconds((*this).delay_ms as isize));
        IdleTask::run((*this).task.arrow(), deadline_in_seconds);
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

impl DelayedJob {
    #[inline]
    pub unsafe fn new(mut job_task: unique_ptr<JobTask, default_delete<JobTask>>, delay_ms: i32) -> Self {
        let _job_task = rt::guard(&raw mut job_task);
        let mut this = Self {
            base: JobTask::new(),
            job_task: unique_ptr::<JobTask, default_delete<JobTask>>::new_move(&raw mut job_task),
            delay_ms,
        };
        this.base.vptr = rt::table!(DELAYED_JOB_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        // If this job is being executed via worker tasks (as e.g. the
        // {DefaultJobHandle} implementation does it), the worker task would
        // already include a delay. In order to not depend on that, we add our own
        // delay here anyway.
        OS::sleep(TimeDelta::from_microseconds((*this).delay_ms as isize));
        JobTask::run((*this).job_task.arrow(), delegate);
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        JobTask::get_max_concurrency((*this).job_task.arrow(), worker_count)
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
    pub unsafe fn construct(this: *mut Self, mut platform: unique_ptr<Platform, default_delete<Platform>>) {
        let _platform = rt::guard(&raw mut platform);
        *(this as *mut Platform) = Platform::new();
        (*this).base.vptr = rt::table!(DELAYED_TASKS_PLATFORM_VTABLE);
        (*this).platform = unique_ptr::<Platform, default_delete<Platform>>::new_move(&raw mut platform);
        Mutex::construct(&raw mut (*this).mutex);
        RandomNumberGenerator::construct(&raw mut (*this).rng);
        (*this).delayed_task_runners = UnorderedMapDelayedTaskRunner::new();
    }

    #[inline]
    pub unsafe fn construct_with_random_seed(
        this: *mut Self,
        mut platform: unique_ptr<Platform, default_delete<Platform>>,
        random_seed: isize,
    ) {
        let _platform = rt::guard(&raw mut platform);
        *(this as *mut Platform) = Platform::new();
        (*this).base.vptr = rt::table!(DELAYED_TASKS_PLATFORM_VTABLE);
        (*this).platform = unique_ptr::<Platform, default_delete<Platform>>::new_move(&raw mut platform);
        Mutex::construct(&raw mut (*this).mutex);
        RandomNumberGenerator::construct_with_seed(&raw mut (*this).rng, random_seed);
        (*this).delayed_task_runners = UnorderedMapDelayedTaskRunner::new();
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DelayedTasksPlatformVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        // When the platform shuts down, all task runners must be freed.
        UnorderedMapDelayedTaskRunner::destroy_2(&raw mut (*this).delayed_task_runners);
        Mutex::destroy(&raw mut (*this).mutex);
        unique_ptr::<Platform, default_delete<Platform>>::destroy::<(), (), ()>(&raw mut (*this).platform);
        Platform::destroy(this as *mut Platform);
    }

    #[inline]
    pub unsafe fn get_page_allocator(this: *mut Self) -> *mut PageAllocator {
        Platform::dyn_get_page_allocator((*this).platform.arrow())
    }

    #[inline]
    pub unsafe fn on_critical_memory_pressure(this: *mut Self) {
        Platform::dyn_on_critical_memory_pressure((*this).platform.arrow());
    }

    #[inline]
    pub unsafe fn get_foreground_task_runner(
        this: *mut Self,
        isolate: *mut Isolate,
        priority: TaskPriority,
    ) -> shared_ptr<TaskRunner> {
        rt::scoped!(
            shared_ptr<TaskRunner>,
            runner = Platform::get_foreground_task_runner_with_priority((*this).platform.arrow(), isolate, priority)
        );
        let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        // Check if we can re-materialize the weak ptr in our map.
        let weak_delayed_runner =
            UnorderedMapDelayedTaskRunner::index(&raw mut (*this).delayed_task_runners, &mut runner.get());
        rt::scoped!(
            shared_ptr<DelayedTaskRunner>,
            delayed_runner = weak_ptr::<DelayedTaskRunner>::lock(weak_delayed_runner)
        );
        if !delayed_runner.to_bool() {
            // Create a new {DelayedTaskRunner} and keep a weak reference in our map.
            <shared_ptr<DelayedTaskRunner>>::assign_move(
                &raw mut delayed_runner,
                &mut rt::scoped(make_shared_0_2::<
                    shared_ptr<TaskRunner>,
                    *mut *mut Self,
                    DelayedTaskRunner,
                    *mut shared_ptr<TaskRunner>,
                    *mut Self,
                >(runner, &mut { this }))
                .0,
            );
            weak_ptr::<DelayedTaskRunner>::assign(weak_delayed_runner, delayed_runner);
        }
        <shared_ptr<TaskRunner>>::from_shared_ptr::<DelayedTaskRunner>(&raw mut delayed_runner)
    }

    #[inline]
    pub unsafe fn number_of_worker_threads(this: *mut Self) -> i32 {
        Platform::number_of_worker_threads((*this).platform.arrow())
    }

    #[inline]
    pub unsafe fn post_task_on_worker_thread_impl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        Platform::post_task_on_worker_thread(
            (*this).platform.arrow(),
            priority,
            Self::make_delayed_task(this, unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task)),
            *location,
        );
    }

    #[inline]
    pub unsafe fn post_delayed_task_on_worker_thread_impl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        Platform::post_delayed_task_on_worker_thread(
            (*this).platform.arrow(),
            priority,
            Self::make_delayed_task(this, unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task)),
            delay_in_seconds,
            *location,
        );
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(this: *mut Self, isolate: *mut Isolate) -> bool {
        Platform::dyn_idle_tasks_enabled((*this).platform.arrow(), isolate)
    }

    #[inline]
    pub unsafe fn create_job_impl(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
        location: *const SourceLocation,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(&raw mut job_task);
        Platform::create_job(
            (*this).platform.arrow(),
            priority,
            Self::make_delayed_job(this, unique_ptr::<JobTask, default_delete<JobTask>>::new_move(&raw mut job_task)),
            *location,
        )
    }

    #[inline]
    pub unsafe fn monotonically_increasing_time(this: *mut Self) -> f64 {
        Platform::monotonically_increasing_time((*this).platform.arrow())
    }

    #[inline]
    pub unsafe fn current_clock_time_millis(this: *mut Self) -> f64 {
        Platform::current_clock_time_millis((*this).platform.arrow())
    }

    #[inline]
    pub unsafe fn get_tracing_controller(this: *mut Self) -> *mut TracingController {
        Platform::get_tracing_controller((*this).platform.arrow())
    }

    #[inline]
    pub unsafe fn get_thread_isolated_allocator(this: *mut Self) -> *mut ThreadIsolatedAllocator {
        Platform::dyn_get_thread_isolated_allocator((*this).platform.arrow())
    }

    #[inline]
    pub unsafe fn get_zero_segment_size(this: *mut Self) -> usize { PartitionAddressSpace::get_zero_segment_size() }
}

pub static DELAYED_TASK_RUNNER_VTABLE: rt::Const<(rt::VTable<DelayedTaskRunnerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DelayedTaskRunnerVtable {
            idle_tasks_enabled: DelayedTaskRunner::idle_tasks_enabled,
            non_nestable_tasks_enabled: DelayedTaskRunner::non_nestable_tasks_enabled,
            non_nestable_delayed_tasks_enabled: DelayedTaskRunner::non_nestable_delayed_tasks_enabled,
            destroy: DelayedTaskRunner::destroy,
            delete: |p0| unsafe {
                DelayedTaskRunner::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            post_task_impl: |p0, p1, p2| unsafe { DelayedTaskRunner::post_task_impl(p0, rt::same_bytes(p1), p2) },
            post_non_nestable_task_impl: |p0, p1, p2| unsafe {
                DelayedTaskRunner::post_non_nestable_task_impl(p0, rt::same_bytes(p1), p2)
            },
            post_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                DelayedTaskRunner::post_delayed_task_impl(p0, rt::same_bytes(p1), p2, p3)
            },
            post_non_nestable_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                DelayedTaskRunner::post_non_nestable_delayed_task_impl(p0, rt::same_bytes(p1), p2, p3)
            },
            post_idle_task_impl: |p0, p1, p2| unsafe {
                DelayedTaskRunner::post_idle_task_impl(p0, rt::same_bytes(p1), p2)
            },
        },
    },));

impl DelayedTask {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DelayedTaskVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<Task, default_delete<Task>>::destroy::<(), (), ()>(&raw mut (*this).task);
        Task::destroy(this as *mut Task);
    }
}

pub static DELAYED_TASK_VTABLE: rt::Const<(rt::VTable<DelayedTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DelayedTaskVtable {
        destroy: DelayedTask::destroy,
        delete: |p0| unsafe {
            DelayedTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: DelayedTask::run,
    },
},));

impl DelayedIdleTask {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DelayedIdleTaskVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<IdleTask, default_delete<IdleTask>>::destroy::<(), (), ()>(&raw mut (*this).task);
        IdleTask::destroy(this as *mut IdleTask);
    }
}

pub static DELAYED_IDLE_TASK_VTABLE: rt::Const<(rt::VTable<DelayedIdleTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DelayedIdleTaskVtable {
        destroy: DelayedIdleTask::destroy,
        delete: |p0| unsafe {
            DelayedIdleTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: DelayedIdleTask::run,
    },
},));

impl DelayedJob {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DelayedJobVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<JobTask, default_delete<JobTask>>::destroy::<(), (), ()>(&raw mut (*this).job_task);
        JobTask::destroy(this as *mut JobTask);
    }
}

pub static DELAYED_JOB_VTABLE: rt::Const<(rt::VTable<DelayedJobVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DelayedJobVtable {
        destroy: DelayedJob::destroy,
        delete: |p0| unsafe {
            DelayedJob::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: DelayedJob::run,
        get_max_concurrency: DelayedJob::get_max_concurrency,
    },
},));

impl DelayedTasksPlatform {
    #[inline]
    pub unsafe fn get_random_delay_in_milliseconds(this: *mut Self) -> i32 {
        let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let delay_fraction = RandomNumberGenerator::next_double(&raw mut (*this).rng);
        // Sleep up to 100ms (100000us). Square {delay_fraction} to shift
        // distribution towards shorter sleeps.
        rt::f64_to_i32(1e5 * (delay_fraction * delay_fraction))
    }

    #[inline]
    pub unsafe fn make_delayed_task(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
    ) -> unique_ptr<Task, default_delete<Task>> {
        let _task = rt::guard(&raw mut task);
        unique_ptr::<Task, default_delete<Task>>::from_unique_ptr::<
            unique_ptr<DelayedTask, default_delete<DelayedTask>>,
            DelayedTask,
        >(
            &mut rt::scoped(make_unique_with_args_move_3::<
                *mut unique_ptr<Task, default_delete<Task>>,
                i32,
                DelayedTask,
                unique_ptr<Task, default_delete<Task>>,
            >(&raw mut task, &mut Self::get_random_delay_in_milliseconds(this)))
            .0,
        )
    }

    #[inline]
    pub unsafe fn make_delayed_idle_task(
        this: *mut Self,
        mut task: unique_ptr<IdleTask, default_delete<IdleTask>>,
    ) -> unique_ptr<IdleTask, default_delete<IdleTask>> {
        let _task = rt::guard(&raw mut task);
        unique_ptr::<IdleTask, default_delete<IdleTask>>::from_unique_ptr::<
            unique_ptr<DelayedIdleTask, default_delete<DelayedIdleTask>>,
            DelayedIdleTask,
        >(
            &mut rt::scoped(make_unique_with_args_move_3::<
                *mut unique_ptr<IdleTask, default_delete<IdleTask>>,
                i32,
                DelayedIdleTask,
                unique_ptr<IdleTask, default_delete<IdleTask>>,
            >(&raw mut task, &mut Self::get_random_delay_in_milliseconds(this)))
            .0,
        )
    }

    #[inline]
    pub unsafe fn make_delayed_job(
        this: *mut Self,
        mut task: unique_ptr<JobTask, default_delete<JobTask>>,
    ) -> unique_ptr<JobTask, default_delete<JobTask>> {
        let _task = rt::guard(&raw mut task);
        unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<
            unique_ptr<DelayedJob, default_delete<DelayedJob>>,
            DelayedJob,
        >(
            &mut rt::scoped(make_unique_with_args_move_3::<
                *mut unique_ptr<JobTask, default_delete<JobTask>>,
                i32,
                DelayedJob,
                unique_ptr<JobTask, default_delete<JobTask>>,
            >(&raw mut task, &mut Self::get_random_delay_in_milliseconds(this)))
            .0,
        )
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
        type_info: std::ptr::null(),
        slots: DelayedTasksPlatformVtable {
            destroy: DelayedTasksPlatform::destroy,
            delete: |p0| unsafe {
                DelayedTasksPlatform::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_page_allocator: DelayedTasksPlatform::get_page_allocator,
            get_thread_isolated_allocator: DelayedTasksPlatform::get_thread_isolated_allocator,
            get_zero_segment_size: DelayedTasksPlatform::get_zero_segment_size,
            on_critical_memory_pressure: DelayedTasksPlatform::on_critical_memory_pressure,
            number_of_worker_threads: DelayedTasksPlatform::number_of_worker_threads,
            get_foreground_task_runner: |p0, p1, p2| unsafe {
                DelayedTasksPlatform::get_foreground_task_runner(p0, p1, TaskPriority::from_raw(p2))
            },
            idle_tasks_enabled: DelayedTasksPlatform::idle_tasks_enabled,
            create_boostable_priority_scope: |p0| unsafe {
                Platform::create_boostable_priority_scope(p0 as *mut Platform)
            },
            create_blocking_scope: |p0, p1| unsafe {
                Platform::create_blocking_scope(p0 as *mut Platform, BlockingType::from_raw(p1))
            },
            monotonically_increasing_time: DelayedTasksPlatform::monotonically_increasing_time,
            current_clock_time_milliseconds: |p0| unsafe {
                Platform::current_clock_time_milliseconds(p0 as *mut Platform)
            },
            current_clock_time_millis: DelayedTasksPlatform::current_clock_time_millis,
            current_clock_time_milliseconds_high_resolution: |p0| unsafe {
                Platform::current_clock_time_milliseconds_high_resolution(p0 as *mut Platform)
            },
            get_stack_trace_printer: |p0| unsafe { Platform::get_stack_trace_printer(p0 as *mut Platform) },
            get_tracing_controller: DelayedTasksPlatform::get_tracing_controller,
            dump_without_crashing: |p0| unsafe { Platform::dump_without_crashing(p0 as *mut Platform) },
            get_high_allocation_throughput_observer: |p0| unsafe {
                Platform::get_high_allocation_throughput_observer(p0 as *mut Platform)
            },
            create_job_impl: |p0, p1, p2, p3| unsafe {
                DelayedTasksPlatform::create_job_impl(p0, TaskPriority::from_raw(p1), rt::same_bytes(p2), p3)
            },
            post_task_on_worker_thread_impl: |p0, p1, p2, p3| unsafe {
                DelayedTasksPlatform::post_task_on_worker_thread_impl(
                    p0,
                    TaskPriority::from_raw(p1),
                    rt::same_bytes(p2),
                    p3,
                )
            },
            post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| unsafe {
                DelayedTasksPlatform::post_delayed_task_on_worker_thread_impl(
                    p0,
                    TaskPriority::from_raw(p1),
                    rt::same_bytes(p2),
                    p3,
                    p4,
                )
            },
        },
    },));

rt::forward!(DelayedTasksPlatform as ConstructWithImpl<unique_ptr<Platform, default_delete<Platform>>>: construct(this: *mut Self, platform: unique_ptr<Platform, default_delete<Platform>>) = Self::construct);
rt::forward!(DelayedTasksPlatform as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
rt::forward!(DelayedTaskRunner as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(DelayedTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
rt::forward!(DelayedTask as NewWithTask<unique_ptr<Task, default_delete<Task>>, i32>: new(task: unique_ptr<Task, default_delete<Task>>, delay_ms: i32) -> Self = Self::new);
rt::forward!(DelayedIdleTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
rt::forward!(DelayedIdleTask as NewWithTask<unique_ptr<IdleTask, default_delete<IdleTask>>, i32>: new(task: unique_ptr<IdleTask, default_delete<IdleTask>>, delay_ms: i32) -> Self = Self::new);
rt::forward!(DelayedJob as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
rt::forward!(DelayedJob as NewWithTask<unique_ptr<JobTask, default_delete<JobTask>>, i32>: new(job_task: unique_ptr<JobTask, default_delete<JobTask>>, delay_ms: i32) -> Self = Self::new);

/// Returns a v8::Platform implementation which randomly delays tasks (both
/// foreground and background) for stress-testing different interleavings.
/// If {random_seed} is 0, a random seed is chosen.
pub unsafe fn make_delayed_tasks_platform(
    mut platform: unique_ptr<Platform, default_delete<Platform>>,
    mut random_seed: isize,
) -> unique_ptr<Platform, default_delete<Platform>> {
    let _platform = rt::guard(&raw mut platform);
    if random_seed != 0 {
        return unique_ptr::<Platform, default_delete<Platform>>::from_unique_ptr::<
            unique_ptr<DelayedTasksPlatform, default_delete<DelayedTasksPlatform>>,
            DelayedTasksPlatform,
        >(
            &mut rt::scoped(make_unique_args_delayed_tasks_platform(&raw mut platform, &raw mut random_seed)).0
        );
    }
    unique_ptr::<Platform, default_delete<Platform>>::from_unique_ptr::<
        unique_ptr<DelayedTasksPlatform, default_delete<DelayedTasksPlatform>>,
        DelayedTasksPlatform,
    >(
        &mut rt::scoped(make_unique_with_args_move_2::<
            unique_ptr<Platform, default_delete<Platform>>,
            DelayedTasksPlatform,
        >(&raw mut platform))
        .0,
    )
}
