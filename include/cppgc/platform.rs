// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/platform.h

use crate::include::v8_platform::{JobHandle, JobTask, PageAllocator, TaskPriority, TaskRunner, TracingController};
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};

/// Interface for observing object-level allocations and deallocations in cppgc.
///
/// Implementations of these methods must not allocate on the managed heap(s)
/// (C++ or JS) or otherwise call back into V8.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSampler {
    pub vptr: *const rt::Table,
}

impl AllocationSampler {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(ALLOCATION_SAMPLER_VTABLE) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_get_sample_interval(this: *const Self) -> usize {
        ((**(this as *const *const AllocationSamplerVtable)).get_sample_interval)(this)
    }

    /// Returns the desired sampling interval in bytes. Embedders must return a
    /// non-zero value to activate periodic sampling. Must not allocate on the
    /// managed heap(s) (C++ or JS) or otherwise call back into V8.
    ///
    /// \returns the configured mean sampling interval in bytes, or 0 if unset.
    #[inline]
    pub unsafe fn get_sample_interval(this: *const Self) -> usize { 0 }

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
    pub unsafe fn on_allocated(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        ((**(this as *const *const AllocationSamplerVtable)).on_allocated)(this, address, size)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Invoked when an allocated object or memory chunk is freed/reclaimed. Must
    /// not allocate on the managed heap(s) (C++ or JS) or otherwise call back into
    /// V8.
    ///
    /// \param address Pointer to the allocated memory.
    #[inline(always)]
    pub unsafe fn on_freed(this: *mut Self, address: *mut rt::c_void) {
        ((**(this as *const *const AllocationSamplerVtable)).on_freed)(this, address)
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
    pub unsafe fn on_move(this: *mut Self, from: *mut rt::c_void, to: *mut rt::c_void, size: usize) -> bool {
        ((**(this as *const *const AllocationSamplerVtable)).on_move)(this, from, to, size)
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
        type_info: std::ptr::null(),
        slots: AllocationSamplerVtable {
            destroy: AllocationSampler::destroy,
            delete: |p0| unsafe {
                AllocationSampler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_sample_interval: AllocationSampler::get_sample_interval,
            on_allocated: |p0, p1, p2| rt::pure_virtual(),
            on_freed: |p0, p1| rt::pure_virtual(),
            on_move: |p0, p1, p2, p3| rt::pure_virtual(),
        },
    },));

/// Platform interface used by Heap. Contains allocators and executors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Platform {
    pub vptr: *const rt::Table,
}

impl Platform {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(PLATFORM_VTABLE) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[cfg(not(feature = "libv8.so"))]
    /// \returns the allocator used by cppgc to allocate its heap and various
    /// support structures. Returning nullptr results in using the `PageAllocator`
    /// provided by `cppgc::initialize_process()` instead.
    #[inline(always)]
    pub unsafe fn get_page_allocator(this: *mut Self) -> *mut PageAllocator {
        ((**(this as *const *const PlatformVtable)).get_page_allocator)(this)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Foreground task runner that should be used by a Heap.
    #[inline]
    pub unsafe fn get_foreground_task_runner(this: *mut Self) -> shared_ptr<TaskRunner> {
        Self::dyn_get_foreground_task_runner(this, TaskPriority::UserBlocking)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_get_foreground_task_runner(this: *mut Self, priority: TaskPriority) -> shared_ptr<TaskRunner> {
        ((**(this as *const *const PlatformVtable)).get_foreground_task_runner_2)(this, priority as u8)
    }

    /// Returns a TaskRunner with a specific |priority| which can be used to post a
    /// task on the foreground thread.
    #[inline]
    pub unsafe fn get_foreground_task_runner_with_priority(
        this: *mut Self,
        priority: TaskPriority,
    ) -> shared_ptr<TaskRunner> {
        <shared_ptr<TaskRunner>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_post_job(
        this: *mut Self,
        priority: TaskPriority,
        job_task: unique_ptr<JobTask, default_delete<JobTask>>,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        ((**(this as *const *const PlatformVtable)).post_job)(this, priority as u8, rt::same_bytes(job_task))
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
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(&raw mut job_task);
        unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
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
    type_info: std::ptr::null(),
    slots: PlatformVtable {
        destroy: Platform::destroy,
        delete: |p0| unsafe {
            Platform::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_page_allocator: |p0| rt::pure_virtual(),
        monotonically_increasing_time: |p0| rt::pure_virtual(),
        get_foreground_task_runner: Platform::get_foreground_task_runner,
        get_foreground_task_runner_2: |p0, p1| unsafe {
            Platform::get_foreground_task_runner_with_priority(p0, TaskPriority::from_raw(p1))
        },
        post_job: |p0, p1, p2| unsafe { Platform::post_job(p0, TaskPriority::from_raw(p1), rt::same_bytes(p2)) },
        get_tracing_controller: Platform::get_tracing_controller,
    },
},));

#[cfg(feature = "libv8.so")]
#[path = "../../embed/include/cppgc/platform.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
