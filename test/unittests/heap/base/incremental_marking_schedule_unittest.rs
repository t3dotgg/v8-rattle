// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/base/incremental-marking-schedule-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest,
    UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest,
    UniquePtrIncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest,
    UniquePtrIncrementalMarkingScheduleTestEmptyStepDurationTest,
    UniquePtrIncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest,
    UniquePtrIncrementalMarkingScheduleTestGetCurrentStepInfoTest,
    UniquePtrIncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest,
    UniquePtrIncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::platform::time::TimeDelta;
use crate::src::heap::base::incremental_marking_schedule::{ESTIMATED_MARKING_TIME_STATIC, IncrementalMarkingSchedule};
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_isize;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl, get_type_id_incremental_marking_schedule_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(IncrementalMarkingScheduleTest, base: Test);

impl IncrementalMarkingScheduleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(INCREMENTAL_MARKING_SCHEDULE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }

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
        type_info: ptr::null(),
        slots: IncrementalMarkingScheduleTestVtable {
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

pub static HALF_ESTIMATED_MARKING_TIME: rt::Late<TimeDelta> = rt::Late::zeroed();

pub unsafe fn start_half_estimated_marking_time() {
    *HALF_ESTIMATED_MARKING_TIME.start().m() =
        TimeDelta::from_milliseconds_d(ESTIMATED_MARKING_TIME_STATIC.p().in_milliseconds_f() * 0.5);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest {
    pub base: IncrementalMarkingScheduleTest,
}

rt::derives!(IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest, base: IncrementalMarkingScheduleTest);

impl IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<IncrementalMarkingSchedule, default_delete<IncrementalMarkingSchedule>>, schedule = IncrementalMarkingSchedule::create_with_marked_bytes_per_step_for_testing(MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP, false));
        schedule.notify_incremental_marking_start();
        schedule.set_elapsed_time_for_testing(TimeDelta::from_milliseconds(0));
        expect_eq_2!(
            MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP_STATIC.p(),
            Ptr::to(
                &mut schedule.get_next_incremental_step_duration(IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE)
            ),
            usize,
            usize,
            c"kMinimumMarkedBytesPerIncrementalStep",
            c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)",
            c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc",
            41
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IncrementalMarkingScheduleTest".p(), rt::zeroed!(allocator<i8>))).0), c"FirstStepReturnsDefaultDuration".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 34)).0), get_type_id_incremental_marking_schedule_test(), SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), 34), SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), 34), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest>(TestFactoryImpl::<IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest>::new_incremental_marking_schedule_test_first_step_returns_default_duration_test())).0).release().cast())
    };
}

impl IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IncrementalMarkingScheduleTest::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(INCREMENTAL_MARKING_SCHEDULE_TEST_FIRST_STEP_RETURNS_DEFAULT_DURATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IncrementalMarkingScheduleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: IncrementalMarkingScheduleTestFirstStepReturnsDefaultDurationTestVtable {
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
pub struct IncrementalMarkingScheduleTestEmptyStepDurationTest {
    pub base: IncrementalMarkingScheduleTest,
}

rt::derives!(IncrementalMarkingScheduleTestEmptyStepDurationTest, base: IncrementalMarkingScheduleTest);

impl IncrementalMarkingScheduleTestEmptyStepDurationTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<IncrementalMarkingSchedule, default_delete<IncrementalMarkingSchedule>>, schedule = IncrementalMarkingSchedule::create(false));
        schedule.notify_incremental_marking_start();
        schedule.set_elapsed_time_for_testing(TimeDelta::from_milliseconds(0));
        // Make some progress on the marker to avoid returning step size for no
        // progress.
        schedule.add_mutator_thread_marked_bytes(IncrementalMarkingSchedule::STEP_SIZE_WHEN_NOT_MAKING_PROGRESS);
        expect_eq_2!(
            ZERO_BYTES_STEP_STATIC.p(),
            Ptr::to(
                &mut schedule.get_next_incremental_step_duration(IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE)
            ),
            usize,
            usize,
            c"kZeroBytesStep",
            c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)",
            c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc",
            53
        );
    }
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_EMPTY_STEP_DURATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_incremental_marking_schedule_test_empty_step_duration_test_test_info() {
    *INCREMENTAL_MARKING_SCHEDULE_TEST_EMPTY_STEP_DURATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IncrementalMarkingScheduleTest".p(), rt::zeroed!(allocator<i8>))).0), c"EmptyStepDuration".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 44)).0), get_type_id_incremental_marking_schedule_test(), SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), 44), SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), 44), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIncrementalMarkingScheduleTestEmptyStepDurationTest>(TestFactoryImpl::<IncrementalMarkingScheduleTestEmptyStepDurationTest>::new_incremental_marking_schedule_test_empty_step_duration_test())).0).release().cast())
    };
}

impl IncrementalMarkingScheduleTestEmptyStepDurationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IncrementalMarkingScheduleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(INCREMENTAL_MARKING_SCHEDULE_TEST_EMPTY_STEP_DURATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IncrementalMarkingScheduleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: IncrementalMarkingScheduleTestEmptyStepDurationTestVtable {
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

/// If marking is not behind schedule and very small time passed between steps
/// the oracle should return the minimum step duration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest {
    pub base: IncrementalMarkingScheduleTest,
}

rt::derives!(IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest, base: IncrementalMarkingScheduleTest);

impl IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<IncrementalMarkingSchedule, default_delete<IncrementalMarkingSchedule>>, schedule = IncrementalMarkingSchedule::create_with_marked_bytes_per_step_for_testing(MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP, false));
        schedule.notify_incremental_marking_start();
        // Add incrementally marked bytes to tell oracle this is not the first step.
        schedule.add_mutator_thread_marked_bytes(MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP);
        schedule.set_elapsed_time_for_testing(TimeDelta::from_milliseconds(0));
        expect_eq_2!(
            MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP_STATIC.p(),
            Ptr::to(
                &mut schedule.get_next_incremental_step_duration(IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE)
            ),
            usize,
            usize,
            c"kMinimumMarkedBytesPerIncrementalStep",
            c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)",
            c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc",
            67
        );
    }
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_NO_TIME_PASSED_RETURNS_MINIMUM_DURATION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_incremental_marking_schedule_test_no_time_passed_returns_minimum_duration_test_test_info() {
    *INCREMENTAL_MARKING_SCHEDULE_TEST_NO_TIME_PASSED_RETURNS_MINIMUM_DURATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IncrementalMarkingScheduleTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoTimePassedReturnsMinimumDuration".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 58)).0), get_type_id_incremental_marking_schedule_test(), SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), 58), SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), 58), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest>(TestFactoryImpl::<IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest>::new_incremental_marking_schedule_test_no_time_passed_returns_minimum_duration_test())).0).release().cast())
    };
}

impl IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IncrementalMarkingScheduleTest::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(INCREMENTAL_MARKING_SCHEDULE_TEST_NO_TIME_PASSED_RETURNS_MINIMUM_DURATION_TEST_VTABLE));
        // If marking is not behind schedule and very small time passed between steps
        // the oracle should return the minimum step duration.
    }

    #[inline]
    pub unsafe fn destroy(&self) { IncrementalMarkingScheduleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: IncrementalMarkingScheduleTestNoTimePassedReturnsMinimumDurationTestVtable {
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
pub struct IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest {
    pub base: IncrementalMarkingScheduleTest,
}

rt::derives!(IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest, base: IncrementalMarkingScheduleTest);

impl IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<IncrementalMarkingSchedule, default_delete<IncrementalMarkingSchedule>>, schedule = IncrementalMarkingSchedule::create_with_marked_bytes_per_step_for_testing(MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP, false));
        schedule.notify_incremental_marking_start();
        // Add incrementally marked bytes to tell oracle this is not the first step.
        // Add at least `STEP_SIZE_WHEN_NOT_MAKING_PROGRESS` bytes or otherwise we'd get
        // the step size for not making progress.
        schedule.add_mutator_thread_marked_bytes(MARKED_BYTES);
        schedule.set_elapsed_time_for_testing(IncrementalMarkingSchedule::ESTIMATED_MARKING_TIME);
        expect_eq_2!(
            Ptr::to(
                &mut (IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE
                    - IncrementalMarkingSchedule::STEP_SIZE_WHEN_NOT_MAKING_PROGRESS)
            ),
            Ptr::to(
                &mut schedule.get_next_incremental_step_duration(IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE)
            ),
            usize,
            usize,
            c"kEstimatedLiveSize - kMarkedBytes",
            c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)",
            c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc",
            84
        );
    }
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_ORACLE_DOESNT_EXCCED_MAXIMUM_STEP_DURATION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_incremental_marking_schedule_test_oracle_doesnt_excced_maximum_step_duration_test_test_info() {
    *INCREMENTAL_MARKING_SCHEDULE_TEST_ORACLE_DOESNT_EXCCED_MAXIMUM_STEP_DURATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IncrementalMarkingScheduleTest".p(), rt::zeroed!(allocator<i8>))).0), c"OracleDoesntExccedMaximumStepDuration".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 70)).0), get_type_id_incremental_marking_schedule_test(), SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), 70), SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), 70), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest>(TestFactoryImpl::<IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest>::new_incremental_marking_schedule_test_oracle_doesnt_excced_maximum_step_duration_test())).0).release().cast())
    };
}

/// Add incrementally marked bytes to tell oracle this is not the first step.
/// Add at least `STEP_SIZE_WHEN_NOT_MAKING_PROGRESS` bytes or otherwise we'd get
/// the step size for not making progress.
pub const MARKED_BYTES: usize = IncrementalMarkingSchedule::STEP_SIZE_WHEN_NOT_MAKING_PROGRESS;

impl IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IncrementalMarkingScheduleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            INCREMENTAL_MARKING_SCHEDULE_TEST_ORACLE_DOESNT_EXCCED_MAXIMUM_STEP_DURATION_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IncrementalMarkingScheduleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: IncrementalMarkingScheduleTestOracleDoesntExccedMaximumStepDurationTestVtable {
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
pub struct IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest {
    pub base: IncrementalMarkingScheduleTest,
}

rt::derives!(IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest, base: IncrementalMarkingScheduleTest);

impl IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<IncrementalMarkingSchedule, default_delete<IncrementalMarkingSchedule>>, schedule = IncrementalMarkingSchedule::create_with_marked_bytes_per_step_for_testing(MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP, false));
        schedule.notify_incremental_marking_start();
        // Add incrementally marked bytes to tell oracle this is not the first step.
        schedule.add_mutator_thread_marked_bytes(MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP);
        schedule.add_concurrently_marked_bytes(rt::f64_to_usize(
            0.6 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64,
        ));
        schedule.set_elapsed_time_for_testing(*HALF_ESTIMATED_MARKING_TIME.p());
        expect_eq_2!(
            MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP_STATIC.p(),
            Ptr::to(
                &mut schedule.get_next_incremental_step_duration(IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE)
            ),
            usize,
            usize,
            c"kMinimumMarkedBytesPerIncrementalStep",
            c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)",
            c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc",
            97
        );
    }
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_AHEAD_OF_SCHEDULE_RETURNS_MINIMUM_DURATION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_test_test_info() {
    *INCREMENTAL_MARKING_SCHEDULE_TEST_AHEAD_OF_SCHEDULE_RETURNS_MINIMUM_DURATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IncrementalMarkingScheduleTest".p(), rt::zeroed!(allocator<i8>))).0), c"AheadOfScheduleReturnsMinimumDuration".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 87)).0), get_type_id_incremental_marking_schedule_test(), SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), 87), SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), 87), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest>(TestFactoryImpl::<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest>::new_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_test())).0).release().cast())
    };
}

impl IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IncrementalMarkingScheduleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            INCREMENTAL_MARKING_SCHEDULE_TEST_AHEAD_OF_SCHEDULE_RETURNS_MINIMUM_DURATION_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IncrementalMarkingScheduleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationTestVtable {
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
pub struct IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest {
    pub base: IncrementalMarkingScheduleTest,
}

rt::derives!(IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest, base: IncrementalMarkingScheduleTest);

impl IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<IncrementalMarkingSchedule, default_delete<IncrementalMarkingSchedule>>, schedule = IncrementalMarkingSchedule::create(false));
        schedule.notify_incremental_marking_start();
        // Add incrementally marked bytes to tell oracle this is not the first step.
        schedule.add_mutator_thread_marked_bytes(MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP);
        schedule.add_concurrently_marked_bytes(rt::f64_to_usize(
            0.6 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64,
        ));
        schedule.set_elapsed_time_for_testing(*HALF_ESTIMATED_MARKING_TIME.p());
        expect_eq_2!(
            ZERO_BYTES_STEP_STATIC.p(),
            Ptr::to(
                &mut schedule.get_next_incremental_step_duration(IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE)
            ),
            usize,
            usize,
            c"kZeroBytesStep",
            c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)",
            c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc",
            109
        );
    }
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_AHEAD_OF_SCHEDULE_RETURNS_MINIMUM_DURATION_ZERO_STEP_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_zero_step_test_test_info()
 {
    *INCREMENTAL_MARKING_SCHEDULE_TEST_AHEAD_OF_SCHEDULE_RETURNS_MINIMUM_DURATION_ZERO_STEP_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IncrementalMarkingScheduleTest".p(), rt::zeroed!(allocator<i8>))).0), c"AheadOfScheduleReturnsMinimumDurationZeroStep".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 101)).0), get_type_id_incremental_marking_schedule_test(), SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), 101), SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), 101), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest>(TestFactoryImpl::<IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest>::new_incremental_marking_schedule_test_ahead_of_schedule_returns_minimum_duration_zero_step_test())).0).release().cast())
    };
}

impl IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IncrementalMarkingScheduleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            INCREMENTAL_MARKING_SCHEDULE_TEST_AHEAD_OF_SCHEDULE_RETURNS_MINIMUM_DURATION_ZERO_STEP_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IncrementalMarkingScheduleTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: IncrementalMarkingScheduleTestAheadOfScheduleReturnsMinimumDurationZeroStepTestVtable {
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
pub struct IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest {
    pub base: IncrementalMarkingScheduleTest,
}

rt::derives!(IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest, base: IncrementalMarkingScheduleTest);

impl IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<IncrementalMarkingSchedule, default_delete<IncrementalMarkingSchedule>>, schedule = IncrementalMarkingSchedule::create_with_marked_bytes_per_step_for_testing(MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP, false));
        schedule.notify_incremental_marking_start();
        schedule.add_mutator_thread_marked_bytes(rt::f64_to_usize(
            0.1 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64,
        ));
        schedule.add_concurrently_marked_bytes(rt::f64_to_usize(
            0.25 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64,
        ));
        schedule.set_elapsed_time_for_testing(*HALF_ESTIMATED_MARKING_TIME.p());
        expect_eq!(
            Ptr::to(&mut (0.15 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64)),
            Ptr::to(
                &mut schedule.get_next_incremental_step_duration(IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE)
            ),
            f64,
            usize,
            c"0.15 * kEstimatedLiveSize",
            c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)",
            c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc",
            121
        );
        schedule.add_concurrently_marked_bytes(rt::f64_to_usize(
            0.05 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64,
        ));
        schedule.set_elapsed_time_for_testing(*HALF_ESTIMATED_MARKING_TIME.p());
        expect_eq!(
            Ptr::to(&mut (0.1 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64)),
            Ptr::to(
                &mut schedule.get_next_incremental_step_duration(IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE)
            ),
            f64,
            usize,
            c"0.1 * kEstimatedLiveSize",
            c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)",
            c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc",
            125
        );
        schedule.add_concurrently_marked_bytes(rt::f64_to_usize(
            0.05 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64,
        ));
        schedule.set_elapsed_time_for_testing(*HALF_ESTIMATED_MARKING_TIME.p());
        expect_eq_2!(
            Ptr::to(&mut (0.05 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64)),
            Ptr::to(
                &mut schedule.get_next_incremental_step_duration(IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE)
            ),
            f64,
            usize,
            c"0.05 * kEstimatedLiveSize",
            c"schedule->GetNextIncrementalStepDuration(kEstimatedLiveSize)",
            c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc",
            129
        );
    }
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_BEHIND_SCHEDULE_RETURNS_DELTA_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_incremental_marking_schedule_test_behind_schedule_returns_delta_test_test_info() {
    *INCREMENTAL_MARKING_SCHEDULE_TEST_BEHIND_SCHEDULE_RETURNS_DELTA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IncrementalMarkingScheduleTest".p(), rt::zeroed!(allocator<i8>))).0), c"BehindScheduleReturnsDelta".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 112)).0), get_type_id_incremental_marking_schedule_test(), SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), 112), SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), 112), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest>(TestFactoryImpl::<IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest>::new_incremental_marking_schedule_test_behind_schedule_returns_delta_test())).0).release().cast())
    };
}

impl IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IncrementalMarkingScheduleTest::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(INCREMENTAL_MARKING_SCHEDULE_TEST_BEHIND_SCHEDULE_RETURNS_DELTA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IncrementalMarkingScheduleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: IncrementalMarkingScheduleTestBehindScheduleReturnsDeltaTestVtable {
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
pub struct IncrementalMarkingScheduleTestGetCurrentStepInfoTest {
    pub base: IncrementalMarkingScheduleTest,
}

rt::derives!(IncrementalMarkingScheduleTestGetCurrentStepInfoTest, base: IncrementalMarkingScheduleTest);

impl IncrementalMarkingScheduleTestGetCurrentStepInfoTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<IncrementalMarkingSchedule, default_delete<IncrementalMarkingSchedule>>, schedule = IncrementalMarkingSchedule::create_with_marked_bytes_per_step_for_testing(MINIMUM_MARKED_BYTES_PER_INCREMENTAL_STEP, false));
        schedule.notify_incremental_marking_start();
        schedule.add_mutator_thread_marked_bytes(rt::f64_to_usize(
            0.3 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64,
        ));
        schedule.add_concurrently_marked_bytes(rt::f64_to_usize(
            0.4 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64,
        ));
        schedule.set_elapsed_time_for_testing(*HALF_ESTIMATED_MARKING_TIME.p());
        schedule.get_next_incremental_step_duration(IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE);
        let step_info = schedule.get_current_step_info();
        expect_eq!(
            step_info.elapsed_time.p(),
            HALF_ESTIMATED_MARKING_TIME.p(),
            TimeDelta,
            TimeDelta,
            c"step_info.elapsed_time",
            c"kHalfEstimatedMarkingTime",
            c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc",
            142
        );
        expect_eq!(
            step_info.mutator_marked_bytes.p(),
            Ptr::to(&mut (0.3 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64)),
            usize,
            f64,
            c"step_info.mutator_marked_bytes",
            c"0.3 * kEstimatedLiveSize",
            c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc",
            143
        );
        expect_eq!(
            step_info.concurrent_marked_bytes.p(),
            Ptr::to(&mut (0.4 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64)),
            usize,
            f64,
            c"step_info.concurrent_marked_bytes",
            c"0.4 * kEstimatedLiveSize",
            c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc",
            144
        );
        expect_eq!(
            Ptr::to(&mut step_info.marked_bytes()),
            Ptr::to(&mut (0.7 * IncrementalMarkingScheduleTest::ESTIMATED_LIVE_SIZE as f64)),
            usize,
            f64,
            c"step_info.marked_bytes()",
            c"0.7 * kEstimatedLiveSize",
            c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc",
            145
        );
        expect_eq!(
            step_info.estimated_live_bytes.p(),
            ESTIMATED_LIVE_SIZE_STATIC.p(),
            usize,
            usize,
            c"step_info.estimated_live_bytes",
            c"kEstimatedLiveSize",
            c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc",
            146
        );
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_isize(c"step_info.scheduled_delta_bytes()".p(), c"0".p(), Ptr::to(&mut step_info.scheduled_delta_bytes()), Ptr::to(&mut 0)));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(),
                    147,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static INCREMENTAL_MARKING_SCHEDULE_TEST_GET_CURRENT_STEP_INFO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_incremental_marking_schedule_test_get_current_step_info_test_test_info() {
    *INCREMENTAL_MARKING_SCHEDULE_TEST_GET_CURRENT_STEP_INFO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IncrementalMarkingScheduleTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetCurrentStepInfo".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 132)).0), get_type_id_incremental_marking_schedule_test(), SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), 132), SuiteApiResolver::<IncrementalMarkingScheduleTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/incremental-marking-schedule-unittest.cc".p(), 132), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIncrementalMarkingScheduleTestGetCurrentStepInfoTest>(TestFactoryImpl::<IncrementalMarkingScheduleTestGetCurrentStepInfoTest>::new_incremental_marking_schedule_test_get_current_step_info_test())).0).release().cast())
    };
}

impl IncrementalMarkingScheduleTestGetCurrentStepInfoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        IncrementalMarkingScheduleTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(INCREMENTAL_MARKING_SCHEDULE_TEST_GET_CURRENT_STEP_INFO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IncrementalMarkingScheduleTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: IncrementalMarkingScheduleTestGetCurrentStepInfoTestVtable {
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
