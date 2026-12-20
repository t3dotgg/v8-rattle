// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/default-platform.h

use crate::include::v8_platform;
use crate::include::cppgc::platform::Platform;
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, PriorityMode};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_platform::{JobHandle, JobTask, PageAllocator, TaskPriority, TaskRunner, TracingController};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_504_VALUE, source_location};
use crate::src::libplatform::default_platform::new_default_platform;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::Destroy;

/// Platform provided by cppgc. Uses V8's DefaultPlatform provided by
/// libplatform internally. Exception: `get_foreground_task_runner()`, see below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatform {
    pub base: Platform,
    pub v8_platform: unique_ptr<v8_platform::Platform, default_delete<v8_platform::Platform>>,
}

#[cfg(not(feature = "libv8.so"))]
impl DefaultPlatform {
    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) { ((**(this as *const *const DefaultPlatformVtable)).destroy)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(DEFAULT_PLATFORM_VTABLE);
        unique_ptr::<v8_platform::Platform, default_delete<v8_platform::Platform>>::destroy::<(), (), ()>(
            &raw mut (*this).v8_platform,
        );
        Platform::destroy(this as *mut Platform);
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(DefaultPlatform as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::dyn_destroy);

impl DefaultPlatform {
    #[inline]
    pub unsafe fn new(
        thread_pool_size: i32,
        idle_task_support: IdleTaskSupport,
        mut tracing_controller: unique_ptr<TracingController, default_delete<TracingController>>,
    ) -> Self {
        let _tracing_controller = rt::guard(&raw mut tracing_controller);
        let mut this = Self {
            base: Platform::new(),
            v8_platform: new_default_platform(
                thread_pool_size,
                idle_task_support,
                InProcessStackDumping::Disabled,
                unique_ptr::<TracingController, default_delete<TracingController>>::new_move(
                    &raw mut tracing_controller,
                ),
                PriorityMode::DontApply,
            ),
        };
        this.base.vptr = rt::table!(DEFAULT_PLATFORM_VTABLE);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn get_page_allocator(this: *mut Self) -> *mut PageAllocator {
        v8_platform::Platform::dyn_get_page_allocator((*this).v8_platform.arrow())
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn monotonically_increasing_time(this: *mut Self) -> f64 {
        v8_platform::Platform::monotonically_increasing_time((*this).v8_platform.arrow())
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn get_foreground_task_runner(this: *mut Self, priority: TaskPriority) -> shared_ptr<TaskRunner> {
        // V8's default platform creates a new task runner when passed the
        // `v8::Isolate` pointer the first time. For non-default platforms this will
        // require getting the appropriate task runner.
        v8_platform::Platform::get_foreground_task_runner_with_priority(
            (*this).v8_platform.arrow(),
            *NO_ISOLATE.p(),
            priority,
        )
    }

    #[inline]
    pub unsafe fn post_job(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(&raw mut job_task);
        v8_platform::Platform::post_job(
            (*this).v8_platform.arrow(),
            priority,
            unique_ptr::<JobTask, default_delete<JobTask>>::new_move(&raw mut job_task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_504_VALUE.p() }),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn get_tracing_controller(this: *mut Self) -> *mut TracingController {
        v8_platform::Platform::get_tracing_controller((*this).v8_platform.arrow())
    }

    #[inline]
    pub unsafe fn get_v8_platform(this: *const Self) -> *mut v8_platform::Platform { (*this).v8_platform.get() }
}

pub static NO_ISOLATE: rt::Const<*mut Isolate> = rt::Const::new(std::ptr::null_mut::<Isolate>());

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
    type_info: std::ptr::null(),
    slots: DefaultPlatformVtable {
        destroy: DefaultPlatform::destroy,
        delete: |p0| unsafe {
            DefaultPlatform::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_page_allocator: DefaultPlatform::get_page_allocator,
        monotonically_increasing_time: DefaultPlatform::monotonically_increasing_time,
        get_foreground_task_runner: |p0| unsafe { Platform::get_foreground_task_runner(p0 as *mut Platform) },
        get_foreground_task_runner_2: |p0, p1| unsafe {
            DefaultPlatform::get_foreground_task_runner(p0, TaskPriority::from_raw(p1))
        },
        post_job: |p0, p1, p2| unsafe { DefaultPlatform::post_job(p0, TaskPriority::from_raw(p1), rt::same_bytes(p2)) },
        get_tracing_controller: DefaultPlatform::get_tracing_controller,
    },
},));

#[cfg(feature = "libv8.so")]
#[path = "../../embed/include/cppgc/default_platform.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
