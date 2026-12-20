// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/base/incremental-marking-schedule-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_1d9a, unique_ptr_24db, unique_ptr_3a23, unique_ptr_51bb, unique_ptr_84f5,
    unique_ptr_8904, unique_ptr_8b44, unique_ptr_9566,
};
use crate::lib::string::basic_string;
use crate::src::base::platform::time::TimeDelta;
use crate::src::heap::base::incremental_marking_schedule::{
    IncrementalMarkingSchedule, IncrementalMarkingSchedule_StepInfo, IncrementalMarkingSchedule_kEstimatedMarkingTime_,
};
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_IncrementalMarkingScheduleTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, CmpHelperNE_isize_i32, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub const kZeroBytesStep: usize = 0;

pub static kZeroBytesStep_: rt::Const<usize> = rt::Const::new(kZeroBytesStep);

/// Minimum number of bytes that should be marked during an incremental
/// marking step.
pub const kMinimumMarkedBytesPerIncrementalStep: usize = IncrementalMarkingSchedule::kStepSizeWhenNotMakingProgress;

pub static kMinimumMarkedBytesPerIncrementalStep_: rt::Const<usize> =
    rt::Const::new(kMinimumMarkedBytesPerIncrementalStep);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTest {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTest_vtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingScheduleTest),
    pub delete: unsafe fn(*mut IncrementalMarkingScheduleTest),
    pub SetUp: unsafe fn(*mut IncrementalMarkingScheduleTest),
    pub TearDown: unsafe fn(*mut IncrementalMarkingScheduleTest),
    pub TestBody: unsafe fn(*mut IncrementalMarkingScheduleTest),
    pub Setup: unsafe fn(*mut IncrementalMarkingScheduleTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IncrementalMarkingScheduleTest_VTABLE: rt::Const<(rt::VTable<IncrementalMarkingScheduleTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IncrementalMarkingScheduleTest_vtable {
            destroy: IncrementalMarkingScheduleTest::dtor,
            delete: |p0| unsafe {
                IncrementalMarkingScheduleTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl IncrementalMarkingScheduleTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const IncrementalMarkingScheduleTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }

    pub const kEstimatedLiveSize: usize = 100 * kMinimumMarkedBytesPerIncrementalStep;
}

pub static IncrementalMarkingScheduleTest_kEstimatedLiveSize_: rt::Const<usize> =
    rt::Const::new(IncrementalMarkingScheduleTest::kEstimatedLiveSize);

pub static kHalfEstimatedMarkingTime: rt::Late<TimeDelta> = rt::Late::zeroed();

pub unsafe fn start_kHalfEstimatedMarkingTime() {
    *kHalfEstimatedMarkingTime.start() = TimeDelta::FromMillisecondsD(
        TimeDelta::InMillisecondsF(IncrementalMarkingSchedule_kEstimatedMarkingTime_.p()) * 0.5,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test {
    pub base: IncrementalMarkingScheduleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test_vtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test),
    pub delete: unsafe fn(*mut IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test),
    pub SetUp: unsafe fn(*mut IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test),
    pub TearDown: unsafe fn(*mut IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test),
    pub TestBody: unsafe fn(*mut IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test),
    pub Setup: unsafe fn(
        *mut IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test_vtable {
        destroy: IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test::dtor,
        delete: |p0| unsafe {
            IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IncrementalMarkingScheduleTest::ctor(this as *mut IncrementalMarkingScheduleTest);
        (*this).base.base.vptr =
            &raw const IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = IncrementalMarkingSchedule::CreateWithMarkedBytesPerStepForTesting(
            kMinimumMarkedBytesPerIncrementalStep,
            false,
        );
        let _schedule = rt::guard(&raw mut schedule);
        IncrementalMarkingSchedule::NotifyIncrementalMarkingStart(schedule.op_arrow());
        IncrementalMarkingSchedule::SetElapsedTimeForTesting(schedule.op_arrow(), TimeDelta::FromMilliseconds(0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kMinimumMarkedBytesPerIncrementalStep".as_ptr(),
                c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)".as_ptr(),
                kMinimumMarkedBytesPerIncrementalStep_.p(),
                &IncrementalMarkingSchedule::GetNextIncrementalStepDuration(
                    schedule.op_arrow(),
                    IncrementalMarkingScheduleTest::kEstimatedLiveSize,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test_test_info_() {
    *IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_51bb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IncrementalMarkingScheduleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FirstStepReturnsDefaultDuration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    34,
                );
                t_2.live()
            },
            GetTypeId_IncrementalMarkingScheduleTest(),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                34,
            ),
            unique_ptr_51bb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test>,
                >(TestFactoryImpl::<
                    IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test,
                >::internal_new_d74e5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingScheduleTest_FirstStepReturnsDefaultDuration_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        IncrementalMarkingScheduleTest::dtor(this as *mut IncrementalMarkingScheduleTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTest_EmptyStepDuration_Test {
    pub base: IncrementalMarkingScheduleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTest_EmptyStepDuration_Test_vtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingScheduleTest_EmptyStepDuration_Test),
    pub delete: unsafe fn(*mut IncrementalMarkingScheduleTest_EmptyStepDuration_Test),
    pub SetUp: unsafe fn(*mut IncrementalMarkingScheduleTest_EmptyStepDuration_Test),
    pub TearDown: unsafe fn(*mut IncrementalMarkingScheduleTest_EmptyStepDuration_Test),
    pub TestBody: unsafe fn(*mut IncrementalMarkingScheduleTest_EmptyStepDuration_Test),
    pub Setup: unsafe fn(
        *mut IncrementalMarkingScheduleTest_EmptyStepDuration_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IncrementalMarkingScheduleTest_EmptyStepDuration_Test_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingScheduleTest_EmptyStepDuration_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingScheduleTest_EmptyStepDuration_Test_vtable {
        destroy: IncrementalMarkingScheduleTest_EmptyStepDuration_Test::dtor,
        delete: |p0| unsafe {
            IncrementalMarkingScheduleTest_EmptyStepDuration_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IncrementalMarkingScheduleTest_EmptyStepDuration_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IncrementalMarkingScheduleTest_EmptyStepDuration_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IncrementalMarkingScheduleTest::ctor(this as *mut IncrementalMarkingScheduleTest);
        (*this).base.base.vptr =
            &raw const IncrementalMarkingScheduleTest_EmptyStepDuration_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = IncrementalMarkingSchedule::Create(false);
        let _schedule = rt::guard(&raw mut schedule);
        IncrementalMarkingSchedule::NotifyIncrementalMarkingStart(schedule.op_arrow());
        IncrementalMarkingSchedule::SetElapsedTimeForTesting(schedule.op_arrow(), TimeDelta::FromMilliseconds(0));
        // Make some progress on the marker to avoid returning step size for no
        // progress.
        IncrementalMarkingSchedule::AddMutatorThreadMarkedBytes(
            schedule.op_arrow(),
            IncrementalMarkingSchedule::kStepSizeWhenNotMakingProgress,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kZeroBytesStep".as_ptr(),
                c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)".as_ptr(),
                kZeroBytesStep_.p(),
                &IncrementalMarkingSchedule::GetNextIncrementalStepDuration(
                    schedule.op_arrow(),
                    IncrementalMarkingScheduleTest::kEstimatedLiveSize,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static IncrementalMarkingScheduleTest_EmptyStepDuration_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_IncrementalMarkingScheduleTest_EmptyStepDuration_Test_test_info_() {
    *IncrementalMarkingScheduleTest_EmptyStepDuration_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8904);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IncrementalMarkingScheduleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptyStepDuration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    44,
                );
                t_2.live()
            },
            GetTypeId_IncrementalMarkingScheduleTest(),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                44,
            ),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                44,
            ),
            unique_ptr_8904::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IncrementalMarkingScheduleTest_EmptyStepDuration_Test>>(
                    TestFactoryImpl::<IncrementalMarkingScheduleTest_EmptyStepDuration_Test>::internal_new_dc0bd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingScheduleTest_EmptyStepDuration_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        IncrementalMarkingScheduleTest::dtor(this as *mut IncrementalMarkingScheduleTest);
    }
}

/// If marking is not behind schedule and very small time passed between steps
/// the oracle should return the minimum step duration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test {
    pub base: IncrementalMarkingScheduleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test_vtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test),
    pub delete: unsafe fn(*mut IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test),
    pub SetUp: unsafe fn(*mut IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test),
    pub TearDown: unsafe fn(*mut IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test),
    pub TestBody: unsafe fn(*mut IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test),
    pub Setup: unsafe fn(
        *mut IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test_vtable {
        destroy: IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test::dtor,
        delete: |p0| unsafe {
            IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IncrementalMarkingScheduleTest::ctor(this as *mut IncrementalMarkingScheduleTest);
        (*this).base.base.vptr =
            &raw const IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // If marking is not behind schedule and very small time passed between steps
        // the oracle should return the minimum step duration.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = IncrementalMarkingSchedule::CreateWithMarkedBytesPerStepForTesting(
            kMinimumMarkedBytesPerIncrementalStep,
            false,
        );
        let _schedule = rt::guard(&raw mut schedule);
        IncrementalMarkingSchedule::NotifyIncrementalMarkingStart(schedule.op_arrow());
        // Add incrementally marked bytes to tell oracle this is not the first step.
        IncrementalMarkingSchedule::AddMutatorThreadMarkedBytes(
            schedule.op_arrow(),
            kMinimumMarkedBytesPerIncrementalStep,
        );
        IncrementalMarkingSchedule::SetElapsedTimeForTesting(schedule.op_arrow(), TimeDelta::FromMilliseconds(0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kMinimumMarkedBytesPerIncrementalStep".as_ptr(),
                c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)".as_ptr(),
                kMinimumMarkedBytesPerIncrementalStep_.p(),
                &IncrementalMarkingSchedule::GetNextIncrementalStepDuration(
                    schedule.op_arrow(),
                    IncrementalMarkingScheduleTest::kEstimatedLiveSize,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test_test_info_() {
    *IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9566);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IncrementalMarkingScheduleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoTimePassedReturnsMinimumDuration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    58,
                );
                t_2.live()
            },
            GetTypeId_IncrementalMarkingScheduleTest(),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                58,
            ),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                58,
            ),
            unique_ptr_9566::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test>,
                >(TestFactoryImpl::<
                    IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test,
                >::internal_new_71a1d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingScheduleTest_NoTimePassedReturnsMinimumDuration_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        IncrementalMarkingScheduleTest::dtor(this as *mut IncrementalMarkingScheduleTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test {
    pub base: IncrementalMarkingScheduleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test_vtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test),
    pub delete: unsafe fn(*mut IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test),
    pub SetUp: unsafe fn(*mut IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test),
    pub TearDown: unsafe fn(*mut IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test),
    pub TestBody: unsafe fn(*mut IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test),
    pub Setup: unsafe fn(
        *mut IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test_vtable {
        destroy: IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test::dtor,
        delete: |p0| unsafe {
            IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IncrementalMarkingScheduleTest::ctor(this as *mut IncrementalMarkingScheduleTest);
        (*this).base.base.vptr =
            &raw const IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = IncrementalMarkingSchedule::CreateWithMarkedBytesPerStepForTesting(
            kMinimumMarkedBytesPerIncrementalStep,
            false,
        );
        let _schedule = rt::guard(&raw mut schedule);
        IncrementalMarkingSchedule::NotifyIncrementalMarkingStart(schedule.op_arrow());
        // Add incrementally marked bytes to tell oracle this is not the first step.
        // Add at least `kStepSizeWhenNotMakingProgress` bytes or otherwise we'd get
        // the step size for not making progress.
        IncrementalMarkingSchedule::AddMutatorThreadMarkedBytes(
            schedule.op_arrow(),
            IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test_TestBody_kMarkedBytes,
        );
        IncrementalMarkingSchedule::SetElapsedTimeForTesting(
            schedule.op_arrow(),
            IncrementalMarkingSchedule::kEstimatedMarkingTime,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kEstimatedLiveSize - kMarkedBytes".as_ptr(),
                c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)".as_ptr(),
                &(IncrementalMarkingScheduleTest::kEstimatedLiveSize
                    - IncrementalMarkingSchedule::kStepSizeWhenNotMakingProgress),
                &IncrementalMarkingSchedule::GetNextIncrementalStepDuration(
                    schedule.op_arrow(),
                    IncrementalMarkingScheduleTest::kEstimatedLiveSize,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test_test_info_() {
    *IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a23);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IncrementalMarkingScheduleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OracleDoesntExccedMaximumStepDuration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    70,
                );
                t_2.live()
            },
            GetTypeId_IncrementalMarkingScheduleTest(),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                70,
            ),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                70,
            ),
            unique_ptr_3a23::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test>,
                >(TestFactoryImpl::<
                    IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test,
                >::internal_new_2c2e1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        IncrementalMarkingScheduleTest::dtor(this as *mut IncrementalMarkingScheduleTest);
    }
}

/// Add incrementally marked bytes to tell oracle this is not the first step.
/// Add at least `kStepSizeWhenNotMakingProgress` bytes or otherwise we'd get
/// the step size for not making progress.
pub const IncrementalMarkingScheduleTest_OracleDoesntExccedMaximumStepDuration_Test_TestBody_kMarkedBytes: usize =
    IncrementalMarkingSchedule::kStepSizeWhenNotMakingProgress;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test {
    pub base: IncrementalMarkingScheduleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test_vtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test),
    pub delete: unsafe fn(*mut IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test),
    pub SetUp: unsafe fn(*mut IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test),
    pub TearDown: unsafe fn(*mut IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test),
    pub TestBody: unsafe fn(*mut IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test),
    pub Setup: unsafe fn(
        *mut IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test_vtable {
        destroy: IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test::dtor,
        delete: |p0| unsafe {
            IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IncrementalMarkingScheduleTest::ctor(this as *mut IncrementalMarkingScheduleTest);
        (*this).base.base.vptr =
            &raw const IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = IncrementalMarkingSchedule::CreateWithMarkedBytesPerStepForTesting(
            kMinimumMarkedBytesPerIncrementalStep,
            false,
        );
        let _schedule = rt::guard(&raw mut schedule);
        IncrementalMarkingSchedule::NotifyIncrementalMarkingStart(schedule.op_arrow());
        // Add incrementally marked bytes to tell oracle this is not the first step.
        IncrementalMarkingSchedule::AddMutatorThreadMarkedBytes(
            schedule.op_arrow(),
            kMinimumMarkedBytesPerIncrementalStep,
        );
        IncrementalMarkingSchedule::AddConcurrentlyMarkedBytes(
            schedule.op_arrow(),
            rt::f64_to_usize(0.6 * IncrementalMarkingScheduleTest::kEstimatedLiveSize as f64),
        );
        IncrementalMarkingSchedule::SetElapsedTimeForTesting(schedule.op_arrow(), *kHalfEstimatedMarkingTime.p());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kMinimumMarkedBytesPerIncrementalStep".as_ptr(),
                c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)".as_ptr(),
                kMinimumMarkedBytesPerIncrementalStep_.p(),
                &IncrementalMarkingSchedule::GetNextIncrementalStepDuration(
                    schedule.op_arrow(),
                    IncrementalMarkingScheduleTest::kEstimatedLiveSize,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test_test_info_() {
    *IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1d9a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IncrementalMarkingScheduleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AheadOfScheduleReturnsMinimumDuration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    87,
                );
                t_2.live()
            },
            GetTypeId_IncrementalMarkingScheduleTest(),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                87,
            ),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                87,
            ),
            unique_ptr_1d9a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test>,
                >(TestFactoryImpl::<
                    IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test,
                >::internal_new_a36aa());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDuration_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        IncrementalMarkingScheduleTest::dtor(this as *mut IncrementalMarkingScheduleTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test {
    pub base: IncrementalMarkingScheduleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test_vtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test),
    pub delete: unsafe fn(*mut IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test),
    pub SetUp: unsafe fn(*mut IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test),
    pub TearDown: unsafe fn(*mut IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test),
    pub TestBody: unsafe fn(*mut IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test),
    pub Setup: unsafe fn(
        *mut IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test_vtable {
        destroy: IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test::dtor,
        delete: |p0| unsafe {
            IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IncrementalMarkingScheduleTest::ctor(this as *mut IncrementalMarkingScheduleTest);
        (*this).base.base.vptr =
            &raw const IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = IncrementalMarkingSchedule::Create(false);
        let _schedule = rt::guard(&raw mut schedule);
        IncrementalMarkingSchedule::NotifyIncrementalMarkingStart(schedule.op_arrow());
        // Add incrementally marked bytes to tell oracle this is not the first step.
        IncrementalMarkingSchedule::AddMutatorThreadMarkedBytes(
            schedule.op_arrow(),
            kMinimumMarkedBytesPerIncrementalStep,
        );
        IncrementalMarkingSchedule::AddConcurrentlyMarkedBytes(
            schedule.op_arrow(),
            rt::f64_to_usize(0.6 * IncrementalMarkingScheduleTest::kEstimatedLiveSize as f64),
        );
        IncrementalMarkingSchedule::SetElapsedTimeForTesting(schedule.op_arrow(), *kHalfEstimatedMarkingTime.p());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kZeroBytesStep".as_ptr(),
                c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)".as_ptr(),
                kZeroBytesStep_.p(),
                &IncrementalMarkingSchedule::GetNextIncrementalStepDuration(
                    schedule.op_arrow(),
                    IncrementalMarkingScheduleTest::kEstimatedLiveSize,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test_test_info_() {
    *IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8b44);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IncrementalMarkingScheduleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AheadOfScheduleReturnsMinimumDurationZeroStep".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            GetTypeId_IncrementalMarkingScheduleTest(),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                101,
            ),
            unique_ptr_8b44::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test>,
                >(TestFactoryImpl::<
                    IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test,
                >::internal_new_04fc2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingScheduleTest_AheadOfScheduleReturnsMinimumDurationZeroStep_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        IncrementalMarkingScheduleTest::dtor(this as *mut IncrementalMarkingScheduleTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test {
    pub base: IncrementalMarkingScheduleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test_vtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test),
    pub delete: unsafe fn(*mut IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test),
    pub SetUp: unsafe fn(*mut IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test),
    pub TearDown: unsafe fn(*mut IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test),
    pub TestBody: unsafe fn(*mut IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test),
    pub Setup: unsafe fn(
        *mut IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test_vtable {
        destroy: IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test::dtor,
        delete: |p0| unsafe {
            IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IncrementalMarkingScheduleTest::ctor(this as *mut IncrementalMarkingScheduleTest);
        (*this).base.base.vptr =
            &raw const IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = IncrementalMarkingSchedule::CreateWithMarkedBytesPerStepForTesting(
            kMinimumMarkedBytesPerIncrementalStep,
            false,
        );
        let _schedule = rt::guard(&raw mut schedule);
        IncrementalMarkingSchedule::NotifyIncrementalMarkingStart(schedule.op_arrow());
        IncrementalMarkingSchedule::AddMutatorThreadMarkedBytes(
            schedule.op_arrow(),
            rt::f64_to_usize(0.1 * IncrementalMarkingScheduleTest::kEstimatedLiveSize as f64),
        );
        IncrementalMarkingSchedule::AddConcurrentlyMarkedBytes(
            schedule.op_arrow(),
            rt::f64_to_usize(0.25 * IncrementalMarkingScheduleTest::kEstimatedLiveSize as f64),
        );
        IncrementalMarkingSchedule::SetElapsedTimeForTesting(schedule.op_arrow(), *kHalfEstimatedMarkingTime.p());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_usize(
                &raw mut gtest_ar,
                c"0.15 * kEstimatedLiveSize".as_ptr(),
                c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)".as_ptr(),
                &(0.15 * IncrementalMarkingScheduleTest::kEstimatedLiveSize as f64),
                &IncrementalMarkingSchedule::GetNextIncrementalStepDuration(
                    schedule.op_arrow(),
                    IncrementalMarkingScheduleTest::kEstimatedLiveSize,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        IncrementalMarkingSchedule::AddConcurrentlyMarkedBytes(
            schedule.op_arrow(),
            rt::f64_to_usize(0.05 * IncrementalMarkingScheduleTest::kEstimatedLiveSize as f64),
        );
        IncrementalMarkingSchedule::SetElapsedTimeForTesting(schedule.op_arrow(), *kHalfEstimatedMarkingTime.p());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_usize(
                &raw mut gtest_ar,
                c"0.1 * kEstimatedLiveSize".as_ptr(),
                c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)".as_ptr(),
                &(0.1 * IncrementalMarkingScheduleTest::kEstimatedLiveSize as f64),
                &IncrementalMarkingSchedule::GetNextIncrementalStepDuration(
                    schedule.op_arrow(),
                    IncrementalMarkingScheduleTest::kEstimatedLiveSize,
                ),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        IncrementalMarkingSchedule::AddConcurrentlyMarkedBytes(
            schedule.op_arrow(),
            rt::f64_to_usize(0.05 * IncrementalMarkingScheduleTest::kEstimatedLiveSize as f64),
        );
        IncrementalMarkingSchedule::SetElapsedTimeForTesting(schedule.op_arrow(), *kHalfEstimatedMarkingTime.p());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_usize(
                &raw mut gtest_ar,
                c"0.05 * kEstimatedLiveSize".as_ptr(),
                c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)".as_ptr(),
                &(0.05 * IncrementalMarkingScheduleTest::kEstimatedLiveSize as f64),
                &IncrementalMarkingSchedule::GetNextIncrementalStepDuration(
                    schedule.op_arrow(),
                    IncrementalMarkingScheduleTest::kEstimatedLiveSize,
                ),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test_test_info_() {
    *IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_84f5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IncrementalMarkingScheduleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BehindScheduleReturnsDelta".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    112,
                );
                t_2.live()
            },
            GetTypeId_IncrementalMarkingScheduleTest(),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                112,
            ),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                112,
            ),
            unique_ptr_84f5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test>,
                >(TestFactoryImpl::<
                    IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test,
                >::internal_new_d963f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingScheduleTest_BehindScheduleReturnsDelta_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        IncrementalMarkingScheduleTest::dtor(this as *mut IncrementalMarkingScheduleTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test {
    pub base: IncrementalMarkingScheduleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test_vtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test),
    pub delete: unsafe fn(*mut IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test),
    pub SetUp: unsafe fn(*mut IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test),
    pub TearDown: unsafe fn(*mut IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test),
    pub TestBody: unsafe fn(*mut IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test),
    pub Setup: unsafe fn(
        *mut IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test_vtable {
        destroy: IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test::dtor,
        delete: |p0| unsafe {
            IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IncrementalMarkingScheduleTest::ctor(this as *mut IncrementalMarkingScheduleTest);
        (*this).base.base.vptr =
            &raw const IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut schedule = IncrementalMarkingSchedule::CreateWithMarkedBytesPerStepForTesting(
            kMinimumMarkedBytesPerIncrementalStep,
            false,
        );
        let _schedule = rt::guard(&raw mut schedule);
        IncrementalMarkingSchedule::NotifyIncrementalMarkingStart(schedule.op_arrow());
        IncrementalMarkingSchedule::AddMutatorThreadMarkedBytes(
            schedule.op_arrow(),
            rt::f64_to_usize(0.3 * IncrementalMarkingScheduleTest::kEstimatedLiveSize as f64),
        );
        IncrementalMarkingSchedule::AddConcurrentlyMarkedBytes(
            schedule.op_arrow(),
            rt::f64_to_usize(0.4 * IncrementalMarkingScheduleTest::kEstimatedLiveSize as f64),
        );
        IncrementalMarkingSchedule::SetElapsedTimeForTesting(schedule.op_arrow(), *kHalfEstimatedMarkingTime.p());
        IncrementalMarkingSchedule::GetNextIncrementalStepDuration(
            schedule.op_arrow(),
            IncrementalMarkingScheduleTest::kEstimatedLiveSize,
        );
        let step_info = IncrementalMarkingSchedule::GetCurrentStepInfo(schedule.op_arrow());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"step_info.elapsed_time".as_ptr(),
                c"kHalfEstimatedMarkingTime".as_ptr(),
                &raw const step_info.elapsed_time,
                kHalfEstimatedMarkingTime.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_f64(
                &raw mut gtest_ar,
                c"step_info.mutator_marked_bytes".as_ptr(),
                c"0.3 * kEstimatedLiveSize".as_ptr(),
                &raw const step_info.mutator_marked_bytes,
                &(0.3 * IncrementalMarkingScheduleTest::kEstimatedLiveSize as f64),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        143,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_f64(
                &raw mut gtest_ar,
                c"step_info.concurrent_marked_bytes".as_ptr(),
                c"0.4 * kEstimatedLiveSize".as_ptr(),
                &raw const step_info.concurrent_marked_bytes,
                &(0.4 * IncrementalMarkingScheduleTest::kEstimatedLiveSize as f64),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_f64(
                &raw mut gtest_ar,
                c"step_info.marked_bytes()".as_ptr(),
                c"0.7 * kEstimatedLiveSize".as_ptr(),
                &IncrementalMarkingSchedule_StepInfo::marked_bytes(&raw const step_info),
                &(0.7 * IncrementalMarkingScheduleTest::kEstimatedLiveSize as f64),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"step_info.estimated_live_bytes".as_ptr(),
                c"kEstimatedLiveSize".as_ptr(),
                &raw const step_info.estimated_live_bytes,
                IncrementalMarkingScheduleTest_kEstimatedLiveSize_.p(),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_isize_i32(
                &raw mut gtest_ar,
                c"step_info.scheduled_delta_bytes()".as_ptr(),
                c"0".as_ptr(),
                &IncrementalMarkingSchedule_StepInfo::scheduled_delta_bytes(&raw const step_info),
                &0,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test_test_info_() {
    *IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_24db);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IncrementalMarkingScheduleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetCurrentStepInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    132,
                );
                t_2.live()
            },
            GetTypeId_IncrementalMarkingScheduleTest(),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                132,
            ),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                132,
            ),
            unique_ptr_24db::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test>>(
                    TestFactoryImpl::<IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test>::internal_new_47576(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingScheduleTest_GetCurrentStepInfo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        IncrementalMarkingScheduleTest::dtor(this as *mut IncrementalMarkingScheduleTest);
    }
}
