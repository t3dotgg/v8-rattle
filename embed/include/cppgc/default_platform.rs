// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/default-platform.h
// What libv8.so has in another form than include/cppgc/default_platform.rs, or alone.

use super::*;
use crate::include::v8_platform::PlatformVtable;

impl DefaultPlatform {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(DEFAULT_PLATFORM_VTABLE);
        unique_ptr::<v8_platform::Platform, default_delete<v8_platform::Platform>>::destroy_platform(
            &raw mut (*this).v8_platform,
        );
        Platform::destroy(this as *mut Platform);
    }

    #[inline]
    pub unsafe fn get_page_allocator(this: *mut Self) -> *mut PageAllocator {
        let object = (*this).v8_platform.arrow();
        ((**(object as *const *const PlatformVtable)).get_page_allocator)(object)
    }

    #[inline]
    pub unsafe fn monotonically_increasing_time(this: *mut Self) -> f64 {
        let object = (*this).v8_platform.arrow();
        ((**(object as *const *const PlatformVtable)).monotonically_increasing_time)(object)
    }

    #[inline]
    pub unsafe fn get_foreground_task_runner(this: *mut Self, priority: TaskPriority) -> shared_ptr<TaskRunner> {
        // V8's default platform creates a new task runner when passed the
        // `v8::Isolate` pointer the first time. For non-default platforms this will
        // require getting the appropriate task runner.
        let object = (*this).v8_platform.arrow();
        ((**(object as *const *const PlatformVtable)).get_foreground_task_runner)(
            object,
            *NO_ISOLATE.p(),
            priority as u8,
        )
    }

    #[inline]
    pub unsafe fn get_tracing_controller(this: *mut Self) -> *mut TracingController {
        let object = (*this).v8_platform.arrow();
        ((**(object as *const *const PlatformVtable)).get_tracing_controller)(object)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformVtable {
    pub destroy: unsafe extern "C" fn(*mut DefaultPlatform),
    pub delete: unsafe extern "C" fn(*mut DefaultPlatform),
    pub get_page_allocator: unsafe extern "C" fn(*mut DefaultPlatform) -> *mut PageAllocator,
    pub monotonically_increasing_time: unsafe extern "C" fn(*mut DefaultPlatform) -> f64,
    pub get_foreground_task_runner: unsafe extern "C" fn(*mut DefaultPlatform) -> shared_ptr<TaskRunner>,
    pub get_foreground_task_runner_2: unsafe extern "C" fn(*mut DefaultPlatform, u8) -> shared_ptr<TaskRunner>,
    pub post_job: unsafe extern "C" fn(*mut DefaultPlatform, u8, usize) -> usize,
    pub get_tracing_controller: unsafe extern "C" fn(*mut DefaultPlatform) -> *mut TracingController,
}

unsafe extern "C" fn default_platform_vtable_destroy(p0: *mut DefaultPlatform) { DefaultPlatform::destroy(p0) }

unsafe extern "C" fn default_platform_vtable_delete(p0: *mut DefaultPlatform) {
    DefaultPlatform::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn default_platform_vtable_get_page_allocator(p0: *mut DefaultPlatform) -> *mut PageAllocator {
    DefaultPlatform::get_page_allocator(p0)
}

unsafe extern "C" fn default_platform_vtable_monotonically_increasing_time(p0: *mut DefaultPlatform) -> f64 {
    DefaultPlatform::monotonically_increasing_time(p0)
}

unsafe extern "C" fn default_platform_vtable_get_foreground_task_runner(
    p0: *mut DefaultPlatform,
) -> shared_ptr<TaskRunner> {
    Platform::get_foreground_task_runner(p0 as *mut Platform)
}

unsafe extern "C" fn default_platform_vtable_get_foreground_task_runner_2(
    p0: *mut DefaultPlatform,
    p1: u8,
) -> shared_ptr<TaskRunner> {
    DefaultPlatform::get_foreground_task_runner(p0, TaskPriority::from_raw(p1))
}

unsafe extern "C" fn default_platform_vtable_post_job(p0: *mut DefaultPlatform, p1: u8, p2: usize) -> usize {
    rt::same_bytes(DefaultPlatform::post_job(p0, TaskPriority::from_raw(p1), rt::same_bytes(p2)))
}

unsafe extern "C" fn default_platform_vtable_get_tracing_controller(
    p0: *mut DefaultPlatform,
) -> *mut TracingController {
    DefaultPlatform::get_tracing_controller(p0)
}

pub static DEFAULT_PLATFORM_VTABLE: rt::Const<(rt::VTable<DefaultPlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPlatformVtable {
        destroy: default_platform_vtable_destroy,
        delete: default_platform_vtable_delete,
        get_page_allocator: default_platform_vtable_get_page_allocator,
        monotonically_increasing_time: default_platform_vtable_monotonically_increasing_time,
        get_foreground_task_runner: default_platform_vtable_get_foreground_task_runner,
        get_foreground_task_runner_2: default_platform_vtable_get_foreground_task_runner_2,
        post_job: default_platform_vtable_post_job,
        get_tracing_controller: default_platform_vtable_get_tracing_controller,
    },
},));
