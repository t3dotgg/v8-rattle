// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libplatform/default-platform-unittest.cc

use crate::include::v8_platform;
use crate::include::libplatform::libplatform::{IdleTaskSupport, MessageLoopBehavior, PriorityMode};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, IdleTask, JobHandle, PageAllocator, Platform, ScopedBlockingCall,
    ScopedBoostablePriority, Task, TaskPriority, ThreadIsolatedAllocator, TracingController,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function, function_6};
use crate::lib::memory::{
    UniquePtrCustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest,
    UniquePtrCustomDefaultPlatformTestRunBackgroundTaskTest, UniquePtrDefaultPlatformTestPumpMessageLoopNestedTest,
    UniquePtrDefaultPlatformTestPumpMessageLoopTest, UniquePtrDefaultPlatformTestPumpMessageLoopWithTaskRunnerTest,
    UniquePtrDefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest,
    UniquePtrDefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest,
    UniquePtrDefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest,
    UniquePtrDefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest,
    UniquePtrDefaultPlatformTestWithMockTimeRunIdleTasksTest, allocator, default_delete, make_unique, shared_ptr,
    unique_ptr,
};
use crate::lib::source_location::{source_location, source_location_impl};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{TupleMatcher, tuple_0};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::libplatform::default_platform::DefaultPlatform;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_170_VALUE, SOURCE_LOCATION_IMPL_201_VALUE, SOURCE_LOCATION_IMPL_21_VALUE,
    SOURCE_LOCATION_IMPL_23_VALUE, SOURCE_LOCATION_IMPL_313_VALUE, SOURCE_LOCATION_IMPL_481_VALUE,
    SOURCE_LOCATION_IMPL_58_VALUE, SOURCE_LOCATION_IMPL_78_VALUE,
};
use crate::test_::unittests::copies::lib::tuple::TupleF64;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_default_platform_test, get_type_id_default_platform_test_with_mock_time,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::OnceAction;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::StrictMock;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    FunctionMocker, InSequence, MockSpec, TypedExpectation, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{
    Function, WithoutMatchers,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTask {
    pub base: Task,
    pub gmock00_run_22: FunctionMocker,
    pub gmock00_die_23: FunctionMocker,
}

impl MockTask {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut Task) = Task::new();
        (*this).base.vptr = rt::table!(MOCK_TASK_VTABLE);
        FunctionMocker::construct_12(&raw mut (*this).gmock00_run_22);
        FunctionMocker::construct_12(&raw mut (*this).gmock00_die_23);
    }

    /// See issue v8:8185
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(MOCK_TASK_VTABLE);
        Self::die(this);
        FunctionMocker::destroy::<tuple_0, tuple_0, function_6>(&raw mut (*this).gmock00_die_23);
        FunctionMocker::destroy::<tuple_0, tuple_0, function_6>(&raw mut (*this).gmock00_run_22);
        Task::destroy(this as *mut Task);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock00_run_22.base,
            this as *const rt::c_void,
            c"Run".as_ptr(),
        );
        FunctionMocker::invoke_fn(&raw mut (*this).gmock00_run_22);
    }

    #[inline]
    pub unsafe fn gmock_run_with_without_matchers(
        this: *const Self,
        p1: WithoutMatchers,
        p2: *mut Function,
    ) -> MockSpec<tuple_0> {
        Self::gmock_run(this as *mut Self)
    }

    #[inline]
    pub unsafe fn gmock_run(this: *mut Self) -> MockSpec<tuple_0> {
        UntypedFunctionMockerBase::register_owner(&raw mut (*this).gmock00_run_22.base, this as *const rt::c_void);
        FunctionMocker::with_2(&raw mut (*this).gmock00_run_22)
    }

    #[inline]
    pub unsafe fn die(this: *mut Self) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock00_die_23.base,
            this as *const rt::c_void,
            c"Die".as_ptr(),
        );
        FunctionMocker::invoke_fn(&raw mut (*this).gmock00_die_23);
    }

    #[inline]
    pub unsafe fn gmock_die(this: *mut Self) -> MockSpec<tuple_0> {
        UntypedFunctionMockerBase::register_owner(&raw mut (*this).gmock00_die_23.base, this as *const rt::c_void);
        FunctionMocker::with_2(&raw mut (*this).gmock00_die_23)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTaskVtable {
    pub destroy: unsafe fn(*mut MockTask),
    pub delete: unsafe fn(*mut MockTask),
    pub run: unsafe fn(*mut MockTask),
}

pub static MOCK_TASK_VTABLE: rt::Const<(rt::VTable<MockTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MockTaskVtable {
        destroy: MockTask::destroy,
        delete: |p0| unsafe {
            MockTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: MockTask::run,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockIdleTask {
    pub base: IdleTask,
    pub gmock01_run_29: FunctionMocker,
    pub gmock00_die_30: FunctionMocker,
}

impl MockIdleTask {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut IdleTask) = IdleTask::new();
        (*this).base.vptr = rt::table!(MOCK_IDLE_TASK_VTABLE);
        FunctionMocker::construct_15(&raw mut (*this).gmock01_run_29);
        FunctionMocker::construct_12(&raw mut (*this).gmock00_die_30);
    }

    /// See issue v8:8185
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(MOCK_IDLE_TASK_VTABLE);
        Self::die(this);
        FunctionMocker::destroy::<tuple_0, tuple_0, function_6>(&raw mut (*this).gmock00_die_30);
        FunctionMocker::destroy::<TupleMatcher<Matcher<f64>>, TupleF64, function<*const __policy_storage, f64>>(
            &raw mut (*this).gmock01_run_29,
        );
        IdleTask::destroy(this as *mut IdleTask);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, gmock_a0: f64) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock01_run_29.base,
            this as *const rt::c_void,
            c"Run".as_ptr(),
        );
        FunctionMocker::invoke::<f64, TupleF64>(&raw mut (*this).gmock01_run_29, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_run(
        ret: *mut MockSpec<TupleMatcher<Matcher<f64>>>,
        this: *mut Self,
        gmock_a0: *const Matcher<f64>,
    ) {
        UntypedFunctionMockerBase::register_owner(&raw mut (*this).gmock01_run_29.base, this as *const rt::c_void);
        FunctionMocker::with::<f64>(
            ret,
            &raw mut (*this).gmock01_run_29,
            &mut rt::scoped(<Matcher<f64>>::new_copy(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn die(this: *mut Self) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock00_die_30.base,
            this as *const rt::c_void,
            c"Die".as_ptr(),
        );
        FunctionMocker::invoke_fn(&raw mut (*this).gmock00_die_30);
    }

    #[inline]
    pub unsafe fn gmock_die(this: *mut Self) -> MockSpec<tuple_0> {
        UntypedFunctionMockerBase::register_owner(&raw mut (*this).gmock00_die_30.base, this as *const rt::c_void);
        FunctionMocker::with_2(&raw mut (*this).gmock00_die_30)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockIdleTaskVtable {
    pub destroy: unsafe fn(*mut MockIdleTask),
    pub delete: unsafe fn(*mut MockIdleTask),
    pub run: unsafe fn(*mut MockIdleTask, f64),
}

pub static MOCK_IDLE_TASK_VTABLE: rt::Const<(rt::VTable<MockIdleTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MockIdleTaskVtable {
        destroy: MockIdleTask::destroy,
        delete: |p0| unsafe {
            MockIdleTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: MockIdleTask::run,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformWithMockTime {
    pub base: DefaultPlatform,
}

impl DefaultPlatformWithMockTime {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DefaultPlatform::destroy(this as *mut DefaultPlatform); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, thread_pool_size: i32) {
        DefaultPlatform::construct(
            this as *mut DefaultPlatform,
            thread_pool_size,
            IdleTaskSupport::Enabled,
            unique_ptr::<TracingController, default_delete<TracingController>>::from_mutrtcvoid(std::ptr::null_mut::<
                rt::c_void,
            >()),
            PriorityMode::DontApply,
        );
        (*this).base.base.vptr = rt::table!(DEFAULT_PLATFORM_WITH_MOCK_TIME_VTABLE);
        *MOCK_TIME.p() = 0.0;
        DefaultPlatform::set_time_function_for_testing(this as *mut DefaultPlatform, Some(|| *MOCK_TIME.p()));
    }

    #[inline]
    pub unsafe fn increase_time(this: *mut Self, seconds: f64) { *MOCK_TIME.p() += seconds; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformWithMockTimeVtable {
    pub destroy: unsafe fn(*mut DefaultPlatformWithMockTime),
    pub delete: unsafe fn(*mut DefaultPlatformWithMockTime),
    pub get_page_allocator: unsafe fn(*mut DefaultPlatformWithMockTime) -> *mut PageAllocator,
    pub get_thread_isolated_allocator: unsafe fn(*mut DefaultPlatformWithMockTime) -> *mut ThreadIsolatedAllocator,
    pub get_zero_segment_size: unsafe fn(*mut DefaultPlatformWithMockTime) -> usize,
    pub on_critical_memory_pressure: unsafe fn(*mut DefaultPlatformWithMockTime),
    pub number_of_worker_threads: unsafe fn(*mut DefaultPlatformWithMockTime) -> i32,
    pub get_foreground_task_runner:
        unsafe fn(*mut DefaultPlatformWithMockTime, *mut Isolate, u8) -> shared_ptr<v8_platform::TaskRunner>,
    pub idle_tasks_enabled: unsafe fn(*mut DefaultPlatformWithMockTime, *mut Isolate) -> bool,
    pub create_boostable_priority_scope:
        unsafe fn(
            *mut DefaultPlatformWithMockTime,
        ) -> unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>,
    pub create_blocking_scope: unsafe fn(
        *mut DefaultPlatformWithMockTime,
        i32,
    ) -> unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>>,
    pub monotonically_increasing_time: unsafe fn(*mut DefaultPlatformWithMockTime) -> f64,
    pub current_clock_time_milliseconds: unsafe fn(*mut DefaultPlatformWithMockTime) -> isize,
    pub current_clock_time_millis: unsafe fn(*mut DefaultPlatformWithMockTime) -> f64,
    pub current_clock_time_milliseconds_high_resolution: unsafe fn(*mut DefaultPlatformWithMockTime) -> f64,
    pub get_stack_trace_printer: unsafe fn(*mut DefaultPlatformWithMockTime) -> Option<unsafe fn()>,
    pub get_tracing_controller: unsafe fn(*mut DefaultPlatformWithMockTime) -> *mut TracingController,
    pub dump_without_crashing: unsafe fn(*mut DefaultPlatformWithMockTime),
    pub get_high_allocation_throughput_observer:
        unsafe fn(*mut DefaultPlatformWithMockTime) -> *mut HighAllocationThroughputObserver,
    pub create_job_impl: unsafe fn(
        *mut DefaultPlatformWithMockTime,
        u8,
        usize,
        *const SourceLocation,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub post_task_on_worker_thread_impl: unsafe fn(*mut DefaultPlatformWithMockTime, u8, usize, *const SourceLocation),
    pub post_delayed_task_on_worker_thread_impl:
        unsafe fn(*mut DefaultPlatformWithMockTime, u8, usize, f64, *const SourceLocation),
}

impl rt::Destroy for DefaultPlatformWithMockTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefaultPlatformWithMockTime) { DefaultPlatformWithMockTime::destroy(this) }
}

pub static DEFAULT_PLATFORM_WITH_MOCK_TIME_VTABLE: rt::Const<(rt::VTable<DefaultPlatformWithMockTimeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultPlatformWithMockTimeVtable {
            destroy: DefaultPlatformWithMockTime::destroy,
            delete: |p0| unsafe {
                DefaultPlatformWithMockTime::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_page_allocator: |p0| unsafe { DefaultPlatform::get_page_allocator(p0 as *mut DefaultPlatform) },
            get_thread_isolated_allocator: |p0| unsafe {
                DefaultPlatform::get_thread_isolated_allocator(p0 as *mut DefaultPlatform)
            },
            get_zero_segment_size: |p0| unsafe { DefaultPlatform::get_zero_segment_size(p0 as *mut DefaultPlatform) },
            on_critical_memory_pressure: |p0| unsafe { Platform::on_critical_memory_pressure(p0 as *mut Platform) },
            number_of_worker_threads: |p0| unsafe {
                DefaultPlatform::number_of_worker_threads(p0 as *mut DefaultPlatform)
            },
            get_foreground_task_runner: |p0, p1, p2| unsafe {
                DefaultPlatform::get_foreground_task_runner(p0 as *mut DefaultPlatform, p1, TaskPriority::from_raw(p2))
            },
            idle_tasks_enabled: |p0, p1| unsafe { DefaultPlatform::idle_tasks_enabled(p0 as *mut DefaultPlatform, p1) },
            create_boostable_priority_scope: |p0| unsafe {
                Platform::create_boostable_priority_scope(p0 as *mut Platform)
            },
            create_blocking_scope: |p0, p1| unsafe {
                Platform::create_blocking_scope(p0 as *mut Platform, BlockingType::from_raw(p1))
            },
            monotonically_increasing_time: |p0| unsafe {
                DefaultPlatform::monotonically_increasing_time(p0 as *mut DefaultPlatform)
            },
            current_clock_time_milliseconds: |p0| unsafe {
                Platform::current_clock_time_milliseconds(p0 as *mut Platform)
            },
            current_clock_time_millis: |p0| unsafe {
                DefaultPlatform::current_clock_time_millis(p0 as *mut DefaultPlatform)
            },
            current_clock_time_milliseconds_high_resolution: |p0| unsafe {
                Platform::current_clock_time_milliseconds_high_resolution(p0 as *mut Platform)
            },
            get_stack_trace_printer: |p0| unsafe {
                DefaultPlatform::get_stack_trace_printer(p0 as *mut DefaultPlatform)
            },
            get_tracing_controller: |p0| unsafe { DefaultPlatform::get_tracing_controller(p0 as *mut DefaultPlatform) },
            dump_without_crashing: |p0| unsafe { Platform::dump_without_crashing(p0 as *mut Platform) },
            get_high_allocation_throughput_observer: |p0| unsafe {
                Platform::get_high_allocation_throughput_observer(p0 as *mut Platform)
            },
            create_job_impl: |p0, p1, p2, p3| unsafe {
                DefaultPlatform::create_job_impl(
                    p0 as *mut DefaultPlatform,
                    TaskPriority::from_raw(p1),
                    rt::same_bytes(p2),
                    p3,
                )
            },
            post_task_on_worker_thread_impl: |p0, p1, p2, p3| unsafe {
                DefaultPlatform::post_task_on_worker_thread_impl(
                    p0 as *mut DefaultPlatform,
                    TaskPriority::from_raw(p1),
                    rt::same_bytes(p2),
                    p3,
                )
            },
            post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| unsafe {
                DefaultPlatform::post_delayed_task_on_worker_thread_impl(
                    p0 as *mut DefaultPlatform,
                    TaskPriority::from_raw(p1),
                    rt::same_bytes(p2),
                    p3,
                    p4,
                )
            },
        },
    },));

pub static MOCK_TIME: rt::Global<f64> = rt::Global::new(0.0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTest<Platform> {
    pub base: Test,
    pub platform: Platform,
    pub in_sequence: InSequence,
    pub task_runner: shared_ptr<v8_platform::TaskRunner>,
    pub dummy: i32,
}

impl PlatformTest<DefaultPlatform> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(PLATFORM_TEST_DEFAULT_PLATFORM_VTABLE);
        DefaultPlatform::construct(
            &raw mut (*this).platform,
            0,
            IdleTaskSupport::Disabled,
            unique_ptr::<TracingController, default_delete<TracingController>>::new(),
            PriorityMode::DontApply,
        );
        InSequence::construct(&raw mut (*this).in_sequence);
        (*this).task_runner = <shared_ptr<v8_platform::TaskRunner>>::new();
        (*this).dummy = 0;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PLATFORM_TEST_DEFAULT_PLATFORM_VTABLE);
        <shared_ptr<v8_platform::TaskRunner>>::destroy(&raw mut (*this).task_runner);
        InSequence::destroy(&raw mut (*this).in_sequence);
        DefaultPlatform::destroy(&raw mut (*this).platform);
        Test::destroy(this as *mut Test);
    }

    #[inline]
    pub unsafe fn task_runner(this: *mut Self) -> shared_ptr<v8_platform::TaskRunner> {
        if !(*this).task_runner.to_bool() {
            <shared_ptr<v8_platform::TaskRunner>>::assign_move(
                &raw mut (*this).task_runner,
                &mut rt::scoped(DefaultPlatform::get_foreground_task_runner(
                    &raw mut (*this).platform,
                    Self::isolate(this),
                    TaskPriority::UserBlocking,
                ))
                .0,
            );
        }
        <shared_ptr<v8_platform::TaskRunner>>::new_copy((*this).task_runner)
    }

    #[inline]
    pub unsafe fn call_non_nestable_on_foreground_thread(this: *mut Self, task: *mut Task) {
        v8_platform::TaskRunner::post_non_nestable_task(
            rt::scoped(Self::task_runner(this)).0.arrow(),
            unique_ptr::<Task, default_delete<Task>>::with_p(task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_201_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn pump_message_loop(this: *mut Self) -> bool {
        DefaultPlatform::pump_message_loop(
            &raw mut (*this).platform,
            Self::isolate(this),
            MessageLoopBehavior::DoNotWait,
        )
    }
}

impl PlatformTest<DefaultPlatformWithMockTime> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(PLATFORM_TEST_DEFAULT_PLATFORM_WITH_MOCK_TIME_VTABLE);
        DefaultPlatformWithMockTime::construct(&raw mut (*this).platform, 0);
        InSequence::construct(&raw mut (*this).in_sequence);
        (*this).task_runner = <shared_ptr<v8_platform::TaskRunner>>::new();
        (*this).dummy = 0;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PLATFORM_TEST_DEFAULT_PLATFORM_WITH_MOCK_TIME_VTABLE);
        <shared_ptr<v8_platform::TaskRunner>>::destroy(&raw mut (*this).task_runner);
        InSequence::destroy(&raw mut (*this).in_sequence);
        DefaultPlatformWithMockTime::destroy(&raw mut (*this).platform);
        Test::destroy(this as *mut Test);
    }

    #[inline]
    pub unsafe fn task_runner(this: *mut Self) -> shared_ptr<v8_platform::TaskRunner> {
        if !(*this).task_runner.to_bool() {
            <shared_ptr<v8_platform::TaskRunner>>::assign_move(
                &raw mut (*this).task_runner,
                &mut rt::scoped(DefaultPlatform::get_foreground_task_runner(
                    &raw mut (*this).platform as *mut DefaultPlatform,
                    Self::isolate(this),
                    TaskPriority::UserBlocking,
                ))
                .0,
            );
        }
        <shared_ptr<v8_platform::TaskRunner>>::new_copy((*this).task_runner)
    }

    #[inline]
    pub unsafe fn call_delayed_on_foreground_thread(this: *mut Self, task: *mut Task, delay_in_seconds: f64) {
        v8_platform::TaskRunner::post_delayed_task(
            rt::scoped(Self::task_runner(this)).0.arrow(),
            unique_ptr::<Task, default_delete<Task>>::with_p(task),
            delay_in_seconds,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_21_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn call_idle_on_foreground_thread(this: *mut Self, task: *mut IdleTask) {
        v8_platform::TaskRunner::post_idle_task(
            rt::scoped(Self::task_runner(this)).0.arrow(),
            unique_ptr::<IdleTask, default_delete<IdleTask>>::with_p(task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_23_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn pump_message_loop(this: *mut Self) -> bool {
        DefaultPlatform::pump_message_loop(
            &raw mut (*this).platform as *mut DefaultPlatform,
            Self::isolate(this),
            MessageLoopBehavior::DoNotWait,
        )
    }
}

impl<Platform: Copy> PlatformTest<Platform> {
    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).dummy as usize as *mut Isolate }

    #[inline]
    pub unsafe fn platform(this: *mut Self) -> *mut Platform { &raw mut (*this).platform }

    /// These methods take ownership of the task. Tests might still reference them,
    /// if the tasks are expected to still exist.
    #[inline]
    pub unsafe fn call_on_foreground_thread(this: *mut Self, task: *mut Task)
    where
        Self: TaskRunner,
        Platform: CallOnForegroundThreadValue,
    {
        v8_platform::TaskRunner::post_task(
            rt::scoped(<Self as TaskRunner>::task_runner(this)).0.arrow(),
            unique_ptr::<Task, default_delete<Task>>::with_p(task),
            SourceLocation::current(source_location { __ptr: <Platform as CallOnForegroundThreadValue>::value().p() }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTestVtable<Platform> {
    pub destroy: unsafe fn(*mut PlatformTest<Platform>),
    pub delete: unsafe fn(*mut PlatformTest<Platform>),
    pub set_up: unsafe fn(*mut PlatformTest<Platform>),
    pub tear_down: unsafe fn(*mut PlatformTest<Platform>),
    pub test_body: unsafe fn(*mut PlatformTest<Platform>),
    pub setup: unsafe fn(*mut PlatformTest<Platform>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PLATFORM_TEST_DEFAULT_PLATFORM_VTABLE: rt::Const<(rt::VTable<PlatformTestVtable<DefaultPlatform>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PlatformTestVtable::<DefaultPlatform> {
            destroy: PlatformTest::<DefaultPlatform>::destroy,
            delete: |p0| unsafe {
                PlatformTest::<DefaultPlatform>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub static PLATFORM_TEST_DEFAULT_PLATFORM_WITH_MOCK_TIME_VTABLE: rt::Const<(
    rt::VTable<PlatformTestVtable<DefaultPlatformWithMockTime>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PlatformTestVtable::<DefaultPlatformWithMockTime> {
        destroy: PlatformTest::<DefaultPlatformWithMockTime>::destroy,
        delete: |p0| unsafe {
            PlatformTest::<DefaultPlatformWithMockTime>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(PlatformTest<DefaultPlatform> as TaskRunner: task_runner(this: *mut Self) -> shared_ptr<v8_platform::TaskRunner> = PlatformTest::<DefaultPlatform>::task_runner);
rt::forward!(PlatformTest<DefaultPlatformWithMockTime> as TaskRunner: task_runner(this: *mut Self) -> shared_ptr<v8_platform::TaskRunner> = PlatformTest::<DefaultPlatformWithMockTime>::task_runner);

pub trait TaskRunner: Sized {
    unsafe fn task_runner(this: *mut Self) -> shared_ptr<v8_platform::TaskRunner>;
}

pub trait CallOnForegroundThreadValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTest {
    pub base: PlatformTest<DefaultPlatform>,
}

impl DefaultPlatformTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PlatformTest::<DefaultPlatform>::construct(this as *mut PlatformTest<DefaultPlatform>);
        (*this).base.base.vptr = rt::table!(DEFAULT_PLATFORM_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        PlatformTest::<DefaultPlatform>::destroy(this as *mut PlatformTest<DefaultPlatform>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestVtable {
    pub destroy: unsafe fn(*mut DefaultPlatformTest),
    pub delete: unsafe fn(*mut DefaultPlatformTest),
    pub set_up: unsafe fn(*mut DefaultPlatformTest),
    pub tear_down: unsafe fn(*mut DefaultPlatformTest),
    pub test_body: unsafe fn(*mut DefaultPlatformTest),
    pub setup: unsafe fn(*mut DefaultPlatformTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_PLATFORM_TEST_VTABLE: rt::Const<(rt::VTable<DefaultPlatformTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultPlatformTestVtable {
            destroy: DefaultPlatformTest::destroy,
            delete: |p0| unsafe {
                DefaultPlatformTest::destroy(p0);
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
pub struct DefaultPlatformTestWithMockTime {
    pub base: PlatformTest<DefaultPlatformWithMockTime>,
}

impl DefaultPlatformTestWithMockTime {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PlatformTest::<DefaultPlatformWithMockTime>::construct(this as *mut PlatformTest<DefaultPlatformWithMockTime>);
        (*this).base.base.vptr = rt::table!(DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        PlatformTest::<DefaultPlatformWithMockTime>::destroy(this as *mut PlatformTest<DefaultPlatformWithMockTime>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTimeVtable {
    pub destroy: unsafe fn(*mut DefaultPlatformTestWithMockTime),
    pub delete: unsafe fn(*mut DefaultPlatformTestWithMockTime),
    pub set_up: unsafe fn(*mut DefaultPlatformTestWithMockTime),
    pub tear_down: unsafe fn(*mut DefaultPlatformTestWithMockTime),
    pub test_body: unsafe fn(*mut DefaultPlatformTestWithMockTime),
    pub setup: unsafe fn(*mut DefaultPlatformTestWithMockTime) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_VTABLE: rt::Const<
    (rt::VTable<DefaultPlatformTestWithMockTimeVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPlatformTestWithMockTimeVtable {
        destroy: DefaultPlatformTestWithMockTime::destroy,
        delete: |p0| unsafe {
            DefaultPlatformTestWithMockTime::destroy(p0);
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
pub struct DefaultPlatformTestPumpMessageLoopTest {
    pub base: DefaultPlatformTest,
}

impl DefaultPlatformTestPumpMessageLoopTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DefaultPlatform::pump_message_loop(
                        PlatformTest::<DefaultPlatform>::platform(this as *mut PlatformTest<DefaultPlatform>),
                        PlatformTest::<DefaultPlatform>::isolate(this as *mut PlatformTest<DefaultPlatform>),
                        MessageLoopBehavior::DoNotWait
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/libplatform/default-platform-unittest.cc"),
                        97,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform()->PumpMessageLoop(isolate())".as_ptr(),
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
        let task = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::construct(task);
        PlatformTest::<DefaultPlatform>::call_on_foreground_thread(
            this as *mut PlatformTest<DefaultPlatform>,
            task as *mut Task,
        );
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_run(task as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            101,
            c"*task".as_ptr(),
            c"Run()".as_ptr(),
        );
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_die(task as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            102,
            c"*task".as_ptr(),
            c"Die()".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(PlatformTest::<DefaultPlatform>::pump_message_loop(
                        this as *mut PlatformTest<DefaultPlatform>
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/libplatform/default-platform-unittest.cc"),
                        103,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(PlatformTest::<DefaultPlatform>::pump_message_loop(
                        this as *mut PlatformTest<DefaultPlatform>
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/libplatform/default-platform-unittest.cc"),
                        104,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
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
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DefaultPlatformTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PumpMessageLoop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 96)).0, get_type_id_default_platform_test(), SuiteApiResolver::<DefaultPlatformTest>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), 96), SuiteApiResolver::<DefaultPlatformTest>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), 96), UniquePtrDefaultPlatformTestPumpMessageLoopTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DefaultPlatformTestPumpMessageLoopTest>, UniquePtrDefaultPlatformTestPumpMessageLoopTest>(TestFactoryImpl::<DefaultPlatformTestPumpMessageLoopTest>::new_default_platform_test_pump_message_loop_test())).0) as *mut TestFactoryBase)
    };
}

impl DefaultPlatformTestPumpMessageLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DefaultPlatformTest::construct(this as *mut DefaultPlatformTest);
        *(this as *mut *const rt::Table) = rt::table!(DEFAULT_PLATFORM_TEST_PUMP_MESSAGE_LOOP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DefaultPlatformTest::destroy(this as *mut DefaultPlatformTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestPumpMessageLoopTestVtable {
    pub destroy: unsafe fn(*mut DefaultPlatformTestPumpMessageLoopTest),
    pub delete: unsafe fn(*mut DefaultPlatformTestPumpMessageLoopTest),
    pub set_up: unsafe fn(*mut DefaultPlatformTestPumpMessageLoopTest),
    pub tear_down: unsafe fn(*mut DefaultPlatformTestPumpMessageLoopTest),
    pub test_body: unsafe fn(*mut DefaultPlatformTestPumpMessageLoopTest),
    pub setup: unsafe fn(*mut DefaultPlatformTestPumpMessageLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_PLATFORM_TEST_PUMP_MESSAGE_LOOP_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultPlatformTestPumpMessageLoopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPlatformTestPumpMessageLoopTestVtable {
        destroy: DefaultPlatformTestPumpMessageLoopTest::destroy,
        delete: |p0| unsafe {
            DefaultPlatformTestPumpMessageLoopTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DefaultPlatformTestPumpMessageLoopTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestPumpMessageLoopWithTaskRunnerTest {
    pub base: DefaultPlatformTest,
}

impl DefaultPlatformTestPumpMessageLoopWithTaskRunnerTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            shared_ptr<v8_platform::TaskRunner>,
            taskrunner = DefaultPlatform::dyn_get_foreground_task_runner(
                PlatformTest::<DefaultPlatform>::platform(this as *mut PlatformTest<DefaultPlatform>),
                PlatformTest::<DefaultPlatform>::isolate(this as *mut PlatformTest<DefaultPlatform>),
                TaskPriority::UserBlocking
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(PlatformTest::<DefaultPlatform>::pump_message_loop(
                        this as *mut PlatformTest<DefaultPlatform>
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/libplatform/default-platform-unittest.cc"),
                        110,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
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
        let task = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::construct(task);
        v8_platform::TaskRunner::post_task(
            taskrunner.arrow(),
            unique_ptr::<Task, default_delete<Task>>::with_p(task as *mut Task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_313_VALUE.p() }),
        );
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_run(task as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            114,
            c"*task".as_ptr(),
            c"Run()".as_ptr(),
        );
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_die(task as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            115,
            c"*task".as_ptr(),
            c"Die()".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(PlatformTest::<DefaultPlatform>::pump_message_loop(
                        this as *mut PlatformTest<DefaultPlatform>
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/libplatform/default-platform-unittest.cc"),
                        116,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(PlatformTest::<DefaultPlatform>::pump_message_loop(
                        this as *mut PlatformTest<DefaultPlatform>
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/libplatform/default-platform-unittest.cc"),
                        117,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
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
    }
}

pub static DEFAULT_PLATFORM_TEST_PUMP_MESSAGE_LOOP_WITH_TASK_RUNNER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_default_platform_test_pump_message_loop_with_task_runner_test_test_info() {
    *DEFAULT_PLATFORM_TEST_PUMP_MESSAGE_LOOP_WITH_TASK_RUNNER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"DefaultPlatformTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"PumpMessageLoopWithTaskRunner".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                107,
            ))
            .0,
            get_type_id_default_platform_test(),
            SuiteApiResolver::<DefaultPlatformTest>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver::<DefaultPlatformTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                107,
            ),
            UniquePtrDefaultPlatformTestPumpMessageLoopWithTaskRunnerTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<DefaultPlatformTestPumpMessageLoopWithTaskRunnerTest>,
                    UniquePtrDefaultPlatformTestPumpMessageLoopWithTaskRunnerTest,
                >(TestFactoryImpl::<
                    DefaultPlatformTestPumpMessageLoopWithTaskRunnerTest,
                >::new_default_platform_test_pump_message_loop_with_task_runner_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl DefaultPlatformTestPumpMessageLoopWithTaskRunnerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DefaultPlatformTest::construct(this as *mut DefaultPlatformTest);
        *(this as *mut *const rt::Table) =
            rt::table!(DEFAULT_PLATFORM_TEST_PUMP_MESSAGE_LOOP_WITH_TASK_RUNNER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DefaultPlatformTest::destroy(this as *mut DefaultPlatformTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestPumpMessageLoopWithTaskRunnerTestVtable {
    pub destroy: unsafe fn(*mut DefaultPlatformTestPumpMessageLoopWithTaskRunnerTest),
    pub delete: unsafe fn(*mut DefaultPlatformTestPumpMessageLoopWithTaskRunnerTest),
    pub set_up: unsafe fn(*mut DefaultPlatformTestPumpMessageLoopWithTaskRunnerTest),
    pub tear_down: unsafe fn(*mut DefaultPlatformTestPumpMessageLoopWithTaskRunnerTest),
    pub test_body: unsafe fn(*mut DefaultPlatformTestPumpMessageLoopWithTaskRunnerTest),
    pub setup:
        unsafe fn(*mut DefaultPlatformTestPumpMessageLoopWithTaskRunnerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_PLATFORM_TEST_PUMP_MESSAGE_LOOP_WITH_TASK_RUNNER_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultPlatformTestPumpMessageLoopWithTaskRunnerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPlatformTestPumpMessageLoopWithTaskRunnerTestVtable {
        destroy: DefaultPlatformTestPumpMessageLoopWithTaskRunnerTest::destroy,
        delete: |p0| unsafe {
            DefaultPlatformTestPumpMessageLoopWithTaskRunnerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DefaultPlatformTestPumpMessageLoopWithTaskRunnerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestPumpMessageLoopNestedTest {
    pub base: DefaultPlatformTest,
}

impl DefaultPlatformTestPumpMessageLoopNestedTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(PlatformTest::<DefaultPlatform>::pump_message_loop(
                        this as *mut PlatformTest<DefaultPlatform>
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/libplatform/default-platform-unittest.cc"),
                        121,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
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
        let nestable_task1 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::construct(nestable_task1);
        let non_nestable_task2 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::construct(non_nestable_task2);
        let nestable_task3 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::construct(nestable_task3);
        let non_nestable_task4 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::construct(non_nestable_task4);
        PlatformTest::<DefaultPlatform>::call_on_foreground_thread(
            this as *mut PlatformTest<DefaultPlatform>,
            nestable_task1 as *mut Task,
        );
        PlatformTest::<DefaultPlatform>::call_non_nestable_on_foreground_thread(
            this as *mut PlatformTest<DefaultPlatform>,
            non_nestable_task2 as *mut Task,
        );
        PlatformTest::<DefaultPlatform>::call_on_foreground_thread(
            this as *mut PlatformTest<DefaultPlatform>,
            nestable_task3 as *mut Task,
        );
        PlatformTest::<DefaultPlatform>::call_non_nestable_on_foreground_thread(
            this as *mut PlatformTest<DefaultPlatform>,
            non_nestable_task4 as *mut Task,
        );
        // Nestable tasks are FIFO; non-nestable tasks are FIFO. A task being
        // non-nestable may cause it to be executed later, but not earlier.
        {
            let mut t = rt::room!(DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure);
            rt::temp!(t_2, OnceAction<function_6>);
            TypedExpectation::<tuple_0, tuple_0, function_6>::will_once(
                MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
                    &mut MockTask::gmock_run_with_without_matchers(
                        nestable_task1 as *const MockTask,
                        WithoutMatchers::get(),
                        std::ptr::null_mut::<Function>(),
                    ),
                    c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                    134,
                    c"*nestable_task1".as_ptr(),
                    c"Run".as_ptr(),
                ),
                {
                    OnceAction::<function_6>::construct::<
                        *mut DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure,
                        DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure,
                    >(t_2.p(), {
                        t = DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure { this_: this };
                        &raw mut t
                    });
                    t_2.live()
                },
            );
        }
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_run(nestable_task3 as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            137,
            c"*nestable_task3".as_ptr(),
            c"Run()".as_ptr(),
        );
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_die(nestable_task3 as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            138,
            c"*nestable_task3".as_ptr(),
            c"Die()".as_ptr(),
        );
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_die(nestable_task1 as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            139,
            c"*nestable_task1".as_ptr(),
            c"Die()".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(PlatformTest::<DefaultPlatform>::pump_message_loop(
                        this as *mut PlatformTest<DefaultPlatform>
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/libplatform/default-platform-unittest.cc"),
                        140,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_run(non_nestable_task2 as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            141,
            c"*non_nestable_task2".as_ptr(),
            c"Run()".as_ptr(),
        );
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_die(non_nestable_task2 as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            142,
            c"*non_nestable_task2".as_ptr(),
            c"Die()".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(PlatformTest::<DefaultPlatform>::pump_message_loop(
                        this as *mut PlatformTest<DefaultPlatform>
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/libplatform/default-platform-unittest.cc"),
                        143,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_run(non_nestable_task4 as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            144,
            c"*non_nestable_task4".as_ptr(),
            c"Run()".as_ptr(),
        );
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_die(non_nestable_task4 as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            145,
            c"*non_nestable_task4".as_ptr(),
            c"Die()".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(PlatformTest::<DefaultPlatform>::pump_message_loop(
                        this as *mut PlatformTest<DefaultPlatform>
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/libplatform/default-platform-unittest.cc"),
                        146,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(PlatformTest::<DefaultPlatform>::pump_message_loop(
                        this as *mut PlatformTest<DefaultPlatform>
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/libplatform/default-platform-unittest.cc"),
                        148,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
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
    }
}

pub static DEFAULT_PLATFORM_TEST_PUMP_MESSAGE_LOOP_NESTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_default_platform_test_pump_message_loop_nested_test_test_info() {
    *DEFAULT_PLATFORM_TEST_PUMP_MESSAGE_LOOP_NESTED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DefaultPlatformTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PumpMessageLoopNested".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 120)).0, get_type_id_default_platform_test(), SuiteApiResolver::<DefaultPlatformTest>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), 120), SuiteApiResolver::<DefaultPlatformTest>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), 120), UniquePtrDefaultPlatformTestPumpMessageLoopNestedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DefaultPlatformTestPumpMessageLoopNestedTest>, UniquePtrDefaultPlatformTestPumpMessageLoopNestedTest>(TestFactoryImpl::<DefaultPlatformTestPumpMessageLoopNestedTest>::new_default_platform_test_pump_message_loop_nested_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure {
    pub this_: *mut DefaultPlatformTestPumpMessageLoopNestedTest,
}

impl DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        expect_true_2!(
            PlatformTest::<DefaultPlatform>::pump_message_loop((*this).this_ as *mut PlatformTest<DefaultPlatform>),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"PumpMessageLoop()"
        );
    }
}

impl DefaultPlatformTestPumpMessageLoopNestedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DefaultPlatformTest::construct(this as *mut DefaultPlatformTest);
        *(this as *mut *const rt::Table) = rt::table!(DEFAULT_PLATFORM_TEST_PUMP_MESSAGE_LOOP_NESTED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DefaultPlatformTest::destroy(this as *mut DefaultPlatformTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestPumpMessageLoopNestedTestVtable {
    pub destroy: unsafe fn(*mut DefaultPlatformTestPumpMessageLoopNestedTest),
    pub delete: unsafe fn(*mut DefaultPlatformTestPumpMessageLoopNestedTest),
    pub set_up: unsafe fn(*mut DefaultPlatformTestPumpMessageLoopNestedTest),
    pub tear_down: unsafe fn(*mut DefaultPlatformTestPumpMessageLoopNestedTest),
    pub test_body: unsafe fn(*mut DefaultPlatformTestPumpMessageLoopNestedTest),
    pub setup: unsafe fn(*mut DefaultPlatformTestPumpMessageLoopNestedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_PLATFORM_TEST_PUMP_MESSAGE_LOOP_NESTED_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultPlatformTestPumpMessageLoopNestedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPlatformTestPumpMessageLoopNestedTestVtable {
        destroy: DefaultPlatformTestPumpMessageLoopNestedTest::destroy,
        delete: |p0| unsafe {
            DefaultPlatformTestPumpMessageLoopNestedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DefaultPlatformTestPumpMessageLoopNestedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest {
    pub base: DefaultPlatformTestWithMockTime,
}

impl DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        PlatformTest::<DefaultPlatformWithMockTime>::pump_message_loop(
                            this as *mut PlatformTest<DefaultPlatformWithMockTime>
                        )
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/libplatform/default-platform-unittest.cc"),
                        152,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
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
        let task1 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::construct(task1);
        let task2 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::construct(task2);
        PlatformTest::<DefaultPlatformWithMockTime>::call_delayed_on_foreground_thread(
            this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            task2 as *mut Task,
            1e02,
        );
        PlatformTest::<DefaultPlatformWithMockTime>::call_delayed_on_foreground_thread(
            this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            task1 as *mut Task,
            1e01,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        PlatformTest::<DefaultPlatformWithMockTime>::pump_message_loop(
                            this as *mut PlatformTest<DefaultPlatformWithMockTime>
                        )
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/libplatform/default-platform-unittest.cc"),
                        159,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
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
        DefaultPlatformWithMockTime::increase_time(
            PlatformTest::<DefaultPlatformWithMockTime>::platform(
                this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            ),
            11.0,
        );
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_run(task1 as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            162,
            c"*task1".as_ptr(),
            c"Run()".as_ptr(),
        );
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_die(task1 as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            163,
            c"*task1".as_ptr(),
            c"Die()".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        PlatformTest::<DefaultPlatformWithMockTime>::pump_message_loop(
                            this as *mut PlatformTest<DefaultPlatformWithMockTime>
                        )
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/libplatform/default-platform-unittest.cc"),
                        164,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        PlatformTest::<DefaultPlatformWithMockTime>::pump_message_loop(
                            this as *mut PlatformTest<DefaultPlatformWithMockTime>
                        )
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/libplatform/default-platform-unittest.cc"),
                        166,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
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
        DefaultPlatformWithMockTime::increase_time(
            PlatformTest::<DefaultPlatformWithMockTime>::platform(
                this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            ),
            9e01,
        );
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_run(task2 as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            169,
            c"*task2".as_ptr(),
            c"Run()".as_ptr(),
        );
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_die(task2 as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            170,
            c"*task2".as_ptr(),
            c"Die()".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        PlatformTest::<DefaultPlatformWithMockTime>::pump_message_loop(
                            this as *mut PlatformTest<DefaultPlatformWithMockTime>
                        )
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/libplatform/default-platform-unittest.cc"),
                        171,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PUMP_MESSAGE_LOOP_DELAYED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_default_platform_test_with_mock_time_pump_message_loop_delayed_test_test_info() {
    *DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PUMP_MESSAGE_LOOP_DELAYED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DefaultPlatformTestWithMockTime".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PumpMessageLoopDelayed".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 151)).0, get_type_id_default_platform_test_with_mock_time(), SuiteApiResolver::<DefaultPlatformTestWithMockTime>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), 151), SuiteApiResolver::<DefaultPlatformTestWithMockTime>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), 151), UniquePtrDefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest>, UniquePtrDefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest>(TestFactoryImpl::<DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest>::new_default_platform_test_with_mock_time_pump_message_loop_delayed_test())).0) as *mut TestFactoryBase)
    };
}

impl DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DefaultPlatformTestWithMockTime::construct(this as *mut DefaultPlatformTestWithMockTime);
        *(this as *mut *const rt::Table) =
            rt::table!(DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PUMP_MESSAGE_LOOP_DELAYED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DefaultPlatformTestWithMockTime::destroy(this as *mut DefaultPlatformTestWithMockTime);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTestVtable {
    pub destroy: unsafe fn(*mut DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest),
    pub delete: unsafe fn(*mut DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest),
    pub set_up: unsafe fn(*mut DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest),
    pub tear_down: unsafe fn(*mut DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest),
    pub test_body: unsafe fn(*mut DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest),
    pub setup:
        unsafe fn(*mut DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PUMP_MESSAGE_LOOP_DELAYED_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTestVtable {
        destroy: DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest::destroy,
        delete: |p0| unsafe {
            DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest {
    pub base: DefaultPlatformTestWithMockTime,
}

impl DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        PlatformTest::<DefaultPlatformWithMockTime>::pump_message_loop(
                            this as *mut PlatformTest<DefaultPlatformWithMockTime>
                        )
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/libplatform/default-platform-unittest.cc"),
                        175,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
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
        let task1 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::construct(task1);
        let task2 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::construct(task2);
        let task3 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::construct(task3);
        PlatformTest::<DefaultPlatformWithMockTime>::call_on_foreground_thread(
            this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            task1 as *mut Task,
        );
        PlatformTest::<DefaultPlatformWithMockTime>::call_delayed_on_foreground_thread(
            this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            task2 as *mut Task,
            1e01,
        );
        DefaultPlatformWithMockTime::increase_time(
            PlatformTest::<DefaultPlatformWithMockTime>::platform(
                this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            ),
            11.0,
        );
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_run(task1 as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            184,
            c"*task1".as_ptr(),
            c"Run()".as_ptr(),
        );
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_die(task1 as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            185,
            c"*task1".as_ptr(),
            c"Die()".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        PlatformTest::<DefaultPlatformWithMockTime>::pump_message_loop(
                            this as *mut PlatformTest<DefaultPlatformWithMockTime>
                        )
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/libplatform/default-platform-unittest.cc"),
                        186,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        PlatformTest::<DefaultPlatformWithMockTime>::call_on_foreground_thread(
            this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            task3 as *mut Task,
        );
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_run(task2 as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            190,
            c"*task2".as_ptr(),
            c"Run()".as_ptr(),
        );
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_die(task2 as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            191,
            c"*task2".as_ptr(),
            c"Die()".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        PlatformTest::<DefaultPlatformWithMockTime>::pump_message_loop(
                            this as *mut PlatformTest<DefaultPlatformWithMockTime>
                        )
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/libplatform/default-platform-unittest.cc"),
                        192,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_run(task3 as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            193,
            c"*task3".as_ptr(),
            c"Run()".as_ptr(),
        );
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_die(task3 as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            194,
            c"*task3".as_ptr(),
            c"Die()".as_ptr(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        PlatformTest::<DefaultPlatformWithMockTime>::pump_message_loop(
                            this as *mut PlatformTest<DefaultPlatformWithMockTime>
                        )
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/libplatform/default-platform-unittest.cc"),
                        195,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PUMP_MESSAGE_LOOP_NO_STARVATION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_default_platform_test_with_mock_time_pump_message_loop_no_starvation_test_test_info() {
    *DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PUMP_MESSAGE_LOOP_NO_STARVATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DefaultPlatformTestWithMockTime".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PumpMessageLoopNoStarvation".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 174)).0, get_type_id_default_platform_test_with_mock_time(), SuiteApiResolver::<DefaultPlatformTestWithMockTime>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), 174), SuiteApiResolver::<DefaultPlatformTestWithMockTime>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), 174), UniquePtrDefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest>, UniquePtrDefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest>(TestFactoryImpl::<DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest>::new_default_platform_test_with_mock_time_pump_message_loop_no_starvation_test())).0) as *mut TestFactoryBase)
    };
}

impl DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DefaultPlatformTestWithMockTime::construct(this as *mut DefaultPlatformTestWithMockTime);
        *(this as *mut *const rt::Table) =
            rt::table!(DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PUMP_MESSAGE_LOOP_NO_STARVATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DefaultPlatformTestWithMockTime::destroy(this as *mut DefaultPlatformTestWithMockTime);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTestVtable {
    pub destroy: unsafe fn(*mut DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest),
    pub delete: unsafe fn(*mut DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest),
    pub set_up: unsafe fn(*mut DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest),
    pub tear_down: unsafe fn(*mut DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest),
    pub test_body: unsafe fn(*mut DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest),
    pub setup: unsafe fn(
        *mut DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PUMP_MESSAGE_LOOP_NO_STARVATION_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTestVtable {
        destroy: DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest::destroy,
        delete: |p0| unsafe {
            DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest {
    pub base: DefaultPlatformTestWithMockTime,
}

impl DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest {
    pub unsafe fn test_body(this: *mut Self) {
        let task = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::construct(task);
        PlatformTest::<DefaultPlatformWithMockTime>::call_delayed_on_foreground_thread(
            this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            task as *mut Task,
            1e01,
        );
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_die(task as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            202,
            c"*task".as_ptr(),
            c"Die()".as_ptr(),
        );
    }
}

pub static DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PENDING_DELAYED_TASKS_ARE_DESTROYED_ON_SHUTDOWN_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_default_platform_test_with_mock_time_pending_delayed_tasks_are_destroyed_on_shutdown_test_test_info()
 {
    *DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PENDING_DELAYED_TASKS_ARE_DESTROYED_ON_SHUTDOWN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DefaultPlatformTestWithMockTime".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PendingDelayedTasksAreDestroyedOnShutdown".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 199)).0, get_type_id_default_platform_test_with_mock_time(), SuiteApiResolver::<DefaultPlatformTestWithMockTime>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), 199), SuiteApiResolver::<DefaultPlatformTestWithMockTime>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), 199), UniquePtrDefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest>, UniquePtrDefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest>(TestFactoryImpl::<DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest>::new_default_platform_test_with_mock_time_pending_delayed_tasks_are_destroyed_on_shutdown_test())).0) as *mut TestFactoryBase)
    };
}

impl DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DefaultPlatformTestWithMockTime::construct(this as *mut DefaultPlatformTestWithMockTime);
        *(this as *mut *const rt::Table) = rt::table!(
            DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PENDING_DELAYED_TASKS_ARE_DESTROYED_ON_SHUTDOWN_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DefaultPlatformTestWithMockTime::destroy(this as *mut DefaultPlatformTestWithMockTime);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTestVtable {
    pub destroy: unsafe fn(*mut DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest),
    pub delete: unsafe fn(*mut DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest),
    pub set_up: unsafe fn(*mut DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest),
    pub tear_down: unsafe fn(*mut DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest),
    pub test_body: unsafe fn(*mut DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest),
    pub setup: unsafe fn(
        *mut DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PENDING_DELAYED_TASKS_ARE_DESTROYED_ON_SHUTDOWN_TEST_VTABLE: rt::Const<
    (rt::VTable<DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTestVtable {
        destroy: DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest::destroy,
        delete: |p0| unsafe {
            DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTimeRunIdleTasksTest {
    pub base: DefaultPlatformTestWithMockTime,
}

impl DefaultPlatformTestWithMockTimeRunIdleTasksTest {
    pub unsafe fn test_body(this: *mut Self) {
        let task = rt::operator_new(size_of::<StrictMock<MockIdleTask>>()) as *mut StrictMock<MockIdleTask>;
        StrictMock::<MockIdleTask>::construct(task);
        PlatformTest::<DefaultPlatformWithMockTime>::call_idle_on_foreground_thread(
            this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            task as *mut IdleTask,
        );
        {
            rt::temp!(t, Matcher<f64>);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<f64>>>);
            MockIdleTask::gmock_run(t_2.p(), task as *mut MockIdleTask, {
                <Matcher<f64>>::construct_from_value(t.p(), 42.0 + 23.0);
                t.live()
            });
            MockSpec::<TupleMatcher<Matcher<f64>>>::internal_expected_at::<
                TupleF64,
                function<*const __policy_storage, f64>,
            >(
                MockSpec::<TupleMatcher<Matcher<f64>>>::call(
                    t_2.live(),
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                208,
                c"*task".as_ptr(),
                c"Run(42.0 + 23.0)".as_ptr(),
            );
        }
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockIdleTask::gmock_die(task as *mut MockIdleTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            209,
            c"*task".as_ptr(),
            c"Die()".as_ptr(),
        );
        DefaultPlatformWithMockTime::increase_time(
            PlatformTest::<DefaultPlatformWithMockTime>::platform(
                this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            ),
            23.0,
        );
        DefaultPlatform::run_idle_tasks(
            PlatformTest::<DefaultPlatformWithMockTime>::platform(
                this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            ) as *mut DefaultPlatform,
            PlatformTest::<DefaultPlatformWithMockTime>::isolate(
                this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            ),
            42.0,
        );
    }
}

pub static DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_RUN_IDLE_TASKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_default_platform_test_with_mock_time_run_idle_tasks_test_test_info() {
    *DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_RUN_IDLE_TASKS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DefaultPlatformTestWithMockTime".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunIdleTasks".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 205)).0, get_type_id_default_platform_test_with_mock_time(), SuiteApiResolver::<DefaultPlatformTestWithMockTime>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), 205), SuiteApiResolver::<DefaultPlatformTestWithMockTime>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), 205), UniquePtrDefaultPlatformTestWithMockTimeRunIdleTasksTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DefaultPlatformTestWithMockTimeRunIdleTasksTest>, UniquePtrDefaultPlatformTestWithMockTimeRunIdleTasksTest>(TestFactoryImpl::<DefaultPlatformTestWithMockTimeRunIdleTasksTest>::new_default_platform_test_with_mock_time_run_idle_tasks_test())).0) as *mut TestFactoryBase)
    };
}

impl DefaultPlatformTestWithMockTimeRunIdleTasksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DefaultPlatformTestWithMockTime::construct(this as *mut DefaultPlatformTestWithMockTime);
        *(this as *mut *const rt::Table) = rt::table!(DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_RUN_IDLE_TASKS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DefaultPlatformTestWithMockTime::destroy(this as *mut DefaultPlatformTestWithMockTime);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTimeRunIdleTasksTestVtable {
    pub destroy: unsafe fn(*mut DefaultPlatformTestWithMockTimeRunIdleTasksTest),
    pub delete: unsafe fn(*mut DefaultPlatformTestWithMockTimeRunIdleTasksTest),
    pub set_up: unsafe fn(*mut DefaultPlatformTestWithMockTimeRunIdleTasksTest),
    pub tear_down: unsafe fn(*mut DefaultPlatformTestWithMockTimeRunIdleTasksTest),
    pub test_body: unsafe fn(*mut DefaultPlatformTestWithMockTimeRunIdleTasksTest),
    pub setup: unsafe fn(*mut DefaultPlatformTestWithMockTimeRunIdleTasksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_RUN_IDLE_TASKS_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultPlatformTestWithMockTimeRunIdleTasksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPlatformTestWithMockTimeRunIdleTasksTestVtable {
        destroy: DefaultPlatformTestWithMockTimeRunIdleTasksTest::destroy,
        delete: |p0| unsafe {
            DefaultPlatformTestWithMockTimeRunIdleTasksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DefaultPlatformTestWithMockTimeRunIdleTasksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest {
    pub base: DefaultPlatformTestWithMockTime,
}

impl DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest {
    pub unsafe fn test_body(this: *mut Self) {
        let task = rt::operator_new(size_of::<StrictMock<MockIdleTask>>()) as *mut StrictMock<MockIdleTask>;
        StrictMock::<MockIdleTask>::construct(task);
        PlatformTest::<DefaultPlatformWithMockTime>::call_idle_on_foreground_thread(
            this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            task as *mut IdleTask,
        );
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockIdleTask::gmock_die(task as *mut MockIdleTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            218,
            c"*task".as_ptr(),
            c"Die()".as_ptr(),
        );
    }
}

pub static DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PENDING_IDLE_TASKS_ARE_DESTROYED_ON_SHUTDOWN_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_default_platform_test_with_mock_time_pending_idle_tasks_are_destroyed_on_shutdown_test_test_info() {
    *DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PENDING_IDLE_TASKS_ARE_DESTROYED_ON_SHUTDOWN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DefaultPlatformTestWithMockTime".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PendingIdleTasksAreDestroyedOnShutdown".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 215)).0, get_type_id_default_platform_test_with_mock_time(), SuiteApiResolver::<DefaultPlatformTestWithMockTime>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), 215), SuiteApiResolver::<DefaultPlatformTestWithMockTime>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), 215), UniquePtrDefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest>, UniquePtrDefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest>(TestFactoryImpl::<DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest>::new_default_platform_test_with_mock_time_pending_idle_tasks_are_destroyed_on_shutdown_test())).0) as *mut TestFactoryBase)
    };
}

impl DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DefaultPlatformTestWithMockTime::construct(this as *mut DefaultPlatformTestWithMockTime);
        *(this as *mut *const rt::Table) =
            rt::table!(DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PENDING_IDLE_TASKS_ARE_DESTROYED_ON_SHUTDOWN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DefaultPlatformTestWithMockTime::destroy(this as *mut DefaultPlatformTestWithMockTime);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTestVtable {
    pub destroy: unsafe fn(*mut DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest),
    pub delete: unsafe fn(*mut DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest),
    pub set_up: unsafe fn(*mut DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest),
    pub tear_down: unsafe fn(*mut DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest),
    pub test_body: unsafe fn(*mut DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest),
    pub setup: unsafe fn(
        *mut DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PENDING_IDLE_TASKS_ARE_DESTROYED_ON_SHUTDOWN_TEST_VTABLE: rt::Const<(
    rt::VTable<DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTestVtable {
        destroy: DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest::destroy,
        delete: |p0| unsafe {
            DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBackgroundTask {
    pub base: Task,
    pub gmock00_die_229: FunctionMocker,
    pub sem: *mut Semaphore,
    pub executed: *mut bool,
}

impl TestBackgroundTask {
    #[inline]
    pub unsafe fn construct(this: *mut Self, sem: *mut Semaphore, executed: *mut bool) {
        *(this as *mut Task) = Task::new();
        (*this).base.vptr = rt::table!(TEST_BACKGROUND_TASK_VTABLE);
        FunctionMocker::construct_12(&raw mut (*this).gmock00_die_229);
        (*this).sem = sem;
        (*this).executed = executed;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TEST_BACKGROUND_TASK_VTABLE);
        Self::die(this);
        FunctionMocker::destroy::<tuple_0, tuple_0, function_6>(&raw mut (*this).gmock00_die_229);
        Task::destroy(this as *mut Task);
    }

    #[inline]
    pub unsafe fn die(this: *mut Self) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock00_die_229.base,
            this as *const rt::c_void,
            c"Die".as_ptr(),
        );
        FunctionMocker::invoke_fn(&raw mut (*this).gmock00_die_229);
    }

    #[inline]
    pub unsafe fn gmock_die(this: *mut Self) -> MockSpec<tuple_0> {
        UntypedFunctionMockerBase::register_owner(&raw mut (*this).gmock00_die_229.base, this as *const rt::c_void);
        FunctionMocker::with_2(&raw mut (*this).gmock00_die_229)
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        *(*this).executed = true;
        Semaphore::signal((*this).sem);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBackgroundTaskVtable {
    pub destroy: unsafe fn(*mut TestBackgroundTask),
    pub delete: unsafe fn(*mut TestBackgroundTask),
    pub run: unsafe fn(*mut TestBackgroundTask),
}

pub static TEST_BACKGROUND_TASK_VTABLE: rt::Const<(rt::VTable<TestBackgroundTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestBackgroundTaskVtable {
            destroy: TestBackgroundTask::destroy,
            delete: |p0| unsafe {
                TestBackgroundTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: TestBackgroundTask::run,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomDefaultPlatformTestRunBackgroundTaskTest {
    pub base: Test,
}

impl CustomDefaultPlatformTestRunBackgroundTaskTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            platform = DefaultPlatform::construct(
                1,
                IdleTaskSupport::Disabled,
                unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                PriorityMode::DontApply
            )
        );
        rt::object!(sem = Semaphore::construct(0));
        let mut task_executed = false;
        let task = rt::operator_new(size_of::<StrictMock<TestBackgroundTask>>()) as *mut StrictMock<TestBackgroundTask>;
        StrictMock::<TestBackgroundTask>::construct_with_arg1(task, &mut { sem }, &mut &raw mut task_executed);
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut TestBackgroundTask::gmock_die(task as *mut TestBackgroundTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            250,
            c"*task".as_ptr(),
            c"Die()".as_ptr(),
        );
        Platform::post_task_on_worker_thread(
            platform as *mut Platform,
            TaskPriority::UserVisible,
            unique_ptr::<Task, default_delete<Task>>::with_p(task as *mut Task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_78_VALUE.p() }),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Semaphore::wait_for(sem, &TimeDelta::from_seconds(1))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/libplatform/default-platform-unittest.cc"),
                        253,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sem.WaitFor(base::TimeDelta::FromSeconds(1))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(task_executed),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/libplatform/default-platform-unittest.cc"),
                        254,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"task_executed".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static CUSTOM_DEFAULT_PLATFORM_TEST_RUN_BACKGROUND_TASK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_custom_default_platform_test_run_background_task_test_test_info() {
    *CUSTOM_DEFAULT_PLATFORM_TEST_RUN_BACKGROUND_TASK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"CustomDefaultPlatformTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunBackgroundTask".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 243)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), 243), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), 243), UniquePtrCustomDefaultPlatformTestRunBackgroundTaskTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<CustomDefaultPlatformTestRunBackgroundTaskTest>, UniquePtrCustomDefaultPlatformTestRunBackgroundTaskTest>(TestFactoryImpl::<CustomDefaultPlatformTestRunBackgroundTaskTest>::new_custom_default_platform_test_run_background_task_test())).0) as *mut TestFactoryBase)
    };
}

impl CustomDefaultPlatformTestRunBackgroundTaskTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(CUSTOM_DEFAULT_PLATFORM_TEST_RUN_BACKGROUND_TASK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomDefaultPlatformTestRunBackgroundTaskTestVtable {
    pub destroy: unsafe fn(*mut CustomDefaultPlatformTestRunBackgroundTaskTest),
    pub delete: unsafe fn(*mut CustomDefaultPlatformTestRunBackgroundTaskTest),
    pub set_up: unsafe fn(*mut CustomDefaultPlatformTestRunBackgroundTaskTest),
    pub tear_down: unsafe fn(*mut CustomDefaultPlatformTestRunBackgroundTaskTest),
    pub test_body: unsafe fn(*mut CustomDefaultPlatformTestRunBackgroundTaskTest),
    pub setup: unsafe fn(*mut CustomDefaultPlatformTestRunBackgroundTaskTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CUSTOM_DEFAULT_PLATFORM_TEST_RUN_BACKGROUND_TASK_TEST_VTABLE: rt::Const<(
    rt::VTable<CustomDefaultPlatformTestRunBackgroundTaskTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomDefaultPlatformTestRunBackgroundTaskTestVtable {
        destroy: CustomDefaultPlatformTestRunBackgroundTaskTest::destroy,
        delete: |p0| unsafe {
            CustomDefaultPlatformTestRunBackgroundTaskTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CustomDefaultPlatformTestRunBackgroundTaskTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest {
    pub base: Test,
}

impl CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            shared_ptr<v8_platform::TaskRunner>,
            foreground_taskrunner = <shared_ptr<v8_platform::TaskRunner>>::new()
        );
        {
            rt::object!(platform = DefaultPlatformWithMockTime::construct(1));
            let mut dummy: i32 = 0;
            let isolate = &raw mut dummy as *mut Isolate;
            <shared_ptr<v8_platform::TaskRunner>>::assign_move(
                &raw mut foreground_taskrunner,
                &mut rt::scoped(DefaultPlatform::get_foreground_task_runner(
                    platform as *mut DefaultPlatform,
                    isolate,
                    TaskPriority::UserBlocking,
                ))
                .0,
            );
        }
        // It should still be possible to post foreground tasks, even when the
        // platform does not exist anymore.
        let task1 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::construct(task1);
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_die(task1 as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            271,
            c"*task1".as_ptr(),
            c"Die()".as_ptr(),
        );
        v8_platform::TaskRunner::post_task(
            foreground_taskrunner.arrow(),
            unique_ptr::<Task, default_delete<Task>>::with_p(task1 as *mut Task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_58_VALUE.p() }),
        );
        let task2 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::construct(task2);
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockTask::gmock_die(task2 as *mut MockTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            275,
            c"*task2".as_ptr(),
            c"Die()".as_ptr(),
        );
        v8_platform::TaskRunner::post_delayed_task(
            foreground_taskrunner.arrow(),
            unique_ptr::<Task, default_delete<Task>>::with_p(task2 as *mut Task),
            1e01,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_481_VALUE.p() }),
        );
        let task3 = rt::operator_new(size_of::<StrictMock<MockIdleTask>>()) as *mut StrictMock<MockIdleTask>;
        StrictMock::<MockIdleTask>::construct(task3);
        MockSpec::<tuple_0>::internal_expected_at::<tuple_0, function_6>(
            MockSpec::<tuple_0>::call(
                &mut MockIdleTask::gmock_die(task3 as *mut MockIdleTask),
                WithoutMatchers::get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            279,
            c"*task3".as_ptr(),
            c"Die()".as_ptr(),
        );
        v8_platform::TaskRunner::post_idle_task(
            foreground_taskrunner.arrow(),
            unique_ptr::<IdleTask, default_delete<IdleTask>>::with_p(task3 as *mut IdleTask),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_170_VALUE.p() }),
        );
    }
}

pub static CUSTOM_DEFAULT_PLATFORM_TEST_POST_FOREGROUND_TASK_AFTER_PLATFORM_TERMINATION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_custom_default_platform_test_post_foreground_task_after_platform_termination_test_test_info() {
    *CUSTOM_DEFAULT_PLATFORM_TEST_POST_FOREGROUND_TASK_AFTER_PLATFORM_TERMINATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"CustomDefaultPlatformTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PostForegroundTaskAfterPlatformTermination".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 257)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), 257), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(), 257), UniquePtrCustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest>, UniquePtrCustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest>(TestFactoryImpl::<CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest>::new_custom_default_platform_test_post_foreground_task_after_platform_termination_test())).0) as *mut TestFactoryBase)
    };
}

impl CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            rt::table!(CUSTOM_DEFAULT_PLATFORM_TEST_POST_FOREGROUND_TASK_AFTER_PLATFORM_TERMINATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTestVtable {
    pub destroy: unsafe fn(*mut CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest),
    pub delete: unsafe fn(*mut CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest),
    pub set_up: unsafe fn(*mut CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest),
    pub tear_down: unsafe fn(*mut CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest),
    pub test_body: unsafe fn(*mut CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest),
    pub setup: unsafe fn(
        *mut CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CUSTOM_DEFAULT_PLATFORM_TEST_POST_FOREGROUND_TASK_AFTER_PLATFORM_TERMINATION_TEST_VTABLE: rt::Const<(
    rt::VTable<CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTestVtable {
        destroy: CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest::destroy,
        delete: |p0| unsafe {
            CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
