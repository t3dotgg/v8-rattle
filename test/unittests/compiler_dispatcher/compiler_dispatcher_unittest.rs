// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc

use std::ptr;
use crate::include::v8_isolate;
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, IdleTask, JobHandle, JobTask, PageAllocator, Platform,
    ScopedBlockingCall, ScopedBoostablePriority, Task, TaskPriority, TaskRunner, ThreadIsolatedAllocator,
    TracingController,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::atomic::AtomicJobState;
use crate::lib::memory::{
    UniquePtrLazyCompileDispatcherTestAbortJobAlreadyStartedTest,
    UniquePtrLazyCompileDispatcherTestAbortJobNotStartedTest, UniquePtrLazyCompileDispatcherTestCompileAndFinalizeTest,
    UniquePtrLazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest,
    UniquePtrLazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest,
    UniquePtrLazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest,
    UniquePtrLazyCompileDispatcherTestConstructTest, UniquePtrLazyCompileDispatcherTestFinishNowExceptionTest,
    UniquePtrLazyCompileDispatcherTestFinishNowTest, UniquePtrLazyCompileDispatcherTestFinishNowWithWorkerTaskTest,
    UniquePtrLazyCompileDispatcherTestIdleTaskExceptionTest,
    UniquePtrLazyCompileDispatcherTestIdleTaskMultipleJobsTest,
    UniquePtrLazyCompileDispatcherTestIdleTaskNoIdleTimeTest,
    UniquePtrLazyCompileDispatcherTestIdleTaskSmallIdleTimeTest, UniquePtrLazyCompileDispatcherTestIsEnqueuedTest,
    allocator, default_delete, eq_unique_ptr, make_shared_with_arg, make_unique, shared_ptr, unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::src::base::atomic_utils::AtomicValueCastHelper;
use crate::src::base::logging::{check_not_null, check_null, unimplemented, unreachable, v8_fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::TimeConstants;
use crate::src::common::globals::js_parameter_count;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::{JobState, LazyCompileDispatcher};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagList, V8_FLAGS};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::init::v8::V8;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::test_::unittests::copies::lib::memory::make_unique_deferred_job_handle;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_107_VALUE, SOURCE_LOCATION_IMPL_321_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_bool;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_lazy_compile_dispatcher_test;
use crate::test_::unittests::test_helpers::{
    ScriptResource, create_shared_function_info, source_character_stream_for_shared,
};
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithNativeContext};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, assert_eq_2, assert_false,
    assert_false_2, assert_ne_4, assert_true, assert_true_2, expect_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestFlags {
    pub _empty: u8,
}

impl LazyCompileDispatcherTestFlags {
    #[inline]
    pub unsafe fn set_flags_for_test() {
        check_null!(*SAVE_FLAGS.p(), c"(save_flags_) == nullptr");
        let p = rt::operator_new(size_of::<SaveFlags>()).cast::<SaveFlags>();
        p.construct();
        *SAVE_FLAGS.p().m() = p;
        V8_FLAGS.lazy_compile_dispatcher.set(true);
        FlagList::enforce_flag_implications();
    }

    #[inline]
    pub unsafe fn restore_flags() {
        check_not_null!(*SAVE_FLAGS.p(), c"(save_flags_) != nullptr");
        let p = *SAVE_FLAGS.p();
        if !p.is_null() {
            p.destroy();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
        *SAVE_FLAGS.p().m() = Ptr::null();
    }
}

pub static SAVE_FLAGS: rt::Global<Ptr<SaveFlags>> = rt::Global::new(Ptr::null());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest {
    pub base: TestWithNativeContext,
}

rt::derives!(LazyCompileDispatcherTest, base: TestWithNativeContext);

impl LazyCompileDispatcherTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LAZY_COMPILE_DISPATCHER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }

    #[inline]
    pub unsafe fn set_up_test_suite() { LazyCompileDispatcherTestFlags::set_flags_for_test(); }

    #[inline]
    pub unsafe fn tear_down_test_suite() { LazyCompileDispatcherTestFlags::restore_flags(); }

    #[inline]
    pub unsafe fn enqueue_unoptimized_compile_job(
        dispatcher: Ptr<LazyCompileDispatcher>,
        isolate: Ptr<Isolate>,
        shared: Handle_2<SharedFunctionInfo>,
    ) {
        if dispatcher.is_enqueued(DirectHandle::from_handle(shared)) {
            return;
        }
        dispatcher.enqueue(
            isolate.main_thread_local_isolate(),
            shared,
            source_character_stream_for_shared(isolate, DirectHandle::from_handle(shared)),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestVtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTest),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTest),
    pub set_up: unsafe fn(*mut LazyCompileDispatcherTest),
    pub tear_down: unsafe fn(*mut LazyCompileDispatcherTest),
    pub test_body: unsafe fn(*mut LazyCompileDispatcherTest),
    pub setup: unsafe fn(*mut LazyCompileDispatcherTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LAZY_COMPILE_DISPATCHER_TEST_VTABLE: rt::Const<(rt::VTable<LazyCompileDispatcherTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LazyCompileDispatcherTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredPostJob {
    pub job_task: unique_ptr<JobTask, default_delete<JobTask>>,
    pub priority: TaskPriority,
    /// Non-owning pointer to the handle returned by post_job. The handle holds
    /// a pointer to this instance, and registers/deregisters itself on
    /// constuction/destruction.
    pub deferred_handle: Ptr<DeferredJobHandle>,
    pub real_handle: unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub was_cancelled: bool,
    pub do_post: bool,
}

impl DeferredPostJob {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            job_task: unique_ptr::new(),
            priority: TaskPriority::BestEffort,
            deferred_handle: Ptr::null(),
            real_handle: unique_ptr::from_ptrrtcvoid(Ptr::null()),
            was_cancelled: false,
            do_post: false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredJobHandle {
    pub base: JobHandle,
    pub owner: Ptr<DeferredPostJob>,
}

rt::derives!(DeferredJobHandle, base: JobHandle);

impl DeferredJobHandle {
    #[inline]
    pub unsafe fn construct(&self, owner: Ptr<DeferredPostJob>) {
        *self.p().cast::<JobHandle>().m() = JobHandle::new();
        self.m().vptr = Ptr::new(rt::table!(DEFERRED_JOB_HANDLE_VTABLE));
        self.m().owner = owner;
        owner.m().deferred_handle = self.p();
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DeferredJobHandleVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.owner.is_null() {
            self.owner.m().deferred_handle = Ptr::null();
        }
        JobHandle::destroy(self);
    }

    #[inline]
    pub unsafe fn notify_concurrency_increase(&self) {
        // DCHECK(!was_cancelled());
        if !self.real_handle().is_null() {
            self.real_handle().notify_concurrency_increase();
        }
        self.owner.notify_concurrency_increase();
    }

    #[inline]
    pub unsafe fn cancel(&self) {
        self.set_cancelled();
        if !self.real_handle().is_null() {
            self.real_handle().cancel();
        }
    }

    #[inline]
    pub unsafe fn join(&self) { unreachable!() }

    #[inline]
    pub unsafe fn cancel_and_detach(&self) { unreachable!() }

    #[inline]
    pub unsafe fn is_active(&self) -> bool { !self.real_handle().is_null() && self.real_handle().is_active() }

    #[inline]
    pub unsafe fn is_valid(&self) -> bool { self.owner.handle_is_valid() }

    #[inline]
    pub unsafe fn clear_owner(&self) { self.m().owner = Ptr::null(); }

    #[inline]
    pub unsafe fn real_handle(&self) -> Ptr<JobHandle> { self.owner.real_handle.get() }

    #[inline]
    pub unsafe fn set_cancelled(&self) {
        // DCHECK(!was_cancelled());
        self.owner.m().was_cancelled = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredJobHandleVtable {
    pub destroy: unsafe fn(*mut DeferredJobHandle),
    pub delete: unsafe fn(*mut DeferredJobHandle),
    pub notify_concurrency_increase: unsafe fn(*mut DeferredJobHandle),
    pub join: unsafe fn(*mut DeferredJobHandle),
    pub cancel: unsafe fn(*mut DeferredJobHandle),
    pub cancel_and_detach: unsafe fn(*mut DeferredJobHandle),
    pub is_active: unsafe fn(*mut DeferredJobHandle) -> bool,
    pub is_valid: unsafe fn(*mut DeferredJobHandle) -> bool,
    pub update_priority_enabled: unsafe fn(*const DeferredJobHandle) -> bool,
    pub update_priority: unsafe fn(*mut DeferredJobHandle, u8),
}

pub static DEFERRED_JOB_HANDLE_VTABLE: rt::Const<(rt::VTable<DeferredJobHandleVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeferredJobHandleVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            notify_concurrency_increase: |p0| unsafe { (*p0).notify_concurrency_increase() },
            join: |p0| unsafe { (*p0).join() },
            cancel: |p0| unsafe { (*p0).cancel() },
            cancel_and_detach: |p0| unsafe { (*p0).cancel_and_detach() },
            is_active: |p0| unsafe { (*p0).is_active() },
            is_valid: |p0| unsafe { (*p0).is_valid() },
            update_priority_enabled: |p0| unsafe { Ptr::new(p0 as *mut JobHandle).update_priority_enabled() },
            update_priority: |p0, p1| unsafe {
                Ptr::new(p0 as *mut JobHandle).update_priority(TaskPriority::from_raw(p1))
            },
        },
    },));

impl DeferredPostJob {
    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.deferred_handle.is_null() {
            self.deferred_handle.clear_owner();
        }
        self.real_handle.destroy::<(), (), (), ()>();
        self.job_task.destroy::<(), (), (), ()>();
    }

    #[inline]
    pub unsafe fn create_job(
        &self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(job_task.p());
        // DCHECK_NULL(job_task);
        self.job_task.assign_move::<(), (), ()>(job_task.p());
        self.m().priority = priority;
        unique_ptr::<JobHandle, default_delete<JobHandle>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_deferred_job_handle(self.p())).0,
        ))
    }

    #[inline]
    pub unsafe fn notify_concurrency_increase(&self) { self.m().do_post = true; }

    #[inline]
    pub unsafe fn is_pending(&self) -> bool { !eq_unique_ptr(self.job_task, Ptr::null()) }

    #[inline]
    pub unsafe fn do_real_post_job(&self, platform: Ptr<Platform>) {
        if self.do_post {
            self.real_handle.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(platform.post_job(
                    self.priority,
                    unique_ptr::new_move(self.job_task.p()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_321_VALUE.p() }),
                ))
                .0,
            ));
        } else {
            self.real_handle.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(platform.create_job(
                    self.priority,
                    unique_ptr::new_move(self.job_task.p()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_107_VALUE.p() }),
                ))
                .0,
            ));
        }
        if self.was_cancelled {
            self.real_handle.cancel();
        }
    }

    #[inline]
    pub unsafe fn block_until_complete(&self) {
        // Join the handle pointed to by the deferred handle. This invalidates that
        // handle, but LazyCompileDispatcher still wants to be able to cancel the
        // job it posted, so clear the deferred handle to go back to relying on
        // was_cancelled for validity.
        self.real_handle.join();
        self.real_handle.assign_ptrrtcvoid(Ptr::null());
    }

    #[inline]
    pub unsafe fn handle_is_valid(&self) -> bool {
        !self.was_cancelled && self.real_handle.to_bool() && self.real_handle.is_valid()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform {
    pub base: Platform,
    pub time: f64,
    pub time_step: f64,
    /// The posted JobTask.
    pub deferred_post_job: DeferredPostJob,
    /// The posted idle task.
    pub idle_task: unique_ptr<IdleTask, default_delete<IdleTask>>,
    /// Protects idle_task.
    pub idle_task_mutex: Mutex,
    pub tracing_controller: Ptr<TracingController>,
}

rt::derives!(MockPlatform, base: Platform);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockForegroundTaskRunner {
    pub base: TaskRunner,
    pub platform: Ptr<MockPlatform>,
}

rt::derives!(MockForegroundTaskRunner, base: TaskRunner);

impl MockForegroundTaskRunner {
    #[inline]
    pub unsafe fn new(platform: Ptr<MockPlatform>) -> Self {
        let mut this = Self { base: TaskRunner::new(), platform };
        this.vptr = Ptr::new(rt::table!(MOCK_FOREGROUND_TASK_RUNNER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn post_task_impl(&self, mut p1: unique_ptr<Task, default_delete<Task>>, p2: Ptr<SourceLocation>) {
        let _unnamed = rt::guard(p1.p());
        unreachable!()
    }

    #[inline]
    pub unsafe fn post_non_nestable_task_impl(
        &self,
        mut p1: unique_ptr<Task, default_delete<Task>>,
        p2: Ptr<SourceLocation>,
    ) {
        let _unnamed = rt::guard(p1.p());
        unreachable!()
    }

    #[inline]
    pub unsafe fn post_delayed_task_impl(
        &self,
        mut p1: unique_ptr<Task, default_delete<Task>>,
        p2: f64,
        p3: Ptr<SourceLocation>,
    ) {
        let _unnamed = rt::guard(p1.p());
        unreachable!()
    }

    #[inline]
    pub unsafe fn post_idle_task_impl(
        &self,
        mut task: unique_ptr<IdleTask, default_delete<IdleTask>>,
        p2: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        rt::dcheck!(self.idle_tasks_enabled());
        let _lock = rt::scoped(MutexGuard::new(self.platform.idle_task_mutex.p()));
        assert_true!(
            eq_unique_ptr(self.platform.idle_task, Ptr::null()),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform_->idle_task_ == nullptr",
            309
        );
        self.platform.idle_task.assign_move::<(), (), ()>(task.p());
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(&self) -> bool { true }

    #[inline]
    pub unsafe fn non_nestable_tasks_enabled(&self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockForegroundTaskRunnerVtable {
    pub idle_tasks_enabled: unsafe fn(*mut MockForegroundTaskRunner) -> bool,
    pub non_nestable_tasks_enabled: unsafe fn(*const MockForegroundTaskRunner) -> bool,
    pub non_nestable_delayed_tasks_enabled: unsafe fn(*const MockForegroundTaskRunner) -> bool,
    pub destroy: unsafe fn(*mut MockForegroundTaskRunner),
    pub delete: unsafe fn(*mut MockForegroundTaskRunner),
    pub post_task_impl: unsafe fn(*mut MockForegroundTaskRunner, usize, *const SourceLocation),
    pub post_non_nestable_task_impl: unsafe fn(*mut MockForegroundTaskRunner, usize, *const SourceLocation),
    pub post_delayed_task_impl: unsafe fn(*mut MockForegroundTaskRunner, usize, f64, *const SourceLocation),
    pub post_non_nestable_delayed_task_impl:
        unsafe fn(*mut MockForegroundTaskRunner, usize, f64, *const SourceLocation),
    pub post_idle_task_impl: unsafe fn(*mut MockForegroundTaskRunner, usize, *const SourceLocation),
}

impl MockPlatform {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<Platform>().m() = Platform::new();
        self.m().vptr = Ptr::new(rt::table!(MOCK_PLATFORM_VTABLE));
        self.m().time = 0.0;
        self.m().time_step = 0.0;
        self.m().deferred_post_job = DeferredPostJob::new();
        self.m().idle_task = unique_ptr::<IdleTask, default_delete<IdleTask>>::from_ptrrtcvoid(Ptr::null());
        self.idle_task_mutex.construct();
        self.m().tracing_controller = V8::get_current_platform().get_tracing_controller();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MOCK_PLATFORM_VTABLE));
        {
            expect_false!(
                self.deferred_post_job.handle_is_valid(),
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
                c"deferred_post_job_.HandleIsValid()",
                199
            );
            let _lock = rt::scoped(MutexGuard::new(self.idle_task_mutex.p()));
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<unique_ptr<IdleTask, default_delete<IdleTask>>, Ptr<rt::c_void>, ()>(c"idle_task_".p(), c"nullptr".p(), self.idle_task.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(),
                        201,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        self.idle_task_mutex.destroy();
        self.idle_task.destroy::<(), (), (), ()>();
        self.deferred_post_job.destroy();
        Platform::destroy(self);
    }

    #[inline]
    pub unsafe fn get_page_allocator(&self) -> Ptr<PageAllocator> { unimplemented!() }

    #[inline]
    pub unsafe fn number_of_worker_threads(&self) -> i32 { 1 }

    #[inline]
    pub unsafe fn get_foreground_task_runner(
        &self,
        isolate: Ptr<v8_isolate::Isolate>,
        priority: TaskPriority,
    ) -> shared_ptr<TaskRunner> {
        shared_ptr::from_shared_ptr(Ptr::to(
            &mut rt::scoped(make_shared_with_arg::<MockForegroundTaskRunner, _, _>(self.p())).0,
        ))
    }

    #[inline]
    pub unsafe fn post_task_on_worker_thread_impl(
        &self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        unreachable!()
    }

    #[inline]
    pub unsafe fn post_delayed_task_on_worker_thread_impl(
        &self,
        priority: TaskPriority,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        unreachable!()
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(&self, isolate: Ptr<v8_isolate::Isolate>) -> bool { true }

    #[inline]
    pub unsafe fn create_job_impl(
        &self,
        priority: TaskPriority,
        mut job_task: unique_ptr<JobTask, default_delete<JobTask>>,
        location: Ptr<SourceLocation>,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>> {
        let _job_task = rt::guard(job_task.p());
        self.deferred_post_job.create_job(priority, unique_ptr::new_move(job_task.p()))
    }

    #[inline]
    pub unsafe fn monotonically_increasing_time(&self) -> f64 {
        self.m().time += self.time_step;
        self.time
    }

    #[inline]
    pub unsafe fn current_clock_time_millis(&self) -> f64 { self.time * TimeConstants::MILLISECONDS_PER_SECOND as f64 }

    #[inline]
    pub unsafe fn get_tracing_controller(&self) -> Ptr<TracingController> { self.tracing_controller }

    #[inline]
    pub unsafe fn run_idle_task(&self, deadline_in_seconds: f64, time_step: f64) {
        self.m().time_step = time_step;
        rt::scoped!(unique_ptr<IdleTask, default_delete<IdleTask>>, task = unique_ptr::<IdleTask, default_delete<IdleTask>>::new());
        {
            let _lock = rt::scoped(MutexGuard::new(self.idle_task_mutex.p()));
            task.swap(self.idle_task.p());
        }
        task.run(deadline_in_seconds);
    }

    #[inline]
    pub unsafe fn idle_task_pending(&self) -> bool {
        let _lock = rt::scoped(MutexGuard::new(self.idle_task_mutex.p()));
        !eq_unique_ptr(self.idle_task, Ptr::null())
    }

    #[inline]
    pub unsafe fn job_task_pending(&self) -> bool { self.deferred_post_job.is_pending() }

    #[inline]
    pub unsafe fn run_job_tasks_and_block(&self, platform: Ptr<Platform>) {
        self.deferred_post_job.do_real_post_job(platform);
        self.deferred_post_job.block_until_complete();
    }

    #[inline]
    pub unsafe fn run_job_tasks(&self, platform: Ptr<Platform>) { self.deferred_post_job.do_real_post_job(platform); }

    #[inline]
    pub unsafe fn block_until_complete(&self) { self.deferred_post_job.block_until_complete(); }

    #[inline]
    pub unsafe fn clear_idle_task(&self) {
        let _lock = rt::scoped(MutexGuard::new(self.idle_task_mutex.p()));
        rt::check!(!eq_unique_ptr(self.idle_task, Ptr::null()), v8_fatal, c"(idle_task_) != nullptr");
        self.idle_task.reset::<(), (), (), ()>(Ptr::null());
    }
}

impl MockForegroundTaskRunner {
    #[inline]
    pub unsafe fn destroy(&self) { TaskRunner::destroy(self); }
}

pub static MOCK_FOREGROUND_TASK_RUNNER_VTABLE: rt::Const<(rt::VTable<MockForegroundTaskRunnerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MockForegroundTaskRunnerVtable {
            idle_tasks_enabled: |p0| unsafe { (*p0).idle_tasks_enabled() },
            non_nestable_tasks_enabled: |p0| unsafe { (*p0).non_nestable_tasks_enabled() },
            non_nestable_delayed_tasks_enabled: |p0| unsafe {
                Ptr::new(p0 as *mut TaskRunner).non_nestable_delayed_tasks_enabled()
            },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            post_task_impl: |p0, p1, p2| unsafe { (*p0).post_task_impl(rt::same_bytes(p1), Ptr::new(p2)) },
            post_non_nestable_task_impl: |p0, p1, p2| unsafe {
                (*p0).post_non_nestable_task_impl(rt::same_bytes(p1), Ptr::new(p2))
            },
            post_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                (*p0).post_delayed_task_impl(rt::same_bytes(p1), p2, Ptr::new(p3))
            },
            post_non_nestable_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut TaskRunner).post_non_nestable_delayed_task_impl(
                    rt::same_bytes(p1),
                    p2,
                    Ptr::new(p3),
                )
            },
            post_idle_task_impl: |p0, p1, p2| unsafe { (*p0).post_idle_task_impl(rt::same_bytes(p1), Ptr::new(p2)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatformVtable {
    pub destroy: unsafe fn(*mut MockPlatform),
    pub delete: unsafe fn(*mut MockPlatform),
    pub get_page_allocator: unsafe fn(*mut MockPlatform) -> *mut PageAllocator,
    pub get_thread_isolated_allocator: unsafe fn(*mut MockPlatform) -> *mut ThreadIsolatedAllocator,
    pub get_zero_segment_size: unsafe fn(*mut MockPlatform) -> usize,
    pub on_critical_memory_pressure: unsafe fn(*mut MockPlatform),
    pub number_of_worker_threads: unsafe fn(*mut MockPlatform) -> i32,
    pub get_foreground_task_runner:
        unsafe fn(*mut MockPlatform, *mut v8_isolate::Isolate, u8) -> shared_ptr<TaskRunner>,
    pub idle_tasks_enabled: unsafe fn(*mut MockPlatform, *mut v8_isolate::Isolate) -> bool,
    pub create_boostable_priority_scope:
        unsafe fn(*mut MockPlatform) -> unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>,
    pub create_blocking_scope:
        unsafe fn(*mut MockPlatform, i32) -> unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>>,
    pub monotonically_increasing_time: unsafe fn(*mut MockPlatform) -> f64,
    pub current_clock_time_milliseconds: unsafe fn(*mut MockPlatform) -> isize,
    pub current_clock_time_millis: unsafe fn(*mut MockPlatform) -> f64,
    pub current_clock_time_milliseconds_high_resolution: unsafe fn(*mut MockPlatform) -> f64,
    pub get_stack_trace_printer: unsafe fn(*mut MockPlatform) -> Option<unsafe fn()>,
    pub get_tracing_controller: unsafe fn(*mut MockPlatform) -> *mut TracingController,
    pub dump_without_crashing: unsafe fn(*mut MockPlatform),
    pub get_high_allocation_throughput_observer: unsafe fn(*mut MockPlatform) -> *mut HighAllocationThroughputObserver,
    pub create_job_impl: unsafe fn(
        *mut MockPlatform,
        u8,
        usize,
        *const SourceLocation,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub post_task_on_worker_thread_impl: unsafe fn(*mut MockPlatform, u8, usize, *const SourceLocation),
    pub post_delayed_task_on_worker_thread_impl: unsafe fn(*mut MockPlatform, u8, usize, f64, *const SourceLocation),
}

impl rt::Destroy for MockPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockPlatform) { MockPlatform::destroy(&*this) }
}

pub static MOCK_PLATFORM_VTABLE: rt::Const<(rt::VTable<MockPlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MockPlatformVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_page_allocator: |p0| unsafe {
            let p_ = (*p0).get_page_allocator();
            p_.raw()
        },
        get_thread_isolated_allocator: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Platform).get_thread_isolated_allocator();
            p_.raw()
        },
        get_zero_segment_size: |p0| unsafe { Ptr::new(p0 as *mut Platform).get_zero_segment_size() },
        on_critical_memory_pressure: |p0| unsafe { Ptr::new(p0 as *mut Platform).on_critical_memory_pressure() },
        number_of_worker_threads: |p0| unsafe { (*p0).number_of_worker_threads() },
        get_foreground_task_runner: |p0, p1, p2| unsafe {
            (*p0).get_foreground_task_runner(Ptr::new(p1), TaskPriority::from_raw(p2))
        },
        idle_tasks_enabled: |p0, p1| unsafe { (*p0).idle_tasks_enabled(Ptr::new(p1)) },
        create_boostable_priority_scope: |p0| unsafe {
            Ptr::new(p0 as *mut Platform).create_boostable_priority_scope()
        },
        create_blocking_scope: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Platform).create_blocking_scope(BlockingType::from_raw(p1))
        },
        monotonically_increasing_time: |p0| unsafe { (*p0).monotonically_increasing_time() },
        current_clock_time_milliseconds: |p0| unsafe {
            Ptr::new(p0 as *mut Platform).current_clock_time_milliseconds()
        },
        current_clock_time_millis: |p0| unsafe { (*p0).current_clock_time_millis() },
        current_clock_time_milliseconds_high_resolution: |p0| unsafe {
            Ptr::new(p0 as *mut Platform).current_clock_time_milliseconds_high_resolution()
        },
        get_stack_trace_printer: |p0| unsafe { Ptr::new(p0 as *mut Platform).get_stack_trace_printer() },
        get_tracing_controller: |p0| unsafe {
            let p_ = (*p0).get_tracing_controller();
            p_.raw()
        },
        dump_without_crashing: |p0| unsafe { Ptr::new(p0 as *mut Platform).dump_without_crashing() },
        get_high_allocation_throughput_observer: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Platform).get_high_allocation_throughput_observer();
            p_.raw()
        },
        create_job_impl: |p0, p1, p2, p3| unsafe {
            (*p0).create_job_impl(TaskPriority::from_raw(p1), rt::same_bytes(p2), Ptr::new(p3))
        },
        post_task_on_worker_thread_impl: |p0, p1, p2, p3| unsafe {
            (*p0).post_task_on_worker_thread_impl(TaskPriority::from_raw(p1), rt::same_bytes(p2), Ptr::new(p3))
        },
        post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| unsafe {
            (*p0).post_delayed_task_on_worker_thread_impl(
                TaskPriority::from_raw(p1),
                rt::same_bytes(p2),
                p3,
                Ptr::new(p4),
            )
        },
    },
},));

rt::forward!(MockForegroundTaskRunner as NewWithZone<Ptr<MockPlatform>, false, (), (), (), false>: new(platform: Ptr<MockPlatform>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestConstructTest {
    pub base: LazyCompileDispatcherTest,
}

rt::derives!(LazyCompileDispatcherTestConstructTest, base: LazyCompileDispatcherTest);

impl LazyCompileDispatcherTestConstructTest {
    pub unsafe fn test_body(&self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(
            dispatcher = LazyCompileDispatcher::construct(
                TestWithIsolate::i_isolate(self),
                platform.cast(),
                V8_FLAGS.stack_size.to_value() as usize
            )
        );
        dispatcher.abort_all();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LazyCompileDispatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"Construct".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 338)).0), get_type_id_lazy_compile_dispatcher_test(), SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 338), SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 338), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLazyCompileDispatcherTestConstructTest>(TestFactoryImpl::<LazyCompileDispatcherTestConstructTest>::new_lazy_compile_dispatcher_test_construct_test())).0).release().cast())
    };
}

impl LazyCompileDispatcherTestConstructTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LazyCompileDispatcherTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LAZY_COMPILE_DISPATCHER_TEST_CONSTRUCT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LazyCompileDispatcherTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestConstructTestVtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTestConstructTest),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTestConstructTest),
    pub set_up: unsafe fn(*mut LazyCompileDispatcherTestConstructTest),
    pub tear_down: unsafe fn(*mut LazyCompileDispatcherTestConstructTest),
    pub test_body: unsafe fn(*mut LazyCompileDispatcherTestConstructTest),
    pub setup: unsafe fn(*mut LazyCompileDispatcherTestConstructTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LAZY_COMPILE_DISPATCHER_TEST_CONSTRUCT_TEST_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTestConstructTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LazyCompileDispatcherTestConstructTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestIsEnqueuedTest {
    pub base: LazyCompileDispatcherTest,
}

rt::derives!(LazyCompileDispatcherTestIsEnqueuedTest, base: LazyCompileDispatcherTest);

impl LazyCompileDispatcherTestIsEnqueuedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(
            dispatcher = LazyCompileDispatcher::construct(
                TestWithIsolate::i_isolate(self),
                platform.cast(),
                V8_FLAGS.stack_size.to_value() as usize
            )
        );
        let shared = create_shared_function_info(TestWithIsolate::i_isolate(self), Ptr::null());
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            350
        );
        assert_false!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.IsEnqueued(shared)",
            351
        );
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(
            dispatcher,
            TestWithIsolate::i_isolate(self),
            shared,
        );
        assert_true!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.IsEnqueued(shared)",
            355
        );
        dispatcher.abort_all();
        assert_false!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.IsEnqueued(shared)",
            358
        );
        assert_false!(
            platform.idle_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.IdleTaskPending()",
            360
        );
        assert_true_2!(
            platform.job_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.JobTaskPending()",
            361
        );
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_IS_ENQUEUED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_is_enqueued_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_IS_ENQUEUED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LazyCompileDispatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"IsEnqueued".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 344)).0), get_type_id_lazy_compile_dispatcher_test(), SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 344), SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 344), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLazyCompileDispatcherTestIsEnqueuedTest>(TestFactoryImpl::<LazyCompileDispatcherTestIsEnqueuedTest>::new_lazy_compile_dispatcher_test_is_enqueued_test())).0).release().cast())
    };
}

impl LazyCompileDispatcherTestIsEnqueuedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LazyCompileDispatcherTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LAZY_COMPILE_DISPATCHER_TEST_IS_ENQUEUED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LazyCompileDispatcherTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestIsEnqueuedTestVtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTestIsEnqueuedTest),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTestIsEnqueuedTest),
    pub set_up: unsafe fn(*mut LazyCompileDispatcherTestIsEnqueuedTest),
    pub tear_down: unsafe fn(*mut LazyCompileDispatcherTestIsEnqueuedTest),
    pub test_body: unsafe fn(*mut LazyCompileDispatcherTestIsEnqueuedTest),
    pub setup: unsafe fn(*mut LazyCompileDispatcherTestIsEnqueuedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LAZY_COMPILE_DISPATCHER_TEST_IS_ENQUEUED_TEST_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTestIsEnqueuedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LazyCompileDispatcherTestIsEnqueuedTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestFinishNowTest {
    pub base: LazyCompileDispatcherTest,
}

rt::derives!(LazyCompileDispatcherTestFinishNowTest, base: LazyCompileDispatcherTest);

impl LazyCompileDispatcherTestFinishNowTest {
    pub unsafe fn test_body(&self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(
            dispatcher = LazyCompileDispatcher::construct(
                TestWithIsolate::i_isolate(self),
                platform.cast(),
                V8_FLAGS.stack_size.to_value() as usize
            )
        );
        let shared = create_shared_function_info(TestWithIsolate::i_isolate(self), Ptr::null());
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            370
        );
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(
            dispatcher,
            TestWithIsolate::i_isolate(self),
            shared,
        );
        assert_true!(
            dispatcher.finish_now(DirectHandle::from_handle(shared)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.FinishNow(shared)",
            374
        );
        // Finishing removes the SFI from the queue.
        assert_false!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.IsEnqueued(shared)",
            376
        );
        assert_true!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            377
        );
        assert_false!(
            platform.idle_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.IdleTaskPending()",
            379
        );
        dispatcher.abort_all();
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_FINISH_NOW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_finish_now_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_FINISH_NOW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LazyCompileDispatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"FinishNow".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 364)).0), get_type_id_lazy_compile_dispatcher_test(), SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 364), SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 364), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLazyCompileDispatcherTestFinishNowTest>(TestFactoryImpl::<LazyCompileDispatcherTestFinishNowTest>::new_lazy_compile_dispatcher_test_finish_now_test())).0).release().cast())
    };
}

impl LazyCompileDispatcherTestFinishNowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LazyCompileDispatcherTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LAZY_COMPILE_DISPATCHER_TEST_FINISH_NOW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LazyCompileDispatcherTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestFinishNowTestVtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTestFinishNowTest),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTestFinishNowTest),
    pub set_up: unsafe fn(*mut LazyCompileDispatcherTestFinishNowTest),
    pub tear_down: unsafe fn(*mut LazyCompileDispatcherTestFinishNowTest),
    pub test_body: unsafe fn(*mut LazyCompileDispatcherTestFinishNowTest),
    pub setup: unsafe fn(*mut LazyCompileDispatcherTestFinishNowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LAZY_COMPILE_DISPATCHER_TEST_FINISH_NOW_TEST_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTestFinishNowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LazyCompileDispatcherTestFinishNowTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestCompileAndFinalizeTest {
    pub base: LazyCompileDispatcherTest,
}

rt::derives!(LazyCompileDispatcherTestCompileAndFinalizeTest, base: LazyCompileDispatcherTest);

impl LazyCompileDispatcherTestCompileAndFinalizeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(
            dispatcher = LazyCompileDispatcher::construct(
                TestWithIsolate::i_isolate(self),
                platform.cast(),
                V8_FLAGS.stack_size.to_value() as usize
            )
        );
        let shared = create_shared_function_info(TestWithIsolate::i_isolate(self), Ptr::null());
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            389
        );
        assert_false!(
            platform.idle_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.IdleTaskPending()",
            390
        );
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(
            dispatcher,
            TestWithIsolate::i_isolate(self),
            shared,
        );
        assert_true!(
            platform.job_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.JobTaskPending()",
            393
        );
        // Run compile steps.
        platform.run_job_tasks_and_block(V8::get_current_platform());
        // Since we haven't yet finalized the job, it should be enqueued for
        // finalization and waiting for an idle task.
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            400
        );
        assert_true!(
            platform.idle_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.IdleTaskPending()",
            401
        );
        platform.run_idle_task(1000.0, 0.0);
        assert_false!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.IsEnqueued(shared)",
            404
        );
        assert_true!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            405
        );
        assert_false!(
            platform.job_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.JobTaskPending()",
            406
        );
        assert_false!(
            platform.idle_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.IdleTaskPending()",
            407
        );
        dispatcher.abort_all();
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_COMPILE_AND_FINALIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_compile_and_finalize_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_COMPILE_AND_FINALIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LazyCompileDispatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileAndFinalize".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 383)).0), get_type_id_lazy_compile_dispatcher_test(), SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 383), SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 383), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLazyCompileDispatcherTestCompileAndFinalizeTest>(TestFactoryImpl::<LazyCompileDispatcherTestCompileAndFinalizeTest>::new_lazy_compile_dispatcher_test_compile_and_finalize_test())).0).release().cast())
    };
}

impl LazyCompileDispatcherTestCompileAndFinalizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LazyCompileDispatcherTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LAZY_COMPILE_DISPATCHER_TEST_COMPILE_AND_FINALIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LazyCompileDispatcherTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestCompileAndFinalizeTestVtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTestCompileAndFinalizeTest),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTestCompileAndFinalizeTest),
    pub set_up: unsafe fn(*mut LazyCompileDispatcherTestCompileAndFinalizeTest),
    pub tear_down: unsafe fn(*mut LazyCompileDispatcherTestCompileAndFinalizeTest),
    pub test_body: unsafe fn(*mut LazyCompileDispatcherTestCompileAndFinalizeTest),
    pub setup: unsafe fn(*mut LazyCompileDispatcherTestCompileAndFinalizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LAZY_COMPILE_DISPATCHER_TEST_COMPILE_AND_FINALIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTestCompileAndFinalizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LazyCompileDispatcherTestCompileAndFinalizeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestIdleTaskNoIdleTimeTest {
    pub base: LazyCompileDispatcherTest,
}

rt::derives!(LazyCompileDispatcherTestIdleTaskNoIdleTimeTest, base: LazyCompileDispatcherTest);

impl LazyCompileDispatcherTestIdleTaskNoIdleTimeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(
            dispatcher = LazyCompileDispatcher::construct(
                TestWithIsolate::i_isolate(self),
                platform.cast(),
                V8_FLAGS.stack_size.to_value() as usize
            )
        );
        let shared = create_shared_function_info(TestWithIsolate::i_isolate(self), Ptr::null());
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            417
        );
        assert_false!(
            platform.idle_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.IdleTaskPending()",
            418
        );
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(
            dispatcher,
            TestWithIsolate::i_isolate(self),
            shared,
        );
        assert_eq!(
            Ptr::to(&mut dispatcher.pending_background_jobs.size()),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"dispatcher.pending_background_jobs_.size()",
            c"1u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            423
        );
        assert_eq!(
            Ptr::to(&mut dispatcher.finalizable_jobs.size()),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"dispatcher.finalizable_jobs_.size()",
            c"0u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            424
        );
        // Run compile steps.
        platform.run_job_tasks_and_block(V8::get_current_platform());
        assert_eq!(
            Ptr::to(&mut dispatcher.pending_background_jobs.size()),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"dispatcher.pending_background_jobs_.size()",
            c"0u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            431
        );
        assert_eq!(
            Ptr::to(&mut dispatcher.finalizable_jobs.size()),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"dispatcher.finalizable_jobs_.size()",
            c"1u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            432
        );
        assert_eq!(
            dispatcher
                .get_job_for(
                    DirectHandle::from_handle(shared),
                    Ptr::to(&mut rt::scoped(MutexGuard::new(dispatcher.mutex.p())).0)
                )
                .state
                .p(),
            Ptr::to(&mut JobState::ReadyToFinalize),
            AtomicJobState,
            JobState,
            c"dispatcher.GetJobFor(shared, base::MutexGuard(&dispatcher.mutex_))->state",
            c"LazyCompileDispatcher::Job::State::kReadyToFinalize",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            435
        );
        assert_true!(
            platform.idle_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.IdleTaskPending()",
            436
        );
        // Grant no idle time and have time advance beyond it in one step.
        platform.run_idle_task(0.0, 1.0);
        assert_true!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.IsEnqueued(shared)",
            441
        );
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            442
        );
        assert_true!(
            platform.idle_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.IdleTaskPending()",
            443
        );
        // Job should be ready to finalize.
        assert_eq!(
            Ptr::to(&mut dispatcher.pending_background_jobs.size()),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"dispatcher.pending_background_jobs_.size()",
            c"0u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            446
        );
        assert_eq!(
            dispatcher
                .get_job_for(
                    DirectHandle::from_handle(shared),
                    Ptr::to(&mut rt::scoped(MutexGuard::new(dispatcher.mutex.p())).0)
                )
                .state
                .p(),
            Ptr::to(&mut JobState::ReadyToFinalize),
            AtomicJobState,
            JobState,
            c"dispatcher.GetJobFor(shared, base::MutexGuard(&dispatcher.mutex_))->state",
            c"LazyCompileDispatcher::Job::State::kReadyToFinalize",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            450
        );
        // Now grant a lot of idle time and freeze time.
        platform.run_idle_task(1000.0, 0.0);
        assert_false!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.IsEnqueued(shared)",
            455
        );
        assert_true!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            456
        );
        assert_false!(
            platform.idle_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.IdleTaskPending()",
            457
        );
        assert_false!(
            platform.job_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.JobTaskPending()",
            458
        );
        dispatcher.abort_all();
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_NO_IDLE_TIME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_idle_task_no_idle_time_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_NO_IDLE_TIME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LazyCompileDispatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"IdleTaskNoIdleTime".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 411)).0), get_type_id_lazy_compile_dispatcher_test(), SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 411), SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 411), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLazyCompileDispatcherTestIdleTaskNoIdleTimeTest>(TestFactoryImpl::<LazyCompileDispatcherTestIdleTaskNoIdleTimeTest>::new_lazy_compile_dispatcher_test_idle_task_no_idle_time_test())).0).release().cast())
    };
}

impl LazyCompileDispatcherTestIdleTaskNoIdleTimeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LazyCompileDispatcherTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_NO_IDLE_TIME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LazyCompileDispatcherTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestIdleTaskNoIdleTimeTestVtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskNoIdleTimeTest),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskNoIdleTimeTest),
    pub set_up: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskNoIdleTimeTest),
    pub tear_down: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskNoIdleTimeTest),
    pub test_body: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskNoIdleTimeTest),
    pub setup: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskNoIdleTimeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_NO_IDLE_TIME_TEST_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTestIdleTaskNoIdleTimeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LazyCompileDispatcherTestIdleTaskNoIdleTimeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestIdleTaskSmallIdleTimeTest {
    pub base: LazyCompileDispatcherTest,
}

rt::derives!(LazyCompileDispatcherTestIdleTaskSmallIdleTimeTest, base: LazyCompileDispatcherTest);

impl LazyCompileDispatcherTestIdleTaskSmallIdleTimeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(
            dispatcher = LazyCompileDispatcher::construct(
                TestWithIsolate::i_isolate(self),
                platform.cast(),
                V8_FLAGS.stack_size.to_value() as usize
            )
        );
        let shared_1 = create_shared_function_info(TestWithIsolate::i_isolate(self), Ptr::null());
        assert_false!(
            shared_1.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared_1->is_compiled()",
            468
        );
        let shared_2 = create_shared_function_info(TestWithIsolate::i_isolate(self), Ptr::null());
        assert_false!(
            shared_2.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared_2->is_compiled()",
            471
        );
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(
            dispatcher,
            TestWithIsolate::i_isolate(self),
            shared_1,
        );
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(
            dispatcher,
            TestWithIsolate::i_isolate(self),
            shared_2,
        );
        assert_eq!(
            Ptr::to(&mut dispatcher.pending_background_jobs.size()),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"dispatcher.pending_background_jobs_.size()",
            c"2u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            477
        );
        assert_eq!(
            Ptr::to(&mut dispatcher.finalizable_jobs.size()),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"dispatcher.finalizable_jobs_.size()",
            c"0u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            478
        );
        // Run compile steps.
        platform.run_job_tasks_and_block(V8::get_current_platform());
        assert_eq!(
            Ptr::to(&mut dispatcher.pending_background_jobs.size()),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"dispatcher.pending_background_jobs_.size()",
            c"0u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            485
        );
        assert_eq!(
            Ptr::to(&mut dispatcher.finalizable_jobs.size()),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"dispatcher.finalizable_jobs_.size()",
            c"2u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            486
        );
        assert_eq!(
            dispatcher
                .get_job_for(
                    DirectHandle::from_handle(shared_1),
                    Ptr::to(&mut rt::scoped(MutexGuard::new(dispatcher.mutex.p())).0)
                )
                .state
                .p(),
            Ptr::to(&mut JobState::ReadyToFinalize),
            AtomicJobState,
            JobState,
            c"dispatcher.GetJobFor(shared_1, base::MutexGuard(&dispatcher.mutex_)) ->state",
            c"LazyCompileDispatcher::Job::State::kReadyToFinalize",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            490
        );
        assert_eq!(
            dispatcher
                .get_job_for(
                    DirectHandle::from_handle(shared_2),
                    Ptr::to(&mut rt::scoped(MutexGuard::new(dispatcher.mutex.p())).0)
                )
                .state
                .p(),
            Ptr::to(&mut JobState::ReadyToFinalize),
            AtomicJobState,
            JobState,
            c"dispatcher.GetJobFor(shared_2, base::MutexGuard(&dispatcher.mutex_)) ->state",
            c"LazyCompileDispatcher::Job::State::kReadyToFinalize",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            494
        );
        assert_true!(
            platform.idle_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.IdleTaskPending()",
            495
        );
        // Grant a small anount of idle time and have time advance beyond it in one
        // step.
        platform.run_idle_task(2.0, 1.0);
        assert_eq!(
            Ptr::to(&mut dispatcher.pending_background_jobs.size()),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"dispatcher.pending_background_jobs_.size()",
            c"0u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            503
        );
        assert_eq!(
            Ptr::to(&mut dispatcher.finalizable_jobs.size()),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"dispatcher.finalizable_jobs_.size()",
            c"1u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            504
        );
        if dispatcher.is_enqueued(DirectHandle::from_handle(shared_1)) {
            assert_eq_2!(
                dispatcher
                    .get_job_for(
                        DirectHandle::from_handle(shared_1),
                        Ptr::to(&mut rt::scoped(MutexGuard::new(dispatcher.mutex.p())).0)
                    )
                    .state
                    .p(),
                Ptr::to(&mut JobState::ReadyToFinalize),
                AtomicJobState,
                JobState,
                c"dispatcher.GetJobFor(shared_1, base::MutexGuard(&dispatcher.mutex_)) ->state",
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize",
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
                509
            );
        } else {
            assert_eq_2!(
                dispatcher
                    .get_job_for(
                        DirectHandle::from_handle(shared_2),
                        Ptr::to(&mut rt::scoped(MutexGuard::new(dispatcher.mutex.p())).0)
                    )
                    .state
                    .p(),
                Ptr::to(&mut JobState::ReadyToFinalize),
                AtomicJobState,
                JobState,
                c"dispatcher.GetJobFor(shared_2, base::MutexGuard(&dispatcher.mutex_)) ->state",
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize",
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
                514
            );
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_bool(c"dispatcher.IsEnqueued(shared_1)".p(), c"dispatcher.IsEnqueued(shared_2)".p(), Ptr::to(&mut dispatcher.is_enqueued(DirectHandle::from_handle(shared_1))), Ptr::to(&mut dispatcher.is_enqueued(DirectHandle::from_handle(shared_2)))));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(),
                            516,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_bool(c"shared_1->is_compiled()".p(), c"shared_2->is_compiled()".p(), Ptr::to(&mut shared_1.is_compiled()), Ptr::to(&mut shared_2.is_compiled())));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(),
                            517,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        assert_true!(
            platform.idle_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.IdleTaskPending()",
            518
        );
        // Now grant a lot of idle time and freeze time.
        platform.run_idle_task(1000.0, 0.0);
        assert_false!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared_1)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.IsEnqueued(shared_1)",
            523
        );
        assert_false!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared_2)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.IsEnqueued(shared_2)",
            524
        );
        assert_true!(
            shared_1.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared_1->is_compiled()",
            525
        );
        assert_true!(
            shared_2.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared_2->is_compiled()",
            526
        );
        assert_false!(
            platform.idle_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.IdleTaskPending()",
            527
        );
        assert_false!(
            platform.job_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.JobTaskPending()",
            528
        );
        dispatcher.abort_all();
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_SMALL_IDLE_TIME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_idle_task_small_idle_time_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_SMALL_IDLE_TIME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LazyCompileDispatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"IdleTaskSmallIdleTime".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 462)).0), get_type_id_lazy_compile_dispatcher_test(), SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 462), SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 462), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLazyCompileDispatcherTestIdleTaskSmallIdleTimeTest>(TestFactoryImpl::<LazyCompileDispatcherTestIdleTaskSmallIdleTimeTest>::new_lazy_compile_dispatcher_test_idle_task_small_idle_time_test())).0).release().cast())
    };
}

impl LazyCompileDispatcherTestIdleTaskSmallIdleTimeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LazyCompileDispatcherTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_SMALL_IDLE_TIME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LazyCompileDispatcherTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestIdleTaskSmallIdleTimeTestVtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskSmallIdleTimeTest),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskSmallIdleTimeTest),
    pub set_up: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskSmallIdleTimeTest),
    pub tear_down: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskSmallIdleTimeTest),
    pub test_body: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskSmallIdleTimeTest),
    pub setup: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskSmallIdleTimeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_SMALL_IDLE_TIME_TEST_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTestIdleTaskSmallIdleTimeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LazyCompileDispatcherTestIdleTaskSmallIdleTimeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestIdleTaskExceptionTest {
    pub base: LazyCompileDispatcherTest,
}

rt::derives!(LazyCompileDispatcherTestIdleTaskExceptionTest, base: LazyCompileDispatcherTest);

impl LazyCompileDispatcherTestIdleTaskExceptionTest {
    pub unsafe fn test_body(&self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(
            dispatcher = LazyCompileDispatcher::construct(TestWithIsolate::i_isolate(self), platform.cast(), 50)
        );
        rt::scoped!(string, raw_script = string::with_value(c"(x) { var a = ".p(), rt::zeroed!(allocator<i8>)));
        for _ in 0..1000i32 {
            // Alternate + and - to avoid n-ary operation nodes.
            raw_script.add_assign_2(c"'x' + 'x' - ".p());
        }
        raw_script.add_assign_2(c" 'x'; };".p());
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()).cast::<ScriptResource>(),
            ScriptResource::new(raw_script.c_str(), rt::strlen(raw_script.c_str()), js_parameter_count(1) as u16),
        );
        let shared = create_shared_function_info(TestWithIsolate::i_isolate(self), script);
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            546
        );
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(
            dispatcher,
            TestWithIsolate::i_isolate(self),
            shared,
        );
        // Run compile steps and finalize.
        platform.run_job_tasks_and_block(V8::get_current_platform());
        platform.run_idle_task(1000.0, 0.0);
        assert_false!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.IsEnqueued(shared)",
            554
        );
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            555
        );
        assert_false!(
            TestWithIsolate::i_isolate(self).has_exception(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"i_isolate()->has_exception()",
            556
        );
        dispatcher.abort_all();
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_EXCEPTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_idle_task_exception_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_EXCEPTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LazyCompileDispatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"IdleTaskException".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 532)).0), get_type_id_lazy_compile_dispatcher_test(), SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 532), SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 532), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLazyCompileDispatcherTestIdleTaskExceptionTest>(TestFactoryImpl::<LazyCompileDispatcherTestIdleTaskExceptionTest>::new_lazy_compile_dispatcher_test_idle_task_exception_test())).0).release().cast())
    };
}

impl LazyCompileDispatcherTestIdleTaskExceptionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LazyCompileDispatcherTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_EXCEPTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LazyCompileDispatcherTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestIdleTaskExceptionTestVtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskExceptionTest),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskExceptionTest),
    pub set_up: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskExceptionTest),
    pub tear_down: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskExceptionTest),
    pub test_body: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskExceptionTest),
    pub setup: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskExceptionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_EXCEPTION_TEST_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTestIdleTaskExceptionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LazyCompileDispatcherTestIdleTaskExceptionTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestFinishNowWithWorkerTaskTest {
    pub base: LazyCompileDispatcherTest,
}

rt::derives!(LazyCompileDispatcherTestFinishNowWithWorkerTaskTest, base: LazyCompileDispatcherTest);

impl LazyCompileDispatcherTestFinishNowWithWorkerTaskTest {
    pub unsafe fn test_body(&self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(
            dispatcher = LazyCompileDispatcher::construct(
                TestWithIsolate::i_isolate(self),
                platform.cast(),
                V8_FLAGS.stack_size.to_value() as usize
            )
        );
        let shared = create_shared_function_info(TestWithIsolate::i_isolate(self), Ptr::null());
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            566
        );
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(
            dispatcher,
            TestWithIsolate::i_isolate(self),
            shared,
        );
        assert_true!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.IsEnqueued(shared)",
            570
        );
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            571
        );
        assert_eq!(
            Ptr::to(&mut dispatcher.pending_background_jobs.size()),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"dispatcher.pending_background_jobs_.size()",
            c"1u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            573
        );
        assert_eq!(
            Ptr::to(&mut dispatcher.finalizable_jobs.size()),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"dispatcher.finalizable_jobs_.size()",
            c"0u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            574
        );
        assert_ne_4!(
            dispatcher
                .get_job_for(
                    DirectHandle::from_handle(shared),
                    Ptr::to(&mut rt::scoped(MutexGuard::new(dispatcher.mutex.p())).0)
                )
                .state
                .p(),
            Ptr::to(&mut JobState::ReadyToFinalize),
            c"dispatcher.GetJobFor(shared, base::MutexGuard(&dispatcher.mutex_))->state",
            577
        );
        assert_true!(
            platform.job_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.JobTaskPending()",
            578
        );
        // This does not block, but races with the finish_now() call below.
        platform.run_job_tasks(V8::get_current_platform());
        assert_true!(
            dispatcher.finish_now(DirectHandle::from_handle(shared)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.FinishNow(shared)",
            583
        );
        // Finishing removes the SFI from the queue.
        assert_false!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.IsEnqueued(shared)",
            585
        );
        assert_true!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            587
        );
        if platform.idle_task_pending() {
            platform.clear_idle_task();
        }
        assert_false!(
            platform.job_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.JobTaskPending()",
            589
        );
        dispatcher.abort_all();
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_FINISH_NOW_WITH_WORKER_TASK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_finish_now_with_worker_task_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_FINISH_NOW_WITH_WORKER_TASK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LazyCompileDispatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"FinishNowWithWorkerTask".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 560)).0), get_type_id_lazy_compile_dispatcher_test(), SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 560), SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 560), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLazyCompileDispatcherTestFinishNowWithWorkerTaskTest>(TestFactoryImpl::<LazyCompileDispatcherTestFinishNowWithWorkerTaskTest>::new_lazy_compile_dispatcher_test_finish_now_with_worker_task_test())).0).release().cast())
    };
}

impl LazyCompileDispatcherTestFinishNowWithWorkerTaskTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LazyCompileDispatcherTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LAZY_COMPILE_DISPATCHER_TEST_FINISH_NOW_WITH_WORKER_TASK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LazyCompileDispatcherTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestFinishNowWithWorkerTaskTestVtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTestFinishNowWithWorkerTaskTest),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTestFinishNowWithWorkerTaskTest),
    pub set_up: unsafe fn(*mut LazyCompileDispatcherTestFinishNowWithWorkerTaskTest),
    pub tear_down: unsafe fn(*mut LazyCompileDispatcherTestFinishNowWithWorkerTaskTest),
    pub test_body: unsafe fn(*mut LazyCompileDispatcherTestFinishNowWithWorkerTaskTest),
    pub setup:
        unsafe fn(*mut LazyCompileDispatcherTestFinishNowWithWorkerTaskTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LAZY_COMPILE_DISPATCHER_TEST_FINISH_NOW_WITH_WORKER_TASK_TEST_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTestFinishNowWithWorkerTaskTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LazyCompileDispatcherTestFinishNowWithWorkerTaskTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestIdleTaskMultipleJobsTest {
    pub base: LazyCompileDispatcherTest,
}

rt::derives!(LazyCompileDispatcherTestIdleTaskMultipleJobsTest, base: LazyCompileDispatcherTest);

impl LazyCompileDispatcherTestIdleTaskMultipleJobsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(
            dispatcher = LazyCompileDispatcher::construct(
                TestWithIsolate::i_isolate(self),
                platform.cast(),
                V8_FLAGS.stack_size.to_value() as usize
            )
        );
        let shared_1 = create_shared_function_info(TestWithIsolate::i_isolate(self), Ptr::null());
        assert_false!(
            shared_1.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared_1->is_compiled()",
            599
        );
        let shared_2 = create_shared_function_info(TestWithIsolate::i_isolate(self), Ptr::null());
        assert_false!(
            shared_2.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared_2->is_compiled()",
            602
        );
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(
            dispatcher,
            TestWithIsolate::i_isolate(self),
            shared_1,
        );
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(
            dispatcher,
            TestWithIsolate::i_isolate(self),
            shared_2,
        );
        assert_true!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared_1)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.IsEnqueued(shared_1)",
            607
        );
        assert_true!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared_2)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.IsEnqueued(shared_2)",
            608
        );
        // Run compile steps and finalize.
        platform.run_job_tasks_and_block(V8::get_current_platform());
        platform.run_idle_task(1000.0, 0.0);
        assert_false!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared_1)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.IsEnqueued(shared_1)",
            614
        );
        assert_false!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared_2)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.IsEnqueued(shared_2)",
            615
        );
        assert_true!(
            shared_1.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared_1->is_compiled()",
            616
        );
        assert_true!(
            shared_2.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared_2->is_compiled()",
            617
        );
        assert_false!(
            platform.idle_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.IdleTaskPending()",
            618
        );
        assert_false!(
            platform.job_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.JobTaskPending()",
            619
        );
        dispatcher.abort_all();
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_MULTIPLE_JOBS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_idle_task_multiple_jobs_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_MULTIPLE_JOBS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LazyCompileDispatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"IdleTaskMultipleJobs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 593)).0), get_type_id_lazy_compile_dispatcher_test(), SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 593), SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 593), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLazyCompileDispatcherTestIdleTaskMultipleJobsTest>(TestFactoryImpl::<LazyCompileDispatcherTestIdleTaskMultipleJobsTest>::new_lazy_compile_dispatcher_test_idle_task_multiple_jobs_test())).0).release().cast())
    };
}

impl LazyCompileDispatcherTestIdleTaskMultipleJobsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LazyCompileDispatcherTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_MULTIPLE_JOBS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LazyCompileDispatcherTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestIdleTaskMultipleJobsTestVtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskMultipleJobsTest),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskMultipleJobsTest),
    pub set_up: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskMultipleJobsTest),
    pub tear_down: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskMultipleJobsTest),
    pub test_body: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskMultipleJobsTest),
    pub setup: unsafe fn(*mut LazyCompileDispatcherTestIdleTaskMultipleJobsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_MULTIPLE_JOBS_TEST_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTestIdleTaskMultipleJobsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LazyCompileDispatcherTestIdleTaskMultipleJobsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestFinishNowExceptionTest {
    pub base: LazyCompileDispatcherTest,
}

rt::derives!(LazyCompileDispatcherTestFinishNowExceptionTest, base: LazyCompileDispatcherTest);

impl LazyCompileDispatcherTestFinishNowExceptionTest {
    pub unsafe fn test_body(&self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(
            dispatcher = LazyCompileDispatcher::construct(TestWithIsolate::i_isolate(self), platform.cast(), 50)
        );
        rt::scoped!(string, raw_script = string::with_value(c"(x) { var a = ".p(), rt::zeroed!(allocator<i8>)));
        for _ in 0..1000i32 {
            // Alternate + and - to avoid n-ary operation nodes.
            raw_script.add_assign_2(c"'x' + 'x' - ".p());
        }
        raw_script.add_assign_2(c" 'x'; };".p());
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()).cast::<ScriptResource>(),
            ScriptResource::new(raw_script.c_str(), rt::strlen(raw_script.c_str()), js_parameter_count(1) as u16),
        );
        let shared = create_shared_function_info(TestWithIsolate::i_isolate(self), script);
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            637
        );
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(
            dispatcher,
            TestWithIsolate::i_isolate(self),
            shared,
        );
        assert_false!(
            dispatcher.finish_now(DirectHandle::from_handle(shared)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.FinishNow(shared)",
            641
        );
        assert_false!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.IsEnqueued(shared)",
            643
        );
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            644
        );
        assert_true!(
            TestWithIsolate::i_isolate(self).has_exception(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"i_isolate()->has_exception()",
            645
        );
        TestWithIsolate::i_isolate(self).clear_exception();
        assert_false!(
            platform.idle_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.IdleTaskPending()",
            648
        );
        dispatcher.abort_all();
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_FINISH_NOW_EXCEPTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_finish_now_exception_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_FINISH_NOW_EXCEPTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LazyCompileDispatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"FinishNowException".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 623)).0), get_type_id_lazy_compile_dispatcher_test(), SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 623), SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 623), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLazyCompileDispatcherTestFinishNowExceptionTest>(TestFactoryImpl::<LazyCompileDispatcherTestFinishNowExceptionTest>::new_lazy_compile_dispatcher_test_finish_now_exception_test())).0).release().cast())
    };
}

impl LazyCompileDispatcherTestFinishNowExceptionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LazyCompileDispatcherTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LAZY_COMPILE_DISPATCHER_TEST_FINISH_NOW_EXCEPTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LazyCompileDispatcherTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestFinishNowExceptionTestVtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTestFinishNowExceptionTest),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTestFinishNowExceptionTest),
    pub set_up: unsafe fn(*mut LazyCompileDispatcherTestFinishNowExceptionTest),
    pub tear_down: unsafe fn(*mut LazyCompileDispatcherTestFinishNowExceptionTest),
    pub test_body: unsafe fn(*mut LazyCompileDispatcherTestFinishNowExceptionTest),
    pub setup: unsafe fn(*mut LazyCompileDispatcherTestFinishNowExceptionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LAZY_COMPILE_DISPATCHER_TEST_FINISH_NOW_EXCEPTION_TEST_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTestFinishNowExceptionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LazyCompileDispatcherTestFinishNowExceptionTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestAbortJobNotStartedTest {
    pub base: LazyCompileDispatcherTest,
}

rt::derives!(LazyCompileDispatcherTestAbortJobNotStartedTest, base: LazyCompileDispatcherTest);

impl LazyCompileDispatcherTestAbortJobNotStartedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(
            dispatcher = LazyCompileDispatcher::construct(
                TestWithIsolate::i_isolate(self),
                platform.cast(),
                V8_FLAGS.stack_size.to_value() as usize
            )
        );
        let shared = create_shared_function_info(TestWithIsolate::i_isolate(self), Ptr::null());
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            658
        );
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(
            dispatcher,
            TestWithIsolate::i_isolate(self),
            shared,
        );
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            662
        );
        assert_eq!(
            Ptr::to(&mut dispatcher.pending_background_jobs.size()),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"dispatcher.pending_background_jobs_.size()",
            c"1u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            664
        );
        assert_eq!(
            Ptr::to(&mut dispatcher.finalizable_jobs.size()),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"dispatcher.finalizable_jobs_.size()",
            c"0u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            665
        );
        assert_ne_4!(
            dispatcher
                .get_job_for(
                    DirectHandle::from_handle(shared),
                    Ptr::to(&mut rt::scoped(MutexGuard::new(dispatcher.mutex.p())).0)
                )
                .state
                .p(),
            Ptr::to(&mut JobState::ReadyToFinalize),
            c"dispatcher.GetJobFor(shared, base::MutexGuard(&dispatcher.mutex_))->state",
            668
        );
        assert_true!(
            platform.job_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.JobTaskPending()",
            669
        );
        dispatcher.abort_job(DirectHandle::from_handle(shared));
        // Aborting removes the job from the queue.
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            674
        );
        assert_false!(
            platform.idle_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.IdleTaskPending()",
            675
        );
        dispatcher.abort_all();
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_ABORT_JOB_NOT_STARTED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_abort_job_not_started_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_ABORT_JOB_NOT_STARTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LazyCompileDispatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"AbortJobNotStarted".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 652)).0), get_type_id_lazy_compile_dispatcher_test(), SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 652), SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 652), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLazyCompileDispatcherTestAbortJobNotStartedTest>(TestFactoryImpl::<LazyCompileDispatcherTestAbortJobNotStartedTest>::new_lazy_compile_dispatcher_test_abort_job_not_started_test())).0).release().cast())
    };
}

impl LazyCompileDispatcherTestAbortJobNotStartedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LazyCompileDispatcherTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LAZY_COMPILE_DISPATCHER_TEST_ABORT_JOB_NOT_STARTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LazyCompileDispatcherTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestAbortJobNotStartedTestVtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTestAbortJobNotStartedTest),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTestAbortJobNotStartedTest),
    pub set_up: unsafe fn(*mut LazyCompileDispatcherTestAbortJobNotStartedTest),
    pub tear_down: unsafe fn(*mut LazyCompileDispatcherTestAbortJobNotStartedTest),
    pub test_body: unsafe fn(*mut LazyCompileDispatcherTestAbortJobNotStartedTest),
    pub setup: unsafe fn(*mut LazyCompileDispatcherTestAbortJobNotStartedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LAZY_COMPILE_DISPATCHER_TEST_ABORT_JOB_NOT_STARTED_TEST_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTestAbortJobNotStartedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LazyCompileDispatcherTestAbortJobNotStartedTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestAbortJobAlreadyStartedTest {
    pub base: LazyCompileDispatcherTest,
}

rt::derives!(LazyCompileDispatcherTestAbortJobAlreadyStartedTest, base: LazyCompileDispatcherTest);

impl LazyCompileDispatcherTestAbortJobAlreadyStartedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(
            dispatcher = LazyCompileDispatcher::construct(
                TestWithIsolate::i_isolate(self),
                platform.cast(),
                V8_FLAGS.stack_size.to_value() as usize
            )
        );
        let shared = create_shared_function_info(TestWithIsolate::i_isolate(self), Ptr::null());
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            685
        );
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(
            dispatcher,
            TestWithIsolate::i_isolate(self),
            shared,
        );
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            689
        );
        assert_eq!(
            Ptr::to(&mut dispatcher.pending_background_jobs.size()),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"dispatcher.pending_background_jobs_.size()",
            c"1u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            691
        );
        assert_eq!(
            Ptr::to(&mut dispatcher.finalizable_jobs.size()),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"dispatcher.finalizable_jobs_.size()",
            c"0u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            692
        );
        assert_ne_4!(
            dispatcher
                .get_job_for(
                    DirectHandle::from_handle(shared),
                    Ptr::to(&mut rt::scoped(MutexGuard::new(dispatcher.mutex.p())).0)
                )
                .state
                .p(),
            Ptr::to(&mut JobState::ReadyToFinalize),
            c"dispatcher.GetJobFor(shared, base::MutexGuard(&dispatcher.mutex_))->state",
            695
        );
        assert_true!(
            platform.job_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.JobTaskPending()",
            696
        );
        // Have dispatcher block on the background thread when running the job.
        {
            let _lock = rt::scoped(MutexGuard::new(dispatcher.mutex.p()));
            dispatcher.block_for_testing.set_value::<AtomicValueCastHelper<bool>>(true);
        }
        // Start background thread and wait until it is about to run the job.
        platform.run_job_tasks(V8::get_current_platform());
        while dispatcher.block_for_testing.value_2() {}
        // Now abort while dispatcher is in the middle of running the job.
        dispatcher.abort_job(DirectHandle::from_handle(shared));
        // Unblock background thread, and wait for job to complete.
        {
            let _lock = rt::scoped(MutexGuard::new(dispatcher.mutex.p()));
            dispatcher.semaphore_for_testing.signal();
        }
        platform.block_until_complete();
        // Job should have finished running and then been aborted.
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            720
        );
        assert_eq!(
            Ptr::to(&mut dispatcher.pending_background_jobs.size()),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"dispatcher.pending_background_jobs_.size()",
            c"0u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            722
        );
        assert_eq!(
            Ptr::to(&mut dispatcher.finalizable_jobs.size()),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"dispatcher.finalizable_jobs_.size()",
            c"1u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            723
        );
        assert_eq!(
            dispatcher
                .get_job_for(
                    DirectHandle::from_handle(shared),
                    Ptr::to(&mut rt::scoped(MutexGuard::new(dispatcher.mutex.p())).0)
                )
                .state
                .p(),
            Ptr::to(&mut JobState::Aborted),
            AtomicJobState,
            JobState,
            c"dispatcher.GetJobFor(shared, base::MutexGuard(&dispatcher.mutex_))->state",
            c"LazyCompileDispatcher::Job::State::kAborted",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            726
        );
        assert_false!(
            platform.job_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.JobTaskPending()",
            727
        );
        assert_true!(
            platform.idle_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.IdleTaskPending()",
            728
        );
        // Runt the pending idle task
        platform.run_idle_task(1000.0, 0.0);
        // Aborting removes the SFI from the queue.
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            734
        );
        assert_false!(
            platform.idle_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.IdleTaskPending()",
            735
        );
        assert_false!(
            platform.job_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.JobTaskPending()",
            736
        );
        dispatcher.abort_all();
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_ABORT_JOB_ALREADY_STARTED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_abort_job_already_started_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_ABORT_JOB_ALREADY_STARTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LazyCompileDispatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"AbortJobAlreadyStarted".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 679)).0), get_type_id_lazy_compile_dispatcher_test(), SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 679), SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 679), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLazyCompileDispatcherTestAbortJobAlreadyStartedTest>(TestFactoryImpl::<LazyCompileDispatcherTestAbortJobAlreadyStartedTest>::new_lazy_compile_dispatcher_test_abort_job_already_started_test())).0).release().cast())
    };
}

impl LazyCompileDispatcherTestAbortJobAlreadyStartedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LazyCompileDispatcherTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LAZY_COMPILE_DISPATCHER_TEST_ABORT_JOB_ALREADY_STARTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LazyCompileDispatcherTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestAbortJobAlreadyStartedTestVtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTestAbortJobAlreadyStartedTest),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTestAbortJobAlreadyStartedTest),
    pub set_up: unsafe fn(*mut LazyCompileDispatcherTestAbortJobAlreadyStartedTest),
    pub tear_down: unsafe fn(*mut LazyCompileDispatcherTestAbortJobAlreadyStartedTest),
    pub test_body: unsafe fn(*mut LazyCompileDispatcherTestAbortJobAlreadyStartedTest),
    pub setup:
        unsafe fn(*mut LazyCompileDispatcherTestAbortJobAlreadyStartedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LAZY_COMPILE_DISPATCHER_TEST_ABORT_JOB_ALREADY_STARTED_TEST_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTestAbortJobAlreadyStartedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LazyCompileDispatcherTestAbortJobAlreadyStartedTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest {
    pub base: LazyCompileDispatcherTest,
}

rt::derives!(LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest, base: LazyCompileDispatcherTest);

impl LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest {
    pub unsafe fn test_body(&self) {
        // Use the real dispatcher so that compile_lazy checks the same one for
        // enqueued functions.
        let dispatcher = TestWithIsolate::i_isolate(self).lazy_compile_dispatcher();
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()).cast::<ScriptResource>(),
            ScriptResource::new(RAW_SCRIPT.p().cast(), 37, js_parameter_count(0) as u16),
        );
        let f = self.run_js_external_one_byte_string_resource(script.cast());
        let shared = Handle_2::with_object(f.shared(), TestWithIsolate::i_isolate(self));
        assert_false!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            750
        );
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(
            dispatcher,
            TestWithIsolate::i_isolate(self),
            shared,
        );
        // Now force the function to run and ensure compile_lazy finished and dequeues
        // it from the dispatcher.
        self.run_js(c"lazy();".p());
        assert_true!(
            shared.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared->is_compiled()",
            757
        );
        assert_false_2!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher->IsEnqueued(shared)",
            758
        );
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_COMPILE_LAZY_FINISHES_DISPATCHER_JOB_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_compile_lazy_finishes_dispatcher_job_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_COMPILE_LAZY_FINISHES_DISPATCHER_JOB_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LazyCompileDispatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileLazyFinishesDispatcherJob".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 740)).0), get_type_id_lazy_compile_dispatcher_test(), SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 740), SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 740), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest>(TestFactoryImpl::<LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest>::new_lazy_compile_dispatcher_test_compile_lazy_finishes_dispatcher_job_test())).0).release().cast())
    };
}

pub static RAW_SCRIPT: rt::Const<[i8; 38]> = rt::Const::new(rt::chars(b"function lazy() { return 42; }; lazy;"));

impl LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LazyCompileDispatcherTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LAZY_COMPILE_DISPATCHER_TEST_COMPILE_LAZY_FINISHES_DISPATCHER_JOB_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LazyCompileDispatcherTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTestVtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest),
    pub set_up: unsafe fn(*mut LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest),
    pub tear_down: unsafe fn(*mut LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest),
    pub test_body: unsafe fn(*mut LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest),
    pub setup: unsafe fn(
        *mut LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LAZY_COMPILE_DISPATCHER_TEST_COMPILE_LAZY_FINISHES_DISPATCHER_JOB_TEST_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest {
    pub base: LazyCompileDispatcherTest,
}

rt::derives!(LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest, base: LazyCompileDispatcherTest);

impl LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest {
    pub unsafe fn test_body(&self) {
        // Use the real dispatcher so that compile_lazy checks the same one for
        // enqueued functions.
        let dispatcher = TestWithIsolate::i_isolate(self).lazy_compile_dispatcher();
        let source_2 = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()).cast::<ScriptResource>(),
            ScriptResource::new(RAW_SOURCE_2.p().cast(), 39, js_parameter_count(0) as u16),
        );
        let lazy2 = self.run_js_external_one_byte_string_resource(source_2.cast());
        let shared_2 = Handle_2::with_object(lazy2.shared(), TestWithIsolate::i_isolate(self));
        assert_false!(
            shared_2.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared_2->is_compiled()",
            771
        );
        let source_1 = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()).cast::<ScriptResource>(),
            ScriptResource::new(RAW_SOURCE_1.p().cast(), 44, js_parameter_count(0) as u16),
        );
        let lazy1 = self.run_js_external_one_byte_string_resource(source_1.cast());
        let shared_1 = Handle_2::with_object(lazy1.shared(), TestWithIsolate::i_isolate(self));
        assert_false!(
            shared_1.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared_1->is_compiled()",
            778
        );
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(
            dispatcher,
            TestWithIsolate::i_isolate(self),
            shared_1,
        );
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(
            dispatcher,
            TestWithIsolate::i_isolate(self),
            shared_2,
        );
        assert_true!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared_1)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher->IsEnqueued(shared_1)",
            783
        );
        assert_true!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared_2)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher->IsEnqueued(shared_2)",
            784
        );
        self.run_js(c"lazy1();".p());
        assert_true!(
            shared_1.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared_1->is_compiled()",
            787
        );
        assert_true!(
            shared_2.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared_2->is_compiled()",
            788
        );
        assert_false!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared_1)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher->IsEnqueued(shared_1)",
            789
        );
        assert_false_2!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared_2)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher->IsEnqueued(shared_2)",
            790
        );
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_COMPILE_LAZY2_FINISHES_DISPATCHER_JOB_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_compile_lazy2_finishes_dispatcher_job_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_COMPILE_LAZY2_FINISHES_DISPATCHER_JOB_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LazyCompileDispatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileLazy2FinishesDispatcherJob".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 761)).0), get_type_id_lazy_compile_dispatcher_test(), SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 761), SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 761), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest>(TestFactoryImpl::<LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest>::new_lazy_compile_dispatcher_test_compile_lazy2_finishes_dispatcher_job_test())).0).release().cast())
    };
}

pub static RAW_SOURCE_2: rt::Const<[i8; 40]> = rt::Const::new(rt::chars(b"function lazy2() { return 42; }; lazy2;"));

pub static RAW_SOURCE_1: rt::Const<[i8; 45]> =
    rt::Const::new(rt::chars(b"function lazy1() { return lazy2(); }; lazy1;"));

impl LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LazyCompileDispatcherTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LAZY_COMPILE_DISPATCHER_TEST_COMPILE_LAZY2_FINISHES_DISPATCHER_JOB_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LazyCompileDispatcherTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTestVtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest),
    pub set_up: unsafe fn(*mut LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest),
    pub tear_down: unsafe fn(*mut LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest),
    pub test_body: unsafe fn(*mut LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest),
    pub setup: unsafe fn(
        *mut LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LAZY_COMPILE_DISPATCHER_TEST_COMPILE_LAZY2_FINISHES_DISPATCHER_JOB_TEST_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest {
    pub base: LazyCompileDispatcherTest,
}

rt::derives!(LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest, base: LazyCompileDispatcherTest);

impl LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest {
    pub unsafe fn test_body(&self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(
            dispatcher = LazyCompileDispatcher::construct(
                TestWithIsolate::i_isolate(self),
                platform.cast(),
                V8_FLAGS.stack_size.to_value() as usize
            )
        );
        let shared_1 = create_shared_function_info(TestWithIsolate::i_isolate(self), Ptr::null());
        assert_false!(
            shared_1.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared_1->is_compiled()",
            799
        );
        let shared_2 = create_shared_function_info(TestWithIsolate::i_isolate(self), Ptr::null());
        assert_false!(
            shared_2.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared_2->is_compiled()",
            803
        );
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(
            dispatcher,
            TestWithIsolate::i_isolate(self),
            shared_1,
        );
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(
            dispatcher,
            TestWithIsolate::i_isolate(self),
            shared_2,
        );
        assert_eq!(
            Ptr::to(&mut dispatcher.pending_background_jobs.size()),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"dispatcher.pending_background_jobs_.size()",
            c"2u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            810
        );
        assert_eq!(
            Ptr::to(&mut dispatcher.finalizable_jobs.size()),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"dispatcher.finalizable_jobs_.size()",
            c"0u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            811
        );
        assert_ne_4!(
            dispatcher
                .get_job_for(
                    DirectHandle::from_handle(shared_1),
                    Ptr::to(&mut rt::scoped(MutexGuard::new(dispatcher.mutex.p())).0)
                )
                .state
                .p(),
            Ptr::to(&mut JobState::ReadyToFinalize),
            c"dispatcher.GetJobFor(shared_1, base::MutexGuard(&dispatcher.mutex_)) ->state",
            815
        );
        assert_ne_4!(
            dispatcher
                .get_job_for(
                    DirectHandle::from_handle(shared_2),
                    Ptr::to(&mut rt::scoped(MutexGuard::new(dispatcher.mutex.p())).0)
                )
                .state
                .p(),
            Ptr::to(&mut JobState::ReadyToFinalize),
            c"dispatcher.GetJobFor(shared_2, base::MutexGuard(&dispatcher.mutex_)) ->state",
            819
        );
        assert_true!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared_1)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.IsEnqueued(shared_1)",
            821
        );
        assert_true!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared_2)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.IsEnqueued(shared_2)",
            822
        );
        assert_false!(
            shared_1.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared_1->is_compiled()",
            823
        );
        assert_false!(
            shared_2.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared_2->is_compiled()",
            824
        );
        assert_false!(
            platform.idle_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.IdleTaskPending()",
            825
        );
        assert_true!(
            platform.job_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.JobTaskPending()",
            826
        );
        platform.run_job_tasks_and_block(V8::get_current_platform());
        assert_true!(
            platform.idle_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.IdleTaskPending()",
            830
        );
        assert_false!(
            platform.job_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.JobTaskPending()",
            831
        );
        assert_eq!(
            Ptr::to(&mut dispatcher.pending_background_jobs.size()),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"dispatcher.pending_background_jobs_.size()",
            c"0u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            833
        );
        assert_eq!(
            Ptr::to(&mut dispatcher.finalizable_jobs.size()),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"dispatcher.finalizable_jobs_.size()",
            c"2u",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            834
        );
        assert_eq!(
            dispatcher
                .get_job_for(
                    DirectHandle::from_handle(shared_1),
                    Ptr::to(&mut rt::scoped(MutexGuard::new(dispatcher.mutex.p())).0)
                )
                .state
                .p(),
            Ptr::to(&mut JobState::ReadyToFinalize),
            AtomicJobState,
            JobState,
            c"dispatcher.GetJobFor(shared_1, base::MutexGuard(&dispatcher.mutex_)) ->state",
            c"LazyCompileDispatcher::Job::State::kReadyToFinalize",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            838
        );
        assert_eq!(
            dispatcher
                .get_job_for(
                    DirectHandle::from_handle(shared_2),
                    Ptr::to(&mut rt::scoped(MutexGuard::new(dispatcher.mutex.p())).0)
                )
                .state
                .p(),
            Ptr::to(&mut JobState::ReadyToFinalize),
            AtomicJobState,
            JobState,
            c"dispatcher.GetJobFor(shared_2, base::MutexGuard(&dispatcher.mutex_)) ->state",
            c"LazyCompileDispatcher::Job::State::kReadyToFinalize",
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            842
        );
        // Now grant a lot of idle time and freeze time.
        platform.run_idle_task(1000.0, 0.0);
        assert_false!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared_1)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.IsEnqueued(shared_1)",
            847
        );
        assert_false!(
            dispatcher.is_enqueued(DirectHandle::from_handle(shared_2)),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"dispatcher.IsEnqueued(shared_2)",
            848
        );
        assert_true!(
            shared_1.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared_1->is_compiled()",
            849
        );
        assert_true!(
            shared_2.is_compiled(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"shared_2->is_compiled()",
            850
        );
        assert_false!(
            platform.idle_task_pending(),
            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc",
            c"platform.IdleTaskPending()",
            851
        );
        dispatcher.abort_all();
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_COMPILE_MULTIPLE_ON_BACKGROUND_THREAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_compile_multiple_on_background_thread_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_COMPILE_MULTIPLE_ON_BACKGROUND_THREAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LazyCompileDispatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileMultipleOnBackgroundThread".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 793)).0), get_type_id_lazy_compile_dispatcher_test(), SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 793), SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".p(), 793), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest>(TestFactoryImpl::<LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest>::new_lazy_compile_dispatcher_test_compile_multiple_on_background_thread_test())).0).release().cast())
    };
}

impl LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LazyCompileDispatcherTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LAZY_COMPILE_DISPATCHER_TEST_COMPILE_MULTIPLE_ON_BACKGROUND_THREAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LazyCompileDispatcherTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTestVtable {
    pub destroy: unsafe fn(*mut LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest),
    pub delete: unsafe fn(*mut LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest),
    pub set_up: unsafe fn(*mut LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest),
    pub tear_down: unsafe fn(*mut LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest),
    pub test_body: unsafe fn(*mut LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest),
    pub setup: unsafe fn(
        *mut LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LAZY_COMPILE_DISPATCHER_TEST_COMPILE_MULTIPLE_ON_BACKGROUND_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
