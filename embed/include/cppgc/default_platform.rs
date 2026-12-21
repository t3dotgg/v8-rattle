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
    pub unsafe fn get_page_allocator(&self) -> Ptr<PageAllocator> {
        let object = self.v8_platform.arrow();
        Ptr::new(((*object.cast::<Ptr<PlatformVtable>>()).get_page_allocator)(object.raw()))
    }

    #[inline]
    pub unsafe fn monotonically_increasing_time(&self) -> f64 {
        let object = self.v8_platform.arrow();
        ((*object.cast::<Ptr<PlatformVtable>>()).monotonically_increasing_time)(object.raw())
    }

    #[inline]
    pub unsafe fn get_foreground_task_runner(&self, priority: TaskPriority) -> shared_ptr<TaskRunner> {
        // V8's default platform creates a new task runner when passed the
        // `v8::Isolate` pointer the first time. For non-default platforms this will
        // require getting the appropriate task runner.
        let object = self.v8_platform.arrow();
        rt::same_bytes(((*object.cast::<Ptr<PlatformVtable>>()).get_foreground_task_runner)(
            object.raw(),
            (*NO_ISOLATE.p()).raw(),
            priority as u8,
        ))
    }

    #[inline]
    pub unsafe fn get_tracing_controller(&self) -> Ptr<TracingController> {
        let object = self.v8_platform.arrow();
        Ptr::new(((*object.cast::<Ptr<PlatformVtable>>()).get_tracing_controller)(object.raw()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformVtable {
    pub destroy: unsafe extern "C" fn(*mut DefaultPlatform),
    pub delete: unsafe extern "C" fn(*mut DefaultPlatform),
    pub get_page_allocator: unsafe extern "C" fn(*mut DefaultPlatform) -> *mut PageAllocator,
    pub monotonically_increasing_time: unsafe extern "C" fn(*mut DefaultPlatform) -> f64,
    pub get_foreground_task_runner: unsafe extern "C" fn(*mut DefaultPlatform) -> rt::Words<u64, u64>,
    pub get_foreground_task_runner_2: unsafe extern "C" fn(*mut DefaultPlatform, u8) -> rt::Words<u64, u64>,
    pub post_job: unsafe extern "C" fn(*mut DefaultPlatform, u8, u64) -> u64,
    pub get_tracing_controller: unsafe extern "C" fn(*mut DefaultPlatform) -> *mut TracingController,
}

unsafe extern "C" fn default_platform_vtable_destroy(p0: *mut DefaultPlatform) { (*p0).destroy() }

unsafe extern "C" fn default_platform_vtable_delete(p0: *mut DefaultPlatform) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn default_platform_vtable_get_page_allocator(p0: *mut DefaultPlatform) -> *mut PageAllocator {
    let p_ = (*p0).get_page_allocator();
    p_.raw()
}

unsafe extern "C" fn default_platform_vtable_monotonically_increasing_time(p0: *mut DefaultPlatform) -> f64 {
    (*p0).monotonically_increasing_time()
}

unsafe extern "C" fn default_platform_vtable_get_foreground_task_runner(
    p0: *mut DefaultPlatform,
) -> rt::Words<u64, u64> {
    rt::same_bytes(Ptr::new(p0 as *mut Platform).get_foreground_task_runner())
}

unsafe extern "C" fn default_platform_vtable_get_foreground_task_runner_2(
    p0: *mut DefaultPlatform,
    p1: u8,
) -> rt::Words<u64, u64> {
    rt::same_bytes((*p0).get_foreground_task_runner(TaskPriority::from_raw(p1)))
}

unsafe extern "C" fn default_platform_vtable_post_job(p0: *mut DefaultPlatform, p1: u8, p2: u64) -> u64 {
    rt::same_bytes((*p0).post_job(TaskPriority::from_raw(p1), rt::same_bytes(p2)))
}

unsafe extern "C" fn default_platform_vtable_get_tracing_controller(
    p0: *mut DefaultPlatform,
) -> *mut TracingController {
    let p_ = (*p0).get_tracing_controller();
    p_.raw()
}

pub static DEFAULT_PLATFORM_VTABLE: rt::Const<(rt::VTable<DefaultPlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
