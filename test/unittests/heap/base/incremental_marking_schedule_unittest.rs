// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/base/incremental-marking-schedule-unittest.cc

use crate::lib::memory::{
    UniquePtrIncrementalMarkingSchedule,
    UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest,
    UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest,
    UniquePtrIncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest,
    UniquePtrIncrementalMarkingScheduleTestEmptyStepDurationTest,
    UniquePtrIncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest,
    UniquePtrIncrementalMarkingScheduleTestGetCurrentStepInfoTest,
    UniquePtrIncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest,
    UniquePtrIncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::platform::time::TimeDelta;
use crate::src::heap::base::incremental_marking_schedule::{
    ESTIMATED_MARKING_TIME_STATIC, IncrementalMarkingSchedule, StepInfo,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_isize,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
    get_type_id_incremental_marking_schedule_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub const ZERO_BYTES_STEP: usize = 0;

pub static ZERO_BYTES_STEP_STATIC: rt::Const<usize> = rt::Const::new(ZERO_BYTES_STEP);

/// Minimum number of bytes that should be marked during an incremental
/// marking step.
pub const MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP: usize =
    IncrementalMarkingSchedule::STEP_SIZE_WHEN_NOT_MAKING_PROGRESS;

pub static MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP_STATIC: rt::Const<usize> =
    rt::Const::new(MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTest {
    pub base: Test,
}

impl IncrementalMarkingScheduleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const INCREMENTAL_MARKING_SCHEDULE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }

    pub const ESTIMATED_LIVE_SIZE: usize = 100 * MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP;
}

pub static ESTIMATED_LIVE_SIZE_STATIC: rt::Const<usize> =
    rt::Const::new(IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTestVtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingScheduleTest),
    pub delete: unsafe fn(*mut IncrementalMarkingScheduleTest),
    pub set_up: unsafe fn(*mut IncrementalMarkingScheduleTest),
    pub tear_down: unsafe fn(*mut IncrementalMarkingScheduleTest),
    pub test_body: unsafe fn(*mut IncrementalMarkingScheduleTest),
    pub setup: unsafe fn(*mut IncrementalMarkingScheduleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_VTABLE: rt::Const<(rt::VTable<IncrementalMarkingScheduleTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IncrementalMarkingScheduleTestVtable {
            destroy: IncrementalMarkingScheduleTest::destroy,
            delete: |p0| unsafe {
                IncrementalMarkingScheduleTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub static HALF_ESTIMATED_MARKING_TIME: rt::Late<TimeDelta> = rt::Late::zeroed();

pub unsafe fn start_half_estimated_marking_time() {
    *HALF_ESTIMATED_MARKING_TIME.start() =
        TimeDelta::from_milliseconds_d(TimeDelta::in_milliseconds_f(ESTIMATED_MARKING_TIME_STATIC.p()) * 0.5);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest {
    pub base: IncrementalMarkingScheduleTest,
}

impl IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrIncrementalMarkingSchedule,
            schedule = IncrementalMarkingSchedule::create_with_marked_bytes_per_step_for_testing(
                MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP,
                false
            )
        );
        IncrementalMarkingSchedule::notify_incremental_marking_start(schedule.arrow());
        IncrementalMarkingSchedule::set_elapsed_time_for_testing(schedule.arrow(), TimeDelta::from_milliseconds(0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kMinimumMarkedBytesPerIncrementalStep".as_ptr(),
                c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)".as_ptr(),
                MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP_STATIC.p(),
                &IncrementalMarkingSchedule::get_next_incremental_step_duration(
                    schedule.arrow(),
                    IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"IncrementalMarkingScheduleTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"FirstStepReturnsDefaultDuration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_incremental_marking_schedule_test(),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                34,
            ),
            UniquePtrIncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest>>(TestFactoryImplVtable::<IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest>::new_incremental_marking_schedule_test_first_step_returns_default_duration_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IncrementalMarkingScheduleTest::construct(this as *mut IncrementalMarkingScheduleTest);
        (*this).base.base.vptr =
            &raw const INCREMENTAL_MARKING_SCHEDULE_TEST_FIRST_STEP_RETURNS_DEFAULT_DURATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IncrementalMarkingScheduleTest::destroy(this as *mut IncrementalMarkingScheduleTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTestVtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest),
    pub delete: unsafe fn(*mut IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest),
    pub set_up: unsafe fn(*mut IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest),
    pub tear_down: unsafe fn(*mut IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest),
    pub test_body: unsafe fn(*mut IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest),
    pub setup: unsafe fn(
        *mut IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_FIRST_STEP_RETURNS_DEFAULT_DURATION_TEST_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTestVtable {
        destroy: IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest::destroy,
        delete: |p0| unsafe {
            IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTestEmptyStepDurationTest {
    pub base: IncrementalMarkingScheduleTest,
}

impl IncrementalMarkingScheduleTestEmptyStepDurationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrIncrementalMarkingSchedule, schedule = IncrementalMarkingSchedule::create(false));
        IncrementalMarkingSchedule::notify_incremental_marking_start(schedule.arrow());
        IncrementalMarkingSchedule::set_elapsed_time_for_testing(schedule.arrow(), TimeDelta::from_milliseconds(0));
        // Make some progress on the marker to avoid returning step size for no
        // progress.
        IncrementalMarkingSchedule::add_mutator_thread_marked_bytes(
            schedule.arrow(),
            IncrementalMarkingSchedule::STEP_SIZE_WHEN_NOT_MAKING_PROGRESS,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kZeroBytesStep".as_ptr(),
                c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)".as_ptr(),
                ZERO_BYTES_STEP_STATIC.p(),
                &IncrementalMarkingSchedule::get_next_incremental_step_duration(
                    schedule.arrow(),
                    IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_EMPTY_STEP_DURATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_incremental_marking_schedule_test_empty_step_duration_test_test_info() {
    *INCREMENTAL_MARKING_SCHEDULE_TEST_EMPTY_STEP_DURATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIncrementalMarkingScheduleTestEmptyStepDurationTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"IncrementalMarkingScheduleTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"EmptyStepDuration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_incremental_marking_schedule_test(),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                44,
            ),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                44,
            ),
            UniquePtrIncrementalMarkingScheduleTestEmptyStepDurationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IncrementalMarkingScheduleTestEmptyStepDurationTest>>(TestFactoryImplVtable::<IncrementalMarkingScheduleTestEmptyStepDurationTest>::new_incremental_marking_schedule_test_empty_step_duration_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingScheduleTestEmptyStepDurationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IncrementalMarkingScheduleTest::construct(this as *mut IncrementalMarkingScheduleTest);
        (*this).base.base.vptr =
            &raw const INCREMENTAL_MARKING_SCHEDULE_TEST_EMPTY_STEP_DURATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IncrementalMarkingScheduleTest::destroy(this as *mut IncrementalMarkingScheduleTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTestEmptyStepDurationTestVtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingScheduleTestEmptyStepDurationTest),
    pub delete: unsafe fn(*mut IncrementalMarkingScheduleTestEmptyStepDurationTest),
    pub set_up: unsafe fn(*mut IncrementalMarkingScheduleTestEmptyStepDurationTest),
    pub tear_down: unsafe fn(*mut IncrementalMarkingScheduleTestEmptyStepDurationTest),
    pub test_body: unsafe fn(*mut IncrementalMarkingScheduleTestEmptyStepDurationTest),
    pub setup:
        unsafe fn(*mut IncrementalMarkingScheduleTestEmptyStepDurationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_EMPTY_STEP_DURATION_TEST_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingScheduleTestEmptyStepDurationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingScheduleTestEmptyStepDurationTestVtable {
        destroy: IncrementalMarkingScheduleTestEmptyStepDurationTest::destroy,
        delete: |p0| unsafe {
            IncrementalMarkingScheduleTestEmptyStepDurationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IncrementalMarkingScheduleTestEmptyStepDurationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// If marking is not behind schedule and very small time passed between steps
/// the oracle should return the minimum step duration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest {
    pub base: IncrementalMarkingScheduleTest,
}

impl IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrIncrementalMarkingSchedule,
            schedule = IncrementalMarkingSchedule::create_with_marked_bytes_per_step_for_testing(
                MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP,
                false
            )
        );
        IncrementalMarkingSchedule::notify_incremental_marking_start(schedule.arrow());
        // Add incrementally marked bytes to tell oracle this is not the first step.
        IncrementalMarkingSchedule::add_mutator_thread_marked_bytes(
            schedule.arrow(),
            MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP,
        );
        IncrementalMarkingSchedule::set_elapsed_time_for_testing(schedule.arrow(), TimeDelta::from_milliseconds(0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kMinimumMarkedBytesPerIncrementalStep".as_ptr(),
                c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)".as_ptr(),
                MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP_STATIC.p(),
                &IncrementalMarkingSchedule::get_next_incremental_step_duration(
                    schedule.arrow(),
                    IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_NO_TIME_PASSED_RETURNS_MINIMUM_DURATION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_incremental_marking_schedule_test_no_time_passed_returns_minimum_duration_test_test_info() {
    *INCREMENTAL_MARKING_SCHEDULE_TEST_NO_TIME_PASSED_RETURNS_MINIMUM_DURATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"IncrementalMarkingScheduleTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"NoTimePassedReturnsMinimumDuration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_incremental_marking_schedule_test(),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                58,
            ),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                58,
            ),
            UniquePtrIncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest>>(TestFactoryImplVtable::<IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest>::new_incremental_marking_schedule_test_no_time_passed_returns_minimum_duration_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IncrementalMarkingScheduleTest::construct(this as *mut IncrementalMarkingScheduleTest);
        (*this).base.base.vptr =
            &raw const INCREMENTAL_MARKING_SCHEDULE_TEST_NO_TIME_PASSED_RETURNS_MINIMUM_DURATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // If marking is not behind schedule and very small time passed between steps
        // the oracle should return the minimum step duration.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IncrementalMarkingScheduleTest::destroy(this as *mut IncrementalMarkingScheduleTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTestVtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest),
    pub delete: unsafe fn(*mut IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest),
    pub set_up: unsafe fn(*mut IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest),
    pub tear_down: unsafe fn(*mut IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest),
    pub test_body: unsafe fn(*mut IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest),
    pub setup: unsafe fn(
        *mut IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_NO_TIME_PASSED_RETURNS_MINIMUM_DURATION_TEST_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTestVtable {
        destroy: IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest::destroy,
        delete: |p0| unsafe {
            IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest {
    pub base: IncrementalMarkingScheduleTest,
}

impl IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrIncrementalMarkingSchedule,
            schedule = IncrementalMarkingSchedule::create_with_marked_bytes_per_step_for_testing(
                MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP,
                false
            )
        );
        IncrementalMarkingSchedule::notify_incremental_marking_start(schedule.arrow());
        // Add incrementally marked bytes to tell oracle this is not the first step.
        // Add at least `STEP_SIZE_WHEN_NOT_MAKING_PROGRESS` bytes or otherwise we'd get
        // the step size for not making progress.
        IncrementalMarkingSchedule::add_mutator_thread_marked_bytes(schedule.arrow(), MARKED_BYTES);
        IncrementalMarkingSchedule::set_elapsed_time_for_testing(
            schedule.arrow(),
            IncrementalMarkingSchedule::ESTIMATED_MARKING_TIME,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kEstimatedLiveSize - kMarkedBytes".as_ptr(),
                c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)".as_ptr(),
                &(IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE
                    - IncrementalMarkingSchedule::STEP_SIZE_WHEN_NOT_MAKING_PROGRESS),
                &IncrementalMarkingSchedule::get_next_incremental_step_duration(
                    schedule.arrow(),
                    IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_ORACLE_DOESNT_EXCCED_MAXIMUM_STEP_DURATION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_incremental_marking_schedule_test_oracle_doesnt_excced_maximum_step_duration_test_test_info() {
    *INCREMENTAL_MARKING_SCHEDULE_TEST_ORACLE_DOESNT_EXCCED_MAXIMUM_STEP_DURATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"IncrementalMarkingScheduleTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"OracleDoesntExccedMaximumStepDuration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_incremental_marking_schedule_test(),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                70,
            ),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                70,
            ),
            UniquePtrIncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest>>(TestFactoryImplVtable::<IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest>::new_incremental_marking_schedule_test_oracle_doesnt_excced_maximum_step_duration_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Add incrementally marked bytes to tell oracle this is not the first step.
/// Add at least `STEP_SIZE_WHEN_NOT_MAKING_PROGRESS` bytes or otherwise we'd get
/// the step size for not making progress.
pub const MARKED_BYTES: usize = IncrementalMarkingSchedule::STEP_SIZE_WHEN_NOT_MAKING_PROGRESS;

impl IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IncrementalMarkingScheduleTest::construct(this as *mut IncrementalMarkingScheduleTest);
        (*this).base.base.vptr =
            &raw const INCREMENTAL_MARKING_SCHEDULE_TEST_ORACLE_DOESNT_EXCCED_MAXIMUM_STEP_DURATION_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IncrementalMarkingScheduleTest::destroy(this as *mut IncrementalMarkingScheduleTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTestVtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest),
    pub delete: unsafe fn(*mut IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest),
    pub set_up: unsafe fn(*mut IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest),
    pub tear_down: unsafe fn(*mut IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest),
    pub test_body: unsafe fn(*mut IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest),
    pub setup: unsafe fn(
        *mut IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_ORACLE_DOESNT_EXCCED_MAXIMUM_STEP_DURATION_TEST_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTestVtable {
        destroy: IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest::destroy,
        delete: |p0| unsafe {
            IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest {
    pub base: IncrementalMarkingScheduleTest,
}

impl IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrIncrementalMarkingSchedule,
            schedule = IncrementalMarkingSchedule::create_with_marked_bytes_per_step_for_testing(
                MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP,
                false
            )
        );
        IncrementalMarkingSchedule::notify_incremental_marking_start(schedule.arrow());
        // Add incrementally marked bytes to tell oracle this is not the first step.
        IncrementalMarkingSchedule::add_mutator_thread_marked_bytes(
            schedule.arrow(),
            MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP,
        );
        IncrementalMarkingSchedule::add_concurrently_marked_bytes(
            schedule.arrow(),
            rt::f64_to_usize(0.6 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64),
        );
        IncrementalMarkingSchedule::set_elapsed_time_for_testing(schedule.arrow(), *HALF_ESTIMATED_MARKING_TIME.p());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kMinimumMarkedBytesPerIncrementalStep".as_ptr(),
                c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)".as_ptr(),
                MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP_STATIC.p(),
                &IncrementalMarkingSchedule::get_next_incremental_step_duration(
                    schedule.arrow(),
                    IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_AHEAD_OF_SCHEDULE_RETURNS_MINIMUM_DURATION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_test_test_info() {
    *INCREMENTAL_MARKING_SCHEDULE_TEST_AHEAD_OF_SCHEDULE_RETURNS_MINIMUM_DURATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"IncrementalMarkingScheduleTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"AheadOfScheduleReturnsMinimumDuration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_incremental_marking_schedule_test(),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                87,
            ),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                87,
            ),
            UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest>>(TestFactoryImplVtable::<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest>::new_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IncrementalMarkingScheduleTest::construct(this as *mut IncrementalMarkingScheduleTest);
        (*this).base.base.vptr =
            &raw const INCREMENTAL_MARKING_SCHEDULE_TEST_AHEAD_OF_SCHEDULE_RETURNS_MINIMUM_DURATION_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IncrementalMarkingScheduleTest::destroy(this as *mut IncrementalMarkingScheduleTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTestVtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest),
    pub delete: unsafe fn(*mut IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest),
    pub set_up: unsafe fn(*mut IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest),
    pub tear_down: unsafe fn(*mut IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest),
    pub test_body: unsafe fn(*mut IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest),
    pub setup: unsafe fn(
        *mut IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_AHEAD_OF_SCHEDULE_RETURNS_MINIMUM_DURATION_TEST_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTestVtable {
        destroy: IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest::destroy,
        delete: |p0| unsafe {
            IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest {
    pub base: IncrementalMarkingScheduleTest,
}

impl IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrIncrementalMarkingSchedule, schedule = IncrementalMarkingSchedule::create(false));
        IncrementalMarkingSchedule::notify_incremental_marking_start(schedule.arrow());
        // Add incrementally marked bytes to tell oracle this is not the first step.
        IncrementalMarkingSchedule::add_mutator_thread_marked_bytes(
            schedule.arrow(),
            MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP,
        );
        IncrementalMarkingSchedule::add_concurrently_marked_bytes(
            schedule.arrow(),
            rt::f64_to_usize(0.6 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64),
        );
        IncrementalMarkingSchedule::set_elapsed_time_for_testing(schedule.arrow(), *HALF_ESTIMATED_MARKING_TIME.p());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kZeroBytesStep".as_ptr(),
                c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)".as_ptr(),
                ZERO_BYTES_STEP_STATIC.p(),
                &IncrementalMarkingSchedule::get_next_incremental_step_duration(
                    schedule.arrow(),
                    IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_AHEAD_OF_SCHEDULE_RETURNS_MINIMUM_DURATION_ZERO_STEP_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_zero_step_test_test_info()
 {
    *INCREMENTAL_MARKING_SCHEDULE_TEST_AHEAD_OF_SCHEDULE_RETURNS_MINIMUM_DURATION_ZERO_STEP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"IncrementalMarkingScheduleTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"AheadOfScheduleReturnsMinimumDurationZeroStep".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_incremental_marking_schedule_test(),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                101,
            ),
            UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest,
                    >::new_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_zero_step_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IncrementalMarkingScheduleTest::construct(this as *mut IncrementalMarkingScheduleTest);
        (*this).base.base.vptr = &raw const INCREMENTAL_MARKING_SCHEDULE_TEST_AHEAD_OF_SCHEDULE_RETURNS_MINIMUM_DURATION_ZERO_STEP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IncrementalMarkingScheduleTest::destroy(this as *mut IncrementalMarkingScheduleTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTestVtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest),
    pub delete: unsafe fn(*mut IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest),
    pub set_up: unsafe fn(*mut IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest),
    pub tear_down: unsafe fn(*mut IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest),
    pub test_body: unsafe fn(*mut IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest),
    pub setup: unsafe fn(
        *mut IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_AHEAD_OF_SCHEDULE_RETURNS_MINIMUM_DURATION_ZERO_STEP_TEST_VTABLE:
    rt::Const<(rt::VTable<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTestVtable {
            destroy: IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest::destroy,
            delete: |p0| unsafe {
                IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest {
    pub base: IncrementalMarkingScheduleTest,
}

impl IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrIncrementalMarkingSchedule,
            schedule = IncrementalMarkingSchedule::create_with_marked_bytes_per_step_for_testing(
                MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP,
                false
            )
        );
        IncrementalMarkingSchedule::notify_incremental_marking_start(schedule.arrow());
        IncrementalMarkingSchedule::add_mutator_thread_marked_bytes(
            schedule.arrow(),
            rt::f64_to_usize(0.1 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64),
        );
        IncrementalMarkingSchedule::add_concurrently_marked_bytes(
            schedule.arrow(),
            rt::f64_to_usize(0.25 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64),
        );
        IncrementalMarkingSchedule::set_elapsed_time_for_testing(schedule.arrow(), *HALF_ESTIMATED_MARKING_TIME.p());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, usize>(
                &raw mut gtest_ar,
                c"0.15 * kEstimatedLiveSize".as_ptr(),
                c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)".as_ptr(),
                &(0.15 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64),
                &IncrementalMarkingSchedule::get_next_incremental_step_duration(
                    schedule.arrow(),
                    IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        IncrementalMarkingSchedule::add_concurrently_marked_bytes(
            schedule.arrow(),
            rt::f64_to_usize(0.05 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64),
        );
        IncrementalMarkingSchedule::set_elapsed_time_for_testing(schedule.arrow(), *HALF_ESTIMATED_MARKING_TIME.p());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, usize>(
                &raw mut gtest_ar,
                c"0.1 * kEstimatedLiveSize".as_ptr(),
                c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)".as_ptr(),
                &(0.1 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64),
                &IncrementalMarkingSchedule::get_next_incremental_step_duration(
                    schedule.arrow(),
                    IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        IncrementalMarkingSchedule::add_concurrently_marked_bytes(
            schedule.arrow(),
            rt::f64_to_usize(0.05 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64),
        );
        IncrementalMarkingSchedule::set_elapsed_time_for_testing(schedule.arrow(), *HALF_ESTIMATED_MARKING_TIME.p());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, usize>(
                &raw mut gtest_ar,
                c"0.05 * kEstimatedLiveSize".as_ptr(),
                c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)".as_ptr(),
                &(0.05 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64),
                &IncrementalMarkingSchedule::get_next_incremental_step_duration(
                    schedule.arrow(),
                    IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE,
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_BEHIND_SCHEDULE_RETURNS_DELTA_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_incremental_marking_schedule_test_behind_schedule_returns_delta_test_test_info() {
    *INCREMENTAL_MARKING_SCHEDULE_TEST_BEHIND_SCHEDULE_RETURNS_DELTA_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"IncrementalMarkingScheduleTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BehindScheduleReturnsDelta".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_incremental_marking_schedule_test(),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                112,
            ),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                112,
            ),
            UniquePtrIncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest>,
                >(TestFactoryImplVtable::<
                    IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest,
                >::new_incremental_marking_schedule_test_behind_schedule_returns_delta_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IncrementalMarkingScheduleTest::construct(this as *mut IncrementalMarkingScheduleTest);
        (*this).base.base.vptr =
            &raw const INCREMENTAL_MARKING_SCHEDULE_TEST_BEHIND_SCHEDULE_RETURNS_DELTA_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IncrementalMarkingScheduleTest::destroy(this as *mut IncrementalMarkingScheduleTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTestVtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest),
    pub delete: unsafe fn(*mut IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest),
    pub set_up: unsafe fn(*mut IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest),
    pub tear_down: unsafe fn(*mut IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest),
    pub test_body: unsafe fn(*mut IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest),
    pub setup: unsafe fn(
        *mut IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_BEHIND_SCHEDULE_RETURNS_DELTA_TEST_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTestVtable {
        destroy: IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest::destroy,
        delete: |p0| unsafe {
            IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTestGetCurrentStepInfoTest {
    pub base: IncrementalMarkingScheduleTest,
}

impl IncrementalMarkingScheduleTestGetCurrentStepInfoTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrIncrementalMarkingSchedule,
            schedule = IncrementalMarkingSchedule::create_with_marked_bytes_per_step_for_testing(
                MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP,
                false
            )
        );
        IncrementalMarkingSchedule::notify_incremental_marking_start(schedule.arrow());
        IncrementalMarkingSchedule::add_mutator_thread_marked_bytes(
            schedule.arrow(),
            rt::f64_to_usize(0.3 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64),
        );
        IncrementalMarkingSchedule::add_concurrently_marked_bytes(
            schedule.arrow(),
            rt::f64_to_usize(0.4 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64),
        );
        IncrementalMarkingSchedule::set_elapsed_time_for_testing(schedule.arrow(), *HALF_ESTIMATED_MARKING_TIME.p());
        IncrementalMarkingSchedule::get_next_incremental_step_duration(
            schedule.arrow(),
            IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE,
        );
        let step_info = IncrementalMarkingSchedule::get_current_step_info(schedule.arrow());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"step_info.elapsed_time".as_ptr(),
                c"kHalfEstimatedMarkingTime".as_ptr(),
                &raw const step_info.elapsed_time,
                HALF_ESTIMATED_MARKING_TIME.p(),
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
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, f64>(
                &raw mut gtest_ar,
                c"step_info.mutator_marked_bytes".as_ptr(),
                c"0.3 * kEstimatedLiveSize".as_ptr(),
                &raw const step_info.mutator_marked_bytes,
                &(0.3 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64),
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
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        143,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, f64>(
                &raw mut gtest_ar,
                c"step_info.concurrent_marked_bytes".as_ptr(),
                c"0.4 * kEstimatedLiveSize".as_ptr(),
                &raw const step_info.concurrent_marked_bytes,
                &(0.4 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64),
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
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, f64>(
                &raw mut gtest_ar,
                c"step_info.marked_bytes()".as_ptr(),
                c"0.7 * kEstimatedLiveSize".as_ptr(),
                &StepInfo::marked_bytes(&raw const step_info),
                &(0.7 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64),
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
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"step_info.estimated_live_bytes".as_ptr(),
                c"kEstimatedLiveSize".as_ptr(),
                &raw const step_info.estimated_live_bytes,
                ESTIMATED_LIVE_SIZE_STATIC.p(),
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
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_isize(
                &raw mut gtest_ar,
                c"step_info.scheduled_delta_bytes()".as_ptr(),
                c"0".as_ptr(),
                &StepInfo::scheduled_delta_bytes(&raw const step_info),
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_GET_CURRENT_STEP_INFO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_incremental_marking_schedule_test_get_current_step_info_test_test_info() {
    *INCREMENTAL_MARKING_SCHEDULE_TEST_GET_CURRENT_STEP_INFO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIncrementalMarkingScheduleTestGetCurrentStepInfoTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"IncrementalMarkingScheduleTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"GetCurrentStepInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_incremental_marking_schedule_test(),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                132,
            ),
            SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".as_ptr(),
                132,
            ),
            UniquePtrIncrementalMarkingScheduleTestGetCurrentStepInfoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IncrementalMarkingScheduleTestGetCurrentStepInfoTest>>(TestFactoryImplVtable::<IncrementalMarkingScheduleTestGetCurrentStepInfoTest>::new_incremental_marking_schedule_test_get_current_step_info_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncrementalMarkingScheduleTestGetCurrentStepInfoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IncrementalMarkingScheduleTest::construct(this as *mut IncrementalMarkingScheduleTest);
        (*this).base.base.vptr =
            &raw const INCREMENTAL_MARKING_SCHEDULE_TEST_GET_CURRENT_STEP_INFO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IncrementalMarkingScheduleTest::destroy(this as *mut IncrementalMarkingScheduleTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTestGetCurrentStepInfoTestVtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingScheduleTestGetCurrentStepInfoTest),
    pub delete: unsafe fn(*mut IncrementalMarkingScheduleTestGetCurrentStepInfoTest),
    pub set_up: unsafe fn(*mut IncrementalMarkingScheduleTestGetCurrentStepInfoTest),
    pub tear_down: unsafe fn(*mut IncrementalMarkingScheduleTestGetCurrentStepInfoTest),
    pub test_body: unsafe fn(*mut IncrementalMarkingScheduleTestGetCurrentStepInfoTest),
    pub setup:
        unsafe fn(*mut IncrementalMarkingScheduleTestGetCurrentStepInfoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_GET_CURRENT_STEP_INFO_TEST_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingScheduleTestGetCurrentStepInfoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingScheduleTestGetCurrentStepInfoTestVtable {
        destroy: IncrementalMarkingScheduleTestGetCurrentStepInfoTest::destroy,
        delete: |p0| unsafe {
            IncrementalMarkingScheduleTestGetCurrentStepInfoTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IncrementalMarkingScheduleTestGetCurrentStepInfoTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
