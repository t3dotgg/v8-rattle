// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/d8/d8-platforms.cc, src/d8/d8-platforms.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, IdleTask, IdleTask_vtable, JobDelegate, JobTask, JobTask_vtable,
    PageAllocator, Platform, Platform_vtable, Task, TaskPriority, TaskRunner, TaskRunner_vtable, Task_vtable,
    ThreadIsolatedAllocator, TracingController,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, __Cr_unique_ptr_Platform_41566, __Cr_unique_ptr_Task_abff1, unique_ptr_IdleTask,
    unique_ptr_JobHandle, unique_ptr_ScopedBlockingCall, unique_ptr_ScopedBoostablePriority,
};
use crate::lib::source_location::source_location;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_address_space::PartitionAddressSpace;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_TaskRunner_ptr_f88f};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::{TimeConstants, TimeDelta};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::d8::copies::lib::__memory::shared_ptr::make_shared_9017;
use crate::src::d8::copies::lib::__memory::unique_ptr::{
    make_unique_42d5, make_unique_DelayedIdleTask_f93f, make_unique_DelayedJob_757c, make_unique_DelayedTask_1995,
    make_unique_b41d, make_unique_cc9f,
};
use crate::src::d8::copies::lib::source_location::__Cr_source_location___impl_value_9fb48;
use crate::src::libplatform::default_platform::NewDefaultJobHandle;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PredictablePlatform {
    pub base: Platform,
    pub synthetic_time_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub platform_: __Cr_unique_ptr_Platform_41566,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PredictablePlatform_vtable {
    pub destroy: unsafe fn(*mut PredictablePlatform),
    pub delete: unsafe fn(*mut PredictablePlatform),
    pub GetPageAllocator: unsafe fn(*mut PredictablePlatform) -> *mut PageAllocator,
    pub GetThreadIsolatedAllocator: unsafe fn(*mut PredictablePlatform) -> *mut ThreadIsolatedAllocator,
    pub GetZeroSegmentSize: unsafe fn(*mut PredictablePlatform) -> usize,
    pub OnCriticalMemoryPressure: unsafe fn(*mut PredictablePlatform),
    pub NumberOfWorkerThreads: unsafe fn(*mut PredictablePlatform) -> i32,
    pub GetForegroundTaskRunner:
        unsafe fn(*mut PredictablePlatform, *mut Isolate, TaskPriority) -> shared_ptr<TaskRunner, *mut TaskRunner>,
    pub IdleTasksEnabled: unsafe fn(*mut PredictablePlatform, *mut Isolate) -> bool,
    pub CreateBoostablePriorityScope: unsafe fn(*mut PredictablePlatform) -> unique_ptr_ScopedBoostablePriority,
    pub CreateBlockingScope: unsafe fn(*mut PredictablePlatform, BlockingType) -> unique_ptr_ScopedBlockingCall,
    pub MonotonicallyIncreasingTime: unsafe fn(*mut PredictablePlatform) -> f64,
    pub CurrentClockTimeMilliseconds: unsafe fn(*mut PredictablePlatform) -> isize,
    pub CurrentClockTimeMillis: unsafe fn(*mut PredictablePlatform) -> f64,
    pub CurrentClockTimeMillisecondsHighResolution: unsafe fn(*mut PredictablePlatform) -> f64,
    pub GetStackTracePrinter: unsafe fn(*mut PredictablePlatform) -> Option<unsafe fn()>,
    pub GetTracingController: unsafe fn(*mut PredictablePlatform) -> *mut TracingController,
    pub DumpWithoutCrashing: unsafe fn(*mut PredictablePlatform),
    pub GetHighAllocationThroughputObserver:
        unsafe fn(*mut PredictablePlatform) -> *mut HighAllocationThroughputObserver,
    pub CreateJobImpl:
        unsafe fn(*mut PredictablePlatform, TaskPriority, usize, *const SourceLocation) -> unique_ptr_JobHandle,
    pub PostTaskOnWorkerThreadImpl: unsafe fn(*mut PredictablePlatform, TaskPriority, usize, *const SourceLocation),
    pub PostDelayedTaskOnWorkerThreadImpl:
        unsafe fn(*mut PredictablePlatform, TaskPriority, usize, f64, *const SourceLocation),
}

pub static PredictablePlatform_VTABLE: rt::Const<(rt::VTable<PredictablePlatform_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PredictablePlatform_vtable {
            destroy: PredictablePlatform::dtor,
            delete: |p0| unsafe {
                PredictablePlatform::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetPageAllocator: PredictablePlatform::GetPageAllocator,
            GetThreadIsolatedAllocator: PredictablePlatform::GetThreadIsolatedAllocator,
            GetZeroSegmentSize: PredictablePlatform::GetZeroSegmentSize,
            OnCriticalMemoryPressure: PredictablePlatform::OnCriticalMemoryPressure,
            NumberOfWorkerThreads: PredictablePlatform::NumberOfWorkerThreads,
            GetForegroundTaskRunner: PredictablePlatform::GetForegroundTaskRunner,
            IdleTasksEnabled: PredictablePlatform::IdleTasksEnabled,
            CreateBoostablePriorityScope: |p0| unsafe { Platform::CreateBoostablePriorityScope(p0 as *mut Platform) },
            CreateBlockingScope: |p0, p1| unsafe { Platform::CreateBlockingScope(p0 as *mut Platform, p1) },
            MonotonicallyIncreasingTime: PredictablePlatform::MonotonicallyIncreasingTime,
            CurrentClockTimeMilliseconds: |p0| unsafe { Platform::CurrentClockTimeMilliseconds(p0 as *mut Platform) },
            CurrentClockTimeMillis: PredictablePlatform::CurrentClockTimeMillis,
            CurrentClockTimeMillisecondsHighResolution: |p0| unsafe {
                Platform::CurrentClockTimeMillisecondsHighResolution(p0 as *mut Platform)
            },
            GetStackTracePrinter: |p0| unsafe { Platform::GetStackTracePrinter(p0 as *mut Platform) },
            GetTracingController: PredictablePlatform::GetTracingController,
            DumpWithoutCrashing: |p0| unsafe { Platform::DumpWithoutCrashing(p0 as *mut Platform) },
            GetHighAllocationThroughputObserver: |p0| unsafe {
                Platform::GetHighAllocationThroughputObserver(p0 as *mut Platform)
            },
            CreateJobImpl: |p0, p1, p2, p3| unsafe {
                PredictablePlatform::CreateJobImpl(p0, p1, rt::same_bytes(p2), p3)
            },
            PostTaskOnWorkerThreadImpl: |p0, p1, p2, p3| unsafe {
                PredictablePlatform::PostTaskOnWorkerThreadImpl(p0, p1, rt::same_bytes(p2), p3)
            },
            PostDelayedTaskOnWorkerThreadImpl: |p0, p1, p2, p3, p4| unsafe {
                PredictablePlatform::PostDelayedTaskOnWorkerThreadImpl(p0, p1, rt::same_bytes(p2), p3, p4)
            },
        },
    },));

impl PredictablePlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_Platform_41566::__Cr_dtor_d5f60(&raw mut (*this).platform_);
        Platform::dtor(this as *mut Platform);
    }

    #[inline]
    pub unsafe fn new(mut platform: __Cr_unique_ptr_Platform_41566) -> Self {
        let _platform = rt::guard(&raw mut platform);
        let mut this = Self {
            base: Platform::new(),
            synthetic_time_: __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0),
            platform_: __Cr_unique_ptr_Platform_41566::new(&raw mut platform),
        };
        this.base.vptr = &raw const PredictablePlatform_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetPageAllocator(this: *mut Self) -> *mut PageAllocator {
        let this_1 = (*this).platform_.op_arrow();
        ((**(this_1 as *const *const Platform_vtable)).GetPageAllocator)(this_1)
    }

    #[inline]
    pub unsafe fn OnCriticalMemoryPressure(this: *mut Self) {
        let this_1 = (*this).platform_.op_arrow();
        ((**(this_1 as *const *const Platform_vtable)).OnCriticalMemoryPressure)(this_1);
    }

    #[inline]
    pub unsafe fn GetForegroundTaskRunner(
        this: *mut Self,
        isolate: *mut Isolate,
        priority: TaskPriority,
    ) -> shared_ptr<TaskRunner, *mut TaskRunner> {
        let this_1 = (*this).platform_.op_arrow();
        ((**(this_1 as *const *const Platform_vtable)).GetForegroundTaskRunner)(this_1, isolate, priority)
    }

    #[inline]
    pub unsafe fn NumberOfWorkerThreads(this: *mut Self) -> i32 {
        // The predictable platform executes everything on the main thread, but we
        // still pretend to have the default number of worker threads to not
        // unnecessarily change behaviour of the platform.
        let this_1 = (*this).platform_.op_arrow();
        ((**(this_1 as *const *const Platform_vtable)).NumberOfWorkerThreads)(this_1)
    }

    #[inline]
    pub unsafe fn PostTaskOnWorkerThreadImpl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: __Cr_unique_ptr_Task_abff1,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        // We post worker tasks on the foreground task runner of the
        // {kProcessGlobalPredictablePlatformWorkerTaskQueue} isolate. The task
        // queue of the {kProcessGlobalPredictablePlatformWorkerTaskQueue} isolate
        // is then executed on the main thread to achieve predictable behavior.
        //
        // In this context here it is okay to call {GetForegroundTaskRunner} from a
        // background thread. The reason is that code is executed sequentially with
        // the PredictablePlatform, and that the {DefaultPlatform} does not access
        // the isolate but only uses it as the key in a HashMap.
        let this_1 = (*this).platform_.op_arrow();
        TaskRunner::PostTask(
            rt::scoped(((**(this_1 as *const *const Platform_vtable)).GetForegroundTaskRunner)(
                this_1,
                *kProcessGlobalPredictablePlatformWorkerTaskQueue.p(),
                priority,
            ))
            .0
            .op_arrow(),
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9fb48.p() }),
        );
    }

    #[inline]
    pub unsafe fn PostDelayedTaskOnWorkerThreadImpl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        // Never run delayed tasks.
    }

    #[inline]
    pub unsafe fn IdleTasksEnabled(this: *mut Self, isolate: *mut Isolate) -> bool { false }

    #[inline]
    pub unsafe fn CreateJobImpl(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: __Cr_unique_ptr_JobTask_1a2db,
        location: *const SourceLocation,
    ) -> unique_ptr_JobHandle {
        let _job_task = rt::guard(&raw mut job_task);
        // Do not call {platform_->PostJob} here, as this would create a job that
        // posts tasks directly to the underlying default platform.
        NewDefaultJobHandle(
            this as *mut Platform,
            priority,
            __Cr_unique_ptr_JobTask_1a2db::new(&raw mut job_task),
            Self::NumberOfWorkerThreads(this) as usize,
        )
    }

    #[inline]
    pub unsafe fn MonotonicallyIncreasingTime(this: *mut Self) -> f64 {
        // In predictable mode, there should be no (observable) concurrency, but we
        // still run some tests that explicitly specify '--predictable' in the
        // '--isolates' variant, where several threads run the same test in
        // different isolates. To avoid TSan issues in that scenario we use atomic
        // increments here.
        let synthetic_time = __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*this).synthetic_time_.base,
            1,
            memory_order_relaxed,
        );
        1e-5 * synthetic_time as f64
    }

    #[inline]
    pub unsafe fn CurrentClockTimeMillis(this: *mut Self) -> f64 {
        Self::MonotonicallyIncreasingTime(this) * TimeConstants::kMillisecondsPerSecond as f64
    }

    #[inline]
    pub unsafe fn GetTracingController(this: *mut Self) -> *mut TracingController {
        let this_1 = (*this).platform_.op_arrow();
        ((**(this_1 as *const *const Platform_vtable)).GetTracingController)(this_1)
    }

    #[inline]
    pub unsafe fn GetThreadIsolatedAllocator(this: *mut Self) -> *mut ThreadIsolatedAllocator {
        let this_1 = (*this).platform_.op_arrow();
        ((**(this_1 as *const *const Platform_vtable)).GetThreadIsolatedAllocator)(this_1)
    }

    #[inline]
    pub unsafe fn GetZeroSegmentSize(this: *mut Self) -> usize { PartitionAddressSpace::GetZeroSegmentSize() }
}

/// Returns a predictable v8::Platform implementation.
/// Worker threads are disabled, idle tasks are disallowed, and the time reported
/// by {MonotonicallyIncreasingTime} is deterministic.
pub unsafe fn MakePredictablePlatform(mut platform: __Cr_unique_ptr_Platform_41566) -> __Cr_unique_ptr_Platform_41566 {
    let _platform = rt::guard(&raw mut platform);
    __Cr_unique_ptr_Platform_41566::__Cr_new_T_192_5224d::<PredictablePlatform>(
        &mut rt::scoped(make_unique_b41d(&raw mut platform)).0,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedTasksPlatform {
    pub base: Platform,
    pub platform_: __Cr_unique_ptr_Platform_41566,
    /// The Mutex protects the RNG, which is used by foreground and background
    /// threads, and the {delayed_task_runners_} map might be accessed concurrently
    /// by the shared_ptr destructor.
    pub mutex_: Mutex,
    pub rng_: RandomNumberGenerator,
    pub delayed_task_runners_: unordered_map_TaskRunner_ptr_f88f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedTasksPlatform_vtable {
    pub destroy: unsafe fn(*mut DelayedTasksPlatform),
    pub delete: unsafe fn(*mut DelayedTasksPlatform),
    pub GetPageAllocator: unsafe fn(*mut DelayedTasksPlatform) -> *mut PageAllocator,
    pub GetThreadIsolatedAllocator: unsafe fn(*mut DelayedTasksPlatform) -> *mut ThreadIsolatedAllocator,
    pub GetZeroSegmentSize: unsafe fn(*mut DelayedTasksPlatform) -> usize,
    pub OnCriticalMemoryPressure: unsafe fn(*mut DelayedTasksPlatform),
    pub NumberOfWorkerThreads: unsafe fn(*mut DelayedTasksPlatform) -> i32,
    pub GetForegroundTaskRunner:
        unsafe fn(*mut DelayedTasksPlatform, *mut Isolate, TaskPriority) -> shared_ptr<TaskRunner, *mut TaskRunner>,
    pub IdleTasksEnabled: unsafe fn(*mut DelayedTasksPlatform, *mut Isolate) -> bool,
    pub CreateBoostablePriorityScope: unsafe fn(*mut DelayedTasksPlatform) -> unique_ptr_ScopedBoostablePriority,
    pub CreateBlockingScope: unsafe fn(*mut DelayedTasksPlatform, BlockingType) -> unique_ptr_ScopedBlockingCall,
    pub MonotonicallyIncreasingTime: unsafe fn(*mut DelayedTasksPlatform) -> f64,
    pub CurrentClockTimeMilliseconds: unsafe fn(*mut DelayedTasksPlatform) -> isize,
    pub CurrentClockTimeMillis: unsafe fn(*mut DelayedTasksPlatform) -> f64,
    pub CurrentClockTimeMillisecondsHighResolution: unsafe fn(*mut DelayedTasksPlatform) -> f64,
    pub GetStackTracePrinter: unsafe fn(*mut DelayedTasksPlatform) -> Option<unsafe fn()>,
    pub GetTracingController: unsafe fn(*mut DelayedTasksPlatform) -> *mut TracingController,
    pub DumpWithoutCrashing: unsafe fn(*mut DelayedTasksPlatform),
    pub GetHighAllocationThroughputObserver:
        unsafe fn(*mut DelayedTasksPlatform) -> *mut HighAllocationThroughputObserver,
    pub CreateJobImpl:
        unsafe fn(*mut DelayedTasksPlatform, TaskPriority, usize, *const SourceLocation) -> unique_ptr_JobHandle,
    pub PostTaskOnWorkerThreadImpl: unsafe fn(*mut DelayedTasksPlatform, TaskPriority, usize, *const SourceLocation),
    pub PostDelayedTaskOnWorkerThreadImpl:
        unsafe fn(*mut DelayedTasksPlatform, TaskPriority, usize, f64, *const SourceLocation),
}

pub static DelayedTasksPlatform_VTABLE: rt::Const<(rt::VTable<DelayedTasksPlatform_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DelayedTasksPlatform_vtable {
            destroy: DelayedTasksPlatform::dtor,
            delete: |p0| unsafe {
                DelayedTasksPlatform::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetPageAllocator: DelayedTasksPlatform::GetPageAllocator,
            GetThreadIsolatedAllocator: DelayedTasksPlatform::GetThreadIsolatedAllocator,
            GetZeroSegmentSize: DelayedTasksPlatform::GetZeroSegmentSize,
            OnCriticalMemoryPressure: DelayedTasksPlatform::OnCriticalMemoryPressure,
            NumberOfWorkerThreads: DelayedTasksPlatform::NumberOfWorkerThreads,
            GetForegroundTaskRunner: DelayedTasksPlatform::GetForegroundTaskRunner,
            IdleTasksEnabled: DelayedTasksPlatform::IdleTasksEnabled,
            CreateBoostablePriorityScope: |p0| unsafe { Platform::CreateBoostablePriorityScope(p0 as *mut Platform) },
            CreateBlockingScope: |p0, p1| unsafe { Platform::CreateBlockingScope(p0 as *mut Platform, p1) },
            MonotonicallyIncreasingTime: DelayedTasksPlatform::MonotonicallyIncreasingTime,
            CurrentClockTimeMilliseconds: |p0| unsafe { Platform::CurrentClockTimeMilliseconds(p0 as *mut Platform) },
            CurrentClockTimeMillis: DelayedTasksPlatform::CurrentClockTimeMillis,
            CurrentClockTimeMillisecondsHighResolution: |p0| unsafe {
                Platform::CurrentClockTimeMillisecondsHighResolution(p0 as *mut Platform)
            },
            GetStackTracePrinter: |p0| unsafe { Platform::GetStackTracePrinter(p0 as *mut Platform) },
            GetTracingController: DelayedTasksPlatform::GetTracingController,
            DumpWithoutCrashing: |p0| unsafe { Platform::DumpWithoutCrashing(p0 as *mut Platform) },
            GetHighAllocationThroughputObserver: |p0| unsafe {
                Platform::GetHighAllocationThroughputObserver(p0 as *mut Platform)
            },
            CreateJobImpl: |p0, p1, p2, p3| unsafe {
                DelayedTasksPlatform::CreateJobImpl(p0, p1, rt::same_bytes(p2), p3)
            },
            PostTaskOnWorkerThreadImpl: |p0, p1, p2, p3| unsafe {
                DelayedTasksPlatform::PostTaskOnWorkerThreadImpl(p0, p1, rt::same_bytes(p2), p3)
            },
            PostDelayedTaskOnWorkerThreadImpl: |p0, p1, p2, p3, p4| unsafe {
                DelayedTasksPlatform::PostDelayedTaskOnWorkerThreadImpl(p0, p1, rt::same_bytes(p2), p3, p4)
            },
        },
    },));

impl DelayedTasksPlatform {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut platform: __Cr_unique_ptr_Platform_41566) {
        let _platform = rt::guard(&raw mut platform);
        *(this as *mut Platform) = Platform::new();
        (*this).base.vptr = &raw const DelayedTasksPlatform_VTABLE.0.0.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new(&raw mut platform);
        Mutex::ctor(&raw mut (*this).mutex_);
        RandomNumberGenerator::ctor(&raw mut (*this).rng_);
        (*this).delayed_task_runners_ = unordered_map_TaskRunner_ptr_f88f::new();
    }

    #[inline]
    pub unsafe fn ctor_isize(this: *mut Self, mut platform: __Cr_unique_ptr_Platform_41566, random_seed: isize) {
        let _platform = rt::guard(&raw mut platform);
        *(this as *mut Platform) = Platform::new();
        (*this).base.vptr = &raw const DelayedTasksPlatform_VTABLE.0.0.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new(&raw mut platform);
        Mutex::ctor(&raw mut (*this).mutex_);
        RandomNumberGenerator::ctor_isize(&raw mut (*this).rng_, random_seed);
        (*this).delayed_task_runners_ = unordered_map_TaskRunner_ptr_f88f::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // When the platform shuts down, all task runners must be freed.
        unordered_map_TaskRunner_ptr_f88f::__Cr_dtor_c5739(&raw mut (*this).delayed_task_runners_);
        Mutex::dtor(&raw mut (*this).mutex_);
        __Cr_unique_ptr_Platform_41566::__Cr_dtor_d5f60(&raw mut (*this).platform_);
        Platform::dtor(this as *mut Platform);
    }

    #[inline]
    pub unsafe fn GetPageAllocator(this: *mut Self) -> *mut PageAllocator {
        let this_1 = (*this).platform_.op_arrow();
        ((**(this_1 as *const *const Platform_vtable)).GetPageAllocator)(this_1)
    }

    #[inline]
    pub unsafe fn OnCriticalMemoryPressure(this: *mut Self) {
        let this_1 = (*this).platform_.op_arrow();
        ((**(this_1 as *const *const Platform_vtable)).OnCriticalMemoryPressure)(this_1);
    }

    #[inline]
    pub unsafe fn GetForegroundTaskRunner(
        this: *mut Self,
        isolate: *mut Isolate,
        priority: TaskPriority,
    ) -> shared_ptr<TaskRunner, *mut TaskRunner> {
        let this_1 = (*this).platform_.op_arrow();
        let mut runner: shared_ptr<TaskRunner, *mut TaskRunner> =
            ((**(this_1 as *const *const Platform_vtable)).GetForegroundTaskRunner)(this_1, isolate, priority);
        let _runner = rt::guard(&raw mut runner);
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        // Check if we can re-materialize the weak ptr in our map.
        let weak_delayed_runner = unordered_map_TaskRunner_ptr_f88f::op_index_TaskRunner_ptr_ref(
            &raw mut (*this).delayed_task_runners_,
            &mut runner.get(),
        );
        let mut delayed_runner = weak_ptr::<DelayedTasksPlatform_DelayedTaskRunner>::lock(weak_delayed_runner);
        let _delayed_runner = rt::guard(&raw mut delayed_runner);
        if !delayed_runner.__Cr_to_bool_const_8afed() {
            // Create a new {DelayedTaskRunner} and keep a weak reference in our map.
            shared_ptr::<DelayedTasksPlatform_DelayedTaskRunner, *mut DelayedTasksPlatform_DelayedTaskRunner>::__Cr_op_assign_T_9eac1(&raw mut delayed_runner, &mut rt::scoped(make_shared_9017(runner, &mut { this })).0);
            weak_ptr::<DelayedTasksPlatform_DelayedTaskRunner>::op_assign_1228(weak_delayed_runner, delayed_runner);
        }
        shared_ptr::<TaskRunner, *mut TaskRunner>::__Cr_new_T_418_2498b::<DelayedTasksPlatform_DelayedTaskRunner>(
            &raw mut delayed_runner,
        )
    }

    #[inline]
    pub unsafe fn NumberOfWorkerThreads(this: *mut Self) -> i32 {
        let this_1 = (*this).platform_.op_arrow();
        ((**(this_1 as *const *const Platform_vtable)).NumberOfWorkerThreads)(this_1)
    }

    #[inline]
    pub unsafe fn PostTaskOnWorkerThreadImpl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: __Cr_unique_ptr_Task_abff1,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        Platform::PostTaskOnWorkerThread(
            (*this).platform_.op_arrow(),
            priority,
            Self::MakeDelayedTask(this, __Cr_unique_ptr_Task_abff1::new(&raw mut task)),
            *location,
        );
    }

    #[inline]
    pub unsafe fn PostDelayedTaskOnWorkerThreadImpl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        Platform::PostDelayedTaskOnWorkerThread(
            (*this).platform_.op_arrow(),
            priority,
            Self::MakeDelayedTask(this, __Cr_unique_ptr_Task_abff1::new(&raw mut task)),
            delay_in_seconds,
            *location,
        );
    }

    #[inline]
    pub unsafe fn IdleTasksEnabled(this: *mut Self, isolate: *mut Isolate) -> bool {
        let this_1 = (*this).platform_.op_arrow();
        ((**(this_1 as *const *const Platform_vtable)).IdleTasksEnabled)(this_1, isolate)
    }

    #[inline]
    pub unsafe fn CreateJobImpl(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: __Cr_unique_ptr_JobTask_1a2db,
        location: *const SourceLocation,
    ) -> unique_ptr_JobHandle {
        let _job_task = rt::guard(&raw mut job_task);
        Platform::CreateJob(
            (*this).platform_.op_arrow(),
            priority,
            Self::MakeDelayedJob(this, __Cr_unique_ptr_JobTask_1a2db::new(&raw mut job_task)),
            *location,
        )
    }

    #[inline]
    pub unsafe fn MonotonicallyIncreasingTime(this: *mut Self) -> f64 {
        let this_1 = (*this).platform_.op_arrow();
        ((**(this_1 as *const *const Platform_vtable)).MonotonicallyIncreasingTime)(this_1)
    }

    #[inline]
    pub unsafe fn CurrentClockTimeMillis(this: *mut Self) -> f64 {
        let this_1 = (*this).platform_.op_arrow();
        ((**(this_1 as *const *const Platform_vtable)).CurrentClockTimeMillis)(this_1)
    }

    #[inline]
    pub unsafe fn GetTracingController(this: *mut Self) -> *mut TracingController {
        let this_1 = (*this).platform_.op_arrow();
        ((**(this_1 as *const *const Platform_vtable)).GetTracingController)(this_1)
    }

    #[inline]
    pub unsafe fn GetThreadIsolatedAllocator(this: *mut Self) -> *mut ThreadIsolatedAllocator {
        let this_1 = (*this).platform_.op_arrow();
        ((**(this_1 as *const *const Platform_vtable)).GetThreadIsolatedAllocator)(this_1)
    }

    #[inline]
    pub unsafe fn GetZeroSegmentSize(this: *mut Self) -> usize { PartitionAddressSpace::GetZeroSegmentSize() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedTasksPlatform_DelayedTaskRunner_vtable {
    pub IdleTasksEnabled: unsafe fn(*mut DelayedTasksPlatform_DelayedTaskRunner) -> bool,
    pub NonNestableTasksEnabled: unsafe fn(*const DelayedTasksPlatform_DelayedTaskRunner) -> bool,
    pub NonNestableDelayedTasksEnabled: unsafe fn(*const DelayedTasksPlatform_DelayedTaskRunner) -> bool,
    pub destroy: unsafe fn(*mut DelayedTasksPlatform_DelayedTaskRunner),
    pub delete: unsafe fn(*mut DelayedTasksPlatform_DelayedTaskRunner),
    pub PostTaskImpl: unsafe fn(*mut DelayedTasksPlatform_DelayedTaskRunner, usize, *const SourceLocation),
    pub PostNonNestableTaskImpl: unsafe fn(*mut DelayedTasksPlatform_DelayedTaskRunner, usize, *const SourceLocation),
    pub PostDelayedTaskImpl: unsafe fn(*mut DelayedTasksPlatform_DelayedTaskRunner, usize, f64, *const SourceLocation),
    pub PostNonNestableDelayedTaskImpl:
        unsafe fn(*mut DelayedTasksPlatform_DelayedTaskRunner, usize, f64, *const SourceLocation),
    pub PostIdleTaskImpl: unsafe fn(*mut DelayedTasksPlatform_DelayedTaskRunner, usize, *const SourceLocation),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedTasksPlatform_DelayedTaskRunner {
    pub base: TaskRunner,
    pub task_runner_: shared_ptr<TaskRunner, *mut TaskRunner>,
    pub platform_: *mut DelayedTasksPlatform,
}

pub static DelayedTasksPlatform_DelayedTaskRunner_VTABLE: rt::Const<(
    rt::VTable<DelayedTasksPlatform_DelayedTaskRunner_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DelayedTasksPlatform_DelayedTaskRunner_vtable {
        IdleTasksEnabled: DelayedTasksPlatform_DelayedTaskRunner::IdleTasksEnabled,
        NonNestableTasksEnabled: DelayedTasksPlatform_DelayedTaskRunner::NonNestableTasksEnabled,
        NonNestableDelayedTasksEnabled: DelayedTasksPlatform_DelayedTaskRunner::NonNestableDelayedTasksEnabled,
        destroy: DelayedTasksPlatform_DelayedTaskRunner::dtor,
        delete: |p0| unsafe {
            DelayedTasksPlatform_DelayedTaskRunner::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        PostTaskImpl: |p0, p1, p2| unsafe {
            DelayedTasksPlatform_DelayedTaskRunner::PostTaskImpl(p0, rt::same_bytes(p1), p2)
        },
        PostNonNestableTaskImpl: |p0, p1, p2| unsafe {
            DelayedTasksPlatform_DelayedTaskRunner::PostNonNestableTaskImpl(p0, rt::same_bytes(p1), p2)
        },
        PostDelayedTaskImpl: |p0, p1, p2, p3| unsafe {
            DelayedTasksPlatform_DelayedTaskRunner::PostDelayedTaskImpl(p0, rt::same_bytes(p1), p2, p3)
        },
        PostNonNestableDelayedTaskImpl: |p0, p1, p2, p3| unsafe {
            DelayedTasksPlatform_DelayedTaskRunner::PostNonNestableDelayedTaskImpl(p0, rt::same_bytes(p1), p2, p3)
        },
        PostIdleTaskImpl: |p0, p1, p2| unsafe {
            DelayedTasksPlatform_DelayedTaskRunner::PostIdleTaskImpl(p0, rt::same_bytes(p1), p2)
        },
    },
},));

impl DelayedTasksPlatform_DelayedTaskRunner {
    #[inline]
    pub unsafe fn new(
        mut task_runner: shared_ptr<TaskRunner, *mut TaskRunner>,
        platform: *mut DelayedTasksPlatform,
    ) -> Self {
        let _task_runner = rt::guard(&raw mut task_runner);
        let mut this = Self {
            base: TaskRunner::new(),
            task_runner_: shared_ptr::<TaskRunner, *mut TaskRunner>::__Cr_new_T_d58d3(task_runner),
            platform_: platform,
        };
        this.base.vptr = &raw const DelayedTasksPlatform_DelayedTaskRunner_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        {
            let original_runner = (*this).task_runner_.get();
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(*this).platform_).mutex_));
            let delayed_task_runners = &raw mut (*(*this).platform_).delayed_task_runners_;
            // The strong reference count drops to zero before this destructor
            // acquires {platform_->mutex_}. In that window, a concurrent call to
            // {GetForegroundTaskRunner} for the same {original_runner} may have
            // already created a new {DelayedTaskRunner} (and possibly also destroyed
            // it). Only erase the map entry if it still exists and is expired.
            let it =
                unordered_map_TaskRunner_ptr_f88f::__Cr_find_T_b8631(delayed_task_runners, &raw const original_runner);
            if !__Cr_op_eq_T_T_95895::<*mut TaskRunner, weak_ptr<Self>>(
                it,
                unordered_map_TaskRunner_ptr_f88f::end(delayed_task_runners),
            ) && (*it.op_arrow()).second.expired()
            {
                unordered_map_TaskRunner_ptr_f88f::__Cr_erase_T_d10a5(delayed_task_runners, it);
            }
        }
        shared_ptr::<TaskRunner, *mut TaskRunner>::dtor(&raw mut (*this).task_runner_);
        TaskRunner::dtor(this as *mut TaskRunner);
    }

    #[inline]
    pub unsafe fn IdleTasksEnabled(this: *mut Self) -> bool {
        let this_1 = (*this).task_runner_.op_arrow();
        ((**(this_1 as *const *const TaskRunner_vtable)).IdleTasksEnabled)(this_1)
    }

    #[inline]
    pub unsafe fn NonNestableTasksEnabled(this: *const Self) -> bool {
        let this_1 = (*this).task_runner_.op_arrow() as *const TaskRunner;
        ((**(this_1 as *const *const TaskRunner_vtable)).NonNestableTasksEnabled)(this_1)
    }

    #[inline]
    pub unsafe fn NonNestableDelayedTasksEnabled(this: *const Self) -> bool {
        let this_1 = (*this).task_runner_.op_arrow() as *const TaskRunner;
        ((**(this_1 as *const *const TaskRunner_vtable)).NonNestableDelayedTasksEnabled)(this_1)
    }

    #[inline]
    pub unsafe fn PostTaskImpl(this: *mut Self, mut task: __Cr_unique_ptr_Task_abff1, location: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::PostTask(
            (*this).task_runner_.op_arrow(),
            DelayedTasksPlatform::MakeDelayedTask((*this).platform_, __Cr_unique_ptr_Task_abff1::new(&raw mut task)),
            *location,
        );
    }

    #[inline]
    pub unsafe fn PostNonNestableTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::PostNonNestableTask(
            (*this).task_runner_.op_arrow(),
            DelayedTasksPlatform::MakeDelayedTask((*this).platform_, __Cr_unique_ptr_Task_abff1::new(&raw mut task)),
            *location,
        );
    }

    #[inline]
    pub unsafe fn PostDelayedTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::PostDelayedTask(
            (*this).task_runner_.op_arrow(),
            DelayedTasksPlatform::MakeDelayedTask((*this).platform_, __Cr_unique_ptr_Task_abff1::new(&raw mut task)),
            delay_in_seconds,
            *location,
        );
    }

    #[inline]
    pub unsafe fn PostNonNestableDelayedTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::PostNonNestableDelayedTask(
            (*this).task_runner_.op_arrow(),
            DelayedTasksPlatform::MakeDelayedTask((*this).platform_, __Cr_unique_ptr_Task_abff1::new(&raw mut task)),
            delay_in_seconds,
            *location,
        );
    }

    #[inline]
    pub unsafe fn PostIdleTaskImpl(this: *mut Self, mut task: unique_ptr_IdleTask, location: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::PostIdleTask(
            (*this).task_runner_.op_arrow(),
            DelayedTasksPlatform::MakeDelayedIdleTask((*this).platform_, unique_ptr_IdleTask::new(&raw mut task)),
            *location,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedTasksPlatform_DelayedTask {
    pub base: Task,
    pub task_: __Cr_unique_ptr_Task_abff1,
    pub delay_ms_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedTasksPlatform_DelayedTask_vtable {
    pub destroy: unsafe fn(*mut DelayedTasksPlatform_DelayedTask),
    pub delete: unsafe fn(*mut DelayedTasksPlatform_DelayedTask),
    pub Run: unsafe fn(*mut DelayedTasksPlatform_DelayedTask),
}

pub static DelayedTasksPlatform_DelayedTask_VTABLE: rt::Const<(rt::VTable<DelayedTasksPlatform_DelayedTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DelayedTasksPlatform_DelayedTask_vtable {
            destroy: DelayedTasksPlatform_DelayedTask::dtor,
            delete: |p0| unsafe {
                DelayedTasksPlatform_DelayedTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: DelayedTasksPlatform_DelayedTask::Run,
        },
    },));

impl DelayedTasksPlatform_DelayedTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_Task_abff1::__Cr_dtor_82e25(&raw mut (*this).task_);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(mut task: __Cr_unique_ptr_Task_abff1, delay_ms: i32) -> Self {
        let _task = rt::guard(&raw mut task);
        let mut this =
            Self { base: Task::new(), task_: __Cr_unique_ptr_Task_abff1::new(&raw mut task), delay_ms_: delay_ms };
        this.base.vptr = &raw const DelayedTasksPlatform_DelayedTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        OS::Sleep(TimeDelta::FromMicroseconds((*this).delay_ms_ as isize));
        let this_1 = (*this).task_.op_arrow();
        ((**(this_1 as *const *const Task_vtable)).Run)(this_1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedTasksPlatform_DelayedIdleTask {
    pub base: IdleTask,
    pub task_: unique_ptr_IdleTask,
    pub delay_ms_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedTasksPlatform_DelayedIdleTask_vtable {
    pub destroy: unsafe fn(*mut DelayedTasksPlatform_DelayedIdleTask),
    pub delete: unsafe fn(*mut DelayedTasksPlatform_DelayedIdleTask),
    pub Run: unsafe fn(*mut DelayedTasksPlatform_DelayedIdleTask, f64),
}

pub static DelayedTasksPlatform_DelayedIdleTask_VTABLE: rt::Const<(
    rt::VTable<DelayedTasksPlatform_DelayedIdleTask_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DelayedTasksPlatform_DelayedIdleTask_vtable {
        destroy: DelayedTasksPlatform_DelayedIdleTask::dtor,
        delete: |p0| unsafe {
            DelayedTasksPlatform_DelayedIdleTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: DelayedTasksPlatform_DelayedIdleTask::Run,
    },
},));

impl DelayedTasksPlatform_DelayedIdleTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_IdleTask::__Cr_dtor_29736(&raw mut (*this).task_);
        IdleTask::dtor(this as *mut IdleTask);
    }

    #[inline]
    pub unsafe fn new(mut task: unique_ptr_IdleTask, delay_ms: i32) -> Self {
        let _task = rt::guard(&raw mut task);
        let mut this =
            Self { base: IdleTask::new(), task_: unique_ptr_IdleTask::new(&raw mut task), delay_ms_: delay_ms };
        this.base.vptr = &raw const DelayedTasksPlatform_DelayedIdleTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, deadline_in_seconds: f64) {
        OS::Sleep(TimeDelta::FromMicroseconds((*this).delay_ms_ as isize));
        let this_1 = (*this).task_.op_arrow();
        ((**(this_1 as *const *const IdleTask_vtable)).Run)(this_1, deadline_in_seconds);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedTasksPlatform_DelayedJob {
    pub base: JobTask,
    pub job_task_: __Cr_unique_ptr_JobTask_1a2db,
    pub delay_ms_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedTasksPlatform_DelayedJob_vtable {
    pub destroy: unsafe fn(*mut DelayedTasksPlatform_DelayedJob),
    pub delete: unsafe fn(*mut DelayedTasksPlatform_DelayedJob),
    pub Run: unsafe fn(*mut DelayedTasksPlatform_DelayedJob, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const DelayedTasksPlatform_DelayedJob, usize) -> usize,
}

pub static DelayedTasksPlatform_DelayedJob_VTABLE: rt::Const<(rt::VTable<DelayedTasksPlatform_DelayedJob_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DelayedTasksPlatform_DelayedJob_vtable {
            destroy: DelayedTasksPlatform_DelayedJob::dtor,
            delete: |p0| unsafe {
                DelayedTasksPlatform_DelayedJob::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: DelayedTasksPlatform_DelayedJob::Run,
            GetMaxConcurrency: DelayedTasksPlatform_DelayedJob::GetMaxConcurrency,
        },
    },));

impl DelayedTasksPlatform_DelayedJob {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_JobTask_1a2db::__Cr_dtor_de31a(&raw mut (*this).job_task_);
        JobTask::dtor(this as *mut JobTask);
    }

    #[inline]
    pub unsafe fn new(mut job_task: __Cr_unique_ptr_JobTask_1a2db, delay_ms: i32) -> Self {
        let _job_task = rt::guard(&raw mut job_task);
        let mut this = Self {
            base: JobTask::new(),
            job_task_: __Cr_unique_ptr_JobTask_1a2db::new(&raw mut job_task),
            delay_ms_: delay_ms,
        };
        this.base.vptr = &raw const DelayedTasksPlatform_DelayedJob_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        // If this job is being executed via worker tasks (as e.g. the
        // {DefaultJobHandle} implementation does it), the worker task would
        // already include a delay. In order to not depend on that, we add our own
        // delay here anyway.
        OS::Sleep(TimeDelta::FromMicroseconds((*this).delay_ms_ as isize));
        let this_1 = (*this).job_task_.op_arrow();
        ((**(this_1 as *const *const JobTask_vtable)).Run)(this_1, delegate);
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, worker_count: usize) -> usize {
        let this_1 = (*this).job_task_.op_arrow() as *const JobTask;
        ((**(this_1 as *const *const JobTask_vtable)).GetMaxConcurrency)(this_1, worker_count)
    }
}

impl DelayedTasksPlatform {
    #[inline]
    pub unsafe fn GetRandomDelayInMilliseconds(this: *mut Self) -> i32 {
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let delay_fraction = RandomNumberGenerator::NextDouble(&raw mut (*this).rng_);
        // Sleep up to 100ms (100000us). Square {delay_fraction} to shift
        // distribution towards shorter sleeps.
        rt::f64_to_i32(1e5 * (delay_fraction * delay_fraction))
    }

    #[inline]
    pub unsafe fn MakeDelayedTask(this: *mut Self, mut task: __Cr_unique_ptr_Task_abff1) -> __Cr_unique_ptr_Task_abff1 {
        let _task = rt::guard(&raw mut task);
        __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<DelayedTasksPlatform_DelayedTask>(
            &mut rt::scoped(make_unique_DelayedTask_1995(&raw mut task, &mut Self::GetRandomDelayInMilliseconds(this)))
                .0,
        )
    }

    #[inline]
    pub unsafe fn MakeDelayedIdleTask(this: *mut Self, mut task: unique_ptr_IdleTask) -> unique_ptr_IdleTask {
        let _task = rt::guard(&raw mut task);
        unique_ptr_IdleTask::__Cr_new_T_192_5224d::<DelayedTasksPlatform_DelayedIdleTask>(
            &mut rt::scoped(make_unique_DelayedIdleTask_f93f(
                &raw mut task,
                &mut Self::GetRandomDelayInMilliseconds(this),
            ))
            .0,
        )
    }

    #[inline]
    pub unsafe fn MakeDelayedJob(
        this: *mut Self,
        mut task: __Cr_unique_ptr_JobTask_1a2db,
    ) -> __Cr_unique_ptr_JobTask_1a2db {
        let _task = rt::guard(&raw mut task);
        __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<DelayedTasksPlatform_DelayedJob>(
            &mut rt::scoped(make_unique_DelayedJob_757c(&raw mut task, &mut Self::GetRandomDelayInMilliseconds(this)))
                .0,
        )
    }
}

/// Returns a v8::Platform implementation which randomly delays tasks (both
/// foreground and background) for stress-testing different interleavings.
/// If {random_seed} is 0, a random seed is chosen.
pub unsafe fn MakeDelayedTasksPlatform(
    mut platform: __Cr_unique_ptr_Platform_41566,
    mut random_seed: isize,
) -> __Cr_unique_ptr_Platform_41566 {
    let _platform = rt::guard(&raw mut platform);
    if random_seed != 0 {
        return __Cr_unique_ptr_Platform_41566::__Cr_new_T_192_5224d::<DelayedTasksPlatform>(
            &mut rt::scoped(make_unique_cc9f(&raw mut platform, &raw mut random_seed)).0,
        );
    }
    __Cr_unique_ptr_Platform_41566::__Cr_new_T_192_5224d::<DelayedTasksPlatform>(
        &mut rt::scoped(make_unique_42d5(&raw mut platform)).0,
    )
}

/// We use the task queue of {kProcessGlobalPredictablePlatformWorkerTaskQueue}
/// for worker tasks of the {PredictablePlatform}. At the moment, {nullptr} is a
/// valid value for the isolate. If this ever changes, we either have to allocate
/// a core isolate, or refactor the implementation of worker tasks in the
/// {PredictablePlatform}.
pub static kProcessGlobalPredictablePlatformWorkerTaskQueue: rt::Const<*mut Isolate> =
    rt::Const::new(std::ptr::null_mut::<Isolate>());
