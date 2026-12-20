// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/default-platform.h

use crate::include::cppgc::platform::Platform;
use crate::include::libplatform::libplatform::{IdleTaskSupport, in_process_stack_dumping, priority_mode};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_platform::{PageAllocator, Platform_vtable, TaskPriority, TaskRunner, TracingController};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, __Cr_unique_ptr_Platform_41566, __Cr_unique_ptr_TracingController_f7ec3,
    unique_ptr_JobHandle,
};
use crate::lib::source_location::{__Cr_source_location___impl_value_1b412, source_location};
use crate::src::libplatform::default_platform::NewDefaultPlatform;

/// *
/// Platform provided by cppgc. Uses V8's DefaultPlatform provided by
/// libplatform internally. Exception: `GetForegroundTaskRunner()`, see below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatform {
    pub base: Platform,
    pub v8_platform_: __Cr_unique_ptr_Platform_41566,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatform_vtable {
    pub destroy: unsafe fn(*mut DefaultPlatform),
    pub delete: unsafe fn(*mut DefaultPlatform),
    pub GetPageAllocator: unsafe fn(*mut DefaultPlatform) -> *mut PageAllocator,
    pub MonotonicallyIncreasingTime: unsafe fn(*mut DefaultPlatform) -> f64,
    pub GetForegroundTaskRunner: unsafe fn(*mut DefaultPlatform) -> shared_ptr<TaskRunner, *mut TaskRunner>,
    pub GetForegroundTaskRunner_2:
        unsafe fn(*mut DefaultPlatform, TaskPriority) -> shared_ptr<TaskRunner, *mut TaskRunner>,
    pub PostJob: unsafe fn(*mut DefaultPlatform, TaskPriority, usize) -> unique_ptr_JobHandle,
    pub GetTracingController: unsafe fn(*mut DefaultPlatform) -> *mut TracingController,
}

pub static DefaultPlatform_VTABLE: rt::Const<(rt::VTable<DefaultPlatform_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPlatform_vtable {
        destroy: DefaultPlatform::dtor,
        delete: |p0| unsafe {
            DefaultPlatform::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetPageAllocator: DefaultPlatform::GetPageAllocator,
        MonotonicallyIncreasingTime: DefaultPlatform::MonotonicallyIncreasingTime,
        GetForegroundTaskRunner: |p0| unsafe { Platform::GetForegroundTaskRunner(p0 as *mut Platform) },
        GetForegroundTaskRunner_2: DefaultPlatform::GetForegroundTaskRunner,
        PostJob: |p0, p1, p2| unsafe { DefaultPlatform::PostJob(p0, p1, rt::same_bytes(p2)) },
        GetTracingController: DefaultPlatform::GetTracingController,
    },
},));

impl DefaultPlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const DefaultPlatform_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_Platform_41566::__Cr_dtor_d5f60(&raw mut (*this).v8_platform_);
        Platform::dtor(this as *mut Platform);
    }

    #[inline]
    pub unsafe fn new(
        thread_pool_size: i32,
        idle_task_support: IdleTaskSupport,
        mut tracing_controller: __Cr_unique_ptr_TracingController_f7ec3,
    ) -> Self {
        let _tracing_controller = rt::guard(&raw mut tracing_controller);
        let mut this = Self {
            base: Platform::new(),
            v8_platform_: NewDefaultPlatform(
                thread_pool_size,
                idle_task_support,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new(&raw mut tracing_controller),
                priority_mode::kDontApply,
            ),
        };
        this.base.vptr = &raw const DefaultPlatform_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetPageAllocator(this: *mut Self) -> *mut PageAllocator {
        let this_1 = (*this).v8_platform_.op_arrow();
        ((**(this_1 as *const *const Platform_vtable)).GetPageAllocator)(this_1)
    }

    #[inline]
    pub unsafe fn MonotonicallyIncreasingTime(this: *mut Self) -> f64 {
        let this_1 = (*this).v8_platform_.op_arrow();
        ((**(this_1 as *const *const Platform_vtable)).MonotonicallyIncreasingTime)(this_1)
    }

    #[inline]
    pub unsafe fn GetForegroundTaskRunner(
        this: *mut Self,
        priority: TaskPriority,
    ) -> shared_ptr<TaskRunner, *mut TaskRunner> {
        // V8's default platform creates a new task runner when passed the
        // `v8::Isolate` pointer the first time. For non-default platforms this will
        // require getting the appropriate task runner.
        let this_1 = (*this).v8_platform_.op_arrow();
        ((**(this_1 as *const *const Platform_vtable)).GetForegroundTaskRunner)(
            this_1,
            *DefaultPlatform_kNoIsolate.p(),
            priority,
        )
    }

    #[inline]
    pub unsafe fn PostJob(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: __Cr_unique_ptr_JobTask_1a2db,
    ) -> unique_ptr_JobHandle {
        let _job_task = rt::guard(&raw mut job_task);
        crate::include::v8_platform::Platform::PostJob(
            (*this).v8_platform_.op_arrow(),
            priority,
            __Cr_unique_ptr_JobTask_1a2db::new(&raw mut job_task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1b412.p() }),
        )
    }

    #[inline]
    pub unsafe fn GetTracingController(this: *mut Self) -> *mut TracingController {
        let this_1 = (*this).v8_platform_.op_arrow();
        ((**(this_1 as *const *const Platform_vtable)).GetTracingController)(this_1)
    }

    #[inline]
    pub unsafe fn GetV8Platform(this: *const Self) -> *mut crate::include::v8_platform::Platform {
        (*this).v8_platform_.get()
    }
}

pub static DefaultPlatform_kNoIsolate: rt::Const<*mut Isolate> = rt::Const::new(std::ptr::null_mut::<Isolate>());
