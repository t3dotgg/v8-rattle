// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc

use crate::experimental::fuzztests::modules_fuzztest::New;
use crate::include::v8_isolate;
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, IdleTask, IdleTaskVtable, JobHandle, JobHandleVtable, JobTask,
    PageAllocator, Platform, PlatformVtable, TaskPriority, TaskRunner, ThreadIsolatedAllocator, TracingController,
};
use crate::include::v8_primitive::ExternalOneByteStringResource;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::atomic::{AtomicBaseJobState, atomic};
use crate::lib::memory::{
    UniquePtrDeferredJobHandle, UniquePtrIdleTask, UniquePtrJobHandle, UniquePtrJobTask,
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
    UniquePtrScopedBlockingCall, UniquePtrScopedBoostablePriority, UniquePtrTask, allocator, default_delete,
    eq_unique_ptr, make_shared, make_unique, shared_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorLazyCompileDispatcherJob;
use crate::src::base::atomic_utils::{AtomicValue, AtomicValueCastHelper};
use crate::src::base::logging::{check_not_null, check_null, unimplemented, unreachable, v8_fatal};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeConstants;
use crate::src::common::globals::js_parameter_count;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::{JobState, LazyCompileDispatcher};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagList, FlagValue, V8_FLAGS};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::init::v8::V8;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::test_::unittests::copies::lib::memory::make_unique_0_deferred_job_handle;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_493_VALUE, SOURCE_LOCATION_IMPL_588_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ne_bool, cmp_helper_ne_job_state,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_lazy_compile_dispatcher_test;
use crate::test_::unittests::test_helpers::{
    ScriptResource, create_shared_function_info, source_character_stream_for_shared,
};
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixinTestWithContext, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestFlags {
    pub _empty: u8,
}

impl LazyCompileDispatcherTestFlags {
    #[inline]
    pub unsafe fn set_flags_for_test() {
        check_null!(*SAVE_FLAGS.p(), c"(save_flags_) == nullptr");
        let p = rt::operator_new(size_of::<SaveFlags>()) as *mut SaveFlags;
        SaveFlags::construct(p);
        *SAVE_FLAGS.p() = p;
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).lazy_compile_dispatcher, true);
        FlagList::enforce_flag_implications();
    }

    #[inline]
    pub unsafe fn restore_flags() {
        check_not_null!(*SAVE_FLAGS.p(), c"(save_flags_) != nullptr");
        let p = *SAVE_FLAGS.p();
        if !p.is_null() {
            SaveFlags::destroy(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
        *SAVE_FLAGS.p() = std::ptr::null_mut::<SaveFlags>();
    }
}

pub static SAVE_FLAGS: rt::Global<*mut SaveFlags> = rt::Global::new(std::ptr::null_mut::<SaveFlags>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl LazyCompileDispatcherTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) = &raw const LAZY_COMPILE_DISPATCHER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }

    #[inline]
    pub unsafe fn set_up_test_suite() { LazyCompileDispatcherTestFlags::set_flags_for_test(); }

    #[inline]
    pub unsafe fn tear_down_test_suite() { LazyCompileDispatcherTestFlags::restore_flags(); }

    #[inline]
    pub unsafe fn enqueue_unoptimized_compile_job(
        dispatcher: *mut LazyCompileDispatcher,
        isolate: *mut Isolate,
        shared: Handle<SharedFunctionInfo>,
    ) {
        if LazyCompileDispatcher::is_enqueued(dispatcher, DirectHandle::<SharedFunctionInfo>::from_handle(shared)) {
            return;
        }
        LazyCompileDispatcher::enqueue(
            dispatcher,
            Isolate::main_thread_local_isolate(isolate),
            shared,
            source_character_stream_for_shared(isolate, DirectHandle::<SharedFunctionInfo>::from_handle(shared)),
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
        type_info: std::ptr::null(),
        slots: LazyCompileDispatcherTestVtable {
            destroy: LazyCompileDispatcherTest::destroy,
            delete: |p0| unsafe {
                LazyCompileDispatcherTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredPostJob {
    pub job_task: UniquePtrJobTask,
    pub priority: TaskPriority,
    /// Non-owning pointer to the handle returned by post_job. The handle holds
    /// a pointer to this instance, and registers/deregisters itself on
    /// constuction/destruction.
    pub deferred_handle: *mut DeferredJobHandle,
    pub real_handle: UniquePtrJobHandle,
    pub was_cancelled: bool,
    pub do_post: bool,
}

impl DeferredPostJob {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            job_task: UniquePtrJobTask::new(),
            priority: TaskPriority::BestEffort,
            deferred_handle: std::ptr::null_mut::<DeferredJobHandle>(),
            real_handle: UniquePtrJobHandle::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            was_cancelled: false,
            do_post: false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredJobHandle {
    pub base: JobHandle,
    pub owner: *mut DeferredPostJob,
}

impl DeferredJobHandle {
    #[inline]
    pub unsafe fn construct(this: *mut Self, owner: *mut DeferredPostJob) {
        *(this as *mut JobHandle) = JobHandle::new();
        (*this).base.vptr = &raw const DEFERRED_JOB_HANDLE_VTABLE.0.0.slots as *const rt::Table;
        (*this).owner = owner;
        (*owner).deferred_handle = this;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).owner.is_null() {
            (*(*this).owner).deferred_handle = std::ptr::null_mut::<Self>();
        }
        JobHandle::destroy(this as *mut JobHandle);
    }

    #[inline]
    pub unsafe fn notify_concurrency_increase(this: *mut Self) {
        if !Self::real_handle(this).is_null() {
            let object = Self::real_handle(this);
            ((**(object as *const *const JobHandleVtable)).notify_concurrency_increase)(object);
        }
        DeferredPostJob::notify_concurrency_increase((*this).owner);
    }

    #[inline]
    pub unsafe fn cancel(this: *mut Self) {
        Self::set_cancelled(this);
        if !Self::real_handle(this).is_null() {
            let object = Self::real_handle(this);
            ((**(object as *const *const JobHandleVtable)).cancel)(object);
        }
    }

    #[inline]
    pub unsafe fn join(this: *mut Self) { unreachable!() }

    #[inline]
    pub unsafe fn cancel_and_detach(this: *mut Self) { unreachable!() }

    #[inline]
    pub unsafe fn is_active(this: *mut Self) -> bool {
        !Self::real_handle(this).is_null() && {
            let object = Self::real_handle(this);
            ((**(object as *const *const JobHandleVtable)).is_active)(object)
        }
    }

    #[inline]
    pub unsafe fn is_valid(this: *mut Self) -> bool { DeferredPostJob::handle_is_valid((*this).owner) }

    #[inline]
    pub unsafe fn clear_owner(this: *mut Self) { (*this).owner = std::ptr::null_mut::<DeferredPostJob>(); }

    #[inline]
    pub unsafe fn real_handle(this: *mut Self) -> *mut JobHandle { (*(*this).owner).real_handle.get() }

    #[inline]
    pub unsafe fn set_cancelled(this: *mut Self) { (*(*this).owner).was_cancelled = true; }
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
        type_info: std::ptr::null(),
        slots: DeferredJobHandleVtable {
            destroy: DeferredJobHandle::destroy,
            delete: |p0| unsafe {
                DeferredJobHandle::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            notify_concurrency_increase: DeferredJobHandle::notify_concurrency_increase,
            join: DeferredJobHandle::join,
            cancel: DeferredJobHandle::cancel,
            cancel_and_detach: DeferredJobHandle::cancel_and_detach,
            is_active: DeferredJobHandle::is_active,
            is_valid: DeferredJobHandle::is_valid,
            update_priority_enabled: |p0| unsafe { JobHandle::update_priority_enabled(p0 as *const JobHandle) },
            update_priority: |p0, p1| unsafe {
                JobHandle::update_priority(p0 as *mut JobHandle, TaskPriority::task_priority(p1))
            },
        },
    },));

impl DeferredPostJob {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).deferred_handle.is_null() {
            DeferredJobHandle::clear_owner((*this).deferred_handle);
        }
        UniquePtrJobHandle::destroy::<(), (), ()>(&raw mut (*this).real_handle);
        UniquePtrJobTask::destroy::<(), (), ()>(&raw mut (*this).job_task);
    }

    #[inline]
    pub unsafe fn create_job(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: UniquePtrJobTask,
    ) -> UniquePtrJobHandle {
        let _job_task = rt::guard(&raw mut job_task);
        UniquePtrJobTask::assign_move::<(), ()>(&raw mut (*this).job_task, &raw mut job_task);
        (*this).priority = priority;
        UniquePtrJobHandle::from_unique_ptr::<UniquePtrDeferredJobHandle, DeferredJobHandle>(
            &mut rt::scoped(make_unique_0_deferred_job_handle(this)).0,
        )
    }

    #[inline]
    pub unsafe fn notify_concurrency_increase(this: *mut Self) { (*this).do_post = true; }

    #[inline]
    pub unsafe fn is_pending(this: *mut Self) -> bool {
        !eq_unique_ptr::<JobTask, default_delete<JobTask>>((*this).job_task, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn do_real_post_job(this: *mut Self, platform: *mut Platform) {
        if (*this).do_post {
            UniquePtrJobHandle::assign_move::<(), ()>(
                &raw mut (*this).real_handle,
                &mut rt::scoped(Platform::post_job(
                    platform,
                    (*this).priority,
                    UniquePtrJobTask::new_move(&raw mut (*this).job_task),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_493_VALUE.p() }),
                ))
                .0,
            );
        } else {
            UniquePtrJobHandle::assign_move::<(), ()>(
                &raw mut (*this).real_handle,
                &mut rt::scoped(Platform::create_job(
                    platform,
                    (*this).priority,
                    UniquePtrJobTask::new_move(&raw mut (*this).job_task),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_588_VALUE.p() }),
                ))
                .0,
            );
        }
        if (*this).was_cancelled {
            let object = (*this).real_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).cancel)(object);
        }
    }

    #[inline]
    pub unsafe fn block_until_complete(this: *mut Self) {
        // Join the handle pointed to by the deferred handle. This invalidates that
        // handle, but LazyCompileDispatcher still wants to be able to cancel the
        // job it posted, so clear the deferred handle to go back to relying on
        // was_cancelled for validity.
        let object = (*this).real_handle.arrow();
        ((**(object as *const *const JobHandleVtable)).join)(object);
        UniquePtrJobHandle::assign_mutrtcvoid(&raw mut (*this).real_handle, std::ptr::null_mut::<rt::c_void>());
    }

    #[inline]
    pub unsafe fn handle_is_valid(this: *mut Self) -> bool {
        !(*this).was_cancelled && (*this).real_handle.to_bool() && {
            let object = (*this).real_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).is_valid)(object)
        }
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
    pub idle_task: UniquePtrIdleTask,
    /// Protects idle_task.
    pub idle_task_mutex: Mutex,
    pub tracing_controller: *mut TracingController,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockForegroundTaskRunner {
    pub base: TaskRunner,
    pub platform: *mut MockPlatform,
}

impl MockForegroundTaskRunner {
    #[inline]
    pub unsafe fn new(platform: *mut MockPlatform) -> Self {
        let mut this = Self { base: TaskRunner::new(), platform };
        this.base.vptr = &raw const MOCK_FOREGROUND_TASK_RUNNER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn post_task_impl(this: *mut Self, mut p1: UniquePtrTask, p2: *const SourceLocation) {
        let _unnamed = rt::guard(&raw mut p1);
        unreachable!()
    }

    #[inline]
    pub unsafe fn post_non_nestable_task_impl(this: *mut Self, mut p1: UniquePtrTask, p2: *const SourceLocation) {
        let _unnamed = rt::guard(&raw mut p1);
        unreachable!()
    }

    #[inline]
    pub unsafe fn post_delayed_task_impl(this: *mut Self, mut p1: UniquePtrTask, p2: f64, p3: *const SourceLocation) {
        let _unnamed = rt::guard(&raw mut p1);
        unreachable!()
    }

    #[inline]
    pub unsafe fn post_idle_task_impl(this: *mut Self, mut task: UniquePtrIdleTask, p2: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(*this).platform).idle_task_mutex));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(eq_unique_ptr::<IdleTask, default_delete<IdleTask>>(
                        (*(*this).platform).idle_task,
                        std::ptr::null_mut::<rt::c_void>()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        309,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform_->idle_task_ == nullptr".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        UniquePtrIdleTask::assign_move::<(), ()>(&raw mut (*(*this).platform).idle_task, &raw mut task);
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn non_nestable_tasks_enabled(this: *const Self) -> bool { false }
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
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut Platform) = Platform::new();
        (*this).base.vptr = &raw const MOCK_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
        (*this).time = 0.0;
        (*this).time_step = 0.0;
        (*this).deferred_post_job = DeferredPostJob::new();
        (*this).idle_task = UniquePtrIdleTask::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        Mutex::construct(&raw mut (*this).idle_task_mutex);
        let object = V8::get_current_platform();
        (*this).tracing_controller = ((**(object as *const *const PlatformVtable)).get_tracing_controller)(object);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MOCK_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
        {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(DeferredPostJob::handle_is_valid(
                            &raw mut (*this).deferred_post_job
                        )),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                    .as_ptr(),
                                __size: 72,
                                _of: std::marker::PhantomData,
                            },
                            199,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"deferred_post_job_.HandleIsValid()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).idle_task_mutex));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<UniquePtrIdleTask, *mut rt::c_void>(
                    &raw mut gtest_ar,
                    c"idle_task_".as_ptr(),
                    c"nullptr".as_ptr(),
                    &raw const (*this).idle_task,
                    &std::ptr::null_mut::<rt::c_void>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            201,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        Mutex::destroy(&raw mut (*this).idle_task_mutex);
        UniquePtrIdleTask::destroy::<(), (), ()>(&raw mut (*this).idle_task);
        DeferredPostJob::destroy(&raw mut (*this).deferred_post_job);
        Platform::destroy(this as *mut Platform);
    }

    #[inline]
    pub unsafe fn get_page_allocator(this: *mut Self) -> *mut PageAllocator { unimplemented!() }

    #[inline]
    pub unsafe fn number_of_worker_threads(this: *mut Self) -> i32 { 1 }

    #[inline]
    pub unsafe fn get_foreground_task_runner(
        this: *mut Self,
        isolate: *mut v8_isolate::Isolate,
        priority: TaskPriority,
    ) -> shared_ptr<TaskRunner> {
        <shared_ptr<TaskRunner>>::from_shared_ptr_move_2::<MockForegroundTaskRunner>(
            &mut rt::scoped(make_shared::<*mut Self, MockForegroundTaskRunner, *mut Self>(this)).0,
        )
    }

    #[inline]
    pub unsafe fn post_task_on_worker_thread_impl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: UniquePtrTask,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        unreachable!()
    }

    #[inline]
    pub unsafe fn post_delayed_task_on_worker_thread_impl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: UniquePtrTask,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        unreachable!()
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(this: *mut Self, isolate: *mut v8_isolate::Isolate) -> bool { true }

    #[inline]
    pub unsafe fn create_job_impl(
        this: *mut Self,
        priority: TaskPriority,
        mut job_task: UniquePtrJobTask,
        location: *const SourceLocation,
    ) -> UniquePtrJobHandle {
        let _job_task = rt::guard(&raw mut job_task);
        DeferredPostJob::create_job(
            &raw mut (*this).deferred_post_job,
            priority,
            UniquePtrJobTask::new_move(&raw mut job_task),
        )
    }

    #[inline]
    pub unsafe fn monotonically_increasing_time(this: *mut Self) -> f64 {
        (*this).time += (*this).time_step;
        (*this).time
    }

    #[inline]
    pub unsafe fn current_clock_time_millis(this: *mut Self) -> f64 {
        (*this).time * TimeConstants::MILLISECONDS_PER_SECOND as f64
    }

    #[inline]
    pub unsafe fn get_tracing_controller(this: *mut Self) -> *mut TracingController { (*this).tracing_controller }

    #[inline]
    pub unsafe fn run_idle_task(this: *mut Self, deadline_in_seconds: f64, time_step: f64) {
        (*this).time_step = time_step;
        rt::scoped!(UniquePtrIdleTask, task = UniquePtrIdleTask::new());
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).idle_task_mutex));
            UniquePtrIdleTask::swap(&raw mut task, &raw mut (*this).idle_task);
        }
        let object = task.arrow();
        ((**(object as *const *const IdleTaskVtable)).run)(object, deadline_in_seconds);
    }

    #[inline]
    pub unsafe fn idle_task_pending(this: *mut Self) -> bool {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).idle_task_mutex));
        !eq_unique_ptr::<IdleTask, default_delete<IdleTask>>((*this).idle_task, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn job_task_pending(this: *mut Self) -> bool {
        DeferredPostJob::is_pending(&raw mut (*this).deferred_post_job)
    }

    #[inline]
    pub unsafe fn run_job_tasks_and_block(this: *mut Self, platform: *mut Platform) {
        DeferredPostJob::do_real_post_job(&raw mut (*this).deferred_post_job, platform);
        DeferredPostJob::block_until_complete(&raw mut (*this).deferred_post_job);
    }

    #[inline]
    pub unsafe fn run_job_tasks(this: *mut Self, platform: *mut Platform) {
        DeferredPostJob::do_real_post_job(&raw mut (*this).deferred_post_job, platform);
    }

    #[inline]
    pub unsafe fn block_until_complete(this: *mut Self) {
        DeferredPostJob::block_until_complete(&raw mut (*this).deferred_post_job);
    }

    #[inline]
    pub unsafe fn clear_idle_task(this: *mut Self) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).idle_task_mutex));
        rt::check!(
            !eq_unique_ptr::<IdleTask, default_delete<IdleTask>>((*this).idle_task, std::ptr::null_mut::<rt::c_void>()),
            v8_fatal,
            c"(idle_task_) != nullptr"
        );
        UniquePtrIdleTask::reset_idle_task(&raw mut (*this).idle_task, std::ptr::null_mut::<IdleTask>());
    }
}

impl MockForegroundTaskRunner {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TaskRunner::destroy(this as *mut TaskRunner); }
}

pub static MOCK_FOREGROUND_TASK_RUNNER_VTABLE: rt::Const<(rt::VTable<MockForegroundTaskRunnerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockForegroundTaskRunnerVtable {
            idle_tasks_enabled: MockForegroundTaskRunner::idle_tasks_enabled,
            non_nestable_tasks_enabled: MockForegroundTaskRunner::non_nestable_tasks_enabled,
            non_nestable_delayed_tasks_enabled: |p0| unsafe {
                TaskRunner::non_nestable_delayed_tasks_enabled(p0 as *const TaskRunner)
            },
            destroy: MockForegroundTaskRunner::destroy,
            delete: |p0| unsafe {
                MockForegroundTaskRunner::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            post_task_impl: |p0, p1, p2| unsafe {
                MockForegroundTaskRunner::post_task_impl(p0, rt::same_bytes(p1), p2)
            },
            post_non_nestable_task_impl: |p0, p1, p2| unsafe {
                MockForegroundTaskRunner::post_non_nestable_task_impl(p0, rt::same_bytes(p1), p2)
            },
            post_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                MockForegroundTaskRunner::post_delayed_task_impl(p0, rt::same_bytes(p1), p2, p3)
            },
            post_non_nestable_delayed_task_impl: |p0, p1, p2, p3| unsafe {
                TaskRunner::post_non_nestable_delayed_task_impl(p0 as *mut TaskRunner, rt::same_bytes(p1), p2, p3)
            },
            post_idle_task_impl: |p0, p1, p2| unsafe {
                MockForegroundTaskRunner::post_idle_task_impl(p0, rt::same_bytes(p1), p2)
            },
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
    pub create_boostable_priority_scope: unsafe fn(*mut MockPlatform) -> UniquePtrScopedBoostablePriority,
    pub create_blocking_scope: unsafe fn(*mut MockPlatform, i32) -> UniquePtrScopedBlockingCall,
    pub monotonically_increasing_time: unsafe fn(*mut MockPlatform) -> f64,
    pub current_clock_time_milliseconds: unsafe fn(*mut MockPlatform) -> isize,
    pub current_clock_time_millis: unsafe fn(*mut MockPlatform) -> f64,
    pub current_clock_time_milliseconds_high_resolution: unsafe fn(*mut MockPlatform) -> f64,
    pub get_stack_trace_printer: unsafe fn(*mut MockPlatform) -> Option<unsafe fn()>,
    pub get_tracing_controller: unsafe fn(*mut MockPlatform) -> *mut TracingController,
    pub dump_without_crashing: unsafe fn(*mut MockPlatform),
    pub get_high_allocation_throughput_observer: unsafe fn(*mut MockPlatform) -> *mut HighAllocationThroughputObserver,
    pub create_job_impl: unsafe fn(*mut MockPlatform, u8, usize, *const SourceLocation) -> UniquePtrJobHandle,
    pub post_task_on_worker_thread_impl: unsafe fn(*mut MockPlatform, u8, usize, *const SourceLocation),
    pub post_delayed_task_on_worker_thread_impl: unsafe fn(*mut MockPlatform, u8, usize, f64, *const SourceLocation),
}

impl rt::Destroy for MockPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockPlatform) { MockPlatform::destroy(this) }
}

pub static MOCK_PLATFORM_VTABLE: rt::Const<(rt::VTable<MockPlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MockPlatformVtable {
        destroy: MockPlatform::destroy,
        delete: |p0| unsafe {
            MockPlatform::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_page_allocator: MockPlatform::get_page_allocator,
        get_thread_isolated_allocator: |p0| unsafe { Platform::get_thread_isolated_allocator(p0 as *mut Platform) },
        get_zero_segment_size: |p0| unsafe { Platform::get_zero_segment_size(p0 as *mut Platform) },
        on_critical_memory_pressure: |p0| unsafe { Platform::on_critical_memory_pressure(p0 as *mut Platform) },
        number_of_worker_threads: MockPlatform::number_of_worker_threads,
        get_foreground_task_runner: |p0, p1, p2| unsafe {
            MockPlatform::get_foreground_task_runner(p0, p1, TaskPriority::task_priority(p2))
        },
        idle_tasks_enabled: MockPlatform::idle_tasks_enabled,
        create_boostable_priority_scope: |p0| unsafe { Platform::create_boostable_priority_scope(p0 as *mut Platform) },
        create_blocking_scope: |p0, p1| unsafe {
            Platform::create_blocking_scope(p0 as *mut Platform, BlockingType::blocking_type(p1))
        },
        monotonically_increasing_time: MockPlatform::monotonically_increasing_time,
        current_clock_time_milliseconds: |p0| unsafe { Platform::current_clock_time_milliseconds(p0 as *mut Platform) },
        current_clock_time_millis: MockPlatform::current_clock_time_millis,
        current_clock_time_milliseconds_high_resolution: |p0| unsafe {
            Platform::current_clock_time_milliseconds_high_resolution(p0 as *mut Platform)
        },
        get_stack_trace_printer: |p0| unsafe { Platform::get_stack_trace_printer(p0 as *mut Platform) },
        get_tracing_controller: MockPlatform::get_tracing_controller,
        dump_without_crashing: |p0| unsafe { Platform::dump_without_crashing(p0 as *mut Platform) },
        get_high_allocation_throughput_observer: |p0| unsafe {
            Platform::get_high_allocation_throughput_observer(p0 as *mut Platform)
        },
        create_job_impl: |p0, p1, p2, p3| unsafe {
            MockPlatform::create_job_impl(p0, TaskPriority::task_priority(p1), rt::same_bytes(p2), p3)
        },
        post_task_on_worker_thread_impl: |p0, p1, p2, p3| unsafe {
            MockPlatform::post_task_on_worker_thread_impl(p0, TaskPriority::task_priority(p1), rt::same_bytes(p2), p3)
        },
        post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| unsafe {
            MockPlatform::post_delayed_task_on_worker_thread_impl(
                p0,
                TaskPriority::task_priority(p1),
                rt::same_bytes(p2),
                p3,
                p4,
            )
        },
    },
},));

impl New<*mut MockPlatform, false, (), (), (), false> for MockForegroundTaskRunner {
    #[inline(always)]
    unsafe fn new(platform: *mut MockPlatform) -> Self { MockForegroundTaskRunner::new(platform) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestConstructTest {
    pub base: LazyCompileDispatcherTest,
}

impl LazyCompileDispatcherTestConstructTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(dispatcher = LazyCompileDispatcher::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), platform as *mut Platform, (*V8_FLAGS.p()).stack_size.to_i32() as usize));
        LazyCompileDispatcher::abort_all(dispatcher);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLazyCompileDispatcherTestConstructTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Construct".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    338,
                );
                t_2.live()
            },
            get_type_id_lazy_compile_dispatcher_test(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                338,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                338,
            ),
            UniquePtrLazyCompileDispatcherTestConstructTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LazyCompileDispatcherTestConstructTest>>(TestFactoryImplVtable::<LazyCompileDispatcherTestConstructTest>::new_lazy_compile_dispatcher_test_construct_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTestConstructTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LazyCompileDispatcherTest::construct(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LAZY_COMPILE_DISPATCHER_TEST_CONSTRUCT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LazyCompileDispatcherTest::destroy(this as *mut LazyCompileDispatcherTest);
    }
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
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTestConstructTestVtable {
        destroy: LazyCompileDispatcherTestConstructTest::destroy,
        delete: |p0| unsafe {
            LazyCompileDispatcherTestConstructTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LazyCompileDispatcherTestConstructTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestIsEnqueuedTest {
    pub base: LazyCompileDispatcherTest,
}

impl LazyCompileDispatcherTestIsEnqueuedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(dispatcher = LazyCompileDispatcher::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), platform as *mut Platform, (*V8_FLAGS.p()).stack_size.to_i32() as usize));
        let shared = create_shared_function_info(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ScriptResource>());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        350,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        351,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(dispatcher, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), shared);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        355,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcher::abort_all(dispatcher);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        358,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::idle_task_pending(platform)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        360,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::job_task_pending(platform)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        361,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_IS_ENQUEUED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_is_enqueued_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_IS_ENQUEUED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLazyCompileDispatcherTestIsEnqueuedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsEnqueued".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    344,
                );
                t_2.live()
            },
            get_type_id_lazy_compile_dispatcher_test(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                344,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                344,
            ),
            UniquePtrLazyCompileDispatcherTestIsEnqueuedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LazyCompileDispatcherTestIsEnqueuedTest>>(TestFactoryImplVtable::<LazyCompileDispatcherTestIsEnqueuedTest>::new_lazy_compile_dispatcher_test_is_enqueued_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTestIsEnqueuedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LazyCompileDispatcherTest::construct(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LAZY_COMPILE_DISPATCHER_TEST_IS_ENQUEUED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LazyCompileDispatcherTest::destroy(this as *mut LazyCompileDispatcherTest);
    }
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
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTestIsEnqueuedTestVtable {
        destroy: LazyCompileDispatcherTestIsEnqueuedTest::destroy,
        delete: |p0| unsafe {
            LazyCompileDispatcherTestIsEnqueuedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LazyCompileDispatcherTestIsEnqueuedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestFinishNowTest {
    pub base: LazyCompileDispatcherTest,
}

impl LazyCompileDispatcherTestFinishNowTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(dispatcher = LazyCompileDispatcher::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), platform as *mut Platform, (*V8_FLAGS.p()).stack_size.to_i32() as usize));
        let shared = create_shared_function_info(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ScriptResource>());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        370,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(dispatcher, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), shared);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::finish_now(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        374,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.FinishNow(shared)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // Finishing removes the SFI from the queue.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        376,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        377,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::idle_task_pending(platform)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        379,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcher::abort_all(dispatcher);
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_FINISH_NOW_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_finish_now_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_FINISH_NOW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLazyCompileDispatcherTestFinishNowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FinishNow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    364,
                );
                t_2.live()
            },
            get_type_id_lazy_compile_dispatcher_test(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                364,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                364,
            ),
            UniquePtrLazyCompileDispatcherTestFinishNowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LazyCompileDispatcherTestFinishNowTest>>(TestFactoryImplVtable::<LazyCompileDispatcherTestFinishNowTest>::new_lazy_compile_dispatcher_test_finish_now_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTestFinishNowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LazyCompileDispatcherTest::construct(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LAZY_COMPILE_DISPATCHER_TEST_FINISH_NOW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LazyCompileDispatcherTest::destroy(this as *mut LazyCompileDispatcherTest);
    }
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
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTestFinishNowTestVtable {
        destroy: LazyCompileDispatcherTestFinishNowTest::destroy,
        delete: |p0| unsafe {
            LazyCompileDispatcherTestFinishNowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LazyCompileDispatcherTestFinishNowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestCompileAndFinalizeTest {
    pub base: LazyCompileDispatcherTest,
}

impl LazyCompileDispatcherTestCompileAndFinalizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(dispatcher = LazyCompileDispatcher::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), platform as *mut Platform, (*V8_FLAGS.p()).stack_size.to_i32() as usize));
        let shared = create_shared_function_info(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ScriptResource>());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        389,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::idle_task_pending(platform)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        390,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(dispatcher, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), shared);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::job_task_pending(platform)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        393,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // Run compile steps.
        MockPlatform::run_job_tasks_and_block(platform, V8::get_current_platform());
        // Since we haven't yet finalized the job, it should be enqueued for
        // finalization and waiting for an idle task.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        400,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::idle_task_pending(platform)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        401,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        MockPlatform::run_idle_task(platform, 1000.0, 0.0);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        404,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        405,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::job_task_pending(platform)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        406,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::idle_task_pending(platform)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        407,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcher::abort_all(dispatcher);
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_COMPILE_AND_FINALIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_compile_and_finalize_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_COMPILE_AND_FINALIZE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLazyCompileDispatcherTestCompileAndFinalizeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileAndFinalize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    383,
                );
                t_2.live()
            },
            get_type_id_lazy_compile_dispatcher_test(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                383,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                383,
            ),
            UniquePtrLazyCompileDispatcherTestCompileAndFinalizeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LazyCompileDispatcherTestCompileAndFinalizeTest>>(TestFactoryImplVtable::<LazyCompileDispatcherTestCompileAndFinalizeTest>::new_lazy_compile_dispatcher_test_compile_and_finalize_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTestCompileAndFinalizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LazyCompileDispatcherTest::construct(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LAZY_COMPILE_DISPATCHER_TEST_COMPILE_AND_FINALIZE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LazyCompileDispatcherTest::destroy(this as *mut LazyCompileDispatcherTest);
    }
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
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTestCompileAndFinalizeTestVtable {
        destroy: LazyCompileDispatcherTestCompileAndFinalizeTest::destroy,
        delete: |p0| unsafe {
            LazyCompileDispatcherTestCompileAndFinalizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LazyCompileDispatcherTestCompileAndFinalizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestIdleTaskNoIdleTimeTest {
    pub base: LazyCompileDispatcherTest,
}

impl LazyCompileDispatcherTestIdleTaskNoIdleTimeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(dispatcher = LazyCompileDispatcher::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), platform as *mut Platform, (*V8_FLAGS.p()).stack_size.to_i32() as usize));
        let shared = create_shared_function_info(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ScriptResource>());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        417,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::idle_task_pending(platform)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        418,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(dispatcher, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), shared);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"1u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).pending_background_jobs),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        423,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.finalizable_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).finalizable_jobs),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        424,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // Run compile steps.
        MockPlatform::run_job_tasks_and_block(platform, V8::get_current_platform());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).pending_background_jobs),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        431,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.finalizable_jobs_.size()".as_ptr(),
                c"1u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).finalizable_jobs),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        432,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<atomic<JobState, AtomicBaseJobState>, JobState>(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared, base::MutexGuard(&dispatcher.mutex_))->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                &raw const (*LazyCompileDispatcher::get_job_for(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::from_handle(shared),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex)).0,
                ))
                .state,
                &JobState::ReadyToFinalize,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        435,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::idle_task_pending(platform)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        436,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // Grant no idle time and have time advance beyond it in one step.
        MockPlatform::run_idle_task(platform, 0.0, 1.0);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        441,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        442,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::idle_task_pending(platform)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        443,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // Job should be ready to finalize.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).pending_background_jobs),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        446,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<atomic<JobState, AtomicBaseJobState>, JobState>(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared, base::MutexGuard(&dispatcher.mutex_))->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                &raw const (*LazyCompileDispatcher::get_job_for(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::from_handle(shared),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex)).0,
                ))
                .state,
                &JobState::ReadyToFinalize,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        450,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // Now grant a lot of idle time and freeze time.
        MockPlatform::run_idle_task(platform, 1000.0, 0.0);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        455,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        456,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::idle_task_pending(platform)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        457,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::job_task_pending(platform)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        458,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcher::abort_all(dispatcher);
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_NO_IDLE_TIME_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_idle_task_no_idle_time_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_NO_IDLE_TIME_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLazyCompileDispatcherTestIdleTaskNoIdleTimeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IdleTaskNoIdleTime".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    411,
                );
                t_2.live()
            },
            get_type_id_lazy_compile_dispatcher_test(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                411,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                411,
            ),
            UniquePtrLazyCompileDispatcherTestIdleTaskNoIdleTimeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LazyCompileDispatcherTestIdleTaskNoIdleTimeTest>>(TestFactoryImplVtable::<LazyCompileDispatcherTestIdleTaskNoIdleTimeTest>::new_lazy_compile_dispatcher_test_idle_task_no_idle_time_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTestIdleTaskNoIdleTimeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LazyCompileDispatcherTest::construct(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_NO_IDLE_TIME_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LazyCompileDispatcherTest::destroy(this as *mut LazyCompileDispatcherTest);
    }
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
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTestIdleTaskNoIdleTimeTestVtable {
        destroy: LazyCompileDispatcherTestIdleTaskNoIdleTimeTest::destroy,
        delete: |p0| unsafe {
            LazyCompileDispatcherTestIdleTaskNoIdleTimeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LazyCompileDispatcherTestIdleTaskNoIdleTimeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestIdleTaskSmallIdleTimeTest {
    pub base: LazyCompileDispatcherTest,
}

impl LazyCompileDispatcherTestIdleTaskSmallIdleTimeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(dispatcher = LazyCompileDispatcher::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), platform as *mut Platform, (*V8_FLAGS.p()).stack_size.to_i32() as usize));
        let shared_1 = create_shared_function_info(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ScriptResource>());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared_1.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        468,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_1->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let shared_2 = create_shared_function_info(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ScriptResource>());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared_2.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        471,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_2->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(dispatcher, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), shared_1);
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(dispatcher, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), shared_2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"2u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).pending_background_jobs),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        477,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.finalizable_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).finalizable_jobs),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        478,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // Run compile steps.
        MockPlatform::run_job_tasks_and_block(platform, V8::get_current_platform());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).pending_background_jobs),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        485,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.finalizable_jobs_.size()".as_ptr(),
                c"2u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).finalizable_jobs),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        486,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<atomic<JobState, AtomicBaseJobState>, JobState>(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared_1, base::MutexGuard(&dispatcher.mutex_)) ->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                &raw const (*LazyCompileDispatcher::get_job_for(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::from_handle(shared_1),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex)).0,
                ))
                .state,
                &JobState::ReadyToFinalize,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        490,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<atomic<JobState, AtomicBaseJobState>, JobState>(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared_2, base::MutexGuard(&dispatcher.mutex_)) ->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                &raw const (*LazyCompileDispatcher::get_job_for(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::from_handle(shared_2),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex)).0,
                ))
                .state,
                &JobState::ReadyToFinalize,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        494,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::idle_task_pending(platform)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        495,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // Grant a small anount of idle time and have time advance beyond it in one
        // step.
        MockPlatform::run_idle_task(platform, 2.0, 1.0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).pending_background_jobs),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        503,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.finalizable_jobs_.size()".as_ptr(),
                c"1u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).finalizable_jobs),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        504,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        if LazyCompileDispatcher::is_enqueued(dispatcher, DirectHandle::<SharedFunctionInfo>::from_handle(shared_1)) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<atomic<JobState, AtomicBaseJobState>, JobState>(
                    &raw mut gtest_ar,
                    c"dispatcher.GetJobFor(shared_1, base::MutexGuard(&dispatcher.mutex_)) ->state".as_ptr(),
                    c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                    &raw const (*LazyCompileDispatcher::get_job_for(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared_1),
                        &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex)).0,
                    ))
                    .state,
                    &JobState::ReadyToFinalize,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            509,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
        } else {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<atomic<JobState, AtomicBaseJobState>, JobState>(
                    &raw mut gtest_ar,
                    c"dispatcher.GetJobFor(shared_2, base::MutexGuard(&dispatcher.mutex_)) ->state".as_ptr(),
                    c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                    &raw const (*LazyCompileDispatcher::get_job_for(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared_2),
                        &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex)).0,
                    ))
                    .state,
                    &JobState::ReadyToFinalize,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            514,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_bool(
                &raw mut gtest_ar,
                c"dispatcher.IsEnqueued(shared_1)".as_ptr(),
                c"dispatcher.IsEnqueued(shared_2)".as_ptr(),
                &LazyCompileDispatcher::is_enqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::from_handle(shared_1),
                ),
                &LazyCompileDispatcher::is_enqueued(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::from_handle(shared_2),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        516,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_bool(
                &raw mut gtest_ar,
                c"shared_1->is_compiled()".as_ptr(),
                c"shared_2->is_compiled()".as_ptr(),
                &SharedFunctionInfo::is_compiled(shared_1.arrow().arrow()),
                &SharedFunctionInfo::is_compiled(shared_2.arrow().arrow()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        517,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::idle_task_pending(platform)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        518,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // Now grant a lot of idle time and freeze time.
        MockPlatform::run_idle_task(platform, 1000.0, 0.0);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared_1)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        523,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared_1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared_2)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        524,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared_2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared_1.arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        525,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_1->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared_2.arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        526,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_2->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::idle_task_pending(platform)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        527,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::job_task_pending(platform)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        528,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcher::abort_all(dispatcher);
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_SMALL_IDLE_TIME_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_idle_task_small_idle_time_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_SMALL_IDLE_TIME_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLazyCompileDispatcherTestIdleTaskSmallIdleTimeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IdleTaskSmallIdleTime".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    462,
                );
                t_2.live()
            },
            get_type_id_lazy_compile_dispatcher_test(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                462,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                462,
            ),
            UniquePtrLazyCompileDispatcherTestIdleTaskSmallIdleTimeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LazyCompileDispatcherTestIdleTaskSmallIdleTimeTest>>(TestFactoryImplVtable::<LazyCompileDispatcherTestIdleTaskSmallIdleTimeTest>::new_lazy_compile_dispatcher_test_idle_task_small_idle_time_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTestIdleTaskSmallIdleTimeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LazyCompileDispatcherTest::construct(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_SMALL_IDLE_TIME_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LazyCompileDispatcherTest::destroy(this as *mut LazyCompileDispatcherTest);
    }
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
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTestIdleTaskSmallIdleTimeTestVtable {
        destroy: LazyCompileDispatcherTestIdleTaskSmallIdleTimeTest::destroy,
        delete: |p0| unsafe {
            LazyCompileDispatcherTestIdleTaskSmallIdleTimeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LazyCompileDispatcherTestIdleTaskSmallIdleTimeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestIdleTaskExceptionTest {
    pub base: LazyCompileDispatcherTest,
}

impl LazyCompileDispatcherTestIdleTaskExceptionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(dispatcher = LazyCompileDispatcher::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), platform as *mut Platform, 50));
        rt::object!(
            basic_string<i8>,
            raw_script = <basic_string<i8>>::construct_with_s(c"(x) { var a = ".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        for _ in 0..1000i32 {
            // Alternate + and - to avoid n-ary operation nodes.
            <basic_string<i8>>::add_assign_2(raw_script, c"'x' + 'x' - ".as_ptr());
        }
        <basic_string<i8>>::add_assign_2(raw_script, c" 'x'; };".as_ptr());
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(
                <basic_string<i8>>::c_str(raw_script),
                rt::strlen(<basic_string<i8>>::c_str(raw_script)),
                js_parameter_count(1) as u16,
            ),
        );
        let shared = create_shared_function_info(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), script);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        546,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(dispatcher, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), shared);
        // Run compile steps and finalize.
        MockPlatform::run_job_tasks_and_block(platform, V8::get_current_platform());
        MockPlatform::run_idle_task(platform, 1000.0, 0.0);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        554,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        555,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        Isolate::has_exception(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        ))
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        556,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_isolate()->has_exception()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcher::abort_all(dispatcher);
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_EXCEPTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_idle_task_exception_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_EXCEPTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLazyCompileDispatcherTestIdleTaskExceptionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IdleTaskException".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    532,
                );
                t_2.live()
            },
            get_type_id_lazy_compile_dispatcher_test(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                532,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                532,
            ),
            UniquePtrLazyCompileDispatcherTestIdleTaskExceptionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LazyCompileDispatcherTestIdleTaskExceptionTest>>(TestFactoryImplVtable::<LazyCompileDispatcherTestIdleTaskExceptionTest>::new_lazy_compile_dispatcher_test_idle_task_exception_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTestIdleTaskExceptionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LazyCompileDispatcherTest::construct(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_EXCEPTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LazyCompileDispatcherTest::destroy(this as *mut LazyCompileDispatcherTest);
    }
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
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTestIdleTaskExceptionTestVtable {
        destroy: LazyCompileDispatcherTestIdleTaskExceptionTest::destroy,
        delete: |p0| unsafe {
            LazyCompileDispatcherTestIdleTaskExceptionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LazyCompileDispatcherTestIdleTaskExceptionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestFinishNowWithWorkerTaskTest {
    pub base: LazyCompileDispatcherTest,
}

impl LazyCompileDispatcherTestFinishNowWithWorkerTaskTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(dispatcher = LazyCompileDispatcher::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), platform as *mut Platform, (*V8_FLAGS.p()).stack_size.to_i32() as usize));
        let shared = create_shared_function_info(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ScriptResource>());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        566,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(dispatcher, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), shared);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        570,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        571,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"1u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).pending_background_jobs),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        573,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.finalizable_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).finalizable_jobs),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        574,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_job_state(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared, base::MutexGuard(&dispatcher.mutex_))->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                &raw const (*LazyCompileDispatcher::get_job_for(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::from_handle(shared),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex)).0,
                ))
                .state,
                &JobState::ReadyToFinalize,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        577,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::job_task_pending(platform)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        578,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // This does not block, but races with the finish_now() call below.
        MockPlatform::run_job_tasks(platform, V8::get_current_platform());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::finish_now(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        583,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.FinishNow(shared)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // Finishing removes the SFI from the queue.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        585,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        587,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        if MockPlatform::idle_task_pending(platform) {
            MockPlatform::clear_idle_task(platform);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::job_task_pending(platform)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        589,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcher::abort_all(dispatcher);
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_FINISH_NOW_WITH_WORKER_TASK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_finish_now_with_worker_task_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_FINISH_NOW_WITH_WORKER_TASK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLazyCompileDispatcherTestFinishNowWithWorkerTaskTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FinishNowWithWorkerTask".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    560,
                );
                t_2.live()
            },
            get_type_id_lazy_compile_dispatcher_test(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                560,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                560,
            ),
            UniquePtrLazyCompileDispatcherTestFinishNowWithWorkerTaskTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LazyCompileDispatcherTestFinishNowWithWorkerTaskTest>>(TestFactoryImplVtable::<LazyCompileDispatcherTestFinishNowWithWorkerTaskTest>::new_lazy_compile_dispatcher_test_finish_now_with_worker_task_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTestFinishNowWithWorkerTaskTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LazyCompileDispatcherTest::construct(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LAZY_COMPILE_DISPATCHER_TEST_FINISH_NOW_WITH_WORKER_TASK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LazyCompileDispatcherTest::destroy(this as *mut LazyCompileDispatcherTest);
    }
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
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTestFinishNowWithWorkerTaskTestVtable {
        destroy: LazyCompileDispatcherTestFinishNowWithWorkerTaskTest::destroy,
        delete: |p0| unsafe {
            LazyCompileDispatcherTestFinishNowWithWorkerTaskTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LazyCompileDispatcherTestFinishNowWithWorkerTaskTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestIdleTaskMultipleJobsTest {
    pub base: LazyCompileDispatcherTest,
}

impl LazyCompileDispatcherTestIdleTaskMultipleJobsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(dispatcher = LazyCompileDispatcher::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), platform as *mut Platform, (*V8_FLAGS.p()).stack_size.to_i32() as usize));
        let shared_1 = create_shared_function_info(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ScriptResource>());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared_1.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        599,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_1->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let shared_2 = create_shared_function_info(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ScriptResource>());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared_2.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        602,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_2->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(dispatcher, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), shared_1);
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(dispatcher, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), shared_2);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared_1)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        607,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared_1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared_2)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        608,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared_2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // Run compile steps and finalize.
        MockPlatform::run_job_tasks_and_block(platform, V8::get_current_platform());
        MockPlatform::run_idle_task(platform, 1000.0, 0.0);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared_1)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        614,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared_1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared_2)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        615,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared_2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared_1.arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        616,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_1->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared_2.arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        617,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_2->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::idle_task_pending(platform)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        618,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::job_task_pending(platform)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        619,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcher::abort_all(dispatcher);
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_MULTIPLE_JOBS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_idle_task_multiple_jobs_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_MULTIPLE_JOBS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLazyCompileDispatcherTestIdleTaskMultipleJobsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IdleTaskMultipleJobs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    593,
                );
                t_2.live()
            },
            get_type_id_lazy_compile_dispatcher_test(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                593,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                593,
            ),
            UniquePtrLazyCompileDispatcherTestIdleTaskMultipleJobsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LazyCompileDispatcherTestIdleTaskMultipleJobsTest>>(TestFactoryImplVtable::<LazyCompileDispatcherTestIdleTaskMultipleJobsTest>::new_lazy_compile_dispatcher_test_idle_task_multiple_jobs_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTestIdleTaskMultipleJobsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LazyCompileDispatcherTest::construct(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LAZY_COMPILE_DISPATCHER_TEST_IDLE_TASK_MULTIPLE_JOBS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LazyCompileDispatcherTest::destroy(this as *mut LazyCompileDispatcherTest);
    }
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
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTestIdleTaskMultipleJobsTestVtable {
        destroy: LazyCompileDispatcherTestIdleTaskMultipleJobsTest::destroy,
        delete: |p0| unsafe {
            LazyCompileDispatcherTestIdleTaskMultipleJobsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LazyCompileDispatcherTestIdleTaskMultipleJobsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestFinishNowExceptionTest {
    pub base: LazyCompileDispatcherTest,
}

impl LazyCompileDispatcherTestFinishNowExceptionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(dispatcher = LazyCompileDispatcher::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), platform as *mut Platform, 50));
        rt::object!(
            basic_string<i8>,
            raw_script = <basic_string<i8>>::construct_with_s(c"(x) { var a = ".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        for _ in 0..1000i32 {
            // Alternate + and - to avoid n-ary operation nodes.
            <basic_string<i8>>::add_assign_2(raw_script, c"'x' + 'x' - ".as_ptr());
        }
        <basic_string<i8>>::add_assign_2(raw_script, c" 'x'; };".as_ptr());
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(
                <basic_string<i8>>::c_str(raw_script),
                rt::strlen(<basic_string<i8>>::c_str(raw_script)),
                js_parameter_count(1) as u16,
            ),
        );
        let shared = create_shared_function_info(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), script);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        637,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(dispatcher, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), shared);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::finish_now(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        641,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.FinishNow(shared)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        643,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        644,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        Isolate::has_exception(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        ))
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        645,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_isolate()->has_exception()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        Isolate::clear_exception(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::idle_task_pending(platform)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        648,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcher::abort_all(dispatcher);
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_FINISH_NOW_EXCEPTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_finish_now_exception_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_FINISH_NOW_EXCEPTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLazyCompileDispatcherTestFinishNowExceptionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FinishNowException".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    623,
                );
                t_2.live()
            },
            get_type_id_lazy_compile_dispatcher_test(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                623,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                623,
            ),
            UniquePtrLazyCompileDispatcherTestFinishNowExceptionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LazyCompileDispatcherTestFinishNowExceptionTest>>(TestFactoryImplVtable::<LazyCompileDispatcherTestFinishNowExceptionTest>::new_lazy_compile_dispatcher_test_finish_now_exception_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTestFinishNowExceptionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LazyCompileDispatcherTest::construct(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LAZY_COMPILE_DISPATCHER_TEST_FINISH_NOW_EXCEPTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LazyCompileDispatcherTest::destroy(this as *mut LazyCompileDispatcherTest);
    }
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
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTestFinishNowExceptionTestVtable {
        destroy: LazyCompileDispatcherTestFinishNowExceptionTest::destroy,
        delete: |p0| unsafe {
            LazyCompileDispatcherTestFinishNowExceptionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LazyCompileDispatcherTestFinishNowExceptionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestAbortJobNotStartedTest {
    pub base: LazyCompileDispatcherTest,
}

impl LazyCompileDispatcherTestAbortJobNotStartedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(dispatcher = LazyCompileDispatcher::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), platform as *mut Platform, (*V8_FLAGS.p()).stack_size.to_i32() as usize));
        let shared = create_shared_function_info(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ScriptResource>());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        658,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(dispatcher, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), shared);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        662,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"1u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).pending_background_jobs),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        664,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.finalizable_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).finalizable_jobs),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        665,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_job_state(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared, base::MutexGuard(&dispatcher.mutex_))->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                &raw const (*LazyCompileDispatcher::get_job_for(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::from_handle(shared),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex)).0,
                ))
                .state,
                &JobState::ReadyToFinalize,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        668,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::job_task_pending(platform)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        669,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcher::abort_job(dispatcher, DirectHandle::<SharedFunctionInfo>::from_handle(shared));
        // Aborting removes the job from the queue.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        674,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::idle_task_pending(platform)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        675,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcher::abort_all(dispatcher);
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_ABORT_JOB_NOT_STARTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_abort_job_not_started_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_ABORT_JOB_NOT_STARTED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLazyCompileDispatcherTestAbortJobNotStartedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AbortJobNotStarted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    652,
                );
                t_2.live()
            },
            get_type_id_lazy_compile_dispatcher_test(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                652,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                652,
            ),
            UniquePtrLazyCompileDispatcherTestAbortJobNotStartedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LazyCompileDispatcherTestAbortJobNotStartedTest>>(TestFactoryImplVtable::<LazyCompileDispatcherTestAbortJobNotStartedTest>::new_lazy_compile_dispatcher_test_abort_job_not_started_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTestAbortJobNotStartedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LazyCompileDispatcherTest::construct(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LAZY_COMPILE_DISPATCHER_TEST_ABORT_JOB_NOT_STARTED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LazyCompileDispatcherTest::destroy(this as *mut LazyCompileDispatcherTest);
    }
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
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTestAbortJobNotStartedTestVtable {
        destroy: LazyCompileDispatcherTestAbortJobNotStartedTest::destroy,
        delete: |p0| unsafe {
            LazyCompileDispatcherTestAbortJobNotStartedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LazyCompileDispatcherTestAbortJobNotStartedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestAbortJobAlreadyStartedTest {
    pub base: LazyCompileDispatcherTest,
}

impl LazyCompileDispatcherTestAbortJobAlreadyStartedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(dispatcher = LazyCompileDispatcher::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), platform as *mut Platform, (*V8_FLAGS.p()).stack_size.to_i32() as usize));
        let shared = create_shared_function_info(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ScriptResource>());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        685,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(dispatcher, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), shared);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        689,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"1u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).pending_background_jobs),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        691,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.finalizable_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).finalizable_jobs),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        692,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_job_state(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared, base::MutexGuard(&dispatcher.mutex_))->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                &raw const (*LazyCompileDispatcher::get_job_for(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::from_handle(shared),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex)).0,
                ))
                .state,
                &JobState::ReadyToFinalize,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        695,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::job_task_pending(platform)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        696,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // Have dispatcher block on the background thread when running the job.
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex));
            AtomicValue::<bool>::set_value::<AtomicValueCastHelper<bool>>(
                &raw mut (*dispatcher).block_for_testing,
                true,
            );
        }
        // Start background thread and wait until it is about to run the job.
        MockPlatform::run_job_tasks(platform, V8::get_current_platform());
        while AtomicValue::<bool>::value_2(&raw const (*dispatcher).block_for_testing) {}
        // Now abort while dispatcher is in the middle of running the job.
        LazyCompileDispatcher::abort_job(dispatcher, DirectHandle::<SharedFunctionInfo>::from_handle(shared));
        // Unblock background thread, and wait for job to complete.
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex));
            Semaphore::signal(&raw mut (*dispatcher).semaphore_for_testing);
        }
        MockPlatform::block_until_complete(platform);
        // Job should have finished running and then been aborted.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        720,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).pending_background_jobs),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        722,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.finalizable_jobs_.size()".as_ptr(),
                c"1u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).finalizable_jobs),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        723,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<atomic<JobState, AtomicBaseJobState>, JobState>(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared, base::MutexGuard(&dispatcher.mutex_))->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kAborted".as_ptr(),
                &raw const (*LazyCompileDispatcher::get_job_for(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::from_handle(shared),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex)).0,
                ))
                .state,
                &JobState::Aborted,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        726,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::job_task_pending(platform)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        727,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::idle_task_pending(platform)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        728,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // Runt the pending idle task
        MockPlatform::run_idle_task(platform, 1000.0, 0.0);
        // Aborting removes the SFI from the queue.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        734,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::idle_task_pending(platform)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        735,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::job_task_pending(platform)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        736,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcher::abort_all(dispatcher);
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_ABORT_JOB_ALREADY_STARTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_abort_job_already_started_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_ABORT_JOB_ALREADY_STARTED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLazyCompileDispatcherTestAbortJobAlreadyStartedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AbortJobAlreadyStarted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    679,
                );
                t_2.live()
            },
            get_type_id_lazy_compile_dispatcher_test(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                679,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                679,
            ),
            UniquePtrLazyCompileDispatcherTestAbortJobAlreadyStartedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LazyCompileDispatcherTestAbortJobAlreadyStartedTest>>(TestFactoryImplVtable::<LazyCompileDispatcherTestAbortJobAlreadyStartedTest>::new_lazy_compile_dispatcher_test_abort_job_already_started_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTestAbortJobAlreadyStartedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LazyCompileDispatcherTest::construct(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LAZY_COMPILE_DISPATCHER_TEST_ABORT_JOB_ALREADY_STARTED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LazyCompileDispatcherTest::destroy(this as *mut LazyCompileDispatcherTest);
    }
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
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTestAbortJobAlreadyStartedTestVtable {
        destroy: LazyCompileDispatcherTestAbortJobAlreadyStartedTest::destroy,
        delete: |p0| unsafe {
            LazyCompileDispatcherTestAbortJobAlreadyStartedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LazyCompileDispatcherTestAbortJobAlreadyStartedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest {
    pub base: LazyCompileDispatcherTest,
}

impl LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Use the real dispatcher so that compile_lazy checks the same one for
        // enqueued functions.
        let dispatcher = Isolate::lazy_compile_dispatcher(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let script = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(RAW_SCRIPT.p() as *const i8, 37, js_parameter_count(0) as u16),
        );
        let f = WithInternalIsolateMixinTestWithContext::run_js_external_one_byte_string_resource(
            this as *mut WithInternalIsolateMixinTestWithContext,
            script as *mut ExternalOneByteStringResource,
        );
        let shared = Handle::<SharedFunctionInfo>::with_object(JSFunction::shared(f.arrow().arrow().arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        750,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(dispatcher, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), shared);
        // Now force the function to run and ensure compile_lazy finished and dequeues
        // it from the dispatcher.
        WithInternalIsolateMixinTestWithContext::run_js(
            this as *mut WithInternalIsolateMixinTestWithContext,
            c"lazy();".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared.arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        757,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        758,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher->IsEnqueued(shared)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_COMPILE_LAZY_FINISHES_DISPATCHER_JOB_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_compile_lazy_finishes_dispatcher_job_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_COMPILE_LAZY_FINISHES_DISPATCHER_JOB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileLazyFinishesDispatcherJob".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    740,
                );
                t_2.live()
            },
            get_type_id_lazy_compile_dispatcher_test(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                740,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                740,
            ),
            UniquePtrLazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest>>(TestFactoryImplVtable::<LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest>::new_lazy_compile_dispatcher_test_compile_lazy_finishes_dispatcher_job_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static RAW_SCRIPT: rt::Const<[i8; 38]> = rt::Const::new(rt::chars(b"function lazy() { return 42; }; lazy;"));

impl LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LazyCompileDispatcherTest::construct(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LAZY_COMPILE_DISPATCHER_TEST_COMPILE_LAZY_FINISHES_DISPATCHER_JOB_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LazyCompileDispatcherTest::destroy(this as *mut LazyCompileDispatcherTest);
    }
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
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTestVtable {
        destroy: LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest::destroy,
        delete: |p0| unsafe {
            LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LazyCompileDispatcherTestCompileLazyFinishesDispatcherJobTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest {
    pub base: LazyCompileDispatcherTest,
}

impl LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Use the real dispatcher so that compile_lazy checks the same one for
        // enqueued functions.
        let dispatcher = Isolate::lazy_compile_dispatcher(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let source_2 = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(RAW_SOURCE_2.p() as *const i8, 39, js_parameter_count(0) as u16),
        );
        let lazy2 = WithInternalIsolateMixinTestWithContext::run_js_external_one_byte_string_resource(
            this as *mut WithInternalIsolateMixinTestWithContext,
            source_2 as *mut ExternalOneByteStringResource,
        );
        let shared_2 = Handle::<SharedFunctionInfo>::with_object(JSFunction::shared(lazy2.arrow().arrow().arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared_2.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        771,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_2->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let source_1 = rt::new_at(
            rt::operator_new(size_of::<ScriptResource>()) as *mut ScriptResource,
            ScriptResource::new(RAW_SOURCE_1.p() as *const i8, 44, js_parameter_count(0) as u16),
        );
        let lazy1 = WithInternalIsolateMixinTestWithContext::run_js_external_one_byte_string_resource(
            this as *mut WithInternalIsolateMixinTestWithContext,
            source_1 as *mut ExternalOneByteStringResource,
        );
        let shared_1 = Handle::<SharedFunctionInfo>::with_object(JSFunction::shared(lazy1.arrow().arrow().arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared_1.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        778,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_1->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(dispatcher, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), shared_1);
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(dispatcher, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), shared_2);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared_1)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        783,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher->IsEnqueued(shared_1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared_2)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        784,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher->IsEnqueued(shared_2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        WithInternalIsolateMixinTestWithContext::run_js(
            this as *mut WithInternalIsolateMixinTestWithContext,
            c"lazy1();".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared_1.arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        787,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_1->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared_2.arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        788,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_2->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared_1)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        789,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher->IsEnqueued(shared_1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared_2)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        790,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher->IsEnqueued(shared_2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_COMPILE_LAZY2_FINISHES_DISPATCHER_JOB_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_compile_lazy2_finishes_dispatcher_job_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_COMPILE_LAZY2_FINISHES_DISPATCHER_JOB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileLazy2FinishesDispatcherJob".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    761,
                );
                t_2.live()
            },
            get_type_id_lazy_compile_dispatcher_test(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                761,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                761,
            ),
            UniquePtrLazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest>>(TestFactoryImplVtable::<LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest>::new_lazy_compile_dispatcher_test_compile_lazy2_finishes_dispatcher_job_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static RAW_SOURCE_2: rt::Const<[i8; 40]> = rt::Const::new(rt::chars(b"function lazy2() { return 42; }; lazy2;"));

pub static RAW_SOURCE_1: rt::Const<[i8; 45]> =
    rt::Const::new(rt::chars(b"function lazy1() { return lazy2(); }; lazy1;"));

impl LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LazyCompileDispatcherTest::construct(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LAZY_COMPILE_DISPATCHER_TEST_COMPILE_LAZY2_FINISHES_DISPATCHER_JOB_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LazyCompileDispatcherTest::destroy(this as *mut LazyCompileDispatcherTest);
    }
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
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTestVtable {
        destroy: LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest::destroy,
        delete: |p0| unsafe {
            LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LazyCompileDispatcherTestCompileLazy2FinishesDispatcherJobTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest {
    pub base: LazyCompileDispatcherTest,
}

impl LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(platform = MockPlatform::construct());
        rt::object!(dispatcher = LazyCompileDispatcher::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), platform as *mut Platform, (*V8_FLAGS.p()).stack_size.to_i32() as usize));
        let shared_1 = create_shared_function_info(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ScriptResource>());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared_1.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        799,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_1->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let shared_2 = create_shared_function_info(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ScriptResource>());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared_2.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        803,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_2->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(dispatcher, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), shared_1);
        LazyCompileDispatcherTest::enqueue_unoptimized_compile_job(dispatcher, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), shared_2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"2u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).pending_background_jobs),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        810,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.finalizable_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).finalizable_jobs),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        811,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_job_state(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared_1, base::MutexGuard(&dispatcher.mutex_)) ->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                &raw const (*LazyCompileDispatcher::get_job_for(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::from_handle(shared_1),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex)).0,
                ))
                .state,
                &JobState::ReadyToFinalize,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        815,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_job_state(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared_2, base::MutexGuard(&dispatcher.mutex_)) ->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                &raw const (*LazyCompileDispatcher::get_job_for(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::from_handle(shared_2),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex)).0,
                ))
                .state,
                &JobState::ReadyToFinalize,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        819,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared_1)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        821,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared_1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared_2)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        822,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared_2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared_1.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        823,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_1->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared_2.arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        824,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_2->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::idle_task_pending(platform)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        825,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::job_task_pending(platform)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        826,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        MockPlatform::run_job_tasks_and_block(platform, V8::get_current_platform());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::idle_task_pending(platform)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        830,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::job_task_pending(platform)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        831,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.JobTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.pending_background_jobs_.size()".as_ptr(),
                c"0u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).pending_background_jobs),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        833,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"dispatcher.finalizable_jobs_.size()".as_ptr(),
                c"2u".as_ptr(),
                &VectorLazyCompileDispatcherJob::size(&raw const (*dispatcher).finalizable_jobs),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        834,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<atomic<JobState, AtomicBaseJobState>, JobState>(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared_1, base::MutexGuard(&dispatcher.mutex_)) ->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                &raw const (*LazyCompileDispatcher::get_job_for(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::from_handle(shared_1),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex)).0,
                ))
                .state,
                &JobState::ReadyToFinalize,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        838,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<atomic<JobState, AtomicBaseJobState>, JobState>(
                &raw mut gtest_ar,
                c"dispatcher.GetJobFor(shared_2, base::MutexGuard(&dispatcher.mutex_)) ->state".as_ptr(),
                c"LazyCompileDispatcher::Job::State::kReadyToFinalize".as_ptr(),
                &raw const (*LazyCompileDispatcher::get_job_for(
                    dispatcher,
                    DirectHandle::<SharedFunctionInfo>::from_handle(shared_2),
                    &rt::scoped(LockGuard::<Mutex>::new(&raw mut (*dispatcher).mutex)).0,
                ))
                .state,
                &JobState::ReadyToFinalize,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                        842,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // Now grant a lot of idle time and freeze time.
        MockPlatform::run_idle_task(platform, 1000.0, 0.0);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared_1)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        847,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared_1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LazyCompileDispatcher::is_enqueued(
                        dispatcher,
                        DirectHandle::<SharedFunctionInfo>::from_handle(shared_2)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        848,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatcher.IsEnqueued(shared_2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared_1.arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        849,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_1->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        shared_2.arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        850,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"shared_2->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::idle_task_pending(platform)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        851,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform.IdleTaskPending()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        LazyCompileDispatcher::abort_all(dispatcher);
    }
}

pub static LAZY_COMPILE_DISPATCHER_TEST_COMPILE_MULTIPLE_ON_BACKGROUND_THREAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_lazy_compile_dispatcher_test_compile_multiple_on_background_thread_test_test_info() {
    *LAZY_COMPILE_DISPATCHER_TEST_COMPILE_MULTIPLE_ON_BACKGROUND_THREAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LazyCompileDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileMultipleOnBackgroundThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    793,
                );
                t_2.live()
            },
            get_type_id_lazy_compile_dispatcher_test(),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_set_up_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                793,
            ),
            SuiteApiResolver::<LazyCompileDispatcherTest>::get_tear_down_case_or_suite_lazy_compile_dispatcher_test(
                c"../../test/unittests/compiler-dispatcher/compiler-dispatcher-unittest.cc".as_ptr(),
                793,
            ),
            UniquePtrLazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest>>(TestFactoryImplVtable::<LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest>::new_lazy_compile_dispatcher_test_compile_multiple_on_background_thread_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LazyCompileDispatcherTest::construct(this as *mut LazyCompileDispatcherTest);
        *(this as *mut *const rt::Table) =
            &raw const LAZY_COMPILE_DISPATCHER_TEST_COMPILE_MULTIPLE_ON_BACKGROUND_THREAD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LazyCompileDispatcherTest::destroy(this as *mut LazyCompileDispatcherTest);
    }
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
    type_info: std::ptr::null(),
    slots: LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTestVtable {
        destroy: LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest::destroy,
        delete: |p0| unsafe {
            LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LazyCompileDispatcherTestCompileMultipleOnBackgroundThreadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
