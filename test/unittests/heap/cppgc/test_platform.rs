// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/test-platform.cc, test/unittests/heap/cppgc/test-platform.h

use crate::include::cppgc::default_platform::{DefaultPlatform, DefaultPlatform_kNoIsolate};
use crate::include::libplatform::libplatform::{idle_task_support, message_loop_behavior};
use crate::include::v8_platform::{
    PageAllocator, Platform, TaskPriority, TaskRunner, TaskRunner_vtable, TracingController, task_priority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, __Cr_unique_ptr_TracingController_f7ec3, unique_ptr_JobHandle,
};
use crate::lib::source_location::source_location;
use crate::src::libplatform::default_platform::{PumpMessageLoop, RunIdleTasks};
use crate::test_::shared::copies::lib::source_location::source_location___impl_value;

impl TestPlatform {
    pub unsafe fn ctor(this: *mut Self, mut tracing_controller: __Cr_unique_ptr_TracingController_f7ec3) {
        let _tracing_controller = rt::guard(&raw mut tracing_controller);
        *(this as *mut DefaultPlatform) = DefaultPlatform::new(
            0,
            idle_task_support::kEnabled,
            __Cr_unique_ptr_TracingController_f7ec3::new(&raw mut tracing_controller),
        );
        (*this).base.base.vptr = &raw const TestPlatform_VTABLE.0.0.slots as *const rt::Table;
        (*this).disabled_background_tasks_ = 0;
    }

    pub unsafe fn PostJob(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: __Cr_unique_ptr_JobTask_1a2db,
    ) -> unique_ptr_JobHandle {
        let _job_task = rt::guard(&raw mut job_task);
        if Self::AreBackgroundTasksDisabled(this) {
            return unique_ptr_JobHandle::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        Platform::PostJob(
            (*this).base.v8_platform_.op_arrow(),
            priority,
            __Cr_unique_ptr_JobTask_1a2db::new(&raw mut job_task),
            SourceLocation::Current(source_location { __ptr_: source_location___impl_value.p() }),
        )
    }

    pub unsafe fn RunAllForegroundTasks(this: *mut Self) {
        while PumpMessageLoop(
            (*this).base.v8_platform_.get(),
            *DefaultPlatform_kNoIsolate.p(),
            message_loop_behavior::kDoNotWait,
        ) {}
        if {
            rt::temp!(t_2, shared_ptr<TaskRunner, *mut TaskRunner>);
            *t_2.p() =
                DefaultPlatform::GetForegroundTaskRunner(this as *mut DefaultPlatform, task_priority::kUserBlocking);
            let this_1 = (*t_2.live()).op_arrow();
            ((**(this_1 as *const *const TaskRunner_vtable)).IdleTasksEnabled)(this_1)
        } {
            RunIdleTasks((*this).base.v8_platform_.get(), *DefaultPlatform_kNoIsolate.p(), f64::MAX);
        }
    }
}

impl TestPlatform_DisableBackgroundTasksScope {
    pub unsafe fn ctor(this: *mut Self, platform: *mut TestPlatform) {
        (*this).platform_ = platform;
        (*(*this).platform_).disabled_background_tasks_ =
            (*(*this).platform_).disabled_background_tasks_.wrapping_add(1);
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).platform_).disabled_background_tasks_ =
            (*(*this).platform_).disabled_background_tasks_.wrapping_sub(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPlatform {
    pub base: DefaultPlatform,
    pub disabled_background_tasks_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPlatform_vtable {
    pub destroy: unsafe fn(*mut TestPlatform),
    pub delete: unsafe fn(*mut TestPlatform),
    pub GetPageAllocator: unsafe fn(*mut TestPlatform) -> *mut PageAllocator,
    pub MonotonicallyIncreasingTime: unsafe fn(*mut TestPlatform) -> f64,
    pub GetForegroundTaskRunner: unsafe fn(*mut TestPlatform) -> shared_ptr<TaskRunner, *mut TaskRunner>,
    pub GetForegroundTaskRunner_2:
        unsafe fn(*mut TestPlatform, TaskPriority) -> shared_ptr<TaskRunner, *mut TaskRunner>,
    pub PostJob: unsafe fn(*mut TestPlatform, TaskPriority, usize) -> unique_ptr_JobHandle,
    pub GetTracingController: unsafe fn(*mut TestPlatform) -> *mut TracingController,
}

impl rt::Destroy for TestPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestPlatform) { TestPlatform::dtor(this) }
}

pub static TestPlatform_VTABLE: rt::Const<(rt::VTable<TestPlatform_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestPlatform_vtable {
        destroy: TestPlatform::dtor,
        delete: |p0| unsafe {
            TestPlatform::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetPageAllocator: |p0| unsafe { DefaultPlatform::GetPageAllocator(p0 as *mut DefaultPlatform) },
        MonotonicallyIncreasingTime: |p0| unsafe {
            DefaultPlatform::MonotonicallyIncreasingTime(p0 as *mut DefaultPlatform)
        },
        GetForegroundTaskRunner: |p0| unsafe {
            crate::include::cppgc::platform::Platform::GetForegroundTaskRunner(
                p0 as *mut crate::include::cppgc::platform::Platform,
            )
        },
        GetForegroundTaskRunner_2: |p0, p1| unsafe {
            DefaultPlatform::GetForegroundTaskRunner(p0 as *mut DefaultPlatform, p1)
        },
        PostJob: |p0, p1, p2| unsafe { TestPlatform::PostJob(p0, p1, rt::same_bytes(p2)) },
        GetTracingController: |p0| unsafe { DefaultPlatform::GetTracingController(p0 as *mut DefaultPlatform) },
    },
},));

impl TestPlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DefaultPlatform::dtor(this as *mut DefaultPlatform); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPlatform_DisableBackgroundTasksScope {
    pub platform_: *mut TestPlatform,
}

impl rt::Destroy for TestPlatform_DisableBackgroundTasksScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestPlatform_DisableBackgroundTasksScope) {
        TestPlatform_DisableBackgroundTasksScope::dtor(this)
    }
}

impl TestPlatform {
    #[inline]
    pub unsafe fn AreBackgroundTasksDisabled(this: *const Self) -> bool { (*this).disabled_background_tasks_ > 0 }
}
