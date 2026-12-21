// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/test-platform.cc, test/unittests/heap/cppgc/test-platform.h

use std::ptr;
use crate::include::cppgc::default_platform::{DefaultPlatform, NO_ISOLATE};
use crate::include::cppgc::platform::Platform;
use crate::include::libplatform::libplatform::{IdleTaskSupport, MessageLoopBehavior};
use crate::include::v8_platform::{JobHandle, JobTask, PageAllocator, TaskPriority, TaskRunner, TracingController};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use crate::lib::source_location::source_location;
use crate::src::libplatform::default_platform::{pump_message_loop, run_idle_tasks};
use crate::test_::shared::copies::lib::source_location::SOURCE_LOCATION_IMPL_VALUE;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPlatform {
    pub base: DefaultPlatform,
    pub disabled_background_tasks: usize,
}

rt::derives!(TestPlatform, base: DefaultPlatform);

impl TestPlatform {
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<TestPlatformVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { DefaultPlatform::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisableBackgroundTasksScope {
    pub platform: Ptr<TestPlatform>,
}

impl rt::Destroy for DisableBackgroundTasksScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisableBackgroundTasksScope) { DisableBackgroundTasksScope::destroy(&*this) }
}

impl TestPlatform {
    #[inline]
    pub unsafe fn are_background_tasks_disabled(&self) -> bool { self.disabled_background_tasks > 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPlatformVtable {
    pub destroy: unsafe fn(*mut TestPlatform),
    pub delete: unsafe fn(*mut TestPlatform),
    pub get_page_allocator: unsafe fn(*mut TestPlatform) -> *mut PageAllocator,
    pub monotonically_increasing_time: unsafe fn(*mut TestPlatform) -> f64,
    pub get_foreground_task_runner: unsafe fn(*mut TestPlatform) -> shared_ptr<TaskRunner>,
    pub get_foreground_task_runner_2: unsafe fn(*mut TestPlatform, u8) -> shared_ptr<TaskRunner>,
    pub post_job: unsafe fn(*mut TestPlatform, u8, usize) -> unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub get_tracing_controller: unsafe fn(*mut TestPlatform) -> *mut TracingController,
}

impl rt::Destroy for TestPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestPlatform) { TestPlatform::destroy(&*this) }
}

pub static TEST_PLATFORM_VTABLE: rt::Const<(rt::VTable<TestPlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestPlatformVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_page_allocator: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut DefaultPlatform).get_page_allocator();
            p_.raw()
        },
        monotonically_increasing_time: |p0| unsafe {
            Ptr::new(p0 as *mut DefaultPlatform).monotonically_increasing_time()
        },
        get_foreground_task_runner: |p0| unsafe { Ptr::new(p0 as *mut Platform).get_foreground_task_runner() },
        get_foreground_task_runner_2: |p0, p1| unsafe {
            Ptr::new(p0 as *mut DefaultPlatform).get_foreground_task_runner(TaskPriority::from_raw(p1))
        },
        post_job: |p0, p1, p2| unsafe { (*p0).post_job(TaskPriority::from_raw(p1), rt::same_bytes(p2)) },
        get_tracing_controller: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut DefaultPlatform).get_tracing_controller();
            p_.raw()
        },
    },
},));

impl TestPlatform {
    pub unsafe fn construct(
        &self,
        mut tracing_controller: unique_ptr<TracingController, default_delete<TracingController>>,
    ) {
        let _tracing_controller = rt::guard(tracing_controller.p());
        *self.p().cast::<DefaultPlatform>().m() =
            DefaultPlatform::new(0, IdleTaskSupport::Enabled, unique_ptr::new_move(tracing_controller.p()));
        self.m().vptr = Ptr::new(rt::table!(TEST_PLATFORM_VTABLE));
        self.m().disabled_background_tasks = 0;
    }

    pub unsafe fn post_job(
        &self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(job_task.p());
        if self.are_background_tasks_disabled() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        self.v8_platform.post_job(
            priority,
            unique_ptr::new_move(job_task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_VALUE.p() }),
        )
    }

    pub unsafe fn run_all_foreground_tasks(&self) {
        while pump_message_loop(self.v8_platform.get(), *NO_ISOLATE.p(), MessageLoopBehavior::DoNotWait) {}
        if rt::scoped(self.get_foreground_task_runner(TaskPriority::UserBlocking)).0.idle_tasks_enabled() {
            run_idle_tasks(self.v8_platform.get(), *NO_ISOLATE.p(), f64::MAX);
        }
    }
}

impl DisableBackgroundTasksScope {
    pub unsafe fn construct(&self, platform: Ptr<TestPlatform>) {
        self.m().platform = platform;
        self.platform.m().disabled_background_tasks = self.platform.disabled_background_tasks.wrapping_add(1);
    }

    pub unsafe fn destroy(&self) {
        self.platform.m().disabled_background_tasks = self.platform.disabled_background_tasks.wrapping_sub(1);
    }
}
