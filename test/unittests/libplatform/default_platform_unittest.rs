// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libplatform/default-platform-unittest.cc

use crate::include::libplatform::libplatform::{idle_task_support, message_loop_behavior, priority_mode};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, IdleTask, PageAllocator, Platform, Task, TaskPriority, TaskRunner,
    ThreadIsolatedAllocator, TracingController, task_priority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_TracingController_f7ec3, make_unique_T_712, unique_ptr_36a3,
    unique_ptr_5924, unique_ptr_62f3, unique_ptr_7127, unique_ptr_IdleTask, unique_ptr_JobHandle,
    unique_ptr_ScopedBlockingCall, unique_ptr_ScopedBoostablePriority, unique_ptr_a82c, unique_ptr_a959,
    unique_ptr_af35, unique_ptr_b0b8, unique_ptr_d23a, unique_ptr_ed2a,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::__Cr_tuple_ae173;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::libplatform::default_platform::{DefaultPlatform, DefaultPlatform_vtable};
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_02503, __Cr_source_location___impl_value_1163b,
    __Cr_source_location___impl_value_294d2, __Cr_source_location___impl_value_69372,
    __Cr_source_location___impl_value_6a267, __Cr_source_location___impl_value_be938,
    __Cr_source_location___impl_value_d4132, __Cr_source_location___impl_value_dab74,
    __Cr_source_location___impl_value_db562, __Cr_source_location___impl_value_eac52,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_DefaultPlatformTest, GetTypeId_DefaultPlatformTestWithMockTime,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::OnceAction;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::StrictMock;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    FunctionMocker, InSequence, MockSpec, UntypedFunctionMockerBase, internal_MockSpec_fn_a9d77,
    internal_TypedExpectation_fn_f1f5f,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{
    Function, WithoutMatchers,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTask {
    pub base: Task,
    pub gmock00_Run_22: FunctionMocker,
    pub gmock00_Die_23: FunctionMocker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTask_vtable {
    pub destroy: unsafe fn(*mut MockTask),
    pub delete: unsafe fn(*mut MockTask),
    pub Run: unsafe fn(*mut MockTask),
}

pub static MockTask_VTABLE: rt::Const<(rt::VTable<MockTask_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MockTask_vtable {
        destroy: MockTask::dtor,
        delete: |p0| unsafe {
            MockTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: MockTask::Run,
    },
},));

impl MockTask {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut Task) = Task::new();
        (*this).base.vptr = &raw const MockTask_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::internal_ctor_70130(&raw mut (*this).gmock00_Run_22);
        FunctionMocker::internal_ctor_70130(&raw mut (*this).gmock00_Die_23);
    }

    /// See issue v8:8185
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockTask_VTABLE.0.0.slots as *const rt::Table;
        Self::Die(this);
        FunctionMocker::internal_dtor_d488c(&raw mut (*this).gmock00_Die_23);
        FunctionMocker::internal_dtor_d488c(&raw mut (*this).gmock00_Run_22);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock00_Run_22.base,
            this as *const rt::c_void,
            c"Run".as_ptr(),
        );
        FunctionMocker::internal_Invoke_cc88f(&raw mut (*this).gmock00_Run_22);
    }

    #[inline]
    pub unsafe fn gmock_Run_WithoutMatchers_ref(
        this: *const Self,
        p1: WithoutMatchers,
        p2: *mut Function,
    ) -> MockSpec<__Cr_tuple_ae173> {
        Self::gmock_Run(this as *mut Self)
    }

    #[inline]
    pub unsafe fn gmock_Run(this: *mut Self) -> MockSpec<__Cr_tuple_ae173> {
        UntypedFunctionMockerBase::RegisterOwner(&raw mut (*this).gmock00_Run_22.base, this as *const rt::c_void);
        FunctionMocker::With(&raw mut (*this).gmock00_Run_22)
    }

    #[inline]
    pub unsafe fn Die(this: *mut Self) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock00_Die_23.base,
            this as *const rt::c_void,
            c"Die".as_ptr(),
        );
        FunctionMocker::internal_Invoke_cc88f(&raw mut (*this).gmock00_Die_23);
    }

    #[inline]
    pub unsafe fn gmock_Die(this: *mut Self) -> MockSpec<__Cr_tuple_ae173> {
        UntypedFunctionMockerBase::RegisterOwner(&raw mut (*this).gmock00_Die_23.base, this as *const rt::c_void);
        FunctionMocker::With(&raw mut (*this).gmock00_Die_23)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockIdleTask {
    pub base: IdleTask,
    pub gmock01_Run_29: FunctionMocker,
    pub gmock00_Die_30: FunctionMocker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockIdleTask_vtable {
    pub destroy: unsafe fn(*mut MockIdleTask),
    pub delete: unsafe fn(*mut MockIdleTask),
    pub Run: unsafe fn(*mut MockIdleTask, f64),
}

pub static MockIdleTask_VTABLE: rt::Const<(rt::VTable<MockIdleTask_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MockIdleTask_vtable {
        destroy: MockIdleTask::dtor,
        delete: |p0| unsafe {
            MockIdleTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: MockIdleTask::Run,
    },
},));

impl MockIdleTask {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut IdleTask) = IdleTask::new();
        (*this).base.vptr = &raw const MockIdleTask_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::internal_ctor_b2126(&raw mut (*this).gmock01_Run_29);
        FunctionMocker::internal_ctor_70130(&raw mut (*this).gmock00_Die_30);
    }

    /// See issue v8:8185
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockIdleTask_VTABLE.0.0.slots as *const rt::Table;
        Self::Die(this);
        FunctionMocker::internal_dtor_d488c(&raw mut (*this).gmock00_Die_30);
        FunctionMocker::internal_dtor_89d3c(&raw mut (*this).gmock01_Run_29);
        IdleTask::dtor(this as *mut IdleTask);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, gmock_a0: f64) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_Run_29.base,
            this as *const rt::c_void,
            c"Run".as_ptr(),
        );
        FunctionMocker::Invoke_f64(&raw mut (*this).gmock01_Run_29, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_Run(ret: *mut internal_MockSpec_fn_a9d77, this: *mut Self, gmock_a0: *const Matcher<f64>) {
        UntypedFunctionMockerBase::RegisterOwner(&raw mut (*this).gmock01_Run_29.base, this as *const rt::c_void);
        FunctionMocker::With_Matcher_f64(
            ret,
            &raw mut (*this).gmock01_Run_29,
            &mut rt::scoped(<Matcher<f64>>::testing_new_Matcher_f64_ref_5f21a(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn Die(this: *mut Self) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock00_Die_30.base,
            this as *const rt::c_void,
            c"Die".as_ptr(),
        );
        FunctionMocker::internal_Invoke_cc88f(&raw mut (*this).gmock00_Die_30);
    }

    #[inline]
    pub unsafe fn gmock_Die(this: *mut Self) -> MockSpec<__Cr_tuple_ae173> {
        UntypedFunctionMockerBase::RegisterOwner(&raw mut (*this).gmock00_Die_30.base, this as *const rt::c_void);
        FunctionMocker::With(&raw mut (*this).gmock00_Die_30)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformWithMockTime {
    pub base: DefaultPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformWithMockTime_vtable {
    pub destroy: unsafe fn(*mut DefaultPlatformWithMockTime),
    pub delete: unsafe fn(*mut DefaultPlatformWithMockTime),
    pub GetPageAllocator: unsafe fn(*mut DefaultPlatformWithMockTime) -> *mut PageAllocator,
    pub GetThreadIsolatedAllocator: unsafe fn(*mut DefaultPlatformWithMockTime) -> *mut ThreadIsolatedAllocator,
    pub GetZeroSegmentSize: unsafe fn(*mut DefaultPlatformWithMockTime) -> usize,
    pub OnCriticalMemoryPressure: unsafe fn(*mut DefaultPlatformWithMockTime),
    pub NumberOfWorkerThreads: unsafe fn(*mut DefaultPlatformWithMockTime) -> i32,
    pub GetForegroundTaskRunner:
        unsafe fn(*mut DefaultPlatformWithMockTime, *mut Isolate, TaskPriority) -> shared_ptr<TaskRunner>,
    pub IdleTasksEnabled: unsafe fn(*mut DefaultPlatformWithMockTime, *mut Isolate) -> bool,
    pub CreateBoostablePriorityScope: unsafe fn(*mut DefaultPlatformWithMockTime) -> unique_ptr_ScopedBoostablePriority,
    pub CreateBlockingScope: unsafe fn(*mut DefaultPlatformWithMockTime, BlockingType) -> unique_ptr_ScopedBlockingCall,
    pub MonotonicallyIncreasingTime: unsafe fn(*mut DefaultPlatformWithMockTime) -> f64,
    pub CurrentClockTimeMilliseconds: unsafe fn(*mut DefaultPlatformWithMockTime) -> isize,
    pub CurrentClockTimeMillis: unsafe fn(*mut DefaultPlatformWithMockTime) -> f64,
    pub CurrentClockTimeMillisecondsHighResolution: unsafe fn(*mut DefaultPlatformWithMockTime) -> f64,
    pub GetStackTracePrinter: unsafe fn(*mut DefaultPlatformWithMockTime) -> Option<unsafe fn()>,
    pub GetTracingController: unsafe fn(*mut DefaultPlatformWithMockTime) -> *mut TracingController,
    pub DumpWithoutCrashing: unsafe fn(*mut DefaultPlatformWithMockTime),
    pub GetHighAllocationThroughputObserver:
        unsafe fn(*mut DefaultPlatformWithMockTime) -> *mut HighAllocationThroughputObserver,
    pub CreateJobImpl:
        unsafe fn(*mut DefaultPlatformWithMockTime, TaskPriority, usize, *const SourceLocation) -> unique_ptr_JobHandle,
    pub PostTaskOnWorkerThreadImpl:
        unsafe fn(*mut DefaultPlatformWithMockTime, TaskPriority, usize, *const SourceLocation),
    pub PostDelayedTaskOnWorkerThreadImpl:
        unsafe fn(*mut DefaultPlatformWithMockTime, TaskPriority, usize, f64, *const SourceLocation),
}

impl rt::Destroy for DefaultPlatformWithMockTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefaultPlatformWithMockTime) { DefaultPlatformWithMockTime::dtor(this) }
}

pub static DefaultPlatformWithMockTime_VTABLE: rt::Const<(rt::VTable<DefaultPlatformWithMockTime_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultPlatformWithMockTime_vtable {
            destroy: DefaultPlatformWithMockTime::dtor,
            delete: |p0| unsafe {
                DefaultPlatformWithMockTime::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetPageAllocator: |p0| unsafe { DefaultPlatform::GetPageAllocator(p0 as *mut DefaultPlatform) },
            GetThreadIsolatedAllocator: |p0| unsafe {
                DefaultPlatform::GetThreadIsolatedAllocator(p0 as *mut DefaultPlatform)
            },
            GetZeroSegmentSize: |p0| unsafe { DefaultPlatform::GetZeroSegmentSize(p0 as *mut DefaultPlatform) },
            OnCriticalMemoryPressure: |p0| unsafe { Platform::OnCriticalMemoryPressure(p0 as *mut Platform) },
            NumberOfWorkerThreads: |p0| unsafe { DefaultPlatform::NumberOfWorkerThreads(p0 as *mut DefaultPlatform) },
            GetForegroundTaskRunner: |p0, p1, p2| unsafe {
                DefaultPlatform::GetForegroundTaskRunner(p0 as *mut DefaultPlatform, p1, p2)
            },
            IdleTasksEnabled: |p0, p1| unsafe { DefaultPlatform::IdleTasksEnabled(p0 as *mut DefaultPlatform, p1) },
            CreateBoostablePriorityScope: |p0| unsafe { Platform::CreateBoostablePriorityScope(p0 as *mut Platform) },
            CreateBlockingScope: |p0, p1| unsafe { Platform::CreateBlockingScope(p0 as *mut Platform, p1) },
            MonotonicallyIncreasingTime: |p0| unsafe {
                DefaultPlatform::MonotonicallyIncreasingTime(p0 as *mut DefaultPlatform)
            },
            CurrentClockTimeMilliseconds: |p0| unsafe { Platform::CurrentClockTimeMilliseconds(p0 as *mut Platform) },
            CurrentClockTimeMillis: |p0| unsafe { DefaultPlatform::CurrentClockTimeMillis(p0 as *mut DefaultPlatform) },
            CurrentClockTimeMillisecondsHighResolution: |p0| unsafe {
                Platform::CurrentClockTimeMillisecondsHighResolution(p0 as *mut Platform)
            },
            GetStackTracePrinter: |p0| unsafe { DefaultPlatform::GetStackTracePrinter(p0 as *mut DefaultPlatform) },
            GetTracingController: |p0| unsafe { DefaultPlatform::GetTracingController(p0 as *mut DefaultPlatform) },
            DumpWithoutCrashing: |p0| unsafe { Platform::DumpWithoutCrashing(p0 as *mut Platform) },
            GetHighAllocationThroughputObserver: |p0| unsafe {
                Platform::GetHighAllocationThroughputObserver(p0 as *mut Platform)
            },
            CreateJobImpl: |p0, p1, p2, p3| unsafe {
                DefaultPlatform::CreateJobImpl(p0 as *mut DefaultPlatform, p1, rt::same_bytes(p2), p3)
            },
            PostTaskOnWorkerThreadImpl: |p0, p1, p2, p3| unsafe {
                DefaultPlatform::PostTaskOnWorkerThreadImpl(p0 as *mut DefaultPlatform, p1, rt::same_bytes(p2), p3)
            },
            PostDelayedTaskOnWorkerThreadImpl: |p0, p1, p2, p3, p4| unsafe {
                DefaultPlatform::PostDelayedTaskOnWorkerThreadImpl(
                    p0 as *mut DefaultPlatform,
                    p1,
                    rt::same_bytes(p2),
                    p3,
                    p4,
                )
            },
        },
    },));

impl DefaultPlatformWithMockTime {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DefaultPlatform::dtor(this as *mut DefaultPlatform); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, thread_pool_size: i32) {
        DefaultPlatform::ctor(
            this as *mut DefaultPlatform,
            thread_pool_size,
            idle_task_support::kEnabled,
            __Cr_unique_ptr_TracingController_f7ec3::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            priority_mode::kDontApply,
        );
        (*this).base.base.vptr = &raw const DefaultPlatformWithMockTime_VTABLE.0.0.slots as *const rt::Table;
        *DefaultPlatformWithMockTime_mock_time_.p() = 0.0;
        DefaultPlatform::SetTimeFunctionForTesting(
            this as *mut DefaultPlatform,
            DefaultPlatformWithMockTime_ctor_Lambda::to_fn(&DefaultPlatformWithMockTime_ctor_Lambda { _empty: 0 }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformWithMockTime_ctor_Lambda {
    pub _empty: u8,
}

impl DefaultPlatformWithMockTime_ctor_Lambda {
    #[inline]
    pub unsafe fn __invoke() -> f64 { Self::call(std::ptr::null::<Self>()) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn() -> f64> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) -> f64 { *DefaultPlatformWithMockTime_mock_time_.p() }
}

impl DefaultPlatformWithMockTime {
    #[inline]
    pub unsafe fn IncreaseTime(this: *mut Self, seconds: f64) {
        *DefaultPlatformWithMockTime_mock_time_.p() += seconds;
    }
}

pub static DefaultPlatformWithMockTime_mock_time_: rt::Global<f64> = rt::Global::new(0.0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTest<Platform> {
    pub base: Test,
    pub platform_: Platform,
    pub in_sequence_: InSequence,
    pub task_runner_: shared_ptr<TaskRunner>,
    pub dummy_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTest_vtable<Platform> {
    pub destroy: unsafe fn(*mut PlatformTest<Platform>),
    pub delete: unsafe fn(*mut PlatformTest<Platform>),
    pub SetUp: unsafe fn(*mut PlatformTest<Platform>),
    pub TearDown: unsafe fn(*mut PlatformTest<Platform>),
    pub TestBody: unsafe fn(*mut PlatformTest<Platform>),
    pub Setup: unsafe fn(*mut PlatformTest<Platform>) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PlatformTest_DefaultPlatform_VTABLE: rt::Const<(rt::VTable<PlatformTest_vtable<DefaultPlatform>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PlatformTest_vtable::<DefaultPlatform> {
            destroy: PlatformTest::<DefaultPlatform>::local_dtor_13a55,
            delete: |p0| unsafe {
                PlatformTest::<DefaultPlatform>::local_dtor_13a55(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl PlatformTest<DefaultPlatform> {
    #[inline]
    pub unsafe fn local_ctor_129bd(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const PlatformTest_DefaultPlatform_VTABLE.0.0.slots as *const rt::Table;
        DefaultPlatform::ctor(
            &raw mut (*this).platform_,
            0,
            idle_task_support::kDisabled,
            __Cr_unique_ptr_TracingController_f7ec3::new_157(),
            priority_mode::kDontApply,
        );
        InSequence::ctor(&raw mut (*this).in_sequence_);
        (*this).task_runner_ = <shared_ptr<TaskRunner>>::__Cr_new_2f63b();
        (*this).dummy_ = 0;
    }

    #[inline]
    pub unsafe fn local_dtor_13a55(this: *mut Self) {
        (*this).base.vptr = &raw const PlatformTest_DefaultPlatform_VTABLE.0.0.slots as *const rt::Table;
        <shared_ptr<TaskRunner>>::dtor(&raw mut (*this).task_runner_);
        InSequence::dtor(&raw mut (*this).in_sequence_);
        DefaultPlatform::dtor(&raw mut (*this).platform_);
        Test::dtor(this as *mut Test);
    }

    #[inline]
    pub unsafe fn local_task_runner_531bf(this: *mut Self) -> shared_ptr<TaskRunner> {
        if !(*this).task_runner_.__Cr_to_bool_const_8afed() {
            <shared_ptr<TaskRunner>>::__Cr_op_assign_T_9eac1(
                &raw mut (*this).task_runner_,
                &mut rt::scoped(DefaultPlatform::GetForegroundTaskRunner(
                    &raw mut (*this).platform_,
                    Self::isolate(this),
                    task_priority::kUserBlocking,
                ))
                .0,
            );
        }
        <shared_ptr<TaskRunner>>::__Cr_new_T_d58d3((*this).task_runner_)
    }

    /// These methods take ownership of the task. Tests might still reference them,
    /// if the tasks are expected to still exist.
    #[inline]
    pub unsafe fn local_CallOnForegroundThread_Task_ptr_3a580(this: *mut Self, task: *mut Task) {
        TaskRunner::PostTask(
            rt::scoped(Self::local_task_runner_531bf(this)).0.op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_165(task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_294d2.p() }),
        );
    }

    #[inline]
    pub unsafe fn CallNonNestableOnForegroundThread(this: *mut Self, task: *mut Task) {
        TaskRunner::PostNonNestableTask(
            rt::scoped(Self::local_task_runner_531bf(this)).0.op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_165(task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1163b.p() }),
        );
    }

    #[inline]
    pub unsafe fn local_PumpMessageLoop_621f3(this: *mut Self) -> bool {
        DefaultPlatform::PumpMessageLoop(
            &raw mut (*this).platform_,
            Self::isolate(this),
            message_loop_behavior::kDoNotWait,
        )
    }
}

pub static PlatformTest_DefaultPlatformWithMockTime_VTABLE: rt::Const<(
    rt::VTable<PlatformTest_vtable<DefaultPlatformWithMockTime>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PlatformTest_vtable::<DefaultPlatformWithMockTime> {
        destroy: PlatformTest::<DefaultPlatformWithMockTime>::local_dtor_bc464,
        delete: |p0| unsafe {
            PlatformTest::<DefaultPlatformWithMockTime>::local_dtor_bc464(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PlatformTest<DefaultPlatformWithMockTime> {
    #[inline]
    pub unsafe fn local_ctor_803ff(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const PlatformTest_DefaultPlatformWithMockTime_VTABLE.0.0.slots as *const rt::Table;
        DefaultPlatformWithMockTime::ctor(&raw mut (*this).platform_, 0);
        InSequence::ctor(&raw mut (*this).in_sequence_);
        (*this).task_runner_ = <shared_ptr<TaskRunner>>::__Cr_new_2f63b();
        (*this).dummy_ = 0;
    }

    #[inline]
    pub unsafe fn local_dtor_bc464(this: *mut Self) {
        (*this).base.vptr = &raw const PlatformTest_DefaultPlatformWithMockTime_VTABLE.0.0.slots as *const rt::Table;
        <shared_ptr<TaskRunner>>::dtor(&raw mut (*this).task_runner_);
        InSequence::dtor(&raw mut (*this).in_sequence_);
        DefaultPlatformWithMockTime::dtor(&raw mut (*this).platform_);
        Test::dtor(this as *mut Test);
    }

    #[inline]
    pub unsafe fn local_task_runner_5f60b(this: *mut Self) -> shared_ptr<TaskRunner> {
        if !(*this).task_runner_.__Cr_to_bool_const_8afed() {
            <shared_ptr<TaskRunner>>::__Cr_op_assign_T_9eac1(
                &raw mut (*this).task_runner_,
                &mut rt::scoped(DefaultPlatform::GetForegroundTaskRunner(
                    &raw mut (*this).platform_ as *mut DefaultPlatform,
                    Self::isolate(this),
                    task_priority::kUserBlocking,
                ))
                .0,
            );
        }
        <shared_ptr<TaskRunner>>::__Cr_new_T_d58d3((*this).task_runner_)
    }

    #[inline]
    pub unsafe fn local_CallOnForegroundThread_Task_ptr_187c4(this: *mut Self, task: *mut Task) {
        TaskRunner::PostTask(
            rt::scoped(Self::local_task_runner_5f60b(this)).0.op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_165(task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dab74.p() }),
        );
    }

    #[inline]
    pub unsafe fn CallDelayedOnForegroundThread(this: *mut Self, task: *mut Task, delay_in_seconds: f64) {
        TaskRunner::PostDelayedTask(
            rt::scoped(Self::local_task_runner_5f60b(this)).0.op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_165(task),
            delay_in_seconds,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6a267.p() }),
        );
    }

    #[inline]
    pub unsafe fn CallIdleOnForegroundThread(this: *mut Self, task: *mut IdleTask) {
        TaskRunner::PostIdleTask(
            rt::scoped(Self::local_task_runner_5f60b(this)).0.op_arrow(),
            unique_ptr_IdleTask::new_165(task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_db562.p() }),
        );
    }

    #[inline]
    pub unsafe fn local_PumpMessageLoop_07fcd(this: *mut Self) -> bool {
        DefaultPlatform::PumpMessageLoop(
            &raw mut (*this).platform_ as *mut DefaultPlatform,
            Self::isolate(this),
            message_loop_behavior::kDoNotWait,
        )
    }
}

impl<Platform: Copy> PlatformTest<Platform> {
    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).dummy_ as usize as *mut Isolate }

    #[inline]
    pub unsafe fn platform(this: *mut Self) -> *mut Platform { &raw mut (*this).platform_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTest {
    pub base: PlatformTest<DefaultPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTest_vtable {
    pub destroy: unsafe fn(*mut DefaultPlatformTest),
    pub delete: unsafe fn(*mut DefaultPlatformTest),
    pub SetUp: unsafe fn(*mut DefaultPlatformTest),
    pub TearDown: unsafe fn(*mut DefaultPlatformTest),
    pub TestBody: unsafe fn(*mut DefaultPlatformTest),
    pub Setup: unsafe fn(*mut DefaultPlatformTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultPlatformTest_VTABLE: rt::Const<(rt::VTable<DefaultPlatformTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultPlatformTest_vtable {
            destroy: DefaultPlatformTest::dtor,
            delete: |p0| unsafe {
                DefaultPlatformTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DefaultPlatformTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PlatformTest::<DefaultPlatform>::local_ctor_129bd(this as *mut PlatformTest<DefaultPlatform>);
        (*this).base.base.vptr = &raw const DefaultPlatformTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        PlatformTest::<DefaultPlatform>::local_dtor_13a55(this as *mut PlatformTest<DefaultPlatform>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTime {
    pub base: PlatformTest<DefaultPlatformWithMockTime>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTime_vtable {
    pub destroy: unsafe fn(*mut DefaultPlatformTestWithMockTime),
    pub delete: unsafe fn(*mut DefaultPlatformTestWithMockTime),
    pub SetUp: unsafe fn(*mut DefaultPlatformTestWithMockTime),
    pub TearDown: unsafe fn(*mut DefaultPlatformTestWithMockTime),
    pub TestBody: unsafe fn(*mut DefaultPlatformTestWithMockTime),
    pub Setup: unsafe fn(*mut DefaultPlatformTestWithMockTime) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultPlatformTestWithMockTime_VTABLE: rt::Const<(rt::VTable<DefaultPlatformTestWithMockTime_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultPlatformTestWithMockTime_vtable {
            destroy: DefaultPlatformTestWithMockTime::dtor,
            delete: |p0| unsafe {
                DefaultPlatformTestWithMockTime::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DefaultPlatformTestWithMockTime {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PlatformTest::<DefaultPlatformWithMockTime>::local_ctor_803ff(
            this as *mut PlatformTest<DefaultPlatformWithMockTime>,
        );
        (*this).base.base.vptr = &raw const DefaultPlatformTestWithMockTime_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        PlatformTest::<DefaultPlatformWithMockTime>::local_dtor_bc464(
            this as *mut PlatformTest<DefaultPlatformWithMockTime>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTest_PumpMessageLoop_Test {
    pub base: DefaultPlatformTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTest_PumpMessageLoop_Test_vtable {
    pub destroy: unsafe fn(*mut DefaultPlatformTest_PumpMessageLoop_Test),
    pub delete: unsafe fn(*mut DefaultPlatformTest_PumpMessageLoop_Test),
    pub SetUp: unsafe fn(*mut DefaultPlatformTest_PumpMessageLoop_Test),
    pub TearDown: unsafe fn(*mut DefaultPlatformTest_PumpMessageLoop_Test),
    pub TestBody: unsafe fn(*mut DefaultPlatformTest_PumpMessageLoop_Test),
    pub Setup: unsafe fn(*mut DefaultPlatformTest_PumpMessageLoop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultPlatformTest_PumpMessageLoop_Test_VTABLE: rt::Const<(
    rt::VTable<DefaultPlatformTest_PumpMessageLoop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPlatformTest_PumpMessageLoop_Test_vtable {
        destroy: DefaultPlatformTest_PumpMessageLoop_Test::dtor,
        delete: |p0| unsafe {
            DefaultPlatformTest_PumpMessageLoop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DefaultPlatformTest_PumpMessageLoop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DefaultPlatformTest_PumpMessageLoop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DefaultPlatformTest::ctor(this as *mut DefaultPlatformTest);
        *(this as *mut *const rt::Table) =
            &raw const DefaultPlatformTest_PumpMessageLoop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(DefaultPlatform::PumpMessageLoop(
                    PlatformTest::<DefaultPlatform>::platform(this as *mut PlatformTest<DefaultPlatform>),
                    PlatformTest::<DefaultPlatform>::isolate(this as *mut PlatformTest<DefaultPlatform>),
                    message_loop_behavior::kDoNotWait,
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        97,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"platform()->PumpMessageLoop(isolate())".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let task = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::testing_ctor_4a917(task);
        PlatformTest::<DefaultPlatform>::local_CallOnForegroundThread_Task_ptr_3a580(
            this as *mut PlatformTest<DefaultPlatform>,
            task as *mut Task,
        );
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Run(task as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            101,
            c"*task".as_ptr(),
            c"Run()".as_ptr(),
        );
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Die(task as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            102,
            c"*task".as_ptr(),
            c"Die()".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PlatformTest::<DefaultPlatform>::local_PumpMessageLoop_621f3(
                        this as *mut PlatformTest<DefaultPlatform>,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        103,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PlatformTest::<DefaultPlatform>::local_PumpMessageLoop_621f3(
                        this as *mut PlatformTest<DefaultPlatform>,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        104,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub static DefaultPlatformTest_PumpMessageLoop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DefaultPlatformTest_PumpMessageLoop_Test_test_info_() {
    *DefaultPlatformTest_PumpMessageLoop_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_b0b8);
            <basic_string<i8>>::ctor_0(t_1.p(), c"DefaultPlatformTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"PumpMessageLoop".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        96,
                    );
                    t_2.live()
                },
                GetTypeId_DefaultPlatformTest(),
                SuiteApiResolver::<DefaultPlatformTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                    96,
                ),
                SuiteApiResolver::<DefaultPlatformTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                    96,
                ),
                unique_ptr_b0b8::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<DefaultPlatformTest_PumpMessageLoop_Test>>(
                        TestFactoryImpl::<DefaultPlatformTest_PumpMessageLoop_Test>::internal_new_038fb(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl DefaultPlatformTest_PumpMessageLoop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DefaultPlatformTest::dtor(this as *mut DefaultPlatformTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTest_PumpMessageLoopWithTaskRunner_Test {
    pub base: DefaultPlatformTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTest_PumpMessageLoopWithTaskRunner_Test_vtable {
    pub destroy: unsafe fn(*mut DefaultPlatformTest_PumpMessageLoopWithTaskRunner_Test),
    pub delete: unsafe fn(*mut DefaultPlatformTest_PumpMessageLoopWithTaskRunner_Test),
    pub SetUp: unsafe fn(*mut DefaultPlatformTest_PumpMessageLoopWithTaskRunner_Test),
    pub TearDown: unsafe fn(*mut DefaultPlatformTest_PumpMessageLoopWithTaskRunner_Test),
    pub TestBody: unsafe fn(*mut DefaultPlatformTest_PumpMessageLoopWithTaskRunner_Test),
    pub Setup: unsafe fn(
        *mut DefaultPlatformTest_PumpMessageLoopWithTaskRunner_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultPlatformTest_PumpMessageLoopWithTaskRunner_Test_VTABLE: rt::Const<(
    rt::VTable<DefaultPlatformTest_PumpMessageLoopWithTaskRunner_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPlatformTest_PumpMessageLoopWithTaskRunner_Test_vtable {
        destroy: DefaultPlatformTest_PumpMessageLoopWithTaskRunner_Test::dtor,
        delete: |p0| unsafe {
            DefaultPlatformTest_PumpMessageLoopWithTaskRunner_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DefaultPlatformTest_PumpMessageLoopWithTaskRunner_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DefaultPlatformTest_PumpMessageLoopWithTaskRunner_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DefaultPlatformTest::ctor(this as *mut DefaultPlatformTest);
        *(this as *mut *const rt::Table) =
            &raw const DefaultPlatformTest_PumpMessageLoopWithTaskRunner_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let this_1 = PlatformTest::<DefaultPlatform>::platform(this as *mut PlatformTest<DefaultPlatform>);
        let mut taskrunner: shared_ptr<TaskRunner> = ((**(this_1 as *const *const DefaultPlatform_vtable))
            .GetForegroundTaskRunner)(
            this_1,
            PlatformTest::<DefaultPlatform>::isolate(this as *mut PlatformTest<DefaultPlatform>),
            task_priority::kUserBlocking,
        );
        let _taskrunner = rt::guard(&raw mut taskrunner);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PlatformTest::<DefaultPlatform>::local_PumpMessageLoop_621f3(
                        this as *mut PlatformTest<DefaultPlatform>,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        110,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        let task = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::testing_ctor_4a917(task);
        TaskRunner::PostTask(
            taskrunner.op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_165(task as *mut Task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_be938.p() }),
        );
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Run(task as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            114,
            c"*task".as_ptr(),
            c"Run()".as_ptr(),
        );
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Die(task as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            115,
            c"*task".as_ptr(),
            c"Die()".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PlatformTest::<DefaultPlatform>::local_PumpMessageLoop_621f3(
                        this as *mut PlatformTest<DefaultPlatform>,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        116,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PlatformTest::<DefaultPlatform>::local_PumpMessageLoop_621f3(
                        this as *mut PlatformTest<DefaultPlatform>,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        117,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static DefaultPlatformTest_PumpMessageLoopWithTaskRunner_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DefaultPlatformTest_PumpMessageLoopWithTaskRunner_Test_test_info_() {
    *DefaultPlatformTest_PumpMessageLoopWithTaskRunner_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5924);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DefaultPlatformTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PumpMessageLoopWithTaskRunner".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    107,
                );
                t_2.live()
            },
            GetTypeId_DefaultPlatformTest(),
            SuiteApiResolver::<DefaultPlatformTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver::<DefaultPlatformTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                107,
            ),
            unique_ptr_5924::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DefaultPlatformTest_PumpMessageLoopWithTaskRunner_Test>>(
                    TestFactoryImpl::<DefaultPlatformTest_PumpMessageLoopWithTaskRunner_Test>::internal_new_4d235(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DefaultPlatformTest_PumpMessageLoopWithTaskRunner_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DefaultPlatformTest::dtor(this as *mut DefaultPlatformTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTest_PumpMessageLoopNested_Test {
    pub base: DefaultPlatformTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTest_PumpMessageLoopNested_Test_vtable {
    pub destroy: unsafe fn(*mut DefaultPlatformTest_PumpMessageLoopNested_Test),
    pub delete: unsafe fn(*mut DefaultPlatformTest_PumpMessageLoopNested_Test),
    pub SetUp: unsafe fn(*mut DefaultPlatformTest_PumpMessageLoopNested_Test),
    pub TearDown: unsafe fn(*mut DefaultPlatformTest_PumpMessageLoopNested_Test),
    pub TestBody: unsafe fn(*mut DefaultPlatformTest_PumpMessageLoopNested_Test),
    pub Setup:
        unsafe fn(*mut DefaultPlatformTest_PumpMessageLoopNested_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultPlatformTest_PumpMessageLoopNested_Test_VTABLE: rt::Const<(
    rt::VTable<DefaultPlatformTest_PumpMessageLoopNested_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPlatformTest_PumpMessageLoopNested_Test_vtable {
        destroy: DefaultPlatformTest_PumpMessageLoopNested_Test::dtor,
        delete: |p0| unsafe {
            DefaultPlatformTest_PumpMessageLoopNested_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DefaultPlatformTest_PumpMessageLoopNested_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DefaultPlatformTest_PumpMessageLoopNested_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DefaultPlatformTest::ctor(this as *mut DefaultPlatformTest);
        *(this as *mut *const rt::Table) =
            &raw const DefaultPlatformTest_PumpMessageLoopNested_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PlatformTest::<DefaultPlatform>::local_PumpMessageLoop_621f3(
                        this as *mut PlatformTest<DefaultPlatform>,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        121,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let nestable_task1 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::testing_ctor_4a917(nestable_task1);
        let non_nestable_task2 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::testing_ctor_4a917(non_nestable_task2);
        let nestable_task3 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::testing_ctor_4a917(nestable_task3);
        let non_nestable_task4 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::testing_ctor_4a917(non_nestable_task4);
        PlatformTest::<DefaultPlatform>::local_CallOnForegroundThread_Task_ptr_3a580(
            this as *mut PlatformTest<DefaultPlatform>,
            nestable_task1 as *mut Task,
        );
        PlatformTest::<DefaultPlatform>::CallNonNestableOnForegroundThread(
            this as *mut PlatformTest<DefaultPlatform>,
            non_nestable_task2 as *mut Task,
        );
        PlatformTest::<DefaultPlatform>::local_CallOnForegroundThread_Task_ptr_3a580(
            this as *mut PlatformTest<DefaultPlatform>,
            nestable_task3 as *mut Task,
        );
        PlatformTest::<DefaultPlatform>::CallNonNestableOnForegroundThread(
            this as *mut PlatformTest<DefaultPlatform>,
            non_nestable_task4 as *mut Task,
        );
        // Nestable tasks are FIFO; non-nestable tasks are FIFO. A task being
        // non-nestable may cause it to be executed later, but not earlier.
        {
            let mut t_10 = rt::room!(DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda);
            rt::temp!(t_9, OnceAction<__Cr_function_fn_d0930>);
            internal_TypedExpectation_fn_f1f5f::internal_WillOnce_OnceAction_fn_1d494(
                MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
                    &mut MockTask::gmock_Run_WithoutMatchers_ref(
                        nestable_task1 as *const MockTask,
                        WithoutMatchers::Get(),
                        std::ptr::null_mut::<Function>(),
                    ),
                    c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                    134,
                    c"*nestable_task1".as_ptr(),
                    c"Run".as_ptr(),
                ),
                {
                    OnceAction::<__Cr_function_fn_d0930>::testing_ctor_Lambda_0_Lambda_ref_462_c4499(t_9.p(), {
                        t_10 = DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda { this_: this };
                        &raw mut t_10
                    });
                    t_9.live()
                },
            );
        }
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Run(nestable_task3 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            137,
            c"*nestable_task3".as_ptr(),
            c"Run()".as_ptr(),
        );
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Die(nestable_task3 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            138,
            c"*nestable_task3".as_ptr(),
            c"Die()".as_ptr(),
        );
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Die(nestable_task1 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            139,
            c"*nestable_task1".as_ptr(),
            c"Die()".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PlatformTest::<DefaultPlatform>::local_PumpMessageLoop_621f3(
                        this as *mut PlatformTest<DefaultPlatform>,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        140,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Run(non_nestable_task2 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            141,
            c"*non_nestable_task2".as_ptr(),
            c"Run()".as_ptr(),
        );
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Die(non_nestable_task2 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            142,
            c"*non_nestable_task2".as_ptr(),
            c"Die()".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PlatformTest::<DefaultPlatform>::local_PumpMessageLoop_621f3(
                        this as *mut PlatformTest<DefaultPlatform>,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_23, basic_string<i8>);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        143,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_23.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_23.live()
                        }),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Run(non_nestable_task4 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            144,
            c"*non_nestable_task4".as_ptr(),
            c"Run()".as_ptr(),
        );
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Die(non_nestable_task4 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            145,
            c"*non_nestable_task4".as_ptr(),
            c"Die()".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PlatformTest::<DefaultPlatform>::local_PumpMessageLoop_621f3(
                        this as *mut PlatformTest<DefaultPlatform>,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_29, basic_string<i8>);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        146,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_29.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_29.live()
                        }),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PlatformTest::<DefaultPlatform>::local_PumpMessageLoop_621f3(
                        this as *mut PlatformTest<DefaultPlatform>,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_33, basic_string<i8>);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        148,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_33.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_33.live()
                        }),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
    }
}

pub static DefaultPlatformTest_PumpMessageLoopNested_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DefaultPlatformTest_PumpMessageLoopNested_Test_test_info_() {
    *DefaultPlatformTest_PumpMessageLoopNested_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a82c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DefaultPlatformTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PumpMessageLoopNested".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    120,
                );
                t_2.live()
            },
            GetTypeId_DefaultPlatformTest(),
            SuiteApiResolver::<DefaultPlatformTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                120,
            ),
            SuiteApiResolver::<DefaultPlatformTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                120,
            ),
            unique_ptr_a82c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DefaultPlatformTest_PumpMessageLoopNested_Test>>(
                    TestFactoryImpl::<DefaultPlatformTest_PumpMessageLoopNested_Test>::internal_new_55eb6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DefaultPlatformTest_PumpMessageLoopNested_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DefaultPlatformTest::dtor(this as *mut DefaultPlatformTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda {
    pub this_: *mut DefaultPlatformTest_PumpMessageLoopNested_Test,
}

impl DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PlatformTest::<DefaultPlatform>::local_PumpMessageLoop_621f3(
                        (*this).this_ as *mut PlatformTest<DefaultPlatform>,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        135,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTime_PumpMessageLoopDelayed_Test {
    pub base: DefaultPlatformTestWithMockTime,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTime_PumpMessageLoopDelayed_Test_vtable {
    pub destroy: unsafe fn(*mut DefaultPlatformTestWithMockTime_PumpMessageLoopDelayed_Test),
    pub delete: unsafe fn(*mut DefaultPlatformTestWithMockTime_PumpMessageLoopDelayed_Test),
    pub SetUp: unsafe fn(*mut DefaultPlatformTestWithMockTime_PumpMessageLoopDelayed_Test),
    pub TearDown: unsafe fn(*mut DefaultPlatformTestWithMockTime_PumpMessageLoopDelayed_Test),
    pub TestBody: unsafe fn(*mut DefaultPlatformTestWithMockTime_PumpMessageLoopDelayed_Test),
    pub Setup: unsafe fn(
        *mut DefaultPlatformTestWithMockTime_PumpMessageLoopDelayed_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultPlatformTestWithMockTime_PumpMessageLoopDelayed_Test_VTABLE: rt::Const<(
    rt::VTable<DefaultPlatformTestWithMockTime_PumpMessageLoopDelayed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPlatformTestWithMockTime_PumpMessageLoopDelayed_Test_vtable {
        destroy: DefaultPlatformTestWithMockTime_PumpMessageLoopDelayed_Test::dtor,
        delete: |p0| unsafe {
            DefaultPlatformTestWithMockTime_PumpMessageLoopDelayed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DefaultPlatformTestWithMockTime_PumpMessageLoopDelayed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DefaultPlatformTestWithMockTime_PumpMessageLoopDelayed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DefaultPlatformTestWithMockTime::ctor(this as *mut DefaultPlatformTestWithMockTime);
        *(this as *mut *const rt::Table) =
            &raw const DefaultPlatformTestWithMockTime_PumpMessageLoopDelayed_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PlatformTest::<DefaultPlatformWithMockTime>::local_PumpMessageLoop_07fcd(
                        this as *mut PlatformTest<DefaultPlatformWithMockTime>,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        152,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let task1 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::testing_ctor_4a917(task1);
        let task2 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::testing_ctor_4a917(task2);
        PlatformTest::<DefaultPlatformWithMockTime>::CallDelayedOnForegroundThread(
            this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            task2 as *mut Task,
            1e02,
        );
        PlatformTest::<DefaultPlatformWithMockTime>::CallDelayedOnForegroundThread(
            this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            task1 as *mut Task,
            1e01,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PlatformTest::<DefaultPlatformWithMockTime>::local_PumpMessageLoop_07fcd(
                        this as *mut PlatformTest<DefaultPlatformWithMockTime>,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        159,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        DefaultPlatformWithMockTime::IncreaseTime(
            PlatformTest::<DefaultPlatformWithMockTime>::platform(
                this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            ),
            11.0,
        );
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Run(task1 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            162,
            c"*task1".as_ptr(),
            c"Run()".as_ptr(),
        );
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Die(task1 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            163,
            c"*task1".as_ptr(),
            c"Die()".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PlatformTest::<DefaultPlatformWithMockTime>::local_PumpMessageLoop_07fcd(
                        this as *mut PlatformTest<DefaultPlatformWithMockTime>,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        164,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PlatformTest::<DefaultPlatformWithMockTime>::local_PumpMessageLoop_07fcd(
                        this as *mut PlatformTest<DefaultPlatformWithMockTime>,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        166,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        DefaultPlatformWithMockTime::IncreaseTime(
            PlatformTest::<DefaultPlatformWithMockTime>::platform(
                this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            ),
            9e01,
        );
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Run(task2 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            169,
            c"*task2".as_ptr(),
            c"Run()".as_ptr(),
        );
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Die(task2 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            170,
            c"*task2".as_ptr(),
            c"Die()".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PlatformTest::<DefaultPlatformWithMockTime>::local_PumpMessageLoop_07fcd(
                        this as *mut PlatformTest<DefaultPlatformWithMockTime>,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_26, basic_string<i8>);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        171,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_26.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_26.live()
                        }),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
    }
}

pub static DefaultPlatformTestWithMockTime_PumpMessageLoopDelayed_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DefaultPlatformTestWithMockTime_PumpMessageLoopDelayed_Test_test_info_() {
    *DefaultPlatformTestWithMockTime_PumpMessageLoopDelayed_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ed2a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DefaultPlatformTestWithMockTime".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PumpMessageLoopDelayed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    151,
                );
                t_2.live()
            },
            GetTypeId_DefaultPlatformTestWithMockTime(),
            SuiteApiResolver::<DefaultPlatformTestWithMockTime>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                151,
            ),
            SuiteApiResolver::<DefaultPlatformTestWithMockTime>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                151,
            ),
            unique_ptr_ed2a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DefaultPlatformTestWithMockTime_PumpMessageLoopDelayed_Test>,
                >(TestFactoryImpl::<
                    DefaultPlatformTestWithMockTime_PumpMessageLoopDelayed_Test,
                >::internal_new_ae24b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DefaultPlatformTestWithMockTime_PumpMessageLoopDelayed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DefaultPlatformTestWithMockTime::dtor(this as *mut DefaultPlatformTestWithMockTime);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTime_PumpMessageLoopNoStarvation_Test {
    pub base: DefaultPlatformTestWithMockTime,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTime_PumpMessageLoopNoStarvation_Test_vtable {
    pub destroy: unsafe fn(*mut DefaultPlatformTestWithMockTime_PumpMessageLoopNoStarvation_Test),
    pub delete: unsafe fn(*mut DefaultPlatformTestWithMockTime_PumpMessageLoopNoStarvation_Test),
    pub SetUp: unsafe fn(*mut DefaultPlatformTestWithMockTime_PumpMessageLoopNoStarvation_Test),
    pub TearDown: unsafe fn(*mut DefaultPlatformTestWithMockTime_PumpMessageLoopNoStarvation_Test),
    pub TestBody: unsafe fn(*mut DefaultPlatformTestWithMockTime_PumpMessageLoopNoStarvation_Test),
    pub Setup: unsafe fn(
        *mut DefaultPlatformTestWithMockTime_PumpMessageLoopNoStarvation_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultPlatformTestWithMockTime_PumpMessageLoopNoStarvation_Test_VTABLE: rt::Const<(
    rt::VTable<DefaultPlatformTestWithMockTime_PumpMessageLoopNoStarvation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPlatformTestWithMockTime_PumpMessageLoopNoStarvation_Test_vtable {
        destroy: DefaultPlatformTestWithMockTime_PumpMessageLoopNoStarvation_Test::dtor,
        delete: |p0| unsafe {
            DefaultPlatformTestWithMockTime_PumpMessageLoopNoStarvation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DefaultPlatformTestWithMockTime_PumpMessageLoopNoStarvation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DefaultPlatformTestWithMockTime_PumpMessageLoopNoStarvation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DefaultPlatformTestWithMockTime::ctor(this as *mut DefaultPlatformTestWithMockTime);
        *(this as *mut *const rt::Table) =
            &raw const DefaultPlatformTestWithMockTime_PumpMessageLoopNoStarvation_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PlatformTest::<DefaultPlatformWithMockTime>::local_PumpMessageLoop_07fcd(
                        this as *mut PlatformTest<DefaultPlatformWithMockTime>,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        175,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let task1 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::testing_ctor_4a917(task1);
        let task2 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::testing_ctor_4a917(task2);
        let task3 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::testing_ctor_4a917(task3);
        PlatformTest::<DefaultPlatformWithMockTime>::local_CallOnForegroundThread_Task_ptr_187c4(
            this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            task1 as *mut Task,
        );
        PlatformTest::<DefaultPlatformWithMockTime>::CallDelayedOnForegroundThread(
            this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            task2 as *mut Task,
            1e01,
        );
        DefaultPlatformWithMockTime::IncreaseTime(
            PlatformTest::<DefaultPlatformWithMockTime>::platform(
                this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            ),
            11.0,
        );
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Run(task1 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            184,
            c"*task1".as_ptr(),
            c"Run()".as_ptr(),
        );
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Die(task1 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            185,
            c"*task1".as_ptr(),
            c"Die()".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PlatformTest::<DefaultPlatformWithMockTime>::local_PumpMessageLoop_07fcd(
                        this as *mut PlatformTest<DefaultPlatformWithMockTime>,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        186,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        PlatformTest::<DefaultPlatformWithMockTime>::local_CallOnForegroundThread_Task_ptr_187c4(
            this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            task3 as *mut Task,
        );
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Run(task2 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            190,
            c"*task2".as_ptr(),
            c"Run()".as_ptr(),
        );
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Die(task2 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            191,
            c"*task2".as_ptr(),
            c"Die()".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PlatformTest::<DefaultPlatformWithMockTime>::local_PumpMessageLoop_07fcd(
                        this as *mut PlatformTest<DefaultPlatformWithMockTime>,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        192,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Run(task3 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            193,
            c"*task3".as_ptr(),
            c"Run()".as_ptr(),
        );
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Die(task3 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            194,
            c"*task3".as_ptr(),
            c"Die()".as_ptr(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PlatformTest::<DefaultPlatformWithMockTime>::local_PumpMessageLoop_07fcd(
                        this as *mut PlatformTest<DefaultPlatformWithMockTime>,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, basic_string<i8>);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        195,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"PumpMessageLoop()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
    }
}

pub static DefaultPlatformTestWithMockTime_PumpMessageLoopNoStarvation_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DefaultPlatformTestWithMockTime_PumpMessageLoopNoStarvation_Test_test_info_() {
    *DefaultPlatformTestWithMockTime_PumpMessageLoopNoStarvation_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_af35);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DefaultPlatformTestWithMockTime".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PumpMessageLoopNoStarvation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    174,
                );
                t_2.live()
            },
            GetTypeId_DefaultPlatformTestWithMockTime(),
            SuiteApiResolver::<DefaultPlatformTestWithMockTime>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                174,
            ),
            SuiteApiResolver::<DefaultPlatformTestWithMockTime>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                174,
            ),
            unique_ptr_af35::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DefaultPlatformTestWithMockTime_PumpMessageLoopNoStarvation_Test>,
                >(TestFactoryImpl::<
                    DefaultPlatformTestWithMockTime_PumpMessageLoopNoStarvation_Test,
                >::internal_new_4f8df());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DefaultPlatformTestWithMockTime_PumpMessageLoopNoStarvation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DefaultPlatformTestWithMockTime::dtor(this as *mut DefaultPlatformTestWithMockTime);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTime_PendingDelayedTasksAreDestroyedOnShutdown_Test {
    pub base: DefaultPlatformTestWithMockTime,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTime_PendingDelayedTasksAreDestroyedOnShutdown_Test_vtable {
    pub destroy: unsafe fn(*mut DefaultPlatformTestWithMockTime_PendingDelayedTasksAreDestroyedOnShutdown_Test),
    pub delete: unsafe fn(*mut DefaultPlatformTestWithMockTime_PendingDelayedTasksAreDestroyedOnShutdown_Test),
    pub SetUp: unsafe fn(*mut DefaultPlatformTestWithMockTime_PendingDelayedTasksAreDestroyedOnShutdown_Test),
    pub TearDown: unsafe fn(*mut DefaultPlatformTestWithMockTime_PendingDelayedTasksAreDestroyedOnShutdown_Test),
    pub TestBody: unsafe fn(*mut DefaultPlatformTestWithMockTime_PendingDelayedTasksAreDestroyedOnShutdown_Test),
    pub Setup: unsafe fn(
        *mut DefaultPlatformTestWithMockTime_PendingDelayedTasksAreDestroyedOnShutdown_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultPlatformTestWithMockTime_PendingDelayedTasksAreDestroyedOnShutdown_Test_VTABLE: rt::Const<(
    rt::VTable<DefaultPlatformTestWithMockTime_PendingDelayedTasksAreDestroyedOnShutdown_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPlatformTestWithMockTime_PendingDelayedTasksAreDestroyedOnShutdown_Test_vtable {
        destroy: DefaultPlatformTestWithMockTime_PendingDelayedTasksAreDestroyedOnShutdown_Test::dtor,
        delete: |p0| unsafe {
            DefaultPlatformTestWithMockTime_PendingDelayedTasksAreDestroyedOnShutdown_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DefaultPlatformTestWithMockTime_PendingDelayedTasksAreDestroyedOnShutdown_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DefaultPlatformTestWithMockTime_PendingDelayedTasksAreDestroyedOnShutdown_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DefaultPlatformTestWithMockTime::ctor(this as *mut DefaultPlatformTestWithMockTime);
        *(this as *mut *const rt::Table) =
            &raw const DefaultPlatformTestWithMockTime_PendingDelayedTasksAreDestroyedOnShutdown_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let task = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::testing_ctor_4a917(task);
        PlatformTest::<DefaultPlatformWithMockTime>::CallDelayedOnForegroundThread(
            this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            task as *mut Task,
            1e01,
        );
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Die(task as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            202,
            c"*task".as_ptr(),
            c"Die()".as_ptr(),
        );
    }
}

pub static DefaultPlatformTestWithMockTime_PendingDelayedTasksAreDestroyedOnShutdown_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_DefaultPlatformTestWithMockTime_PendingDelayedTasksAreDestroyedOnShutdown_Test_test_info_() {
    *DefaultPlatformTestWithMockTime_PendingDelayedTasksAreDestroyedOnShutdown_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a959);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DefaultPlatformTestWithMockTime".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PendingDelayedTasksAreDestroyedOnShutdown".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    199,
                );
                t_2.live()
            },
            GetTypeId_DefaultPlatformTestWithMockTime(),
            SuiteApiResolver::<DefaultPlatformTestWithMockTime>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                199,
            ),
            SuiteApiResolver::<DefaultPlatformTestWithMockTime>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                199,
            ),
            unique_ptr_a959::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DefaultPlatformTestWithMockTime_PendingDelayedTasksAreDestroyedOnShutdown_Test>,
                >(TestFactoryImpl::<
                    DefaultPlatformTestWithMockTime_PendingDelayedTasksAreDestroyedOnShutdown_Test,
                >::internal_new_c8abe());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DefaultPlatformTestWithMockTime_PendingDelayedTasksAreDestroyedOnShutdown_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DefaultPlatformTestWithMockTime::dtor(this as *mut DefaultPlatformTestWithMockTime);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTime_RunIdleTasks_Test {
    pub base: DefaultPlatformTestWithMockTime,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTime_RunIdleTasks_Test_vtable {
    pub destroy: unsafe fn(*mut DefaultPlatformTestWithMockTime_RunIdleTasks_Test),
    pub delete: unsafe fn(*mut DefaultPlatformTestWithMockTime_RunIdleTasks_Test),
    pub SetUp: unsafe fn(*mut DefaultPlatformTestWithMockTime_RunIdleTasks_Test),
    pub TearDown: unsafe fn(*mut DefaultPlatformTestWithMockTime_RunIdleTasks_Test),
    pub TestBody: unsafe fn(*mut DefaultPlatformTestWithMockTime_RunIdleTasks_Test),
    pub Setup:
        unsafe fn(*mut DefaultPlatformTestWithMockTime_RunIdleTasks_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultPlatformTestWithMockTime_RunIdleTasks_Test_VTABLE: rt::Const<(
    rt::VTable<DefaultPlatformTestWithMockTime_RunIdleTasks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPlatformTestWithMockTime_RunIdleTasks_Test_vtable {
        destroy: DefaultPlatformTestWithMockTime_RunIdleTasks_Test::dtor,
        delete: |p0| unsafe {
            DefaultPlatformTestWithMockTime_RunIdleTasks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DefaultPlatformTestWithMockTime_RunIdleTasks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DefaultPlatformTestWithMockTime_RunIdleTasks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DefaultPlatformTestWithMockTime::ctor(this as *mut DefaultPlatformTestWithMockTime);
        *(this as *mut *const rt::Table) =
            &raw const DefaultPlatformTestWithMockTime_RunIdleTasks_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let task = rt::operator_new(size_of::<StrictMock<MockIdleTask>>()) as *mut StrictMock<MockIdleTask>;
        StrictMock::<MockIdleTask>::testing_ctor_e4058(task);
        PlatformTest::<DefaultPlatformWithMockTime>::CallIdleOnForegroundThread(
            this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            task as *mut IdleTask,
        );
        {
            rt::temp!(t_3, Matcher<f64>);
            rt::temp!(t_2, internal_MockSpec_fn_a9d77);
            MockIdleTask::gmock_Run(t_2.p(), task as *mut MockIdleTask, {
                <Matcher<f64>>::ctor_f64(t_3.p(), 42.0 + 23.0);
                t_3.live()
            });
            internal_MockSpec_fn_a9d77::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_83f6c(
                internal_MockSpec_fn_a9d77::call(
                    t_2.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                208,
                c"*task".as_ptr(),
                c"Run(42.0 + 23.0)".as_ptr(),
            );
        }
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockIdleTask::gmock_Die(task as *mut MockIdleTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            209,
            c"*task".as_ptr(),
            c"Die()".as_ptr(),
        );
        DefaultPlatformWithMockTime::IncreaseTime(
            PlatformTest::<DefaultPlatformWithMockTime>::platform(
                this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            ),
            23.0,
        );
        DefaultPlatform::RunIdleTasks(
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

pub static DefaultPlatformTestWithMockTime_RunIdleTasks_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DefaultPlatformTestWithMockTime_RunIdleTasks_Test_test_info_() {
    *DefaultPlatformTestWithMockTime_RunIdleTasks_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d23a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DefaultPlatformTestWithMockTime".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunIdleTasks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    205,
                );
                t_2.live()
            },
            GetTypeId_DefaultPlatformTestWithMockTime(),
            SuiteApiResolver::<DefaultPlatformTestWithMockTime>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver::<DefaultPlatformTestWithMockTime>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                205,
            ),
            unique_ptr_d23a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DefaultPlatformTestWithMockTime_RunIdleTasks_Test>>(
                    TestFactoryImpl::<DefaultPlatformTestWithMockTime_RunIdleTasks_Test>::internal_new_8b201(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DefaultPlatformTestWithMockTime_RunIdleTasks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DefaultPlatformTestWithMockTime::dtor(this as *mut DefaultPlatformTestWithMockTime);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTime_PendingIdleTasksAreDestroyedOnShutdown_Test {
    pub base: DefaultPlatformTestWithMockTime,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTime_PendingIdleTasksAreDestroyedOnShutdown_Test_vtable {
    pub destroy: unsafe fn(*mut DefaultPlatformTestWithMockTime_PendingIdleTasksAreDestroyedOnShutdown_Test),
    pub delete: unsafe fn(*mut DefaultPlatformTestWithMockTime_PendingIdleTasksAreDestroyedOnShutdown_Test),
    pub SetUp: unsafe fn(*mut DefaultPlatformTestWithMockTime_PendingIdleTasksAreDestroyedOnShutdown_Test),
    pub TearDown: unsafe fn(*mut DefaultPlatformTestWithMockTime_PendingIdleTasksAreDestroyedOnShutdown_Test),
    pub TestBody: unsafe fn(*mut DefaultPlatformTestWithMockTime_PendingIdleTasksAreDestroyedOnShutdown_Test),
    pub Setup: unsafe fn(
        *mut DefaultPlatformTestWithMockTime_PendingIdleTasksAreDestroyedOnShutdown_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DefaultPlatformTestWithMockTime_PendingIdleTasksAreDestroyedOnShutdown_Test_VTABLE: rt::Const<(
    rt::VTable<DefaultPlatformTestWithMockTime_PendingIdleTasksAreDestroyedOnShutdown_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPlatformTestWithMockTime_PendingIdleTasksAreDestroyedOnShutdown_Test_vtable {
        destroy: DefaultPlatformTestWithMockTime_PendingIdleTasksAreDestroyedOnShutdown_Test::dtor,
        delete: |p0| unsafe {
            DefaultPlatformTestWithMockTime_PendingIdleTasksAreDestroyedOnShutdown_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DefaultPlatformTestWithMockTime_PendingIdleTasksAreDestroyedOnShutdown_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DefaultPlatformTestWithMockTime_PendingIdleTasksAreDestroyedOnShutdown_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DefaultPlatformTestWithMockTime::ctor(this as *mut DefaultPlatformTestWithMockTime);
        *(this as *mut *const rt::Table) =
            &raw const DefaultPlatformTestWithMockTime_PendingIdleTasksAreDestroyedOnShutdown_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let task = rt::operator_new(size_of::<StrictMock<MockIdleTask>>()) as *mut StrictMock<MockIdleTask>;
        StrictMock::<MockIdleTask>::testing_ctor_e4058(task);
        PlatformTest::<DefaultPlatformWithMockTime>::CallIdleOnForegroundThread(
            this as *mut PlatformTest<DefaultPlatformWithMockTime>,
            task as *mut IdleTask,
        );
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockIdleTask::gmock_Die(task as *mut MockIdleTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            218,
            c"*task".as_ptr(),
            c"Die()".as_ptr(),
        );
    }
}

pub static DefaultPlatformTestWithMockTime_PendingIdleTasksAreDestroyedOnShutdown_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_DefaultPlatformTestWithMockTime_PendingIdleTasksAreDestroyedOnShutdown_Test_test_info_() {
    *DefaultPlatformTestWithMockTime_PendingIdleTasksAreDestroyedOnShutdown_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_36a3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DefaultPlatformTestWithMockTime".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PendingIdleTasksAreDestroyedOnShutdown".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    215,
                );
                t_2.live()
            },
            GetTypeId_DefaultPlatformTestWithMockTime(),
            SuiteApiResolver::<DefaultPlatformTestWithMockTime>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                215,
            ),
            SuiteApiResolver::<DefaultPlatformTestWithMockTime>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                215,
            ),
            unique_ptr_36a3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DefaultPlatformTestWithMockTime_PendingIdleTasksAreDestroyedOnShutdown_Test>,
                >(TestFactoryImpl::<
                    DefaultPlatformTestWithMockTime_PendingIdleTasksAreDestroyedOnShutdown_Test,
                >::internal_new_25f98());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DefaultPlatformTestWithMockTime_PendingIdleTasksAreDestroyedOnShutdown_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DefaultPlatformTestWithMockTime::dtor(this as *mut DefaultPlatformTestWithMockTime);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBackgroundTask {
    pub base: Task,
    pub gmock00_Die_229: FunctionMocker,
    pub sem_: *mut Semaphore,
    pub executed_: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBackgroundTask_vtable {
    pub destroy: unsafe fn(*mut TestBackgroundTask),
    pub delete: unsafe fn(*mut TestBackgroundTask),
    pub Run: unsafe fn(*mut TestBackgroundTask),
}

pub static TestBackgroundTask_VTABLE: rt::Const<(rt::VTable<TestBackgroundTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestBackgroundTask_vtable {
            destroy: TestBackgroundTask::dtor,
            delete: |p0| unsafe {
                TestBackgroundTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: TestBackgroundTask::Run,
        },
    },));

impl TestBackgroundTask {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, sem: *mut Semaphore, executed: *mut bool) {
        *(this as *mut Task) = Task::new();
        (*this).base.vptr = &raw const TestBackgroundTask_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::internal_ctor_70130(&raw mut (*this).gmock00_Die_229);
        (*this).sem_ = sem;
        (*this).executed_ = executed;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TestBackgroundTask_VTABLE.0.0.slots as *const rt::Table;
        Self::Die(this);
        FunctionMocker::internal_dtor_d488c(&raw mut (*this).gmock00_Die_229);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn Die(this: *mut Self) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock00_Die_229.base,
            this as *const rt::c_void,
            c"Die".as_ptr(),
        );
        FunctionMocker::internal_Invoke_cc88f(&raw mut (*this).gmock00_Die_229);
    }

    #[inline]
    pub unsafe fn gmock_Die(this: *mut Self) -> MockSpec<__Cr_tuple_ae173> {
        UntypedFunctionMockerBase::RegisterOwner(&raw mut (*this).gmock00_Die_229.base, this as *const rt::c_void);
        FunctionMocker::With(&raw mut (*this).gmock00_Die_229)
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        *(*this).executed_ = true;
        Semaphore::Signal((*this).sem_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomDefaultPlatformTest_RunBackgroundTask_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomDefaultPlatformTest_RunBackgroundTask_Test_vtable {
    pub destroy: unsafe fn(*mut CustomDefaultPlatformTest_RunBackgroundTask_Test),
    pub delete: unsafe fn(*mut CustomDefaultPlatformTest_RunBackgroundTask_Test),
    pub SetUp: unsafe fn(*mut CustomDefaultPlatformTest_RunBackgroundTask_Test),
    pub TearDown: unsafe fn(*mut CustomDefaultPlatformTest_RunBackgroundTask_Test),
    pub TestBody: unsafe fn(*mut CustomDefaultPlatformTest_RunBackgroundTask_Test),
    pub Setup:
        unsafe fn(*mut CustomDefaultPlatformTest_RunBackgroundTask_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CustomDefaultPlatformTest_RunBackgroundTask_Test_VTABLE: rt::Const<(
    rt::VTable<CustomDefaultPlatformTest_RunBackgroundTask_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomDefaultPlatformTest_RunBackgroundTask_Test_vtable {
        destroy: CustomDefaultPlatformTest_RunBackgroundTask_Test::dtor,
        delete: |p0| unsafe {
            CustomDefaultPlatformTest_RunBackgroundTask_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CustomDefaultPlatformTest_RunBackgroundTask_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CustomDefaultPlatformTest_RunBackgroundTask_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const CustomDefaultPlatformTest_RunBackgroundTask_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(platform, DefaultPlatform);
        DefaultPlatform::ctor(
            platform,
            1,
            idle_task_support::kDisabled,
            __Cr_unique_ptr_TracingController_f7ec3::new_157(),
            priority_mode::kDontApply,
        );
        let _platform = rt::guard(platform);
        rt::local!(sem, Semaphore);
        Semaphore::ctor(sem, 0);
        let _sem = rt::guard(sem);
        let mut task_executed = false;
        let task = rt::operator_new(size_of::<StrictMock<TestBackgroundTask>>()) as *mut StrictMock<TestBackgroundTask>;
        StrictMock::<TestBackgroundTask>::ctor_Semaphore_ptr_bool_ptr(task, &mut { sem }, &mut &raw mut task_executed);
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut TestBackgroundTask::gmock_Die(task as *mut TestBackgroundTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            250,
            c"*task".as_ptr(),
            c"Die()".as_ptr(),
        );
        Platform::PostTaskOnWorkerThread(
            platform as *mut Platform,
            task_priority::kUserVisible,
            __Cr_unique_ptr_Task_abff1::new_165(task as *mut Task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_02503.p() }),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Semaphore::WaitFor(sem, &TimeDelta::FromSeconds(1))),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        253,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_6.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sem.WaitFor(base::TimeDelta::FromSeconds(1))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_6.live()
                        }),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(task_executed),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        254,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"task_executed".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static CustomDefaultPlatformTest_RunBackgroundTask_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CustomDefaultPlatformTest_RunBackgroundTask_Test_test_info_() {
    *CustomDefaultPlatformTest_RunBackgroundTask_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_62f3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CustomDefaultPlatformTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunBackgroundTask".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    243,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                243,
            ),
            unique_ptr_62f3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CustomDefaultPlatformTest_RunBackgroundTask_Test>>(
                    TestFactoryImpl::<CustomDefaultPlatformTest_RunBackgroundTask_Test>::internal_new_b880f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CustomDefaultPlatformTest_RunBackgroundTask_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test_vtable {
    pub destroy: unsafe fn(*mut CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test),
    pub delete: unsafe fn(*mut CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test),
    pub SetUp: unsafe fn(*mut CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test),
    pub TearDown: unsafe fn(*mut CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test),
    pub TestBody: unsafe fn(*mut CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test),
    pub Setup: unsafe fn(
        *mut CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test_VTABLE: rt::Const<(
    rt::VTable<CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test_vtable {
        destroy: CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test::dtor,
        delete: |p0| unsafe {
            CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut foreground_taskrunner = <shared_ptr<TaskRunner>>::__Cr_new_2f63b();
        let _foreground_taskrunner = rt::guard(&raw mut foreground_taskrunner);
        {
            rt::local!(platform, DefaultPlatformWithMockTime);
            DefaultPlatformWithMockTime::ctor(platform, 1);
            let _platform = rt::guard(platform);
            let mut dummy: i32 = 0;
            let isolate = &raw mut dummy as *mut Isolate;
            <shared_ptr<TaskRunner>>::__Cr_op_assign_T_9eac1(
                &raw mut foreground_taskrunner,
                &mut rt::scoped(DefaultPlatform::GetForegroundTaskRunner(
                    platform as *mut DefaultPlatform,
                    isolate,
                    task_priority::kUserBlocking,
                ))
                .0,
            );
        }
        // It should still be possible to post foreground tasks, even when the
        // platform does not exist anymore.
        let task1 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::testing_ctor_4a917(task1);
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Die(task1 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            271,
            c"*task1".as_ptr(),
            c"Die()".as_ptr(),
        );
        TaskRunner::PostTask(
            foreground_taskrunner.op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_165(task1 as *mut Task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d4132.p() }),
        );
        let task2 = rt::operator_new(size_of::<StrictMock<MockTask>>()) as *mut StrictMock<MockTask>;
        StrictMock::<MockTask>::testing_ctor_4a917(task2);
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockTask::gmock_Die(task2 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            275,
            c"*task2".as_ptr(),
            c"Die()".as_ptr(),
        );
        TaskRunner::PostDelayedTask(
            foreground_taskrunner.op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_165(task2 as *mut Task),
            1e01,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_eac52.p() }),
        );
        let task3 = rt::operator_new(size_of::<StrictMock<MockIdleTask>>()) as *mut StrictMock<MockIdleTask>;
        StrictMock::<MockIdleTask>::testing_ctor_e4058(task3);
        MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_38cab(
            MockSpec::<__Cr_tuple_ae173>::call(
                &mut MockIdleTask::gmock_Die(task3 as *mut MockIdleTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            279,
            c"*task3".as_ptr(),
            c"Die()".as_ptr(),
        );
        TaskRunner::PostIdleTask(
            foreground_taskrunner.op_arrow(),
            unique_ptr_IdleTask::new_165(task3 as *mut IdleTask),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_69372.p() }),
        );
    }
}

pub static CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test_test_info_() {
    *CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7127);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CustomDefaultPlatformTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PostForegroundTaskAfterPlatformTermination".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    257,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                257,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                257,
            ),
            unique_ptr_7127::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test>,
                >(TestFactoryImpl::<
                    CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test,
                >::internal_new_3554c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
