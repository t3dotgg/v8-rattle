// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/platform.h

use crate::include::v8_platform::{PageAllocator, TaskPriority, TaskRunner, TracingController, task_priority};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_JobTask_1a2db, unique_ptr_JobHandle};

/// *
/// Interface for observing object-level allocations and deallocations in cppgc.
///
/// Implementations of these methods must not allocate on the managed heap(s)
/// (C++ or JS) or otherwise call back into V8.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSampler_vtable {
    pub destroy: unsafe fn(*mut AllocationSampler),
    pub delete: unsafe fn(*mut AllocationSampler),
    pub GetSampleInterval: unsafe fn(*const AllocationSampler) -> usize,
    pub OnAllocated: unsafe fn(*mut AllocationSampler, *mut rt::c_void, usize) -> bool,
    pub OnFreed: unsafe fn(*mut AllocationSampler, *mut rt::c_void),
    pub OnMove: unsafe fn(*mut AllocationSampler, *mut rt::c_void, *mut rt::c_void, usize) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSampler {
    pub vptr: *const rt::Table,
}

pub static AllocationSampler_VTABLE: rt::Const<(rt::VTable<AllocationSampler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AllocationSampler_vtable {
            destroy: AllocationSampler::dtor,
            delete: |p0| unsafe {
                AllocationSampler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetSampleInterval: AllocationSampler::GetSampleInterval,
            OnAllocated: |p0, p1, p2| rt::pure_virtual(),
            OnFreed: |p0, p1| rt::pure_virtual(),
            OnMove: |p0, p1, p2, p3| rt::pure_virtual(),
        },
    },));

impl AllocationSampler {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const AllocationSampler_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    /// *
    /// Returns the desired sampling interval in bytes. Embedders must return a
    /// non-zero value to activate periodic sampling. Must not allocate on the
    /// managed heap(s) (C++ or JS) or otherwise call back into V8.
    ///
    /// \returns the configured mean sampling interval in bytes, or 0 if unset.
    #[inline]
    pub unsafe fn GetSampleInterval(this: *const Self) -> usize { 0 }
}

/// *
/// Platform interface used by Heap. Contains allocators and executors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Platform_vtable {
    pub destroy: unsafe fn(*mut Platform),
    pub delete: unsafe fn(*mut Platform),
    pub GetPageAllocator: unsafe fn(*mut Platform) -> *mut PageAllocator,
    pub MonotonicallyIncreasingTime: unsafe fn(*mut Platform) -> f64,
    pub GetForegroundTaskRunner: unsafe fn(*mut Platform) -> shared_ptr<TaskRunner, *mut TaskRunner>,
    pub GetForegroundTaskRunner_2: unsafe fn(*mut Platform, TaskPriority) -> shared_ptr<TaskRunner, *mut TaskRunner>,
    pub PostJob: unsafe fn(*mut Platform, TaskPriority, usize) -> unique_ptr_JobHandle,
    pub GetTracingController: unsafe fn(*mut Platform) -> *mut TracingController,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Platform {
    pub vptr: *const rt::Table,
}

pub static Platform_VTABLE: rt::Const<(rt::VTable<Platform_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Platform_vtable {
        destroy: Platform::dtor,
        delete: |p0| unsafe {
            Platform::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetPageAllocator: |p0| rt::pure_virtual(),
        MonotonicallyIncreasingTime: |p0| rt::pure_virtual(),
        GetForegroundTaskRunner: Platform::GetForegroundTaskRunner,
        GetForegroundTaskRunner_2: Platform::GetForegroundTaskRunner_TaskPriority,
        PostJob: |p0, p1, p2| unsafe { Platform::PostJob(p0, p1, rt::same_bytes(p2)) },
        GetTracingController: Platform::GetTracingController,
    },
},));

impl Platform {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const Platform_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    /// *
    /// Foreground task runner that should be used by a Heap.
    #[inline]
    pub unsafe fn GetForegroundTaskRunner(this: *mut Self) -> shared_ptr<TaskRunner, *mut TaskRunner> {
        ((**(this as *const *const Platform_vtable)).GetForegroundTaskRunner_2)(this, task_priority::kUserBlocking)
    }

    /// *
    /// Returns a TaskRunner with a specific |priority| which can be used to post a
    /// task on the foreground thread.
    #[inline]
    pub unsafe fn GetForegroundTaskRunner_TaskPriority(
        this: *mut Self,
        priority: TaskPriority,
    ) -> shared_ptr<TaskRunner, *mut TaskRunner> {
        shared_ptr::<TaskRunner, *mut TaskRunner>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<rt::c_void>())
    }

    /// *
    /// Posts `job_task` to run in parallel. Returns a `JobHandle` associated with
    /// the `Job`, which can be joined or canceled.
    /// This avoids degenerate cases:
    /// - Calling `CallOnWorkerThread()` for each work item, causing significant
    ///  overhead.
    /// - Fixed number of `CallOnWorkerThread()` calls that split the work and
    ///  might run for a long time. This is problematic when many components post
    ///  "num cores" tasks and all expect to use all the cores. In these cases,
    ///  the scheduler lacks context to be fair to multiple same-priority requests
    ///  and/or ability to request lower priority work to yield when high priority
    ///  work comes in.
    /// A canonical implementation of `job_task` looks like:
    /// \code
    /// class MyJobTask : public JobTask {
    /// public:
    ///  MyJobTask(...) : worker_queue_(...) {}
    ///  // JobTask implementation.
    ///  void Run(JobDelegate* delegate) override {
    ///    while (!delegate->ShouldYield()) {
    ///      // Smallest unit of work.
    ///      auto work_item = worker_queue_.TakeWorkItem(); // Thread safe.
    ///      if (!work_item) return;
    ///      ProcessWork(work_item);
    ///    }
    ///  }
    ///
    ///  size_t GetMaxConcurrency() const override {
    ///    return worker_queue_.GetSize(); // Thread safe.
    ///  }
    /// };
    ///
    /// // ...
    /// auto handle = PostJob(TaskPriority::kUserVisible,
    ///                      std::make_unique<MyJobTask>(...));
    /// handle->Join();
    /// \endcode
    ///
    /// `PostJob()` and methods of the returned JobHandle/JobDelegate, must never
    /// be called while holding a lock that could be acquired by `JobTask::Run()`
    /// or `JobTask::GetMaxConcurrency()` -- that could result in a deadlock. This
    /// is because (1) `JobTask::GetMaxConcurrency()` may be invoked while holding
    /// internal lock (A), hence `JobTask::GetMaxConcurrency()` can only use a lock
    /// (B) if that lock is *never* held while calling back into `JobHandle` from
    /// any thread (A=>B/B=>A deadlock) and (2) `JobTask::Run()` or
    /// `JobTask::GetMaxConcurrency()` may be invoked synchronously from
    /// `JobHandle` (B=>JobHandle::foo=>B deadlock).
    ///
    /// A sufficient `PostJob()` implementation that uses the default Job provided
    /// in libplatform looks like:
    /// \code
    /// std::unique_ptr<JobHandle> PostJob(
    ///    TaskPriority priority, std::unique_ptr<JobTask> job_task) override {
    ///  return std::make_unique<DefaultJobHandle>(
    ///      std::make_shared<DefaultJobState>(
    ///          this, std::move(job_task), kNumThreads));
    /// }
    /// \endcode
    #[inline]
    pub unsafe fn PostJob(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: __Cr_unique_ptr_JobTask_1a2db,
    ) -> unique_ptr_JobHandle {
        let _job_task = rt::guard(&raw mut job_task);
        unique_ptr_JobHandle::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}
