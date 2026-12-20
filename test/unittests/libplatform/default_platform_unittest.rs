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
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::shared_ptr_TaskRunner;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_TracingController_f7ec3, unique_ptr_IdleTask, unique_ptr_JobHandle,
    unique_ptr_ScopedBlockingCall, unique_ptr_ScopedBoostablePriority,
};
use crate::src::libplatform::default_platform::{DefaultPlatform, DefaultPlatform_vtable};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_4520_712_74520, make_unique_0813, make_unique_117f, make_unique_50fa, make_unique_64a3,
    make_unique_aedb, make_unique_c36d, make_unique_cde8, make_unique_f323, make_unique_fa13, unique_ptr_36a3,
    unique_ptr_5924, unique_ptr_62f3, unique_ptr_7127, unique_ptr_a82c, unique_ptr_a959, unique_ptr_af35,
    unique_ptr_b0b8, unique_ptr_d23a, unique_ptr_ed2a,
};
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_02503, __Cr_source_location___impl_value_1163b,
    __Cr_source_location___impl_value_294d2, __Cr_source_location___impl_value_69372,
    __Cr_source_location___impl_value_6a267, __Cr_source_location___impl_value_be938,
    __Cr_source_location___impl_value_d4132, __Cr_source_location___impl_value_dab74,
    __Cr_source_location___impl_value_db562, __Cr_source_location___impl_value_eac52,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    internal_FunctionMocker_fn_0e7dd, internal_FunctionMocker_fn_311ec, internal_MockSpec_fn_a9d77,
    internal_MockSpec_fn_eaeeb, internal_TypedExpectation_fn_f1f5f,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::internal_Function_fn_9514a;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_f64;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_DefaultPlatformTest, GetTypeId_DefaultPlatformTestWithMockTime, SuiteApiResolver_DefaultPlatformTest,
    SuiteApiResolver_DefaultPlatformTestWithMockTime,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::testing_OnceAction_fn_b2a95;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_function_mocker::ThisRefAdjuster_i32;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::{
    StrictMock_MockIdleTask, StrictMock_TestBackgroundTask, testing_StrictMock_MockTask_0e1d6,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    InSequence, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_Test, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTask {
    pub base: Task,
    pub gmock00_Run_22: internal_FunctionMocker_fn_0e7dd,
    pub gmock00_Die_23: internal_FunctionMocker_fn_0e7dd,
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
        internal_FunctionMocker_fn_0e7dd::ctor(&raw mut (*this).gmock00_Run_22);
        internal_FunctionMocker_fn_0e7dd::ctor(&raw mut (*this).gmock00_Die_23);
    }

    // See issue v8:8185
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockTask_VTABLE.0.0.slots as *const rt::Table;
        Self::Die(this);
        internal_FunctionMocker_fn_0e7dd::dtor(&raw mut (*this).gmock00_Die_23);
        internal_FunctionMocker_fn_0e7dd::dtor(&raw mut (*this).gmock00_Run_22);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock00_Run_22.base,
            this as *const rt::c_void,
            c"Run".as_ptr(),
        );
        internal_FunctionMocker_fn_0e7dd::Invoke(&raw mut (*this).gmock00_Run_22);
    }

    #[inline]
    pub unsafe fn gmock_Run_WithoutMatchers_ref(
        this: *const Self,
        p1: WithoutMatchers,
        p2: *mut internal_Function_fn_9514a,
    ) -> internal_MockSpec_fn_eaeeb {
        Self::gmock_Run(ThisRefAdjuster_i32::Adjust_MockTask(this))
    }

    #[inline]
    pub unsafe fn gmock_Run(this: *mut Self) -> internal_MockSpec_fn_eaeeb {
        UntypedFunctionMockerBase::RegisterOwner(&raw mut (*this).gmock00_Run_22.base, this as *const rt::c_void);
        internal_FunctionMocker_fn_0e7dd::With(&raw mut (*this).gmock00_Run_22)
    }

    #[inline]
    pub unsafe fn Die(this: *mut Self) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock00_Die_23.base,
            this as *const rt::c_void,
            c"Die".as_ptr(),
        );
        internal_FunctionMocker_fn_0e7dd::Invoke(&raw mut (*this).gmock00_Die_23);
    }

    #[inline]
    pub unsafe fn gmock_Die(this: *mut Self) -> internal_MockSpec_fn_eaeeb {
        UntypedFunctionMockerBase::RegisterOwner(&raw mut (*this).gmock00_Die_23.base, this as *const rt::c_void);
        internal_FunctionMocker_fn_0e7dd::With(&raw mut (*this).gmock00_Die_23)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockIdleTask {
    pub base: IdleTask,
    pub gmock01_Run_29: internal_FunctionMocker_fn_311ec,
    pub gmock00_Die_30: internal_FunctionMocker_fn_0e7dd,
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
        internal_FunctionMocker_fn_311ec::ctor(&raw mut (*this).gmock01_Run_29);
        internal_FunctionMocker_fn_0e7dd::ctor(&raw mut (*this).gmock00_Die_30);
    }

    // See issue v8:8185
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockIdleTask_VTABLE.0.0.slots as *const rt::Table;
        Self::Die(this);
        internal_FunctionMocker_fn_0e7dd::dtor(&raw mut (*this).gmock00_Die_30);
        internal_FunctionMocker_fn_311ec::dtor(&raw mut (*this).gmock01_Run_29);
        IdleTask::dtor(this as *mut IdleTask);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, gmock_a0: f64) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_Run_29.base,
            this as *const rt::c_void,
            c"Run".as_ptr(),
        );
        internal_FunctionMocker_fn_311ec::Invoke(&raw mut (*this).gmock01_Run_29, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_Run(ret: *mut internal_MockSpec_fn_a9d77, this: *mut Self, gmock_a0: *const Matcher_f64) {
        UntypedFunctionMockerBase::RegisterOwner(&raw mut (*this).gmock01_Run_29.base, this as *const rt::c_void);
        internal_FunctionMocker_fn_311ec::With(
            ret,
            &raw mut (*this).gmock01_Run_29,
            &mut rt::scoped(Matcher_f64::testing_new_Matcher_f64_ref_5f21a(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn Die(this: *mut Self) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock00_Die_30.base,
            this as *const rt::c_void,
            c"Die".as_ptr(),
        );
        internal_FunctionMocker_fn_0e7dd::Invoke(&raw mut (*this).gmock00_Die_30);
    }

    #[inline]
    pub unsafe fn gmock_Die(this: *mut Self) -> internal_MockSpec_fn_eaeeb {
        UntypedFunctionMockerBase::RegisterOwner(&raw mut (*this).gmock00_Die_30.base, this as *const rt::c_void);
        internal_FunctionMocker_fn_0e7dd::With(&raw mut (*this).gmock00_Die_30)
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
        unsafe fn(*mut DefaultPlatformWithMockTime, *mut Isolate, TaskPriority) -> shared_ptr_TaskRunner,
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
            __Cr_unique_ptr_TracingController_f7ec3::new_e5bb(std::ptr::null_mut::<rt::c_void>()),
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
pub struct PlatformTest_DefaultPlatform {
    pub base: Test,
    pub platform_: DefaultPlatform,
    pub in_sequence_: InSequence,
    pub task_runner_: shared_ptr_TaskRunner,
    pub dummy_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTest_DefaultPlatform_vtable {
    pub destroy: unsafe fn(*mut PlatformTest_DefaultPlatform),
    pub delete: unsafe fn(*mut PlatformTest_DefaultPlatform),
    pub SetUp: unsafe fn(*mut PlatformTest_DefaultPlatform),
    pub TearDown: unsafe fn(*mut PlatformTest_DefaultPlatform),
    pub TestBody: unsafe fn(*mut PlatformTest_DefaultPlatform),
    pub Setup: unsafe fn(*mut PlatformTest_DefaultPlatform) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PlatformTest_DefaultPlatform_VTABLE: rt::Const<(rt::VTable<PlatformTest_DefaultPlatform_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PlatformTest_DefaultPlatform_vtable {
            destroy: PlatformTest_DefaultPlatform::dtor,
            delete: |p0| unsafe {
                PlatformTest_DefaultPlatform::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl PlatformTest_DefaultPlatform {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const PlatformTest_DefaultPlatform_VTABLE.0.0.slots as *const rt::Table;
        DefaultPlatform::ctor(
            &raw mut (*this).platform_,
            0,
            idle_task_support::kDisabled,
            __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
            priority_mode::kDontApply,
        );
        InSequence::ctor(&raw mut (*this).in_sequence_);
        (*this).task_runner_ = shared_ptr_TaskRunner::new();
        (*this).dummy_ = 0;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const PlatformTest_DefaultPlatform_VTABLE.0.0.slots as *const rt::Table;
        shared_ptr_TaskRunner::dtor(&raw mut (*this).task_runner_);
        InSequence::dtor(&raw mut (*this).in_sequence_);
        DefaultPlatform::dtor(&raw mut (*this).platform_);
        Test::dtor(this as *mut Test);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTest_DefaultPlatformWithMockTime {
    pub base: Test,
    pub platform_: DefaultPlatformWithMockTime,
    pub in_sequence_: InSequence,
    pub task_runner_: shared_ptr_TaskRunner,
    pub dummy_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTest_DefaultPlatformWithMockTime_vtable {
    pub destroy: unsafe fn(*mut PlatformTest_DefaultPlatformWithMockTime),
    pub delete: unsafe fn(*mut PlatformTest_DefaultPlatformWithMockTime),
    pub SetUp: unsafe fn(*mut PlatformTest_DefaultPlatformWithMockTime),
    pub TearDown: unsafe fn(*mut PlatformTest_DefaultPlatformWithMockTime),
    pub TestBody: unsafe fn(*mut PlatformTest_DefaultPlatformWithMockTime),
    pub Setup: unsafe fn(*mut PlatformTest_DefaultPlatformWithMockTime) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PlatformTest_DefaultPlatformWithMockTime_VTABLE: rt::Const<(
    rt::VTable<PlatformTest_DefaultPlatformWithMockTime_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PlatformTest_DefaultPlatformWithMockTime_vtable {
        destroy: PlatformTest_DefaultPlatformWithMockTime::dtor,
        delete: |p0| unsafe {
            PlatformTest_DefaultPlatformWithMockTime::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PlatformTest_DefaultPlatformWithMockTime {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const PlatformTest_DefaultPlatformWithMockTime_VTABLE.0.0.slots as *const rt::Table;
        DefaultPlatformWithMockTime::ctor(&raw mut (*this).platform_, 0);
        InSequence::ctor(&raw mut (*this).in_sequence_);
        (*this).task_runner_ = shared_ptr_TaskRunner::new();
        (*this).dummy_ = 0;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const PlatformTest_DefaultPlatformWithMockTime_VTABLE.0.0.slots as *const rt::Table;
        shared_ptr_TaskRunner::dtor(&raw mut (*this).task_runner_);
        InSequence::dtor(&raw mut (*this).in_sequence_);
        DefaultPlatformWithMockTime::dtor(&raw mut (*this).platform_);
        Test::dtor(this as *mut Test);
    }
}

impl PlatformTest_DefaultPlatform {
    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).dummy_ as usize as *mut Isolate }
}

impl PlatformTest_DefaultPlatformWithMockTime {
    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).dummy_ as usize as *mut Isolate }
}

impl PlatformTest_DefaultPlatform {
    #[inline]
    pub unsafe fn platform(this: *mut Self) -> *mut DefaultPlatform { &raw mut (*this).platform_ }
}

impl PlatformTest_DefaultPlatformWithMockTime {
    #[inline]
    pub unsafe fn platform(this: *mut Self) -> *mut DefaultPlatformWithMockTime { &raw mut (*this).platform_ }
}

impl PlatformTest_DefaultPlatform {
    #[inline]
    pub unsafe fn task_runner(this: *mut Self) -> shared_ptr_TaskRunner {
        if !(*this).task_runner_.to_bool() {
            shared_ptr_TaskRunner::op_assign(
                &raw mut (*this).task_runner_,
                &mut rt::scoped(DefaultPlatform::GetForegroundTaskRunner(
                    &raw mut (*this).platform_,
                    Self::isolate(this),
                    task_priority::kUserBlocking,
                ))
                .0,
            );
        }
        shared_ptr_TaskRunner::__Cr_new_shared_ptr_TaskRunner_ref_d9fb6((*this).task_runner_)
    }
}

impl PlatformTest_DefaultPlatformWithMockTime {
    #[inline]
    pub unsafe fn task_runner(this: *mut Self) -> shared_ptr_TaskRunner {
        if !(*this).task_runner_.to_bool() {
            shared_ptr_TaskRunner::op_assign(
                &raw mut (*this).task_runner_,
                &mut rt::scoped(DefaultPlatform::GetForegroundTaskRunner(
                    &raw mut (*this).platform_.base,
                    Self::isolate(this),
                    task_priority::kUserBlocking,
                ))
                .0,
            );
        }
        shared_ptr_TaskRunner::__Cr_new_shared_ptr_TaskRunner_ref_d9fb6((*this).task_runner_)
    }
}

impl PlatformTest_DefaultPlatform {
    // These methods take ownership of the task. Tests might still reference them,
    // if the tasks are expected to still exist.
    #[inline]
    pub unsafe fn CallOnForegroundThread(this: *mut Self, task: *mut Task) {
        TaskRunner::PostTask(
            rt::scoped(Self::task_runner(this)).0.op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_default_delete_Task_0_Task_ptr(task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_294d2.p() }),
        );
    }
}

impl PlatformTest_DefaultPlatformWithMockTime {
    #[inline]
    pub unsafe fn CallOnForegroundThread(this: *mut Self, task: *mut Task) {
        TaskRunner::PostTask(
            rt::scoped(Self::task_runner(this)).0.op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_default_delete_Task_0_Task_ptr(task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dab74.p() }),
        );
    }
}

impl PlatformTest_DefaultPlatform {
    #[inline]
    pub unsafe fn CallNonNestableOnForegroundThread(this: *mut Self, task: *mut Task) {
        TaskRunner::PostNonNestableTask(
            rt::scoped(Self::task_runner(this)).0.op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_default_delete_Task_0_Task_ptr(task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1163b.p() }),
        );
    }
}

impl PlatformTest_DefaultPlatformWithMockTime {
    #[inline]
    pub unsafe fn CallDelayedOnForegroundThread(this: *mut Self, task: *mut Task, delay_in_seconds: f64) {
        TaskRunner::PostDelayedTask(
            rt::scoped(Self::task_runner(this)).0.op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_default_delete_Task_0_Task_ptr(task),
            delay_in_seconds,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6a267.p() }),
        );
    }

    #[inline]
    pub unsafe fn CallIdleOnForegroundThread(this: *mut Self, task: *mut IdleTask) {
        TaskRunner::PostIdleTask(
            rt::scoped(Self::task_runner(this)).0.op_arrow(),
            unique_ptr_IdleTask::new_default_delete_IdleTask_0_IdleTask_ptr(task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_db562.p() }),
        );
    }
}

impl PlatformTest_DefaultPlatform {
    #[inline]
    pub unsafe fn PumpMessageLoop(this: *mut Self) -> bool {
        DefaultPlatform::PumpMessageLoop(
            &raw mut (*this).platform_,
            Self::isolate(this),
            message_loop_behavior::kDoNotWait,
        )
    }
}

impl PlatformTest_DefaultPlatformWithMockTime {
    #[inline]
    pub unsafe fn PumpMessageLoop(this: *mut Self) -> bool {
        DefaultPlatform::PumpMessageLoop(
            &raw mut (*this).platform_.base,
            Self::isolate(this),
            message_loop_behavior::kDoNotWait,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTest {
    pub base: PlatformTest_DefaultPlatform,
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
        PlatformTest_DefaultPlatform::ctor(this as *mut PlatformTest_DefaultPlatform);
        (*this).base.base.vptr = &raw const DefaultPlatformTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        PlatformTest_DefaultPlatform::dtor(this as *mut PlatformTest_DefaultPlatform);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatformTestWithMockTime {
    pub base: PlatformTest_DefaultPlatformWithMockTime,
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
        PlatformTest_DefaultPlatformWithMockTime::ctor(this as *mut PlatformTest_DefaultPlatformWithMockTime);
        (*this).base.base.vptr = &raw const DefaultPlatformTestWithMockTime_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        PlatformTest_DefaultPlatformWithMockTime::dtor(this as *mut PlatformTest_DefaultPlatformWithMockTime);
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
                    PlatformTest_DefaultPlatform::platform(this as *mut PlatformTest_DefaultPlatform),
                    PlatformTest_DefaultPlatform::isolate(this as *mut PlatformTest_DefaultPlatform),
                    message_loop_behavior::kDoNotWait,
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        97,
                        string::to_string_view({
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
        let task: *mut testing_StrictMock_MockTask_0e1d6 =
            rt::operator_new(size_of::<testing_StrictMock_MockTask_0e1d6>()) as *mut testing_StrictMock_MockTask_0e1d6;
        testing_StrictMock_MockTask_0e1d6::ctor(task);
        PlatformTest_DefaultPlatform::CallOnForegroundThread(
            this as *mut PlatformTest_DefaultPlatform,
            task as *mut Task,
        );
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
                &mut MockTask::gmock_Run(task as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            101,
            c"*task".as_ptr(),
            c"Run()".as_ptr(),
        );
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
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
                assertion_result: AssertionResult::new_bool_0(PlatformTest_DefaultPlatform::PumpMessageLoop(
                    this as *mut PlatformTest_DefaultPlatform,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        103,
                        string::to_string_view({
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
                assertion_result: AssertionResult::new_bool_0(PlatformTest_DefaultPlatform::PumpMessageLoop(
                    this as *mut PlatformTest_DefaultPlatform,
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, string);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        104,
                        string::to_string_view({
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
    *DefaultPlatformTest_PumpMessageLoop_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b0b8);
        string::ctor_0(t_1.p(), c"DefaultPlatformTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PumpMessageLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    96,
                );
                t_2.live()
            },
            GetTypeId_DefaultPlatformTest(),
            SuiteApiResolver_DefaultPlatformTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                96,
            ),
            SuiteApiResolver_DefaultPlatformTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                96,
            ),
            unique_ptr_b0b8::release({
                *t_4.p() = make_unique_fa13();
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
        let this_1 = PlatformTest_DefaultPlatform::platform(this as *mut PlatformTest_DefaultPlatform);
        let mut taskrunner: shared_ptr_TaskRunner = ((**(this_1 as *const *const DefaultPlatform_vtable))
            .GetForegroundTaskRunner)(
            this_1,
            PlatformTest_DefaultPlatform::isolate(this as *mut PlatformTest_DefaultPlatform),
            task_priority::kUserBlocking,
        );
        let _taskrunner = rt::guard(&raw mut taskrunner);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(PlatformTest_DefaultPlatform::PumpMessageLoop(
                    this as *mut PlatformTest_DefaultPlatform,
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        110,
                        string::to_string_view({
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
        let task: *mut testing_StrictMock_MockTask_0e1d6 =
            rt::operator_new(size_of::<testing_StrictMock_MockTask_0e1d6>()) as *mut testing_StrictMock_MockTask_0e1d6;
        testing_StrictMock_MockTask_0e1d6::ctor(task);
        TaskRunner::PostTask(
            taskrunner.op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_default_delete_Task_0_Task_ptr(task as *mut Task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_be938.p() }),
        );
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
                &mut MockTask::gmock_Run(task as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            114,
            c"*task".as_ptr(),
            c"Run()".as_ptr(),
        );
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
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
                assertion_result: AssertionResult::new_bool_0(PlatformTest_DefaultPlatform::PumpMessageLoop(
                    this as *mut PlatformTest_DefaultPlatform,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        116,
                        string::to_string_view({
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
                assertion_result: AssertionResult::new_bool_0(PlatformTest_DefaultPlatform::PumpMessageLoop(
                    this as *mut PlatformTest_DefaultPlatform,
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        117,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5924);
        string::ctor_0(t_1.p(), c"DefaultPlatformTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PumpMessageLoopWithTaskRunner".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    107,
                );
                t_2.live()
            },
            GetTypeId_DefaultPlatformTest(),
            SuiteApiResolver_DefaultPlatformTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver_DefaultPlatformTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                107,
            ),
            unique_ptr_5924::release({
                *t_4.p() = make_unique_50fa();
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
                assertion_result: AssertionResult::new_bool_0(PlatformTest_DefaultPlatform::PumpMessageLoop(
                    this as *mut PlatformTest_DefaultPlatform,
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        121,
                        string::to_string_view({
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
        let nestable_task1: *mut testing_StrictMock_MockTask_0e1d6 =
            rt::operator_new(size_of::<testing_StrictMock_MockTask_0e1d6>()) as *mut testing_StrictMock_MockTask_0e1d6;
        testing_StrictMock_MockTask_0e1d6::ctor(nestable_task1);
        let non_nestable_task2: *mut testing_StrictMock_MockTask_0e1d6 =
            rt::operator_new(size_of::<testing_StrictMock_MockTask_0e1d6>()) as *mut testing_StrictMock_MockTask_0e1d6;
        testing_StrictMock_MockTask_0e1d6::ctor(non_nestable_task2);
        let nestable_task3: *mut testing_StrictMock_MockTask_0e1d6 =
            rt::operator_new(size_of::<testing_StrictMock_MockTask_0e1d6>()) as *mut testing_StrictMock_MockTask_0e1d6;
        testing_StrictMock_MockTask_0e1d6::ctor(nestable_task3);
        let non_nestable_task4: *mut testing_StrictMock_MockTask_0e1d6 =
            rt::operator_new(size_of::<testing_StrictMock_MockTask_0e1d6>()) as *mut testing_StrictMock_MockTask_0e1d6;
        testing_StrictMock_MockTask_0e1d6::ctor(non_nestable_task4);
        PlatformTest_DefaultPlatform::CallOnForegroundThread(
            this as *mut PlatformTest_DefaultPlatform,
            nestable_task1 as *mut Task,
        );
        PlatformTest_DefaultPlatform::CallNonNestableOnForegroundThread(
            this as *mut PlatformTest_DefaultPlatform,
            non_nestable_task2 as *mut Task,
        );
        PlatformTest_DefaultPlatform::CallOnForegroundThread(
            this as *mut PlatformTest_DefaultPlatform,
            nestable_task3 as *mut Task,
        );
        PlatformTest_DefaultPlatform::CallNonNestableOnForegroundThread(
            this as *mut PlatformTest_DefaultPlatform,
            non_nestable_task4 as *mut Task,
        );
        {
            let mut t_10 = rt::room!(DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda);
            rt::large_temp!(t_9, testing_OnceAction_fn_b2a95);
            internal_TypedExpectation_fn_f1f5f::WillOnce(
                internal_MockSpec_fn_eaeeb::InternalExpectedAt(
                    &mut MockTask::gmock_Run_WithoutMatchers_ref(
                        nestable_task1 as *const MockTask,
                        WithoutMatchers::Get(),
                        std::ptr::null_mut::<internal_Function_fn_9514a>(),
                    ),
                    c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                    134,
                    c"*nestable_task1".as_ptr(),
                    c"Run".as_ptr(),
                ),
                {
                    testing_OnceAction_fn_b2a95::ctor_Lambda_0(t_9.p(), {
                        t_10 = DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda { this_: this };
                        &raw mut t_10
                    });
                    t_9.live()
                },
            )
        };
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
                &mut MockTask::gmock_Run(nestable_task3 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            137,
            c"*nestable_task3".as_ptr(),
            c"Run()".as_ptr(),
        );
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
                &mut MockTask::gmock_Die(nestable_task3 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            138,
            c"*nestable_task3".as_ptr(),
            c"Die()".as_ptr(),
        );
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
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
                assertion_result: AssertionResult::new_bool_0(PlatformTest_DefaultPlatform::PumpMessageLoop(
                    this as *mut PlatformTest_DefaultPlatform,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, string);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        140,
                        string::to_string_view({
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
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
                &mut MockTask::gmock_Run(non_nestable_task2 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            141,
            c"*non_nestable_task2".as_ptr(),
            c"Run()".as_ptr(),
        );
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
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
                assertion_result: AssertionResult::new_bool_0(PlatformTest_DefaultPlatform::PumpMessageLoop(
                    this as *mut PlatformTest_DefaultPlatform,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_23, string);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        143,
                        string::to_string_view({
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
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
                &mut MockTask::gmock_Run(non_nestable_task4 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            144,
            c"*non_nestable_task4".as_ptr(),
            c"Run()".as_ptr(),
        );
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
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
                assertion_result: AssertionResult::new_bool_0(PlatformTest_DefaultPlatform::PumpMessageLoop(
                    this as *mut PlatformTest_DefaultPlatform,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_29, string);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        146,
                        string::to_string_view({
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
                assertion_result: AssertionResult::new_bool_0(PlatformTest_DefaultPlatform::PumpMessageLoop(
                    this as *mut PlatformTest_DefaultPlatform,
                )),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_33, string);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        148,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a82c);
        string::ctor_0(t_1.p(), c"DefaultPlatformTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PumpMessageLoopNested".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    120,
                );
                t_2.live()
            },
            GetTypeId_DefaultPlatformTest(),
            SuiteApiResolver_DefaultPlatformTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                120,
            ),
            SuiteApiResolver_DefaultPlatformTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                120,
            ),
            unique_ptr_a82c::release({
                *t_4.p() = make_unique_64a3();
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
                assertion_result: AssertionResult::new_bool_0(PlatformTest_DefaultPlatform::PumpMessageLoop(
                    (*this).this_ as *mut PlatformTest_DefaultPlatform,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        135,
                        string::to_string_view({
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
                    PlatformTest_DefaultPlatformWithMockTime::PumpMessageLoop(
                        this as *mut PlatformTest_DefaultPlatformWithMockTime,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        152,
                        string::to_string_view({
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
        let task1: *mut testing_StrictMock_MockTask_0e1d6 =
            rt::operator_new(size_of::<testing_StrictMock_MockTask_0e1d6>()) as *mut testing_StrictMock_MockTask_0e1d6;
        testing_StrictMock_MockTask_0e1d6::ctor(task1);
        let task2: *mut testing_StrictMock_MockTask_0e1d6 =
            rt::operator_new(size_of::<testing_StrictMock_MockTask_0e1d6>()) as *mut testing_StrictMock_MockTask_0e1d6;
        testing_StrictMock_MockTask_0e1d6::ctor(task2);
        PlatformTest_DefaultPlatformWithMockTime::CallDelayedOnForegroundThread(
            this as *mut PlatformTest_DefaultPlatformWithMockTime,
            task2 as *mut Task,
            1e02,
        );
        PlatformTest_DefaultPlatformWithMockTime::CallDelayedOnForegroundThread(
            this as *mut PlatformTest_DefaultPlatformWithMockTime,
            task1 as *mut Task,
            1e01,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PlatformTest_DefaultPlatformWithMockTime::PumpMessageLoop(
                        this as *mut PlatformTest_DefaultPlatformWithMockTime,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        159,
                        string::to_string_view({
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
            PlatformTest_DefaultPlatformWithMockTime::platform(this as *mut PlatformTest_DefaultPlatformWithMockTime),
            11.0,
        );
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
                &mut MockTask::gmock_Run(task1 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            162,
            c"*task1".as_ptr(),
            c"Run()".as_ptr(),
        );
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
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
                    PlatformTest_DefaultPlatformWithMockTime::PumpMessageLoop(
                        this as *mut PlatformTest_DefaultPlatformWithMockTime,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        164,
                        string::to_string_view({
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
                    PlatformTest_DefaultPlatformWithMockTime::PumpMessageLoop(
                        this as *mut PlatformTest_DefaultPlatformWithMockTime,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        166,
                        string::to_string_view({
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
            PlatformTest_DefaultPlatformWithMockTime::platform(this as *mut PlatformTest_DefaultPlatformWithMockTime),
            9e01,
        );
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
                &mut MockTask::gmock_Run(task2 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            169,
            c"*task2".as_ptr(),
            c"Run()".as_ptr(),
        );
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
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
                    PlatformTest_DefaultPlatformWithMockTime::PumpMessageLoop(
                        this as *mut PlatformTest_DefaultPlatformWithMockTime,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_26, string);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        171,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ed2a);
        string::ctor_0(t_1.p(), c"DefaultPlatformTestWithMockTime".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PumpMessageLoopDelayed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    151,
                );
                t_2.live()
            },
            GetTypeId_DefaultPlatformTestWithMockTime(),
            SuiteApiResolver_DefaultPlatformTestWithMockTime::GetSetUpCaseOrSuite(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                151,
            ),
            SuiteApiResolver_DefaultPlatformTestWithMockTime::GetTearDownCaseOrSuite(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                151,
            ),
            unique_ptr_ed2a::release({
                *t_4.p() = make_unique_0813();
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
                    PlatformTest_DefaultPlatformWithMockTime::PumpMessageLoop(
                        this as *mut PlatformTest_DefaultPlatformWithMockTime,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        175,
                        string::to_string_view({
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
        let task1: *mut testing_StrictMock_MockTask_0e1d6 =
            rt::operator_new(size_of::<testing_StrictMock_MockTask_0e1d6>()) as *mut testing_StrictMock_MockTask_0e1d6;
        testing_StrictMock_MockTask_0e1d6::ctor(task1);
        let task2: *mut testing_StrictMock_MockTask_0e1d6 =
            rt::operator_new(size_of::<testing_StrictMock_MockTask_0e1d6>()) as *mut testing_StrictMock_MockTask_0e1d6;
        testing_StrictMock_MockTask_0e1d6::ctor(task2);
        let task3: *mut testing_StrictMock_MockTask_0e1d6 =
            rt::operator_new(size_of::<testing_StrictMock_MockTask_0e1d6>()) as *mut testing_StrictMock_MockTask_0e1d6;
        testing_StrictMock_MockTask_0e1d6::ctor(task3);
        PlatformTest_DefaultPlatformWithMockTime::CallOnForegroundThread(
            this as *mut PlatformTest_DefaultPlatformWithMockTime,
            task1 as *mut Task,
        );
        PlatformTest_DefaultPlatformWithMockTime::CallDelayedOnForegroundThread(
            this as *mut PlatformTest_DefaultPlatformWithMockTime,
            task2 as *mut Task,
            1e01,
        );
        DefaultPlatformWithMockTime::IncreaseTime(
            PlatformTest_DefaultPlatformWithMockTime::platform(this as *mut PlatformTest_DefaultPlatformWithMockTime),
            11.0,
        );
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
                &mut MockTask::gmock_Run(task1 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            184,
            c"*task1".as_ptr(),
            c"Run()".as_ptr(),
        );
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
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
                    PlatformTest_DefaultPlatformWithMockTime::PumpMessageLoop(
                        this as *mut PlatformTest_DefaultPlatformWithMockTime,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, string);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        186,
                        string::to_string_view({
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
        PlatformTest_DefaultPlatformWithMockTime::CallOnForegroundThread(
            this as *mut PlatformTest_DefaultPlatformWithMockTime,
            task3 as *mut Task,
        );
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
                &mut MockTask::gmock_Run(task2 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            190,
            c"*task2".as_ptr(),
            c"Run()".as_ptr(),
        );
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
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
                    PlatformTest_DefaultPlatformWithMockTime::PumpMessageLoop(
                        this as *mut PlatformTest_DefaultPlatformWithMockTime,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, string);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        192,
                        string::to_string_view({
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
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
                &mut MockTask::gmock_Run(task3 as *mut MockTask),
                WithoutMatchers::Get(),
                std::ptr::null_mut::<rt::c_void>(),
            ),
            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
            193,
            c"*task3".as_ptr(),
            c"Run()".as_ptr(),
        );
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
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
                    PlatformTest_DefaultPlatformWithMockTime::PumpMessageLoop(
                        this as *mut PlatformTest_DefaultPlatformWithMockTime,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, string);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        195,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_af35);
        string::ctor_0(t_1.p(), c"DefaultPlatformTestWithMockTime".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PumpMessageLoopNoStarvation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    174,
                );
                t_2.live()
            },
            GetTypeId_DefaultPlatformTestWithMockTime(),
            SuiteApiResolver_DefaultPlatformTestWithMockTime::GetSetUpCaseOrSuite(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                174,
            ),
            SuiteApiResolver_DefaultPlatformTestWithMockTime::GetTearDownCaseOrSuite(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                174,
            ),
            unique_ptr_af35::release({
                *t_4.p() = make_unique_c36d();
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
        let task: *mut testing_StrictMock_MockTask_0e1d6 =
            rt::operator_new(size_of::<testing_StrictMock_MockTask_0e1d6>()) as *mut testing_StrictMock_MockTask_0e1d6;
        testing_StrictMock_MockTask_0e1d6::ctor(task);
        PlatformTest_DefaultPlatformWithMockTime::CallDelayedOnForegroundThread(
            this as *mut PlatformTest_DefaultPlatformWithMockTime,
            task as *mut Task,
            1e01,
        );
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a959);
        string::ctor_0(t_1.p(), c"DefaultPlatformTestWithMockTime".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PendingDelayedTasksAreDestroyedOnShutdown".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    199,
                );
                t_2.live()
            },
            GetTypeId_DefaultPlatformTestWithMockTime(),
            SuiteApiResolver_DefaultPlatformTestWithMockTime::GetSetUpCaseOrSuite(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                199,
            ),
            SuiteApiResolver_DefaultPlatformTestWithMockTime::GetTearDownCaseOrSuite(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                199,
            ),
            unique_ptr_a959::release({
                *t_4.p() = make_unique_f323();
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
        let task: *mut StrictMock_MockIdleTask =
            rt::operator_new(size_of::<StrictMock_MockIdleTask>()) as *mut StrictMock_MockIdleTask;
        StrictMock_MockIdleTask::ctor(task);
        PlatformTest_DefaultPlatformWithMockTime::CallIdleOnForegroundThread(
            this as *mut PlatformTest_DefaultPlatformWithMockTime,
            task as *mut IdleTask,
        );
        {
            rt::temp!(t_3, Matcher_f64);
            rt::temp!(t_2, internal_MockSpec_fn_a9d77);
            MockIdleTask::gmock_Run(t_2.p(), task as *mut MockIdleTask, {
                Matcher_f64::ctor(t_3.p(), 42.0 + 23.0);
                t_3.live()
            });
            internal_MockSpec_fn_a9d77::InternalExpectedAt(
                internal_MockSpec_fn_a9d77::call(
                    t_2.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                208,
                c"*task".as_ptr(),
                c"Run(42.0 + 23.0)".as_ptr(),
            )
        };
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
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
            PlatformTest_DefaultPlatformWithMockTime::platform(this as *mut PlatformTest_DefaultPlatformWithMockTime),
            23.0,
        );
        DefaultPlatform::RunIdleTasks(
            PlatformTest_DefaultPlatformWithMockTime::platform(this as *mut PlatformTest_DefaultPlatformWithMockTime)
                as *mut DefaultPlatform,
            PlatformTest_DefaultPlatformWithMockTime::isolate(this as *mut PlatformTest_DefaultPlatformWithMockTime),
            42.0,
        );
    }
}

pub static DefaultPlatformTestWithMockTime_RunIdleTasks_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DefaultPlatformTestWithMockTime_RunIdleTasks_Test_test_info_() {
    *DefaultPlatformTestWithMockTime_RunIdleTasks_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d23a);
        string::ctor_0(t_1.p(), c"DefaultPlatformTestWithMockTime".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunIdleTasks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    205,
                );
                t_2.live()
            },
            GetTypeId_DefaultPlatformTestWithMockTime(),
            SuiteApiResolver_DefaultPlatformTestWithMockTime::GetSetUpCaseOrSuite(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver_DefaultPlatformTestWithMockTime::GetTearDownCaseOrSuite(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                205,
            ),
            unique_ptr_d23a::release({
                *t_4.p() = make_unique_cde8();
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
        let task: *mut StrictMock_MockIdleTask =
            rt::operator_new(size_of::<StrictMock_MockIdleTask>()) as *mut StrictMock_MockIdleTask;
        StrictMock_MockIdleTask::ctor(task);
        PlatformTest_DefaultPlatformWithMockTime::CallIdleOnForegroundThread(
            this as *mut PlatformTest_DefaultPlatformWithMockTime,
            task as *mut IdleTask,
        );
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_36a3);
        string::ctor_0(t_1.p(), c"DefaultPlatformTestWithMockTime".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PendingIdleTasksAreDestroyedOnShutdown".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    215,
                );
                t_2.live()
            },
            GetTypeId_DefaultPlatformTestWithMockTime(),
            SuiteApiResolver_DefaultPlatformTestWithMockTime::GetSetUpCaseOrSuite(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                215,
            ),
            SuiteApiResolver_DefaultPlatformTestWithMockTime::GetTearDownCaseOrSuite(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                215,
            ),
            unique_ptr_36a3::release({
                *t_4.p() = __Cr_make_unique_4520_712_74520();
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
    pub gmock00_Die_229: internal_FunctionMocker_fn_0e7dd,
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
        internal_FunctionMocker_fn_0e7dd::ctor(&raw mut (*this).gmock00_Die_229);
        (*this).sem_ = sem;
        (*this).executed_ = executed;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TestBackgroundTask_VTABLE.0.0.slots as *const rt::Table;
        Self::Die(this);
        internal_FunctionMocker_fn_0e7dd::dtor(&raw mut (*this).gmock00_Die_229);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn Die(this: *mut Self) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock00_Die_229.base,
            this as *const rt::c_void,
            c"Die".as_ptr(),
        );
        internal_FunctionMocker_fn_0e7dd::Invoke(&raw mut (*this).gmock00_Die_229);
    }

    #[inline]
    pub unsafe fn gmock_Die(this: *mut Self) -> internal_MockSpec_fn_eaeeb {
        UntypedFunctionMockerBase::RegisterOwner(&raw mut (*this).gmock00_Die_229.base, this as *const rt::c_void);
        internal_FunctionMocker_fn_0e7dd::With(&raw mut (*this).gmock00_Die_229)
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
        rt::large!(platform, DefaultPlatform);
        DefaultPlatform::ctor(
            platform,
            1,
            idle_task_support::kDisabled,
            __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
            priority_mode::kDontApply,
        );
        let _platform = rt::guard(platform);
        rt::large!(sem, Semaphore);
        Semaphore::ctor(sem, 0);
        let _sem = rt::guard(sem);
        let mut task_executed: bool = false;
        let task: *mut StrictMock_TestBackgroundTask =
            rt::operator_new(size_of::<StrictMock_TestBackgroundTask>()) as *mut StrictMock_TestBackgroundTask;
        let mut t_2: *mut Semaphore = { sem };
        let mut t_3: *mut bool = &raw mut task_executed;
        StrictMock_TestBackgroundTask::ctor_Semaphore_ptr_bool_ptr(task, &raw mut t_2, &raw mut t_3);
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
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
            __Cr_unique_ptr_Task_abff1::new_default_delete_Task_0_Task_ptr(task as *mut Task),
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
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        253,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sem.WaitFor(base::TimeDelta::FromSeconds(1))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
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
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            __size_: 61,
                        },
                        254,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"task_executed".as_ptr(),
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
    }
}

pub static CustomDefaultPlatformTest_RunBackgroundTask_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CustomDefaultPlatformTest_RunBackgroundTask_Test_test_info_() {
    *CustomDefaultPlatformTest_RunBackgroundTask_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_62f3);
        string::ctor_0(t_1.p(), c"CustomDefaultPlatformTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunBackgroundTask".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    243,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                243,
            ),
            unique_ptr_62f3::release({
                *t_4.p() = make_unique_aedb();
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
        let mut foreground_taskrunner = shared_ptr_TaskRunner::new();
        let _foreground_taskrunner = rt::guard(&raw mut foreground_taskrunner);
        {
            rt::large!(platform, DefaultPlatformWithMockTime);
            DefaultPlatformWithMockTime::ctor(platform, 1);
            let _platform = rt::guard(platform);
            let mut dummy: i32 = 0;
            let isolate = &raw mut dummy as *mut Isolate;
            shared_ptr_TaskRunner::op_assign(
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
        let task1: *mut testing_StrictMock_MockTask_0e1d6 =
            rt::operator_new(size_of::<testing_StrictMock_MockTask_0e1d6>()) as *mut testing_StrictMock_MockTask_0e1d6;
        testing_StrictMock_MockTask_0e1d6::ctor(task1);
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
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
            __Cr_unique_ptr_Task_abff1::new_default_delete_Task_0_Task_ptr(task1 as *mut Task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d4132.p() }),
        );
        let task2: *mut testing_StrictMock_MockTask_0e1d6 =
            rt::operator_new(size_of::<testing_StrictMock_MockTask_0e1d6>()) as *mut testing_StrictMock_MockTask_0e1d6;
        testing_StrictMock_MockTask_0e1d6::ctor(task2);
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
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
            __Cr_unique_ptr_Task_abff1::new_default_delete_Task_0_Task_ptr(task2 as *mut Task),
            1e01,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_eac52.p() }),
        );
        let task3: *mut StrictMock_MockIdleTask =
            rt::operator_new(size_of::<StrictMock_MockIdleTask>()) as *mut StrictMock_MockIdleTask;
        StrictMock_MockIdleTask::ctor(task3);
        internal_MockSpec_fn_eaeeb::InternalExpectedAt(
            internal_MockSpec_fn_eaeeb::call(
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
            unique_ptr_IdleTask::new_default_delete_IdleTask_0_IdleTask_ptr(task3 as *mut IdleTask),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_69372.p() }),
        );
    }
}

pub static CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test_test_info_() {
    *CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7127);
        string::ctor_0(t_1.p(), c"CustomDefaultPlatformTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PostForegroundTaskAfterPlatformTermination".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    257,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                257,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/libplatform/default-platform-unittest.cc".as_ptr(),
                257,
            ),
            unique_ptr_7127::release({
                *t_4.p() = make_unique_117f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CustomDefaultPlatformTest_PostForegroundTaskAfterPlatformTermination_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
