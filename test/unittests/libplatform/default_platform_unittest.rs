// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libplatform/default-platform-unittest.cc

use std::ptr;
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
use crate::lib::tuple::{TupleMatcher, tuple_0};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::libplatform::default_platform::DefaultPlatform;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_149_VALUE, SOURCE_LOCATION_IMPL_168_VALUE, SOURCE_LOCATION_IMPL_220_VALUE,
    SOURCE_LOCATION_IMPL_221_VALUE, SOURCE_LOCATION_IMPL_25_VALUE, SOURCE_LOCATION_IMPL_366_VALUE,
    SOURCE_LOCATION_IMPL_575_VALUE, SOURCE_LOCATION_IMPL_578_VALUE,
};
use crate::test_::unittests::copies::lib::tuple::TupleF64;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_default_platform_test, get_type_id_default_platform_test_with_mock_time,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::OnceAction;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::StrictMock;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    FunctionMocker, InSequence, MockSpec, expect_call,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{
    Function, WithoutMatchers,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false, expect_false_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTask {
    pub base: Task,
    pub gmock00_run_22: FunctionMocker,
    pub gmock00_die_23: FunctionMocker,
}

rt::derives!(MockTask, base: Task);

impl MockTask {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<Task>().m() = Task::new();
        self.m().vptr = Ptr::new(rt::table!(MOCK_TASK_VTABLE));
        self.gmock00_run_22.construct_12();
        self.gmock00_die_23.construct_12();
    }

    /// See issue v8:8185
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MOCK_TASK_VTABLE));
        self.die();
        self.gmock00_die_23.destroy::<tuple_0, tuple_0, function_6>();
        self.gmock00_run_22.destroy::<tuple_0, tuple_0, function_6>();
        Task::destroy(self);
    }

    #[inline]
    pub unsafe fn run(&self) {
        self.gmock00_run_22.set_owner_and_name(self.p().cast(), c"Run".p());
        self.gmock00_run_22.invoke_fn();
    }

    #[inline]
    pub unsafe fn gmock_run(&self) -> MockSpec<tuple_0> {
        self.gmock00_run_22.register_owner(self.p().cast());
        self.gmock00_run_22.with_2()
    }

    #[inline]
    pub unsafe fn gmock_run_with_without_matchers(&self, p1: WithoutMatchers, p2: Ptr<Function>) -> MockSpec<tuple_0> {
        self.gmock_run()
    }

    #[inline]
    pub unsafe fn die(&self) {
        self.gmock00_die_23.set_owner_and_name(self.p().cast(), c"Die".p());
        self.gmock00_die_23.invoke_fn();
    }

    #[inline]
    pub unsafe fn gmock_die(&self) -> MockSpec<tuple_0> {
        self.gmock00_die_23.register_owner(self.p().cast());
        self.gmock00_die_23.with_2()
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
    type_info: ptr::null(),
    slots: MockTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockIdleTask {
    pub base: IdleTask,
    pub gmock01_run_29: FunctionMocker,
    pub gmock00_die_30: FunctionMocker,
}

rt::derives!(MockIdleTask, base: IdleTask);

impl MockIdleTask {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<IdleTask>().m() = IdleTask::new();
        self.m().vptr = Ptr::new(rt::table!(MOCK_IDLE_TASK_VTABLE));
        self.gmock01_run_29.construct_15();
        self.gmock00_die_30.construct_12();
    }

    /// See issue v8:8185
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MOCK_IDLE_TASK_VTABLE));
        self.die();
        self.gmock00_die_30.destroy::<tuple_0, tuple_0, function_6>();
        self.gmock01_run_29.destroy::<TupleMatcher<Matcher<f64>>, TupleF64, function<*const __policy_storage, f64>>();
        IdleTask::destroy(self);
    }

    #[inline]
    pub unsafe fn run(&self, gmock_a0: f64) {
        self.gmock01_run_29.set_owner_and_name(self.p().cast(), c"Run".p());
        self.gmock01_run_29.invoke::<_, _, f64>(gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_run(&self, ret: Ptr<MockSpec<TupleMatcher<Matcher<f64>>>>, gmock_a0: Ptr<Matcher<f64>>) {
        self.gmock01_run_29.register_owner(self.p().cast());
        self.gmock01_run_29.with(ret, Ptr::to(&mut rt::scoped(<Matcher<f64>>::new_copy(gmock_a0)).0));
    }

    #[inline]
    pub unsafe fn die(&self) {
        self.gmock00_die_30.set_owner_and_name(self.p().cast(), c"Die".p());
        self.gmock00_die_30.invoke_fn();
    }

    #[inline]
    pub unsafe fn gmock_die(&self) -> MockSpec<tuple_0> {
        self.gmock00_die_30.register_owner(self.p().cast());
        self.gmock00_die_30.with_2()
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
    type_info: ptr::null(),
    slots: MockIdleTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { (*p0).run(p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformWithMockTime {
    pub base: DefaultPlatform,
}

rt::derives!(DefaultPlatformWithMockTime, base: DefaultPlatform);

impl DefaultPlatformWithMockTime {
    #[inline]
    pub unsafe fn destroy(&self) { DefaultPlatform::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, thread_pool_size: i32) {
        DefaultPlatform::construct(
            self,
            thread_pool_size,
            IdleTaskSupport::Enabled,
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
            PriorityMode::DontApply,
        );
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_PLATFORM_WITH_MOCK_TIME_VTABLE));
        *MOCK_TIME.p().m() = 0.0;
        self.set_time_function_for_testing(Some(|| *MOCK_TIME.p()));
    }

    #[inline]
    pub unsafe fn increase_time(&self, seconds: f64) { *MOCK_TIME.p().m() += seconds; }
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
    unsafe fn destroy(this: *mut DefaultPlatformWithMockTime) { DefaultPlatformWithMockTime::destroy(&*this) }
}

pub static DEFAULT_PLATFORM_WITH_MOCK_TIME_VTABLE: rt::Const<(rt::VTable<DefaultPlatformWithMockTimeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DefaultPlatformWithMockTimeVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_page_allocator: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut DefaultPlatform).get_page_allocator();
                p_.raw()
            },
            get_thread_isolated_allocator: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut DefaultPlatform).get_thread_isolated_allocator();
                p_.raw()
            },
            get_zero_segment_size: |p0| unsafe { Ptr::new(p0 as *mut DefaultPlatform).get_zero_segment_size() },
            on_critical_memory_pressure: |p0| unsafe { Ptr::new(p0 as *mut Platform).on_critical_memory_pressure() },
            number_of_worker_threads: |p0| unsafe { Ptr::new(p0 as *mut DefaultPlatform).number_of_worker_threads() },
            get_foreground_task_runner: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut DefaultPlatform)
                    .get_foreground_task_runner(Ptr::new(p1), TaskPriority::from_raw(p2))
            },
            idle_tasks_enabled: |p0, p1| unsafe {
                Ptr::new(p0 as *mut DefaultPlatform).idle_tasks_enabled(Ptr::new(p1))
            },
            create_boostable_priority_scope: |p0| unsafe {
                Ptr::new(p0 as *mut Platform).create_boostable_priority_scope()
            },
            create_blocking_scope: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Platform).create_blocking_scope(BlockingType::from_raw(p1))
            },
            monotonically_increasing_time: |p0| unsafe {
                Ptr::new(p0 as *mut DefaultPlatform).monotonically_increasing_time()
            },
            current_clock_time_milliseconds: |p0| unsafe {
                Ptr::new(p0 as *mut Platform).current_clock_time_milliseconds()
            },
            current_clock_time_millis: |p0| unsafe { Ptr::new(p0 as *mut DefaultPlatform).current_clock_time_millis() },
            current_clock_time_milliseconds_high_resolution: |p0| unsafe {
                Ptr::new(p0 as *mut Platform).current_clock_time_milliseconds_high_resolution()
            },
            get_stack_trace_printer: |p0| unsafe { Ptr::new(p0 as *mut DefaultPlatform).get_stack_trace_printer() },
            get_tracing_controller: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut DefaultPlatform).get_tracing_controller();
                p_.raw()
            },
            dump_without_crashing: |p0| unsafe { Ptr::new(p0 as *mut Platform).dump_without_crashing() },
            get_high_allocation_throughput_observer: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Platform).get_high_allocation_throughput_observer();
                p_.raw()
            },
            create_job_impl: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut DefaultPlatform).create_job_impl(
                    TaskPriority::from_raw(p1),
                    rt::same_bytes(p2),
                    Ptr::new(p3),
                )
            },
            post_task_on_worker_thread_impl: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut DefaultPlatform).post_task_on_worker_thread_impl(
                    TaskPriority::from_raw(p1),
                    rt::same_bytes(p2),
                    Ptr::new(p3),
                )
            },
            post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut DefaultPlatform).post_delayed_task_on_worker_thread_impl(
                    TaskPriority::from_raw(p1),
                    rt::same_bytes(p2),
                    p3,
                    Ptr::new(p4),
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

rt::derives!([Platform: Copy] PlatformTest<Platform>, base: Test);

impl PlatformTest<DefaultPlatform> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PLATFORM_TEST_DEFAULT_PLATFORM_VTABLE));
        self.platform.construct(0, IdleTaskSupport::Disabled, unique_ptr::new(), PriorityMode::DontApply);
        self.in_sequence.construct();
        self.m().task_runner = <shared_ptr<v8_platform::TaskRunner>>::new();
        self.m().dummy = 0;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PLATFORM_TEST_DEFAULT_PLATFORM_VTABLE));
        self.task_runner.destroy();
        self.in_sequence.destroy();
        self.platform.destroy();
        Test::destroy(self);
    }

    #[inline]
    pub unsafe fn task_runner(&self) -> shared_ptr<v8_platform::TaskRunner> {
        if !self.task_runner.to_bool() {
            self.task_runner.assign_move(Ptr::to(
                &mut rt::scoped(self.platform.get_foreground_task_runner(self.isolate(), TaskPriority::UserBlocking)).0,
            ));
        }
        // DCHECK_NOT_NULL(task_runner);
        shared_ptr::new_copy(self.task_runner)
    }

    #[inline]
    pub unsafe fn call_non_nestable_on_foreground_thread(&self, task: Ptr<Task>) {
        rt::scoped(self.task_runner()).0.post_non_nestable_task(
            unique_ptr::with_ptr(task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_366_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn pump_message_loop(&self) -> bool {
        self.platform.pump_message_loop(self.isolate(), MessageLoopBehavior::DoNotWait)
    }
}

impl PlatformTest<DefaultPlatformWithMockTime> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PLATFORM_TEST_DEFAULT_PLATFORM_WITH_MOCK_TIME_VTABLE));
        self.platform.construct(0);
        self.in_sequence.construct();
        self.m().task_runner = <shared_ptr<v8_platform::TaskRunner>>::new();
        self.m().dummy = 0;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PLATFORM_TEST_DEFAULT_PLATFORM_WITH_MOCK_TIME_VTABLE));
        self.task_runner.destroy();
        self.in_sequence.destroy();
        self.platform.destroy();
        Test::destroy(self);
    }

    #[inline]
    pub unsafe fn task_runner(&self) -> shared_ptr<v8_platform::TaskRunner> {
        if !self.task_runner.to_bool() {
            self.task_runner.assign_move(Ptr::to(
                &mut rt::scoped(self.platform.get_foreground_task_runner(self.isolate(), TaskPriority::UserBlocking)).0,
            ));
        }
        // DCHECK_NOT_NULL(task_runner);
        shared_ptr::new_copy(self.task_runner)
    }

    #[inline]
    pub unsafe fn call_delayed_on_foreground_thread(&self, task: Ptr<Task>, delay_in_seconds: f64) {
        rt::scoped(self.task_runner()).0.post_delayed_task(
            unique_ptr::with_ptr(task),
            delay_in_seconds,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_25_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn call_idle_on_foreground_thread(&self, task: Ptr<IdleTask>) {
        rt::scoped(self.task_runner()).0.post_idle_task(
            unique_ptr::with_ptr(task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_578_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn pump_message_loop(&self) -> bool {
        self.platform.pump_message_loop(self.isolate(), MessageLoopBehavior::DoNotWait)
    }
}

impl<Platform: Copy> PlatformTest<Platform> {
    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { Ptr::new(self.dummy as usize as *mut Isolate) }

    #[inline]
    pub unsafe fn platform(&self) -> Ptr<Platform> { self.platform.p() }

    /// These methods take ownership of the task. Tests might still reference them,
    /// if the tasks are expected to still exist.
    #[inline]
    pub unsafe fn call_on_foreground_thread(&self, task: Ptr<Task>)
    where
        Self: TaskRunner,
        Platform: CallOnForegroundThreadValue,
    {
        rt::scoped(<Self as TaskRunner>::task_runner(self)).0.post_task(
            unique_ptr::with_ptr(task),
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
        type_info: ptr::null(),
        slots: PlatformTestVtable::<DefaultPlatform> {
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

pub static PLATFORM_TEST_DEFAULT_PLATFORM_WITH_MOCK_TIME_VTABLE: rt::Const<(
    rt::VTable<PlatformTestVtable<DefaultPlatformWithMockTime>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PlatformTestVtable::<DefaultPlatformWithMockTime> {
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

rt::forward!(PlatformTest<DefaultPlatform> as TaskRunner: task_runner(&self) -> shared_ptr<v8_platform::TaskRunner> = Self::task_runner);
rt::forward!(PlatformTest<DefaultPlatformWithMockTime> as TaskRunner: task_runner(&self) -> shared_ptr<v8_platform::TaskRunner> = Self::task_runner);

pub trait TaskRunner: Sized {
    unsafe fn task_runner(&self) -> shared_ptr<v8_platform::TaskRunner>;
}

pub trait CallOnForegroundThreadValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTest {
    pub base: PlatformTest<DefaultPlatform>,
}

rt::derives!(DefaultPlatformTest, base: PlatformTest<DefaultPlatform>);

impl DefaultPlatformTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PlatformTest::<DefaultPlatform>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_PLATFORM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PlatformTest::<DefaultPlatform>::destroy(self); }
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
        type_info: ptr::null(),
        slots: DefaultPlatformTestVtable {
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
pub struct DefaultPlatformTestWithMockTime {
    pub base: PlatformTest<DefaultPlatformWithMockTime>,
}

rt::derives!(DefaultPlatformTestWithMockTime, base: PlatformTest<DefaultPlatformWithMockTime>);

impl DefaultPlatformTestWithMockTime {
    #[inline]
    pub unsafe fn construct(&self) {
        PlatformTest::<DefaultPlatformWithMockTime>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PlatformTest::<DefaultPlatformWithMockTime>::destroy(self); }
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
    type_info: ptr::null(),
    slots: DefaultPlatformTestWithMockTimeVtable {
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
pub struct DefaultPlatformTestPumpMessageLoopTest {
    pub base: DefaultPlatformTest,
}

rt::derives!(DefaultPlatformTestPumpMessageLoopTest, base: DefaultPlatformTest);

impl DefaultPlatformTestPumpMessageLoopTest {
    pub unsafe fn test_body(&self) {
        expect_false!(
            self.platform().pump_message_loop(self.isolate(), MessageLoopBehavior::DoNotWait),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"platform()->PumpMessageLoop(isolate())",
            97
        );
        let task = rt::operator_new(size_of::<StrictMock<MockTask>>()).cast::<StrictMock<MockTask>>();
        task.construct();
        self.call_on_foreground_thread(task.cast());
        Ptr::to(&mut task.gmock_run())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                101,
                c"*task".p(),
                c"Run()".p(),
            );
        expect_call!(task, 102);
        expect_true!(
            self.pump_message_loop(),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"PumpMessageLoop()",
            103
        );
        expect_false_2!(
            self.pump_message_loop(),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"PumpMessageLoop()",
            104
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DefaultPlatformTest".p(), rt::zeroed!(allocator<i8>))).0), c"PumpMessageLoop".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 96)).0), get_type_id_default_platform_test(), SuiteApiResolver::<DefaultPlatformTest>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), 96), SuiteApiResolver::<DefaultPlatformTest>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), 96), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDefaultPlatformTestPumpMessageLoopTest>(TestFactoryImpl::<DefaultPlatformTestPumpMessageLoopTest>::new_default_platform_test_pump_message_loop_test())).0).release().cast())
    };
}

impl DefaultPlatformTestPumpMessageLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DefaultPlatformTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEFAULT_PLATFORM_TEST_PUMP_MESSAGE_LOOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DefaultPlatformTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DefaultPlatformTestPumpMessageLoopTestVtable {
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
pub struct DefaultPlatformTestPumpMessageLoopWithTaskRunnerTest {
    pub base: DefaultPlatformTest,
}

rt::derives!(DefaultPlatformTestPumpMessageLoopWithTaskRunnerTest, base: DefaultPlatformTest);

impl DefaultPlatformTestPumpMessageLoopWithTaskRunnerTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            shared_ptr<v8_platform::TaskRunner>,
            taskrunner = self.platform().dyn_get_foreground_task_runner(self.isolate(), TaskPriority::UserBlocking)
        );
        expect_false!(
            self.pump_message_loop(),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"PumpMessageLoop()",
            110
        );
        let task = rt::operator_new(size_of::<StrictMock<MockTask>>()).cast::<StrictMock<MockTask>>();
        task.construct();
        taskrunner.post_task(
            unique_ptr::with_ptr(task.cast()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_221_VALUE.p() }),
        );
        Ptr::to(&mut task.gmock_run())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                114,
                c"*task".p(),
                c"Run()".p(),
            );
        expect_call!(task, 115);
        expect_true!(
            self.pump_message_loop(),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"PumpMessageLoop()",
            116
        );
        expect_false_2!(
            self.pump_message_loop(),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"PumpMessageLoop()",
            117
        );
    }
}

pub static DEFAULT_PLATFORM_TEST_PUMP_MESSAGE_LOOP_WITH_TASK_RUNNER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_default_platform_test_pump_message_loop_with_task_runner_test_test_info() {
    *DEFAULT_PLATFORM_TEST_PUMP_MESSAGE_LOOP_WITH_TASK_RUNNER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DefaultPlatformTest".p(), rt::zeroed!(allocator<i8>))).0), c"PumpMessageLoopWithTaskRunner".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 107)).0), get_type_id_default_platform_test(), SuiteApiResolver::<DefaultPlatformTest>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), 107), SuiteApiResolver::<DefaultPlatformTest>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), 107), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDefaultPlatformTestPumpMessageLoopWithTaskRunnerTest>(TestFactoryImpl::<DefaultPlatformTestPumpMessageLoopWithTaskRunnerTest>::new_default_platform_test_pump_message_loop_with_task_runner_test())).0).release().cast())
    };
}

impl DefaultPlatformTestPumpMessageLoopWithTaskRunnerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DefaultPlatformTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEFAULT_PLATFORM_TEST_PUMP_MESSAGE_LOOP_WITH_TASK_RUNNER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DefaultPlatformTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DefaultPlatformTestPumpMessageLoopWithTaskRunnerTestVtable {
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
pub struct DefaultPlatformTestPumpMessageLoopNestedTest {
    pub base: DefaultPlatformTest,
}

rt::derives!(DefaultPlatformTestPumpMessageLoopNestedTest, base: DefaultPlatformTest);

impl DefaultPlatformTestPumpMessageLoopNestedTest {
    pub unsafe fn test_body(&self) {
        expect_false!(
            self.pump_message_loop(),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"PumpMessageLoop()",
            121
        );
        let nestable_task1 = rt::operator_new(size_of::<StrictMock<MockTask>>()).cast::<StrictMock<MockTask>>();
        nestable_task1.construct();
        let non_nestable_task2 = rt::operator_new(size_of::<StrictMock<MockTask>>()).cast::<StrictMock<MockTask>>();
        non_nestable_task2.construct();
        let nestable_task3 = rt::operator_new(size_of::<StrictMock<MockTask>>()).cast::<StrictMock<MockTask>>();
        nestable_task3.construct();
        let non_nestable_task4 = rt::operator_new(size_of::<StrictMock<MockTask>>()).cast::<StrictMock<MockTask>>();
        non_nestable_task4.construct();
        self.call_on_foreground_thread(nestable_task1.cast());
        self.call_non_nestable_on_foreground_thread(non_nestable_task2.cast());
        self.call_on_foreground_thread(nestable_task3.cast());
        self.call_non_nestable_on_foreground_thread(non_nestable_task4.cast());
        // Nestable tasks are FIFO; non-nestable tasks are FIFO. A task being
        // non-nestable may cause it to be executed later, but not earlier.
        {
            let mut t = rt::room!(DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure);
            rt::temp!(t_2, OnceAction<function_6>);
            Ptr::to(&mut nestable_task1.gmock_run_with_without_matchers(WithoutMatchers::get(), Ptr::null()))
                .internal_expected_at::<tuple_0, function_6>(
                    c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                    134,
                    c"*nestable_task1".p(),
                    c"Run".p(),
                )
                .will_once({
                    t_2.p().construct({
                        t = DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure { this_: self.p() };
                        t.p()
                    });
                    t_2.live()
                });
        }
        Ptr::to(&mut nestable_task3.gmock_run())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                137,
                c"*nestable_task3".p(),
                c"Run()".p(),
            );
        Ptr::to(&mut nestable_task3.gmock_die())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                138,
                c"*nestable_task3".p(),
                c"Die()".p(),
            );
        Ptr::to(&mut nestable_task1.gmock_die())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                139,
                c"*nestable_task1".p(),
                c"Die()".p(),
            );
        expect_true!(
            self.pump_message_loop(),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"PumpMessageLoop()",
            140
        );
        Ptr::to(&mut non_nestable_task2.gmock_run())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                141,
                c"*non_nestable_task2".p(),
                c"Run()".p(),
            );
        Ptr::to(&mut non_nestable_task2.gmock_die())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                142,
                c"*non_nestable_task2".p(),
                c"Die()".p(),
            );
        expect_true!(
            self.pump_message_loop(),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"PumpMessageLoop()",
            143
        );
        Ptr::to(&mut non_nestable_task4.gmock_run())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                144,
                c"*non_nestable_task4".p(),
                c"Run()".p(),
            );
        Ptr::to(&mut non_nestable_task4.gmock_die())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                145,
                c"*non_nestable_task4".p(),
                c"Die()".p(),
            );
        expect_true!(
            self.pump_message_loop(),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"PumpMessageLoop()",
            146
        );
        expect_false_2!(
            self.pump_message_loop(),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"PumpMessageLoop()",
            148
        );
    }
}

pub static DEFAULT_PLATFORM_TEST_PUMP_MESSAGE_LOOP_NESTED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_default_platform_test_pump_message_loop_nested_test_test_info() {
    *DEFAULT_PLATFORM_TEST_PUMP_MESSAGE_LOOP_NESTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DefaultPlatformTest".p(), rt::zeroed!(allocator<i8>))).0), c"PumpMessageLoopNested".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 120)).0), get_type_id_default_platform_test(), SuiteApiResolver::<DefaultPlatformTest>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), 120), SuiteApiResolver::<DefaultPlatformTest>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), 120), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDefaultPlatformTestPumpMessageLoopNestedTest>(TestFactoryImpl::<DefaultPlatformTestPumpMessageLoopNestedTest>::new_default_platform_test_pump_message_loop_nested_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure {
    pub this_: Ptr<DefaultPlatformTestPumpMessageLoopNestedTest>,
}

impl DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) {
        expect_true_2!(
            self.this_.pump_message_loop(),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"PumpMessageLoop()",
            135
        );
    }
}

impl DefaultPlatformTestPumpMessageLoopNestedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DefaultPlatformTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEFAULT_PLATFORM_TEST_PUMP_MESSAGE_LOOP_NESTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DefaultPlatformTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DefaultPlatformTestPumpMessageLoopNestedTestVtable {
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
pub struct DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest {
    pub base: DefaultPlatformTestWithMockTime,
}

rt::derives!(DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest, base: DefaultPlatformTestWithMockTime);

impl DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest {
    pub unsafe fn test_body(&self) {
        expect_false!(
            self.pump_message_loop(),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"PumpMessageLoop()",
            152
        );
        let task1 = rt::operator_new(size_of::<StrictMock<MockTask>>()).cast::<StrictMock<MockTask>>();
        task1.construct();
        let task2 = rt::operator_new(size_of::<StrictMock<MockTask>>()).cast::<StrictMock<MockTask>>();
        task2.construct();
        self.call_delayed_on_foreground_thread(task2.cast(), 1e02);
        self.call_delayed_on_foreground_thread(task1.cast(), 1e01);
        expect_false!(
            self.pump_message_loop(),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"PumpMessageLoop()",
            159
        );
        self.platform().increase_time(11.0);
        Ptr::to(&mut task1.gmock_run())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                162,
                c"*task1".p(),
                c"Run()".p(),
            );
        Ptr::to(&mut task1.gmock_die())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                163,
                c"*task1".p(),
                c"Die()".p(),
            );
        expect_true!(
            self.pump_message_loop(),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"PumpMessageLoop()",
            164
        );
        expect_false!(
            self.pump_message_loop(),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"PumpMessageLoop()",
            166
        );
        self.platform().increase_time(9e01);
        Ptr::to(&mut task2.gmock_run())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                169,
                c"*task2".p(),
                c"Run()".p(),
            );
        Ptr::to(&mut task2.gmock_die())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                170,
                c"*task2".p(),
                c"Die()".p(),
            );
        expect_true_2!(
            self.pump_message_loop(),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"PumpMessageLoop()",
            171
        );
    }
}

pub static DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PUMP_MESSAGE_LOOP_DELAYED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_default_platform_test_with_mock_time_pump_message_loop_delayed_test_test_info() {
    *DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PUMP_MESSAGE_LOOP_DELAYED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DefaultPlatformTestWithMockTime".p(), rt::zeroed!(allocator<i8>))).0), c"PumpMessageLoopDelayed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 151)).0), get_type_id_default_platform_test_with_mock_time(), SuiteApiResolver::<DefaultPlatformTestWithMockTime>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), 151), SuiteApiResolver::<DefaultPlatformTestWithMockTime>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), 151), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest>(TestFactoryImpl::<DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest>::new_default_platform_test_with_mock_time_pump_message_loop_delayed_test())).0).release().cast())
    };
}

impl DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DefaultPlatformTestWithMockTime::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PUMP_MESSAGE_LOOP_DELAYED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DefaultPlatformTestWithMockTime::destroy(self); }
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
    type_info: ptr::null(),
    slots: DefaultPlatformTestWithMockTimePumpMessageLoopDelayedTestVtable {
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
pub struct DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest {
    pub base: DefaultPlatformTestWithMockTime,
}

rt::derives!(DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest, base: DefaultPlatformTestWithMockTime);

impl DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest {
    pub unsafe fn test_body(&self) {
        expect_false!(
            self.pump_message_loop(),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"PumpMessageLoop()",
            175
        );
        let task1 = rt::operator_new(size_of::<StrictMock<MockTask>>()).cast::<StrictMock<MockTask>>();
        task1.construct();
        let task2 = rt::operator_new(size_of::<StrictMock<MockTask>>()).cast::<StrictMock<MockTask>>();
        task2.construct();
        let task3 = rt::operator_new(size_of::<StrictMock<MockTask>>()).cast::<StrictMock<MockTask>>();
        task3.construct();
        self.call_on_foreground_thread(task1.cast());
        self.call_delayed_on_foreground_thread(task2.cast(), 1e01);
        self.platform().increase_time(11.0);
        Ptr::to(&mut task1.gmock_run())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                184,
                c"*task1".p(),
                c"Run()".p(),
            );
        Ptr::to(&mut task1.gmock_die())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                185,
                c"*task1".p(),
                c"Die()".p(),
            );
        expect_true!(
            self.pump_message_loop(),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"PumpMessageLoop()",
            186
        );
        self.call_on_foreground_thread(task3.cast());
        Ptr::to(&mut task2.gmock_run())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                190,
                c"*task2".p(),
                c"Run()".p(),
            );
        Ptr::to(&mut task2.gmock_die())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                191,
                c"*task2".p(),
                c"Die()".p(),
            );
        expect_true!(
            self.pump_message_loop(),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"PumpMessageLoop()",
            192
        );
        Ptr::to(&mut task3.gmock_run())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                193,
                c"*task3".p(),
                c"Run()".p(),
            );
        Ptr::to(&mut task3.gmock_die())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                194,
                c"*task3".p(),
                c"Die()".p(),
            );
        expect_true_2!(
            self.pump_message_loop(),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"PumpMessageLoop()",
            195
        );
    }
}

pub static DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PUMP_MESSAGE_LOOP_NO_STARVATION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_default_platform_test_with_mock_time_pump_message_loop_no_starvation_test_test_info() {
    *DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PUMP_MESSAGE_LOOP_NO_STARVATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DefaultPlatformTestWithMockTime".p(), rt::zeroed!(allocator<i8>))).0), c"PumpMessageLoopNoStarvation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 174)).0), get_type_id_default_platform_test_with_mock_time(), SuiteApiResolver::<DefaultPlatformTestWithMockTime>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), 174), SuiteApiResolver::<DefaultPlatformTestWithMockTime>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), 174), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest>(TestFactoryImpl::<DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest>::new_default_platform_test_with_mock_time_pump_message_loop_no_starvation_test())).0).release().cast())
    };
}

impl DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DefaultPlatformTestWithMockTime::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PUMP_MESSAGE_LOOP_NO_STARVATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DefaultPlatformTestWithMockTime::destroy(self); }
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
    type_info: ptr::null(),
    slots: DefaultPlatformTestWithMockTimePumpMessageLoopNoStarvationTestVtable {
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
pub struct DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest {
    pub base: DefaultPlatformTestWithMockTime,
}

rt::derives!(DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest, base: DefaultPlatformTestWithMockTime);

impl DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest {
    pub unsafe fn test_body(&self) {
        let task = rt::operator_new(size_of::<StrictMock<MockTask>>()).cast::<StrictMock<MockTask>>();
        task.construct();
        self.call_delayed_on_foreground_thread(task.cast(), 1e01);
        expect_call!(task, 202);
    }
}

pub static DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PENDING_DELAYED_TASKS_ARE_DESTROYED_ON_SHUTDOWN_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_default_platform_test_with_mock_time_pending_delayed_tasks_are_destroyed_on_shutdown_test_test_info()
 {
    *DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PENDING_DELAYED_TASKS_ARE_DESTROYED_ON_SHUTDOWN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DefaultPlatformTestWithMockTime".p(), rt::zeroed!(allocator<i8>))).0), c"PendingDelayedTasksAreDestroyedOnShutdown".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 199)).0), get_type_id_default_platform_test_with_mock_time(), SuiteApiResolver::<DefaultPlatformTestWithMockTime>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), 199), SuiteApiResolver::<DefaultPlatformTestWithMockTime>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), 199), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest>(TestFactoryImpl::<DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest>::new_default_platform_test_with_mock_time_pending_delayed_tasks_are_destroyed_on_shutdown_test())).0).release().cast())
    };
}

impl DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DefaultPlatformTestWithMockTime::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PENDING_DELAYED_TASKS_ARE_DESTROYED_ON_SHUTDOWN_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DefaultPlatformTestWithMockTime::destroy(self); }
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
    type_info: ptr::null(),
    slots: DefaultPlatformTestWithMockTimePendingDelayedTasksAreDestroyedOnShutdownTestVtable {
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
pub struct DefaultPlatformTestWithMockTimeRunIdleTasksTest {
    pub base: DefaultPlatformTestWithMockTime,
}

rt::derives!(DefaultPlatformTestWithMockTimeRunIdleTasksTest, base: DefaultPlatformTestWithMockTime);

impl DefaultPlatformTestWithMockTimeRunIdleTasksTest {
    pub unsafe fn test_body(&self) {
        let task = rt::operator_new(size_of::<StrictMock<MockIdleTask>>()).cast::<StrictMock<MockIdleTask>>();
        task.construct();
        self.call_idle_on_foreground_thread(task.cast());
        {
            rt::temp!(t, Matcher<f64>);
            t.p().construct_from_value(42.0 + 23.0);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<f64>>>);
            task.gmock_run(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<TupleF64, function<*const __policy_storage, f64>>(
                    c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                    208,
                    c"*task".p(),
                    c"Run(42.0 + 23.0)".p(),
                );
        }
        expect_call!(task, 209);
        self.platform().increase_time(23.0);
        self.platform().run_idle_tasks(self.isolate(), 42.0);
    }
}

pub static DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_RUN_IDLE_TASKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_default_platform_test_with_mock_time_run_idle_tasks_test_test_info() {
    *DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_RUN_IDLE_TASKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DefaultPlatformTestWithMockTime".p(), rt::zeroed!(allocator<i8>))).0), c"RunIdleTasks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 205)).0), get_type_id_default_platform_test_with_mock_time(), SuiteApiResolver::<DefaultPlatformTestWithMockTime>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), 205), SuiteApiResolver::<DefaultPlatformTestWithMockTime>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), 205), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDefaultPlatformTestWithMockTimeRunIdleTasksTest>(TestFactoryImpl::<DefaultPlatformTestWithMockTimeRunIdleTasksTest>::new_default_platform_test_with_mock_time_run_idle_tasks_test())).0).release().cast())
    };
}

impl DefaultPlatformTestWithMockTimeRunIdleTasksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DefaultPlatformTestWithMockTime::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_RUN_IDLE_TASKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DefaultPlatformTestWithMockTime::destroy(self); }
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
    type_info: ptr::null(),
    slots: DefaultPlatformTestWithMockTimeRunIdleTasksTestVtable {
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
pub struct DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest {
    pub base: DefaultPlatformTestWithMockTime,
}

rt::derives!(DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest, base: DefaultPlatformTestWithMockTime);

impl DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest {
    pub unsafe fn test_body(&self) {
        let task = rt::operator_new(size_of::<StrictMock<MockIdleTask>>()).cast::<StrictMock<MockIdleTask>>();
        task.construct();
        self.call_idle_on_foreground_thread(task.cast());
        expect_call!(task, 218);
    }
}

pub static DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PENDING_IDLE_TASKS_ARE_DESTROYED_ON_SHUTDOWN_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_default_platform_test_with_mock_time_pending_idle_tasks_are_destroyed_on_shutdown_test_test_info() {
    *DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PENDING_IDLE_TASKS_ARE_DESTROYED_ON_SHUTDOWN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DefaultPlatformTestWithMockTime".p(), rt::zeroed!(allocator<i8>))).0), c"PendingIdleTasksAreDestroyedOnShutdown".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 215)).0), get_type_id_default_platform_test_with_mock_time(), SuiteApiResolver::<DefaultPlatformTestWithMockTime>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), 215), SuiteApiResolver::<DefaultPlatformTestWithMockTime>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), 215), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest>(TestFactoryImpl::<DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest>::new_default_platform_test_with_mock_time_pending_idle_tasks_are_destroyed_on_shutdown_test())).0).release().cast())
    };
}

impl DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DefaultPlatformTestWithMockTime::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            DEFAULT_PLATFORM_TEST_WITH_MOCK_TIME_PENDING_IDLE_TASKS_ARE_DESTROYED_ON_SHUTDOWN_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DefaultPlatformTestWithMockTime::destroy(self); }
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
    type_info: ptr::null(),
    slots: DefaultPlatformTestWithMockTimePendingIdleTasksAreDestroyedOnShutdownTestVtable {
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
pub struct TestBackgroundTask {
    pub base: Task,
    pub gmock00_die_229: FunctionMocker,
    pub sem: Ptr<Semaphore>,
    pub executed: Ptr<bool>,
}

rt::derives!(TestBackgroundTask, base: Task);

impl TestBackgroundTask {
    #[inline]
    pub unsafe fn construct(&self, sem: Ptr<Semaphore>, executed: Ptr<bool>) {
        *self.p().cast::<Task>().m() = Task::new();
        self.m().vptr = Ptr::new(rt::table!(TEST_BACKGROUND_TASK_VTABLE));
        self.gmock00_die_229.construct_12();
        self.m().sem = sem;
        self.m().executed = executed;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEST_BACKGROUND_TASK_VTABLE));
        self.die();
        self.gmock00_die_229.destroy::<tuple_0, tuple_0, function_6>();
        Task::destroy(self);
    }

    #[inline]
    pub unsafe fn die(&self) {
        self.gmock00_die_229.set_owner_and_name(self.p().cast(), c"Die".p());
        self.gmock00_die_229.invoke_fn();
    }

    #[inline]
    pub unsafe fn gmock_die(&self) -> MockSpec<tuple_0> {
        self.gmock00_die_229.register_owner(self.p().cast());
        self.gmock00_die_229.with_2()
    }

    #[inline]
    pub unsafe fn run(&self) {
        *self.executed.m() = true;
        self.sem.signal();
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
        type_info: ptr::null(),
        slots: TestBackgroundTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomDefaultPlatformTestRunBackgroundTaskTest {
    pub base: Test,
}

rt::derives!(CustomDefaultPlatformTestRunBackgroundTaskTest, base: Test);

impl CustomDefaultPlatformTestRunBackgroundTaskTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            platform =
                DefaultPlatform::construct(1, IdleTaskSupport::Disabled, unique_ptr::new(), PriorityMode::DontApply)
        );
        rt::object!(sem = Semaphore::construct(0));
        let mut task_executed = false;
        let task =
            rt::operator_new(size_of::<StrictMock<TestBackgroundTask>>()).cast::<StrictMock<TestBackgroundTask>>();
        task.construct_with_arg1(Ptr::to(&mut { sem }), Ptr::to(&mut task_executed.p()));
        expect_call!(task, 250);
        platform.post_task_on_worker_thread(
            TaskPriority::UserVisible,
            unique_ptr::with_ptr(task.cast()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_168_VALUE.p() }),
        );
        expect_true!(
            sem.wait_for(Ptr::to(&mut TimeDelta::from_seconds(1))),
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"sem.WaitFor(base::TimeDelta::FromSeconds(1))",
            253
        );
        expect_true_2!(
            task_executed,
            c"../../test/unittests/libplatform/default-platform-unittest.cc",
            c"task_executed",
            254
        );
    }
}

pub static CUSTOM_DEFAULT_PLATFORM_TEST_RUN_BACKGROUND_TASK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_custom_default_platform_test_run_background_task_test_test_info() {
    *CUSTOM_DEFAULT_PLATFORM_TEST_RUN_BACKGROUND_TASK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CustomDefaultPlatformTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunBackgroundTask".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 243)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), 243), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), 243), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCustomDefaultPlatformTestRunBackgroundTaskTest>(TestFactoryImpl::<CustomDefaultPlatformTestRunBackgroundTaskTest>::new_custom_default_platform_test_run_background_task_test())).0).release().cast())
    };
}

impl CustomDefaultPlatformTestRunBackgroundTaskTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CUSTOM_DEFAULT_PLATFORM_TEST_RUN_BACKGROUND_TASK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: CustomDefaultPlatformTestRunBackgroundTaskTestVtable {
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
pub struct CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest {
    pub base: Test,
}

rt::derives!(CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest, base: Test);

impl CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            shared_ptr<v8_platform::TaskRunner>,
            foreground_taskrunner = <shared_ptr<v8_platform::TaskRunner>>::new()
        );
        {
            rt::object!(platform = DefaultPlatformWithMockTime::construct(1));
            let mut dummy: i32 = 0;
            let isolate = dummy.p().cast::<Isolate>();
            foreground_taskrunner.assign_move(Ptr::to(
                &mut rt::scoped(platform.get_foreground_task_runner(isolate, TaskPriority::UserBlocking)).0,
            ));
        }
        // It should still be possible to post foreground tasks, even when the
        // platform does not exist anymore.
        let task1 = rt::operator_new(size_of::<StrictMock<MockTask>>()).cast::<StrictMock<MockTask>>();
        task1.construct();
        Ptr::to(&mut task1.gmock_die())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                271,
                c"*task1".p(),
                c"Die()".p(),
            );
        foreground_taskrunner.post_task(
            unique_ptr::with_ptr(task1.cast()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_220_VALUE.p() }),
        );
        let task2 = rt::operator_new(size_of::<StrictMock<MockTask>>()).cast::<StrictMock<MockTask>>();
        task2.construct();
        Ptr::to(&mut task2.gmock_die())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                275,
                c"*task2".p(),
                c"Die()".p(),
            );
        foreground_taskrunner.post_delayed_task(
            unique_ptr::with_ptr(task2.cast()),
            1e01,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_149_VALUE.p() }),
        );
        let task3 = rt::operator_new(size_of::<StrictMock<MockIdleTask>>()).cast::<StrictMock<MockIdleTask>>();
        task3.construct();
        Ptr::to(&mut task3.gmock_die())
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<tuple_0, function_6>(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".p(),
                279,
                c"*task3".p(),
                c"Die()".p(),
            );
        foreground_taskrunner.post_idle_task(
            unique_ptr::with_ptr(task3.cast()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_575_VALUE.p() }),
        );
    }
}

pub static CUSTOM_DEFAULT_PLATFORM_TEST_POST_FOREGROUND_TASK_AFTER_PLATFORM_TERMINATION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_custom_default_platform_test_post_foreground_task_after_platform_termination_test_test_info() {
    *CUSTOM_DEFAULT_PLATFORM_TEST_POST_FOREGROUND_TASK_AFTER_PLATFORM_TERMINATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CustomDefaultPlatformTest".p(), rt::zeroed!(allocator<i8>))).0), c"PostForegroundTaskAfterPlatformTermination".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 257)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), 257), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/default-platform-unittest.cc".p(), 257), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest>(TestFactoryImpl::<CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest>::new_custom_default_platform_test_post_foreground_task_after_platform_termination_test())).0).release().cast())
    };
}

impl CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            CUSTOM_DEFAULT_PLATFORM_TEST_POST_FOREGROUND_TASK_AFTER_PLATFORM_TERMINATION_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: CustomDefaultPlatformTestPostForegroundTaskAfterPlatformTerminationTestVtable {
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
