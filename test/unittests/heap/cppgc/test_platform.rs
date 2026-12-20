// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/test-platform.cc, test/unittests/heap/cppgc/test-platform.h

use crate::include::v8_platform;
use crate::include::cppgc::default_platform::{DefaultPlatform, NO_ISOLATE};
use crate::include::cppgc::platform::Platform;
use crate::include::libplatform::libplatform::{IdleTaskSupport, MessageLoopBehavior};
use crate::include::v8_maybe::Destroy;
use crate::include::v8_platform::{JobHandle, JobTask, PageAllocator, TaskPriority, TaskRunner, TracingController};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use crate::lib::source_location::source_location;
use crate::src::libplatform::default_platform::{pump_message_loop, run_idle_tasks};
use crate::test_::shared::copies::lib::source_location::SOURCE_LOCATION_IMPL_VALUE;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPlatform {
    pub base: DefaultPlatform,
    pub disabled_background_tasks: usize,
}

impl TestPlatform {
    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) { ((**(this as *const *const TestPlatformVtable)).destroy)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DefaultPlatform::destroy(this as *mut DefaultPlatform); }
}

rt::forward!(TestPlatform as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::dyn_destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisableBackgroundTasksScope {
    pub platform: *mut TestPlatform,
}

impl rt::Destroy for DisableBackgroundTasksScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisableBackgroundTasksScope) { DisableBackgroundTasksScope::destroy(this) }
}

impl TestPlatform {
    #[inline]
    pub unsafe fn are_background_tasks_disabled(this: *const Self) -> bool { (*this).disabled_background_tasks > 0 }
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
    unsafe fn destroy(this: *mut TestPlatform) { TestPlatform::destroy(this) }
}

pub static TEST_PLATFORM_VTABLE: rt::Const<(rt::VTable<TestPlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestPlatformVtable {
        destroy: TestPlatform::destroy,
        delete: |p0| unsafe {
            TestPlatform::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_page_allocator: |p0| unsafe { DefaultPlatform::get_page_allocator(p0 as *mut DefaultPlatform) },
        monotonically_increasing_time: |p0| unsafe {
            DefaultPlatform::monotonically_increasing_time(p0 as *mut DefaultPlatform)
        },
        get_foreground_task_runner: |p0| unsafe { Platform::get_foreground_task_runner(p0 as *mut Platform) },
        get_foreground_task_runner_2: |p0, p1| unsafe {
            DefaultPlatform::get_foreground_task_runner(p0 as *mut DefaultPlatform, TaskPriority::from_raw(p1))
        },
        post_job: |p0, p1, p2| unsafe { TestPlatform::post_job(p0, TaskPriority::from_raw(p1), rt::same_bytes(p2)) },
        get_tracing_controller: |p0| unsafe { DefaultPlatform::get_tracing_controller(p0 as *mut DefaultPlatform) },
    },
},));

impl TestPlatform {
    pub unsafe fn construct(
        this: *mut Self,
        mut tracing_controller: unique_ptr<TracingController, default_delete<TracingController>>,
    ) {
        let _tracing_controller = rt::guard(&raw mut tracing_controller);
        *(this as *mut DefaultPlatform) = DefaultPlatform::new(
            0,
            IdleTaskSupport::Enabled,
            unique_ptr::<TracingController, default_delete<TracingController>>::new_move(&raw mut tracing_controller),
        );
        (*this).base.base.vptr = rt::table!(TEST_PLATFORM_VTABLE);
        (*this).disabled_background_tasks = 0;
    }

    pub unsafe fn post_job(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(&raw mut job_task);
        if Self::are_background_tasks_disabled(this) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        v8_platform::Platform::post_job(
            (*this).base.v8_platform.arrow(),
            priority,
            unique_ptr::<JobTask, default_delete<JobTask>>::new_move(&raw mut job_task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_VALUE.p() }),
        )
    }

    pub unsafe fn run_all_foreground_tasks(this: *mut Self) {
        while pump_message_loop((*this).base.v8_platform.get(), *NO_ISOLATE.p(), MessageLoopBehavior::DoNotWait) {}
        if TaskRunner::idle_tasks_enabled(
            rt::scoped(DefaultPlatform::get_foreground_task_runner(
                this as *mut DefaultPlatform,
                TaskPriority::UserBlocking,
            ))
            .0
            .arrow(),
        ) {
            run_idle_tasks((*this).base.v8_platform.get(), *NO_ISOLATE.p(), f64::MAX);
        }
    }
}

impl DisableBackgroundTasksScope {
    pub unsafe fn construct(this: *mut Self, platform: *mut TestPlatform) {
        (*this).platform = platform;
        (*(*this).platform).disabled_background_tasks = (*(*this).platform).disabled_background_tasks.wrapping_add(1);
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).platform).disabled_background_tasks = (*(*this).platform).disabled_background_tasks.wrapping_sub(1);
    }
}
