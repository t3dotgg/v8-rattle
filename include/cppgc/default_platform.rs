// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/default-platform.h

use std::ptr;
use crate::include::v8_platform;
use crate::include::cppgc::platform::Platform;
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, PriorityMode};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_platform::{JobHandle, JobTask, PageAllocator, TaskPriority, TaskRunner, TracingController};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_403_VALUE, source_location};
use crate::src::libplatform::default_platform::new_default_platform;
use rt::{Place as _, Ptr, Text as _};

/// Platform provided by cppgc. Uses V8's DefaultPlatform provided by
/// libplatform internally. Exception: `get_foreground_task_runner()`, see below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatform {
    pub base: Platform,
    pub v8_platform: unique_ptr<v8_platform::Platform, default_delete<v8_platform::Platform>>,
}

rt::derives!(DefaultPlatform, base: Platform);

impl DefaultPlatform {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<DefaultPlatformVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_PLATFORM_VTABLE));
        self.v8_platform.destroy::<(), (), (), ()>();
        Platform::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        thread_pool_size: i32,
        idle_task_support: IdleTaskSupport,
        mut tracing_controller: unique_ptr<TracingController, default_delete<TracingController>>,
    ) -> Self {
        let _tracing_controller = rt::guard(tracing_controller.p());
        let mut this = Self {
            base: Platform::new(),
            v8_platform: new_default_platform(
                thread_pool_size,
                idle_task_support,
                InProcessStackDumping::Disabled,
                unique_ptr::new_move(tracing_controller.p()),
                PriorityMode::DontApply,
            ),
        };
        this.vptr = Ptr::new(rt::table!(DEFAULT_PLATFORM_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn get_page_allocator(&self) -> Ptr<PageAllocator> { self.v8_platform.dyn_get_page_allocator() }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn monotonically_increasing_time(&self) -> f64 { self.v8_platform.monotonically_increasing_time() }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn get_foreground_task_runner(&self, priority: TaskPriority) -> shared_ptr<TaskRunner> {
        // V8's default platform creates a new task runner when passed the
        // `v8::Isolate` pointer the first time. For non-default platforms this will
        // require getting the appropriate task runner.
        self.v8_platform.get_foreground_task_runner_with_priority(*NO_ISOLATE.p(), priority)
    }

    #[inline]
    pub unsafe fn post_job(
        &self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(job_task.p());
        self.v8_platform.post_job(
            priority,
            unique_ptr::new_move(job_task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_403_VALUE.p() }),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn get_tracing_controller(&self) -> Ptr<TracingController> { self.v8_platform.get_tracing_controller() }

    #[inline]
    pub unsafe fn get_v8_platform(&self) -> Ptr<v8_platform::Platform> { self.v8_platform.get() }
}

pub static NO_ISOLATE: rt::Const<Ptr<Isolate>> = rt::Const::new(Ptr::null());

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformVtable {
    pub destroy: unsafe fn(*mut DefaultPlatform),
    pub delete: unsafe fn(*mut DefaultPlatform),
    pub get_page_allocator: unsafe fn(*mut DefaultPlatform) -> *mut PageAllocator,
    pub monotonically_increasing_time: unsafe fn(*mut DefaultPlatform) -> f64,
    pub get_foreground_task_runner: unsafe fn(*mut DefaultPlatform) -> shared_ptr<TaskRunner>,
    pub get_foreground_task_runner_2: unsafe fn(*mut DefaultPlatform, u8) -> shared_ptr<TaskRunner>,
    pub post_job: unsafe fn(*mut DefaultPlatform, u8, usize) -> unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub get_tracing_controller: unsafe fn(*mut DefaultPlatform) -> *mut TracingController,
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
        monotonically_increasing_time: |p0| unsafe { (*p0).monotonically_increasing_time() },
        get_foreground_task_runner: |p0| unsafe { Ptr::new(p0 as *mut Platform).get_foreground_task_runner() },
        get_foreground_task_runner_2: |p0, p1| unsafe { (*p0).get_foreground_task_runner(TaskPriority::from_raw(p1)) },
        post_job: |p0, p1, p2| unsafe { (*p0).post_job(TaskPriority::from_raw(p1), rt::same_bytes(p2)) },
        get_tracing_controller: |p0| unsafe {
            let p_ = (*p0).get_tracing_controller();
            p_.raw()
        },
    },
},));

#[cfg(feature = "libv8.so")]
#[path = "../../embed/include/cppgc/default_platform.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
