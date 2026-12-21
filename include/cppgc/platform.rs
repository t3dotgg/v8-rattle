// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/platform.h

use std::ptr;
use crate::include::v8_platform::{JobHandle, JobTask, PageAllocator, TaskPriority, TaskRunner, TracingController};
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use rt::{Place as _, Ptr, Text as _};

/// Interface for observing object-level allocations and deallocations in cppgc.
///
/// Implementations of these methods must not allocate on the managed heap(s)
/// (C++ or JS) or otherwise call back into V8.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSampler {
    pub vptr: Ptr<rt::Table>,
}

impl AllocationSampler {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(ALLOCATION_SAMPLER_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_get_sample_interval(&self) -> usize {
        ((*self.p().cast::<Ptr<AllocationSamplerVtable>>()).get_sample_interval)(self.p().raw())
    }

    /// Returns the desired sampling interval in bytes. Embedders must return a
    /// non-zero value to activate periodic sampling. Must not allocate on the
    /// managed heap(s) (C++ or JS) or otherwise call back into V8.
    ///
    /// \returns the configured mean sampling interval in bytes, or 0 if unset.
    #[inline]
    pub unsafe fn get_sample_interval(&self) -> usize { 0 }

    #[cfg(not(feature = "libv8.so"))]
    /// Invoked when an object or memory chunk is allocated. Must not allocate on
    /// the managed heap(s) (C++ or JS) or otherwise call back into V8.
    ///
    /// \param address Pointer to the allocated memory.
    /// \param size Total size of the allocation in bytes (including object
    /// header).
    /// \returns true if this allocation was selected as a sample and should be
    /// tracked for deallocation, false otherwise.
    #[inline(always)]
    pub unsafe fn on_allocated(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        ((*self.p().cast::<Ptr<AllocationSamplerVtable>>()).on_allocated)(self.p().raw(), address.raw(), size)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Invoked when an allocated object or memory chunk is freed/reclaimed. Must
    /// not allocate on the managed heap(s) (C++ or JS) or otherwise call back into
    /// V8.
    ///
    /// \param address Pointer to the allocated memory.
    #[inline(always)]
    pub unsafe fn on_freed(&self, address: Ptr<rt::c_void>) {
        ((*self.p().cast::<Ptr<AllocationSamplerVtable>>()).on_freed)(self.p().raw(), address.raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Invoked when a sampled object is moved to a new location. Must not allocate
    /// on the managed heap(s) (C++ or JS) or otherwise call back into V8.
    ///
    /// \param from Pointer to the old memory location.
    /// \param to Pointer to the new memory location.
    /// \param size Total size of the allocation in bytes (including object
    /// header).
    /// \returns true if the moved allocation was selected as a sample and should
    /// be tracked for deallocation, false otherwise.
    #[inline(always)]
    pub unsafe fn on_move(&self, from: Ptr<rt::c_void>, to: Ptr<rt::c_void>, size: usize) -> bool {
        ((*self.p().cast::<Ptr<AllocationSamplerVtable>>()).on_move)(self.p().raw(), from.raw(), to.raw(), size)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSamplerVtable {
    pub destroy: unsafe fn(*mut AllocationSampler),
    pub delete: unsafe fn(*mut AllocationSampler),
    pub get_sample_interval: unsafe fn(*const AllocationSampler) -> usize,
    pub on_allocated: unsafe fn(*mut AllocationSampler, *mut rt::c_void, usize) -> bool,
    pub on_freed: unsafe fn(*mut AllocationSampler, *mut rt::c_void),
    pub on_move: unsafe fn(*mut AllocationSampler, *mut rt::c_void, *mut rt::c_void, usize) -> bool,
}

#[cfg(not(feature = "libv8.so"))]
pub static ALLOCATION_SAMPLER_VTABLE: rt::Const<(rt::VTable<AllocationSamplerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AllocationSamplerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_sample_interval: |p0| unsafe { (*p0).get_sample_interval() },
            on_allocated: |p0, p1, p2| rt::pure_virtual(),
            on_freed: |p0, p1| rt::pure_virtual(),
            on_move: |p0, p1, p2, p3| rt::pure_virtual(),
        },
    },));

/// Platform interface used by Heap. Contains allocators and executors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Platform {
    pub vptr: Ptr<rt::Table>,
}

impl Platform {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(PLATFORM_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    /// \returns the allocator used by cppgc to allocate its heap and various
    /// support structures. Returning nullptr results in using the `PageAllocator`
    /// provided by `cppgc::initialize_process()` instead.
    #[inline(always)]
    pub unsafe fn get_page_allocator(&self) -> Ptr<PageAllocator> {
        Ptr::new(((*self.p().cast::<Ptr<PlatformVtable>>()).get_page_allocator)(self.p().raw()))
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Foreground task runner that should be used by a Heap.
    #[inline]
    pub unsafe fn get_foreground_task_runner(&self) -> shared_ptr<TaskRunner> {
        self.dyn_get_foreground_task_runner(TaskPriority::UserBlocking)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_get_foreground_task_runner(&self, priority: TaskPriority) -> shared_ptr<TaskRunner> {
        ((*self.p().cast::<Ptr<PlatformVtable>>()).get_foreground_task_runner_2)(self.p().raw(), priority as u8)
    }

    /// Returns a TaskRunner with a specific |priority| which can be used to post a
    /// task on the foreground thread.
    #[inline]
    pub unsafe fn get_foreground_task_runner_with_priority(&self, priority: TaskPriority) -> shared_ptr<TaskRunner> {
        shared_ptr::from_ptrrtcvoid(Ptr::null())
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_post_job(
        &self,
        priority: TaskPriority,
        job_task: unique_ptr<JobTask, default_delete<JobTask>>,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        ((*self.p().cast::<Ptr<PlatformVtable>>()).post_job)(self.p().raw(), priority as u8, rt::same_bytes(job_task))
    }

    /// Posts `job_task` to run in parallel. Returns a `JobHandle` associated with
    /// the `Job`, which can be joined or canceled.
    /// This avoids degenerate cases:
    /// - Calling `call_on_worker_thread()` for each work item, causing significant
    ///  overhead.
    /// - Fixed number of `call_on_worker_thread()` calls that split the work and
    ///  might run for a long time. This is problematic when many components post
    ///  "num cores" tasks and all expect to use all the cores. In these cases,
    ///  the scheduler lacks context to be fair to multiple same-priority requests
    ///  and/or ability to request lower priority work to yield when high priority
    ///  work comes in.
    /// A canonical implementation of `job_task` looks like:
    /// \code
    /// class MyJobTask : public JobTask {
    /// public:
    ///  MyJobTask(...) : worker_queue(...) {}
    ///  // JobTask implementation.
    ///  void Run(JobDelegate* delegate) override {
    ///    while (!delegate->should_yield()) {
    ///      // Smallest unit of work.
    ///      auto work_item = worker_queue.TakeWorkItem(); // Thread safe.
    ///      if (!work_item) return;
    ///      ProcessWork(work_item);
    ///    }
    ///  }
    ///
    ///  size_t get_max_concurrency() const override {
    ///    return worker_queue.GetSize(); // Thread safe.
    ///  }
    /// };
    ///
    /// // ...
    /// auto handle = post_job(TaskPriority::UserVisible,
    ///                      std::make_unique<MyJobTask>(...));
    /// handle->join();
    /// \endcode
    ///
    /// `post_job()` and methods of the returned JobHandle/JobDelegate, must never
    /// be called while holding a lock that could be acquired by `JobTask::Run()`
    /// or `JobTask::get_max_concurrency()` -- that could result in a deadlock. This
    /// is because (1) `JobTask::get_max_concurrency()` may be invoked while holding
    /// internal lock (A), hence `JobTask::get_max_concurrency()` can only use a lock
    /// (B) if that lock is *never* held while calling back into `JobHandle` from
    /// any thread (A=>B/B=>A deadlock) and (2) `JobTask::Run()` or
    /// `JobTask::get_max_concurrency()` may be invoked synchronously from
    /// `JobHandle` (B=>JobHandle::foo=>B deadlock).
    ///
    /// A sufficient `post_job()` implementation that uses the default Job provided
    /// in libplatform looks like:
    /// \code
    /// std::unique_ptr<JobHandle> post_job(
    ///    TaskPriority priority, std::unique_ptr<JobTask> job_task) override {
    ///  return std::make_unique<DefaultJobHandle>(
    ///      std::make_shared<DefaultJobState>(
    ///          this, std::move(job_task), NUM_THREADS));
    /// }
    /// \endcode
    #[inline]
    pub unsafe fn post_job(
        &self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(job_task.p());
        unique_ptr::from_ptrrtcvoid(Ptr::null())
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformVtable {
    pub destroy: unsafe fn(*mut Platform),
    pub delete: unsafe fn(*mut Platform),
    pub get_page_allocator: unsafe fn(*mut Platform) -> *mut PageAllocator,
    pub monotonically_increasing_time: unsafe fn(*mut Platform) -> f64,
    pub get_foreground_task_runner: unsafe fn(*mut Platform) -> shared_ptr<TaskRunner>,
    pub get_foreground_task_runner_2: unsafe fn(*mut Platform, u8) -> shared_ptr<TaskRunner>,
    pub post_job: unsafe fn(*mut Platform, u8, usize) -> unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub get_tracing_controller: unsafe fn(*mut Platform) -> *mut TracingController,
}

#[cfg(not(feature = "libv8.so"))]
pub static PLATFORM_VTABLE: rt::Const<(rt::VTable<PlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PlatformVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_page_allocator: |p0| rt::pure_virtual(),
        monotonically_increasing_time: |p0| rt::pure_virtual(),
        get_foreground_task_runner: |p0| unsafe { (*p0).get_foreground_task_runner() },
        get_foreground_task_runner_2: |p0, p1| unsafe {
            (*p0).get_foreground_task_runner_with_priority(TaskPriority::from_raw(p1))
        },
        post_job: |p0, p1, p2| unsafe { (*p0).post_job(TaskPriority::from_raw(p1), rt::same_bytes(p2)) },
        get_tracing_controller: |p0| unsafe {
            let p_ = (*p0).get_tracing_controller();
            p_.raw()
        },
    },
},));

#[cfg(feature = "libv8.so")]
#[path = "../../embed/include/cppgc/platform.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
