// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/platform/time-unittest.cc

use crate::lib::compare::{CmpUnspecifiedParam, gt_strong_ordering_2, le_2};
use crate::lib::memory::{
    UniquePtrElapsedTimerStartStopArgsTest, UniquePtrElapsedTimerStartStopTest, UniquePtrThreadTicksThreadNowTest,
    UniquePtrTimeDeltaDISABLEDOverflowsTest, UniquePtrTimeDeltaFromAndInTest, UniquePtrTimeDeltaMaxConversionsTest,
    UniquePtrTimeDeltaNumericOperatorsTest, UniquePtrTimeDeltaZeroMinMaxTest, UniquePtrTimeJsTimeTest,
    UniquePtrTimeMaxConversionsTest, UniquePtrTimeMaxTest, UniquePtrTimeNowResolutionTest,
    UniquePtrTimeTicksIsMonotonicTest, UniquePtrTimeTicksNowResolutionTest, UniquePtrTimeTimespecTest,
    UniquePtrTimeTimevalTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::{ThreadTicks, Time, TimeBase, TimeDelta, TimeTicks, add, add_time_ticks};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_isize, cmp_helper_ge_time_delta, cmp_helper_ge_time_ticks, cmp_helper_gt_isize_i32,
    cmp_helper_gt_thread_ticks, cmp_helper_gt_time, cmp_helper_gt_time_delta, cmp_helper_le_i32_i32,
    cmp_helper_le_time_delta, cmp_helper_lt_time_delta, cmp_helper_ne_isize, cmp_helper_ne_time_delta,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_floating_point_eq, expect_true_2,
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
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDeltaZeroMinMaxTest {
    pub base: Test,
}

impl TimeDeltaZeroMinMaxTest {
    pub unsafe fn test_body(this: *mut Self) {
        let max = TimeDelta { delta: isize::MAX };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_time_delta(
                &raw mut gtest_ar,
                c"kMax".as_ptr(),
                c"TimeDelta::FromDays(100 * 365)".as_ptr(),
                &raw const max,
                &TimeDelta::from_days(100 * 365),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let min = TimeDelta { delta: isize::MIN };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_time_delta(
                &raw mut gtest_ar,
                c"kMin".as_ptr(),
                c"TimeDelta::FromDays(-100 * 365)".as_ptr(),
                &raw const min,
                &TimeDelta::from_days(-100 * 365),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        40,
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
        rt::temp!(t_4, UniquePtrTimeDeltaZeroMinMaxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TimeDelta".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ZeroMinMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    27,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                27,
            ),
            UniquePtrTimeDeltaZeroMinMaxTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<TimeDeltaZeroMinMaxTest>>(TestFactoryImplVtable::<
                        TimeDeltaZeroMinMaxTest,
                    >::new_time_delta_zero_min_max_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TimeDeltaZeroMinMaxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const TIME_DELTA_ZERO_MIN_MAX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDeltaZeroMinMaxTestVtable {
    pub destroy: unsafe fn(*mut TimeDeltaZeroMinMaxTest),
    pub delete: unsafe fn(*mut TimeDeltaZeroMinMaxTest),
    pub set_up: unsafe fn(*mut TimeDeltaZeroMinMaxTest),
    pub tear_down: unsafe fn(*mut TimeDeltaZeroMinMaxTest),
    pub test_body: unsafe fn(*mut TimeDeltaZeroMinMaxTest),
    pub setup: unsafe fn(*mut TimeDeltaZeroMinMaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TIME_DELTA_ZERO_MIN_MAX_TEST_VTABLE: rt::Const<(rt::VTable<TimeDeltaZeroMinMaxTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TimeDeltaZeroMinMaxTestVtable {
            destroy: TimeDeltaZeroMinMaxTest::destroy,
            delete: |p0| unsafe {
                TimeDeltaZeroMinMaxTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TimeDeltaZeroMinMaxTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDeltaMaxConversionsTest {
    pub base: Test,
}

impl TimeDeltaMaxConversionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // static_assert also confirms constexpr works as intended.
        let max = TimeDelta { delta: isize::MAX };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kMax.InDays()".as_ptr(),
                c"std::numeric_limits<int>::max()".as_ptr(),
                &TimeDelta::in_days(&raw const max),
                &i32::MAX,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kMax.InHours()".as_ptr(),
                c"std::numeric_limits<int>::max()".as_ptr(),
                &TimeDelta::in_hours(&raw const max),
                &i32::MAX,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kMax.InMinutes()".as_ptr(),
                c"std::numeric_limits<int>::max()".as_ptr(),
                &TimeDelta::in_minutes(&raw const max),
                &i32::MAX,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"kMax.InSecondsF()".as_ptr(),
                c"std::numeric_limits<double>::infinity()".as_ptr(),
                &TimeDelta::in_seconds_f(&raw const max),
                &f64::INFINITY,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"kMax.InSeconds()".as_ptr(),
                c"std::numeric_limits<int64_t>::max()".as_ptr(),
                TimeDelta::in_seconds(&raw const max),
                isize::MAX,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"kMax.InMillisecondsF()".as_ptr(),
                c"std::numeric_limits<double>::infinity()".as_ptr(),
                &TimeDelta::in_milliseconds_f(&raw const max),
                &f64::INFINITY,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"kMax.InMilliseconds()".as_ptr(),
                c"std::numeric_limits<int64_t>::max()".as_ptr(),
                TimeDelta::in_milliseconds(&raw const max),
                isize::MAX,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"kMax.InMillisecondsRoundedUp()".as_ptr(),
                c"std::numeric_limits<int64_t>::max()".as_ptr(),
                TimeDelta::in_milliseconds_rounded_up(&raw const max),
                isize::MAX,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // TODO(v8-team): Import overflow support from Chromium's base.

        // EXPECT_TRUE(TimeDelta::from_days(std::numeric_limits<int>::max()).is_max());

        // EXPECT_TRUE(
        //     TimeDelta::from_hours(std::numeric_limits<int>::max()).is_max());

        // EXPECT_TRUE(
        //     TimeDelta::from_minutes(std::numeric_limits<int>::max()).is_max());

        // constexpr int64_t max_int = std::numeric_limits<int64_t>::max();
        // constexpr int64_t min_int = std::numeric_limits<int64_t>::min();

        // EXPECT_TRUE(
        //     TimeDelta::from_seconds(max_int / Time::MICROSECONDS_PER_SECOND + 1)
        //         .is_max());

        // EXPECT_TRUE(TimeDelta::from_milliseconds(
        //                 max_int / Time::MILLISECONDS_PER_SECOND + 1)
        //                 .is_max());

        // EXPECT_TRUE(TimeDelta::from_microseconds(max_int).is_max());

        // EXPECT_TRUE(
        //     TimeDelta::from_seconds(min_int / Time::MICROSECONDS_PER_SECOND - 1)
        //         .is_min());

        // EXPECT_TRUE(TimeDelta::from_milliseconds(
        //                 min_int / Time::MILLISECONDS_PER_SECOND - 1)
        //                 .is_min());

        // EXPECT_TRUE(TimeDelta::from_microseconds(min_int).is_min());

        // EXPECT_TRUE(
        //     TimeDelta::from_microseconds(std::numeric_limits<int64_t>::min())
        //         .is_min());
    }
}

pub static TIME_DELTA_MAX_CONVERSIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_time_delta_max_conversions_test_test_info() {
    *TIME_DELTA_MAX_CONVERSIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTimeDeltaMaxConversionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TimeDelta".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MaxConversions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    44,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                44,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                44,
            ),
            UniquePtrTimeDeltaMaxConversionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TimeDeltaMaxConversionsTest>>(
                    TestFactoryImplVtable::<TimeDeltaMaxConversionsTest>::new_time_delta_max_conversions_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TimeDeltaMaxConversionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const TIME_DELTA_MAX_CONVERSIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDeltaMaxConversionsTestVtable {
    pub destroy: unsafe fn(*mut TimeDeltaMaxConversionsTest),
    pub delete: unsafe fn(*mut TimeDeltaMaxConversionsTest),
    pub set_up: unsafe fn(*mut TimeDeltaMaxConversionsTest),
    pub tear_down: unsafe fn(*mut TimeDeltaMaxConversionsTest),
    pub test_body: unsafe fn(*mut TimeDeltaMaxConversionsTest),
    pub setup: unsafe fn(*mut TimeDeltaMaxConversionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TIME_DELTA_MAX_CONVERSIONS_TEST_VTABLE: rt::Const<(rt::VTable<TimeDeltaMaxConversionsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TimeDeltaMaxConversionsTestVtable {
            destroy: TimeDeltaMaxConversionsTest::destroy,
            delete: |p0| unsafe {
                TimeDeltaMaxConversionsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TimeDeltaMaxConversionsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDeltaNumericOperatorsTest {
    pub base: Test,
}

impl TimeDeltaNumericOperatorsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let i: i32 = 2;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(2000)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) * i)".as_ptr(),
                &TimeDelta::from_milliseconds(2000),
                &TimeDelta::from_milliseconds(1000).mul(i as isize),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(500)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) / i)".as_ptr(),
                &TimeDelta::from_milliseconds(500),
                &TimeDelta::from_milliseconds(1000).div(i as isize),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(2000)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) *= i)".as_ptr(),
                &TimeDelta::from_milliseconds(2000),
                TimeDelta::mul_assign(&mut TimeDelta::from_milliseconds(1000), i as isize),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(500)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) /= i)".as_ptr(),
                &TimeDelta::from_milliseconds(500),
                TimeDelta::div_assign(&mut TimeDelta::from_milliseconds(1000), i as isize),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let i64_: isize = 2;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(2000)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) * i64)".as_ptr(),
                &TimeDelta::from_milliseconds(2000),
                &TimeDelta::from_milliseconds(1000).mul(i64_),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(500)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) / i64)".as_ptr(),
                &TimeDelta::from_milliseconds(500),
                &TimeDelta::from_milliseconds(1000).div(i64_),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(2000)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) *= i64)".as_ptr(),
                &TimeDelta::from_milliseconds(2000),
                TimeDelta::mul_assign(&mut TimeDelta::from_milliseconds(1000), i64_),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(500)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) /= i64)".as_ptr(),
                &TimeDelta::from_milliseconds(500),
                TimeDelta::div_assign(&mut TimeDelta::from_milliseconds(1000), i64_),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        114,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(2000)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) * 2)".as_ptr(),
                &TimeDelta::from_milliseconds(2000),
                &TimeDelta::from_milliseconds(1000).mul(2),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(500)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) / 2)".as_ptr(),
                &TimeDelta::from_milliseconds(500),
                &TimeDelta::from_milliseconds(1000).div(2),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(2000)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) *= 2)".as_ptr(),
                &TimeDelta::from_milliseconds(2000),
                TimeDelta::mul_assign(&mut TimeDelta::from_milliseconds(1000), 2),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(500)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) /= 2)".as_ptr(),
                &TimeDelta::from_milliseconds(500),
                TimeDelta::div_assign(&mut TimeDelta::from_milliseconds(1000), 2),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TIME_DELTA_NUMERIC_OPERATORS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_time_delta_numeric_operators_test_test_info() {
    *TIME_DELTA_NUMERIC_OPERATORS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTimeDeltaNumericOperatorsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TimeDelta".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NumericOperators".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    95,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                95,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                95,
            ),
            UniquePtrTimeDeltaNumericOperatorsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TimeDeltaNumericOperatorsTest>>(
                    TestFactoryImplVtable::<TimeDeltaNumericOperatorsTest>::new_time_delta_numeric_operators_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TimeDeltaNumericOperatorsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const TIME_DELTA_NUMERIC_OPERATORS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDeltaNumericOperatorsTestVtable {
    pub destroy: unsafe fn(*mut TimeDeltaNumericOperatorsTest),
    pub delete: unsafe fn(*mut TimeDeltaNumericOperatorsTest),
    pub set_up: unsafe fn(*mut TimeDeltaNumericOperatorsTest),
    pub tear_down: unsafe fn(*mut TimeDeltaNumericOperatorsTest),
    pub test_body: unsafe fn(*mut TimeDeltaNumericOperatorsTest),
    pub setup: unsafe fn(*mut TimeDeltaNumericOperatorsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TIME_DELTA_NUMERIC_OPERATORS_TEST_VTABLE: rt::Const<(rt::VTable<TimeDeltaNumericOperatorsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TimeDeltaNumericOperatorsTestVtable {
            destroy: TimeDeltaNumericOperatorsTest::destroy,
            delete: |p0| unsafe {
                TimeDeltaNumericOperatorsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TimeDeltaNumericOperatorsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

/// TODO(v8-team): Import support for overflow from Chromium's base.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDeltaDISABLEDOverflowsTest {
    pub base: Test,
}

impl TimeDeltaDISABLEDOverflowsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Some sanity checks. static_assert's used were possible to verify constexpr
        // evaluation at the same time.
        let large_delta = TimeDelta::max().sub(TimeDelta::from_milliseconds(1));
        let large_negative = large_delta.neg();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_time_delta(
                &raw mut gtest_ar,
                c"TimeDelta()".as_ptr(),
                c"large_negative".as_ptr(),
                &TimeDelta::new(),
                &raw const large_negative,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(large_delta.is_max()),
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
                            __data: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        138,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"large_delta.IsMax()".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(large_negative.neg().is_min()),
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
                            __data: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        139,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(-large_negative).IsMin()".as_ptr(),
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
        let one_second = TimeDelta::from_seconds(1);
        // Test +, -, * and / operators.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(large_delta.add(one_second).is_max()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        143,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(large_delta + kOneSecond).IsMax()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(large_negative.add(one_second.neg()).is_min()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        144,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(large_negative + (-kOneSecond)).IsMin()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(large_negative.sub(one_second).is_min()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        145,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(large_negative - kOneSecond).IsMin()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(large_delta.sub(one_second.neg()).is_max()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        146,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(large_delta - (-kOneSecond)).IsMax()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(large_delta.mul(2).is_max()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        147,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(large_delta * 2).IsMax()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(large_delta.mul(-2).is_min()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        148,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(large_delta * -2).IsMin()".as_ptr(),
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
        // Test +=, -=, *= and /= operators.
        let mut delta = large_delta;
        TimeDelta::add_assign(&raw mut delta, one_second);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(delta.is_max()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        153,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"delta.IsMax()".as_ptr(),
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
        delta = large_negative;
        TimeDelta::add_assign(&raw mut delta, one_second.neg());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(delta.is_min()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        156,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(delta).IsMin()".as_ptr(),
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
        delta = large_negative;
        TimeDelta::sub_assign(&raw mut delta, one_second);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(delta.is_min()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        160,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(delta).IsMin()".as_ptr(),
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
        delta = large_delta;
        TimeDelta::sub_assign(&raw mut delta, one_second.neg());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(delta.is_max()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        163,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"delta.IsMax()".as_ptr(),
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
        delta = large_delta;
        TimeDelta::mul_assign(&raw mut delta, 2);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(delta.is_max()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        167,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"delta.IsMax()".as_ptr(),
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
        // Test operations with Time and TimeTicks.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(add(large_delta, Time::now()).base.is_max()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        170,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(large_delta + Time::Now()).IsMax()".as_ptr(),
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
                        add_time_ticks(large_delta, TimeTicks::now()).base.is_max()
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        171,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(large_delta + TimeTicks::Now()).IsMax()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Time::now().base.add(large_delta).base.is_max()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        172,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(Time::Now() + large_delta).IsMax()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(TimeTicks::now().base.add(large_delta).base.is_max()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        173,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(TimeTicks::Now() + large_delta).IsMax()".as_ptr(),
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
        let time_now = Time::now();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"kOneSecond".as_ptr(),
                c"(time_now + kOneSecond) - time_now".as_ptr(),
                &raw const one_second,
                &time_now.base.add(one_second).base.sub(time_now),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"-kOneSecond".as_ptr(),
                c"(time_now - kOneSecond) - time_now".as_ptr(),
                &one_second.neg(),
                &time_now.base.sub_time_delta(one_second).base.sub(time_now),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let ticks_now = TimeTicks::now();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"-kOneSecond".as_ptr(),
                c"(ticks_now - kOneSecond) - ticks_now".as_ptr(),
                &one_second.neg(),
                &ticks_now.base.sub_time_delta(one_second).base.sub(ticks_now),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"kOneSecond".as_ptr(),
                c"(ticks_now + kOneSecond) - ticks_now".as_ptr(),
                &raw const one_second,
                &ticks_now.base.add(one_second).base.sub(ticks_now),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TIME_DELTA_DISABLED_OVERFLOWS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_time_delta_disabled_overflows_test_test_info() {
    *TIME_DELTA_DISABLED_OVERFLOWS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTimeDeltaDISABLEDOverflowsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TimeDelta".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DISABLED_Overflows".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    127,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                127,
            ),
            UniquePtrTimeDeltaDISABLEDOverflowsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TimeDeltaDISABLEDOverflowsTest>>(
                    TestFactoryImplVtable::<TimeDeltaDISABLEDOverflowsTest>::new_time_delta_disabled_overflows_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TimeDeltaDISABLEDOverflowsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const TIME_DELTA_DISABLED_OVERFLOWS_TEST_VTABLE.0.0.slots as *const rt::Table;
        // TODO(v8-team): Import support for overflow from Chromium's base.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDeltaDISABLEDOverflowsTestVtable {
    pub destroy: unsafe fn(*mut TimeDeltaDISABLEDOverflowsTest),
    pub delete: unsafe fn(*mut TimeDeltaDISABLEDOverflowsTest),
    pub set_up: unsafe fn(*mut TimeDeltaDISABLEDOverflowsTest),
    pub tear_down: unsafe fn(*mut TimeDeltaDISABLEDOverflowsTest),
    pub test_body: unsafe fn(*mut TimeDeltaDISABLEDOverflowsTest),
    pub setup: unsafe fn(*mut TimeDeltaDISABLEDOverflowsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TIME_DELTA_DISABLED_OVERFLOWS_TEST_VTABLE: rt::Const<(rt::VTable<TimeDeltaDISABLEDOverflowsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TimeDeltaDISABLEDOverflowsTestVtable {
            destroy: TimeDeltaDISABLEDOverflowsTest::destroy,
            delete: |p0| unsafe {
                TimeDeltaDISABLEDOverflowsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TimeDeltaDISABLEDOverflowsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDeltaFromAndInTest {
    pub base: Test,
}

impl TimeDeltaFromAndInTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"TimeDelta::FromDays(2)".as_ptr(),
                c"TimeDelta::FromHours(48)".as_ptr(),
                &TimeDelta::from_days(2),
                &TimeDelta::from_hours(48),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"TimeDelta::FromHours(3)".as_ptr(),
                c"TimeDelta::FromMinutes(180)".as_ptr(),
                &TimeDelta::from_hours(3),
                &TimeDelta::from_minutes(180),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"TimeDelta::FromMinutes(2)".as_ptr(),
                c"TimeDelta::FromSeconds(120)".as_ptr(),
                &TimeDelta::from_minutes(2),
                &TimeDelta::from_seconds(120),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"TimeDelta::FromSeconds(2)".as_ptr(),
                c"TimeDelta::FromMilliseconds(2000)".as_ptr(),
                &TimeDelta::from_seconds(2),
                &TimeDelta::from_milliseconds(2000),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TimeDelta, TimeDelta>(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(2)".as_ptr(),
                c"TimeDelta::FromMicroseconds(2000)".as_ptr(),
                &TimeDelta::from_milliseconds(2),
                &TimeDelta::from_microseconds(2000),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"static_cast<int>(13)".as_ptr(),
                c"TimeDelta::FromDays(13).InDays()".as_ptr(),
                &13,
                &TimeDelta::in_days(&TimeDelta::from_days(13)),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"static_cast<int>(13)".as_ptr(),
                c"TimeDelta::FromHours(13).InHours()".as_ptr(),
                &13,
                &TimeDelta::in_hours(&TimeDelta::from_hours(13)),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        191,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"static_cast<int>(13)".as_ptr(),
                c"TimeDelta::FromMinutes(13).InMinutes()".as_ptr(),
                &13,
                &TimeDelta::in_minutes(&TimeDelta::from_minutes(13)),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"static_cast<int64_t>(13)".as_ptr(),
                c"TimeDelta::FromSeconds(13).InSeconds()".as_ptr(),
                13,
                TimeDelta::in_seconds(&TimeDelta::from_seconds(13)),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        193,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(
                &raw mut gtest_ar,
                c"13.0".as_ptr(),
                c"TimeDelta::FromSeconds(13).InSecondsF()".as_ptr(),
                13.0,
                TimeDelta::in_seconds_f(&TimeDelta::from_seconds(13)),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"static_cast<int64_t>(13)".as_ptr(),
                c"TimeDelta::FromMilliseconds(13).InMilliseconds()".as_ptr(),
                13,
                TimeDelta::in_milliseconds(&TimeDelta::from_milliseconds(13)),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        196,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(
                &raw mut gtest_ar,
                c"13.0".as_ptr(),
                c"TimeDelta::FromMilliseconds(13).InMillisecondsF()".as_ptr(),
                13.0,
                TimeDelta::in_milliseconds_f(&TimeDelta::from_milliseconds(13)),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        197,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"static_cast<int64_t>(13)".as_ptr(),
                c"TimeDelta::FromMicroseconds(13).InMicroseconds()".as_ptr(),
                13,
                TimeDelta::in_microseconds(&TimeDelta::from_microseconds(13)),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        199,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TIME_DELTA_FROM_AND_IN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_time_delta_from_and_in_test_test_info() {
    *TIME_DELTA_FROM_AND_IN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTimeDeltaFromAndInTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TimeDelta".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FromAndIn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    184,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                184,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                184,
            ),
            UniquePtrTimeDeltaFromAndInTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<TimeDeltaFromAndInTest>>(TestFactoryImplVtable::<
                        TimeDeltaFromAndInTest,
                    >::new_time_delta_from_and_in_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TimeDeltaFromAndInTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const TIME_DELTA_FROM_AND_IN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDeltaFromAndInTestVtable {
    pub destroy: unsafe fn(*mut TimeDeltaFromAndInTest),
    pub delete: unsafe fn(*mut TimeDeltaFromAndInTest),
    pub set_up: unsafe fn(*mut TimeDeltaFromAndInTest),
    pub tear_down: unsafe fn(*mut TimeDeltaFromAndInTest),
    pub test_body: unsafe fn(*mut TimeDeltaFromAndInTest),
    pub setup: unsafe fn(*mut TimeDeltaFromAndInTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TIME_DELTA_FROM_AND_IN_TEST_VTABLE: rt::Const<(rt::VTable<TimeDeltaFromAndInTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TimeDeltaFromAndInTestVtable {
            destroy: TimeDeltaFromAndInTest::destroy,
            delete: |p0| unsafe {
                TimeDeltaFromAndInTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TimeDeltaFromAndInTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeMaxTest {
    pub base: Test,
}

impl TimeMaxTest {
    pub unsafe fn test_body(this: *mut Self) {
        let max = TimeBase::<Time>::max();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(max.base.is_max()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        215,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"max.IsMax()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Time, Time>(
                &raw mut gtest_ar,
                c"max".as_ptr(),
                c"Time::Max()".as_ptr(),
                &raw const max,
                &TimeBase::<Time>::max(),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        216,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_time(
                &raw mut gtest_ar,
                c"max".as_ptr(),
                c"Time::Now()".as_ptr(),
                &raw const max,
                &Time::now(),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        217,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_time(&raw mut gtest_ar, c"max".as_ptr(), c"Time()".as_ptr(), &raw const max, &Time::new());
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TIME_MAX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_time_max_test_test_info() {
    *TIME_MAX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTimeMaxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Time".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Max".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    213,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                213,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                213,
            ),
            UniquePtrTimeMaxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TimeMaxTest>>(
                    TestFactoryImplVtable::<TimeMaxTest>::new_time_max_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TimeMaxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const TIME_MAX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeMaxTestVtable {
    pub destroy: unsafe fn(*mut TimeMaxTest),
    pub delete: unsafe fn(*mut TimeMaxTest),
    pub set_up: unsafe fn(*mut TimeMaxTest),
    pub tear_down: unsafe fn(*mut TimeMaxTest),
    pub test_body: unsafe fn(*mut TimeMaxTest),
    pub setup: unsafe fn(*mut TimeMaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TIME_MAX_TEST_VTABLE: rt::Const<(rt::VTable<TimeMaxTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TimeMaxTestVtable {
        destroy: TimeMaxTest::destroy,
        delete: |p0| unsafe {
            TimeMaxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TimeMaxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeMaxConversionsTest {
    pub base: Test,
}

impl TimeMaxConversionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t = TimeBase::<Time>::max();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_isize(
                &raw mut gtest_ar,
                c"std::numeric_limits<int64_t>::max()".as_ptr(),
                c"t.ToInternalValue()".as_ptr(),
                isize::MAX,
                t.base.to_internal_value(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TIME_MAX_CONVERSIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_time_max_conversions_test_test_info() {
    *TIME_MAX_CONVERSIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTimeMaxConversionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Time".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MaxConversions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    221,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                221,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                221,
            ),
            UniquePtrTimeMaxConversionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TimeMaxConversionsTest>>(TestFactoryImplVtable::<
                    TimeMaxConversionsTest,
                >::new_time_max_conversions_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TimeMaxConversionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const TIME_MAX_CONVERSIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeMaxConversionsTestVtable {
    pub destroy: unsafe fn(*mut TimeMaxConversionsTest),
    pub delete: unsafe fn(*mut TimeMaxConversionsTest),
    pub set_up: unsafe fn(*mut TimeMaxConversionsTest),
    pub tear_down: unsafe fn(*mut TimeMaxConversionsTest),
    pub test_body: unsafe fn(*mut TimeMaxConversionsTest),
    pub setup: unsafe fn(*mut TimeMaxConversionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TIME_MAX_CONVERSIONS_TEST_VTABLE: rt::Const<(rt::VTable<TimeMaxConversionsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TimeMaxConversionsTestVtable {
            destroy: TimeMaxConversionsTest::destroy,
            delete: |p0| unsafe {
                TimeMaxConversionsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TimeMaxConversionsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeJsTimeTest {
    pub base: Test,
}

impl TimeJsTimeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let t = Time::from_js_time(700000.3);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(
                &raw mut gtest_ar,
                c"700000.3".as_ptr(),
                c"t.ToJsTime()".as_ptr(),
                700000.3,
                Time::to_js_time(&raw const t),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        257,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TIME_JS_TIME_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_time_js_time_test_test_info() {
    *TIME_JS_TIME_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTimeJsTimeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Time".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JsTime".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    255,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                255,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                255,
            ),
            UniquePtrTimeJsTimeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TimeJsTimeTest>>(
                    TestFactoryImplVtable::<TimeJsTimeTest>::new_time_js_time_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TimeJsTimeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const TIME_JS_TIME_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeJsTimeTestVtable {
    pub destroy: unsafe fn(*mut TimeJsTimeTest),
    pub delete: unsafe fn(*mut TimeJsTimeTest),
    pub set_up: unsafe fn(*mut TimeJsTimeTest),
    pub tear_down: unsafe fn(*mut TimeJsTimeTest),
    pub test_body: unsafe fn(*mut TimeJsTimeTest),
    pub setup: unsafe fn(*mut TimeJsTimeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TIME_JS_TIME_TEST_VTABLE: rt::Const<(rt::VTable<TimeJsTimeTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TimeJsTimeTestVtable {
        destroy: TimeJsTimeTest::destroy,
        delete: |p0| unsafe {
            TimeJsTimeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TimeJsTimeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeTimespecTest {
    pub base: Test,
}

impl TimeTimespecTest {
    pub unsafe fn test_body(this: *mut Self) {
        let null = Time::new();
        expect_true_2!(null.base.is_null(), c"../../test/unittests/base/platform/time-unittest.cc", c"null.IsNull()");
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Time, Time>(
                &raw mut gtest_ar,
                c"null".as_ptr(),
                c"Time::FromTimespec(null.ToTimespec())".as_ptr(),
                &raw const null,
                &Time::from_timespec(Time::to_timespec(&raw const null)),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        265,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let now = Time::now();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Time, Time>(
                &raw mut gtest_ar,
                c"now".as_ptr(),
                c"Time::FromTimespec(now.ToTimespec())".as_ptr(),
                &raw const now,
                &Time::from_timespec(Time::to_timespec(&raw const now)),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        267,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let now_sys = Time::now_from_system_time();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Time, Time>(
                &raw mut gtest_ar,
                c"now_sys".as_ptr(),
                c"Time::FromTimespec(now_sys.ToTimespec())".as_ptr(),
                &raw const now_sys,
                &Time::from_timespec(Time::to_timespec(&raw const now_sys)),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        269,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let unix_epoch = Time::unix_epoch();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Time, Time>(
                &raw mut gtest_ar,
                c"unix_epoch".as_ptr(),
                c"Time::FromTimespec(unix_epoch.ToTimespec())".as_ptr(),
                &raw const unix_epoch,
                &Time::from_timespec(Time::to_timespec(&raw const unix_epoch)),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        271,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let max = TimeBase::<Time>::max();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(max.base.is_max()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        273,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"max.IsMax()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Time, Time>(
                &raw mut gtest_ar,
                c"max".as_ptr(),
                c"Time::FromTimespec(max.ToTimespec())".as_ptr(),
                &raw const max,
                &Time::from_timespec(Time::to_timespec(&raw const max)),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        274,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TIME_TIMESPEC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_time_timespec_test_test_info() {
    *TIME_TIMESPEC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTimeTimespecTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Time".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Timespec".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    262,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                262,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                262,
            ),
            UniquePtrTimeTimespecTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TimeTimespecTest>>(TestFactoryImplVtable::<
                    TimeTimespecTest,
                >::new_time_timespec_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TimeTimespecTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const TIME_TIMESPEC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeTimespecTestVtable {
    pub destroy: unsafe fn(*mut TimeTimespecTest),
    pub delete: unsafe fn(*mut TimeTimespecTest),
    pub set_up: unsafe fn(*mut TimeTimespecTest),
    pub tear_down: unsafe fn(*mut TimeTimespecTest),
    pub test_body: unsafe fn(*mut TimeTimespecTest),
    pub setup: unsafe fn(*mut TimeTimespecTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TIME_TIMESPEC_TEST_VTABLE: rt::Const<(rt::VTable<TimeTimespecTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TimeTimespecTestVtable {
        destroy: TimeTimespecTest::destroy,
        delete: |p0| unsafe {
            TimeTimespecTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TimeTimespecTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeTimevalTest {
    pub base: Test,
}

impl TimeTimevalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let null = Time::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(null.base.is_null()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        280,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"null.IsNull()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Time, Time>(
                &raw mut gtest_ar,
                c"null".as_ptr(),
                c"Time::FromTimeval(null.ToTimeval())".as_ptr(),
                &raw const null,
                &Time::from_timeval(Time::to_timeval(&raw const null)),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        281,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let now = Time::now();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Time, Time>(
                &raw mut gtest_ar,
                c"now".as_ptr(),
                c"Time::FromTimeval(now.ToTimeval())".as_ptr(),
                &raw const now,
                &Time::from_timeval(Time::to_timeval(&raw const now)),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        283,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let now_sys = Time::now_from_system_time();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Time, Time>(
                &raw mut gtest_ar,
                c"now_sys".as_ptr(),
                c"Time::FromTimeval(now_sys.ToTimeval())".as_ptr(),
                &raw const now_sys,
                &Time::from_timeval(Time::to_timeval(&raw const now_sys)),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        285,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let unix_epoch = Time::unix_epoch();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Time, Time>(
                &raw mut gtest_ar,
                c"unix_epoch".as_ptr(),
                c"Time::FromTimeval(unix_epoch.ToTimeval())".as_ptr(),
                &raw const unix_epoch,
                &Time::from_timeval(Time::to_timeval(&raw const unix_epoch)),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        287,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let max = TimeBase::<Time>::max();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(max.base.is_max()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        289,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"max.IsMax()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Time, Time>(
                &raw mut gtest_ar,
                c"max".as_ptr(),
                c"Time::FromTimeval(max.ToTimeval())".as_ptr(),
                &raw const max,
                &Time::from_timeval(Time::to_timeval(&raw const max)),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        290,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TIME_TIMEVAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_time_timeval_test_test_info() {
    *TIME_TIMEVAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTimeTimevalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Time".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Timeval".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    278,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                278,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                278,
            ),
            UniquePtrTimeTimevalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TimeTimevalTest>>(TestFactoryImplVtable::<
                    TimeTimevalTest,
                >::new_time_timeval_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TimeTimevalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const TIME_TIMEVAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeTimevalTestVtable {
    pub destroy: unsafe fn(*mut TimeTimevalTest),
    pub delete: unsafe fn(*mut TimeTimevalTest),
    pub set_up: unsafe fn(*mut TimeTimevalTest),
    pub tear_down: unsafe fn(*mut TimeTimevalTest),
    pub test_body: unsafe fn(*mut TimeTimevalTest),
    pub setup: unsafe fn(*mut TimeTimevalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TIME_TIMEVAL_TEST_VTABLE: rt::Const<(rt::VTable<TimeTimevalTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TimeTimevalTestVtable {
        destroy: TimeTimevalTest::destroy,
        delete: |p0| unsafe {
            TimeTimevalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TimeTimevalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn resolution_test_time(now: Option<unsafe fn() -> Time>, target_granularity: TimeDelta) {
    // We're trying to measure that intervals increment in a VERY small amount
    // of time -- according to the specified target granularity. Unfortunately,
    // if we happen to have a context switch in the middle of our test, the
    // context switch could easily exceed our limit. So, we iterate on this
    // several times. As long as we're able to detect the fine-granularity
    // timers at least once, then the test has succeeded.
    let mut timer = ElapsedTimer::new();
    ElapsedTimer::start(&raw mut timer);
    let mut delta = TimeDelta::new();
    loop {
        let start: Time = rt::known(now)();
        let mut now_2 = start;
        // Loop until we can detect that the clock has changed. Non-HighRes timers
        // will increment in chunks, i.e. 15ms. By spinning until we see a clock
        // change, we detect the minimum time between measurements.
        loop {
            now_2 = rt::known(now)();
            delta = now_2.base.sub(start);
            if !le_2(now_2.base.cmp(start.base), CmpUnspecifiedParam { _empty: 0 }) {
                break;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_isize(
                &raw mut gtest_ar,
                c"static_cast<int64_t>(0)".as_ptr(),
                c"delta.InMicroseconds()".as_ptr(),
                &0,
                &TimeDelta::in_microseconds(&raw const delta),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        337,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        if !(gt_strong_ordering_2(delta.cmp(target_granularity), CmpUnspecifiedParam { _empty: 0 })
            && !ElapsedTimer::has_expired(&raw const timer, EXPIRATION_TIMEOUT))
        {
            break;
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_time_delta(
            &raw mut gtest_ar,
            c"delta".as_ptr(),
            c"target_granularity".as_ptr(),
            &raw const delta,
            &raw const target_granularity,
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
                    c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                    339,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

pub unsafe fn resolution_test_time_ticks(now: Option<unsafe fn() -> TimeTicks>, target_granularity: TimeDelta) {
    // We're trying to measure that intervals increment in a VERY small amount
    // of time -- according to the specified target granularity. Unfortunately,
    // if we happen to have a context switch in the middle of our test, the
    // context switch could easily exceed our limit. So, we iterate on this
    // several times. As long as we're able to detect the fine-granularity
    // timers at least once, then the test has succeeded.
    let mut timer = ElapsedTimer::new();
    ElapsedTimer::start(&raw mut timer);
    let mut delta = TimeDelta::new();
    loop {
        let start: TimeTicks = rt::known(now)();
        let mut now_2 = start;
        // Loop until we can detect that the clock has changed. Non-HighRes timers
        // will increment in chunks, i.e. 15ms. By spinning until we see a clock
        // change, we detect the minimum time between measurements.
        loop {
            now_2 = rt::known(now)();
            delta = now_2.base.sub(start);
            if !le_2(now_2.base.cmp(start.base), CmpUnspecifiedParam { _empty: 0 }) {
                break;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_isize(
                &raw mut gtest_ar,
                c"static_cast<int64_t>(0)".as_ptr(),
                c"delta.InMicroseconds()".as_ptr(),
                &0,
                &TimeDelta::in_microseconds(&raw const delta),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        337,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        if !(gt_strong_ordering_2(delta.cmp(target_granularity), CmpUnspecifiedParam { _empty: 0 })
            && !ElapsedTimer::has_expired(&raw const timer, EXPIRATION_TIMEOUT))
        {
            break;
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_time_delta(
            &raw mut gtest_ar,
            c"delta".as_ptr(),
            c"target_granularity".as_ptr(),
            &raw const delta,
            &raw const target_granularity,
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
                    c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                    339,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

/// We're trying to measure that intervals increment in a VERY small amount
/// of time -- according to the specified target granularity. Unfortunately,
/// if we happen to have a context switch in the middle of our test, the
/// context switch could easily exceed our limit. So, we iterate on this
/// several times. As long as we're able to detect the fine-granularity
/// timers at least once, then the test has succeeded.
pub const EXPIRATION_TIMEOUT: TimeDelta = TimeDelta { delta: 1000000 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeNowResolutionTest {
    pub base: Test,
}

impl TimeNowResolutionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // We assume that Time::now() has at least 16ms resolution.
        resolution_test_time(Some(Time::now), TARGET_GRANULARITY);
    }
}

pub static TIME_NOW_RESOLUTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_time_now_resolution_test_test_info() {
    *TIME_NOW_RESOLUTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTimeNowResolutionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Time".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NowResolution".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    345,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                345,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                345,
            ),
            UniquePtrTimeNowResolutionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TimeNowResolutionTest>>(TestFactoryImplVtable::<
                    TimeNowResolutionTest,
                >::new_time_now_resolution_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// We assume that Time::now() has at least 16ms resolution.
pub const TARGET_GRANULARITY: TimeDelta = TimeDelta { delta: 16000 };

impl TimeNowResolutionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const TIME_NOW_RESOLUTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeNowResolutionTestVtable {
    pub destroy: unsafe fn(*mut TimeNowResolutionTest),
    pub delete: unsafe fn(*mut TimeNowResolutionTest),
    pub set_up: unsafe fn(*mut TimeNowResolutionTest),
    pub tear_down: unsafe fn(*mut TimeNowResolutionTest),
    pub test_body: unsafe fn(*mut TimeNowResolutionTest),
    pub setup: unsafe fn(*mut TimeNowResolutionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TIME_NOW_RESOLUTION_TEST_VTABLE: rt::Const<(rt::VTable<TimeNowResolutionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TimeNowResolutionTestVtable {
            destroy: TimeNowResolutionTest::destroy,
            delete: |p0| unsafe {
                TimeNowResolutionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TimeNowResolutionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeTicksNowResolutionTest {
    pub base: Test,
}

impl TimeTicksNowResolutionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // TimeTicks::now() is documented as having "no worse than one microsecond"
        // resolution. Unless !TimeTicks::is_high_resolution() in which case the clock
        // could be as coarse as ~15.6ms.
        let target_granularity: TimeDelta = if TimeTicks::is_high_resolution() {
            TimeDelta::from_microseconds(1)
        } else {
            TimeDelta::from_milliseconds(16)
        };
        resolution_test_time_ticks(Some(TimeTicks::now), target_granularity);
    }
}

pub static TIME_TICKS_NOW_RESOLUTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_time_ticks_now_resolution_test_test_info() {
    *TIME_TICKS_NOW_RESOLUTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTimeTicksNowResolutionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TimeTicks".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NowResolution".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    352,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                352,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                352,
            ),
            UniquePtrTimeTicksNowResolutionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TimeTicksNowResolutionTest>>(
                    TestFactoryImplVtable::<TimeTicksNowResolutionTest>::new_time_ticks_now_resolution_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TimeTicksNowResolutionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const TIME_TICKS_NOW_RESOLUTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeTicksNowResolutionTestVtable {
    pub destroy: unsafe fn(*mut TimeTicksNowResolutionTest),
    pub delete: unsafe fn(*mut TimeTicksNowResolutionTest),
    pub set_up: unsafe fn(*mut TimeTicksNowResolutionTest),
    pub tear_down: unsafe fn(*mut TimeTicksNowResolutionTest),
    pub test_body: unsafe fn(*mut TimeTicksNowResolutionTest),
    pub setup: unsafe fn(*mut TimeTicksNowResolutionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TIME_TICKS_NOW_RESOLUTION_TEST_VTABLE: rt::Const<(rt::VTable<TimeTicksNowResolutionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TimeTicksNowResolutionTestVtable {
            destroy: TimeTicksNowResolutionTest::destroy,
            delete: |p0| unsafe {
                TimeTicksNowResolutionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TimeTicksNowResolutionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeTicksIsMonotonicTest {
    pub base: Test,
}

impl TimeTicksIsMonotonicTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut previous_ticks = TimeTicks::new();
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::start(&raw mut timer);
        while !ElapsedTimer::has_expired(&raw const timer, TimeDelta::from_milliseconds(100)) {
            let ticks = TimeTicks::now();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_time_ticks(
                    &raw mut gtest_ar,
                    c"ticks".as_ptr(),
                    c"previous_ticks".as_ptr(),
                    &raw const ticks,
                    &raw const previous_ticks,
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
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            368,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_isize(
                    &raw mut gtest_ar,
                    c"(ticks - previous_ticks).InMicroseconds()".as_ptr(),
                    c"0".as_ptr(),
                    &TimeDelta::in_microseconds(&ticks.base.sub(previous_ticks)),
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
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            369,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            previous_ticks = ticks;
        }
    }
}

pub static TIME_TICKS_IS_MONOTONIC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_time_ticks_is_monotonic_test_test_info() {
    *TIME_TICKS_IS_MONOTONIC_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrTimeTicksIsMonotonicTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"TimeTicks".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"IsMonotonic".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        362,
                    );
                    t_2.live()
                },
                get_test_type_id(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                    362,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                    362,
                ),
                UniquePtrTimeTicksIsMonotonicTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<TimeTicksIsMonotonicTest>>(
                        TestFactoryImplVtable::<TimeTicksIsMonotonicTest>::new_time_ticks_is_monotonic_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TimeTicksIsMonotonicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const TIME_TICKS_IS_MONOTONIC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeTicksIsMonotonicTestVtable {
    pub destroy: unsafe fn(*mut TimeTicksIsMonotonicTest),
    pub delete: unsafe fn(*mut TimeTicksIsMonotonicTest),
    pub set_up: unsafe fn(*mut TimeTicksIsMonotonicTest),
    pub tear_down: unsafe fn(*mut TimeTicksIsMonotonicTest),
    pub test_body: unsafe fn(*mut TimeTicksIsMonotonicTest),
    pub setup: unsafe fn(*mut TimeTicksIsMonotonicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TIME_TICKS_IS_MONOTONIC_TEST_VTABLE: rt::Const<(rt::VTable<TimeTicksIsMonotonicTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TimeTicksIsMonotonicTestVtable {
            destroy: TimeTicksIsMonotonicTest::destroy,
            delete: |p0| unsafe {
                TimeTicksIsMonotonicTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TimeTicksIsMonotonicTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn sleep(wait_time: TimeDelta) {
    let mut waiter = ElapsedTimer::new();
    ElapsedTimer::start(&raw mut waiter);
    while !ElapsedTimer::has_expired(&raw const waiter, wait_time) {
        OS::sleep(TimeDelta::from_milliseconds(1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElapsedTimerStartStopTest {
    pub base: Test,
}

impl ElapsedTimerStartStopTest {
    pub unsafe fn test_body(this: *mut Self) {
        let wait_time = TimeDelta::from_milliseconds(100);
        let noise = TimeDelta::from_milliseconds(200);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::start(&raw mut timer);
        sleep(wait_time);
        let mut delta = ElapsedTimer::elapsed(&raw const timer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_time_delta(
                &raw mut gtest_ar,
                c"delta".as_ptr(),
                c"wait_time".as_ptr(),
                &raw const delta,
                &raw const wait_time,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_time_delta(
                &raw mut gtest_ar,
                c"delta".as_ptr(),
                c"wait_time + noise".as_ptr(),
                &raw const delta,
                &wait_time.add(noise),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        397,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        ElapsedTimer::pause(&raw mut timer);
        sleep(wait_time);
        ElapsedTimer::resume(&raw mut timer);
        delta = ElapsedTimer::elapsed(&raw const timer);
        ElapsedTimer::pause(&raw mut timer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_time_delta(
                &raw mut gtest_ar,
                c"delta".as_ptr(),
                c"wait_time".as_ptr(),
                &raw const delta,
                &raw const wait_time,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        410,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_time_delta(
                &raw mut gtest_ar,
                c"delta".as_ptr(),
                c"wait_time + noise".as_ptr(),
                &raw const delta,
                &wait_time.add(noise),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        411,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        sleep(wait_time);
        ElapsedTimer::resume(&raw mut timer);
        delta = ElapsedTimer::elapsed(&raw const timer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_time_delta(
                &raw mut gtest_ar,
                c"delta".as_ptr(),
                c"wait_time".as_ptr(),
                &raw const delta,
                &raw const wait_time,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        418,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_time_delta(
                &raw mut gtest_ar,
                c"delta".as_ptr(),
                c"wait_time + noise".as_ptr(),
                &raw const delta,
                &wait_time.add(noise),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        419,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        ElapsedTimer::stop(&raw mut timer);
    }
}

pub static ELAPSED_TIMER_START_STOP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_elapsed_timer_start_stop_test_test_info() {
    *ELAPSED_TIMER_START_STOP_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrElapsedTimerStartStopTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"ElapsedTimer".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"StartStop".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        384,
                    );
                    t_2.live()
                },
                get_test_type_id(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                    384,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                    384,
                ),
                UniquePtrElapsedTimerStartStopTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<ElapsedTimerStartStopTest>>(
                        TestFactoryImplVtable::<ElapsedTimerStartStopTest>::new_elapsed_timer_start_stop_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ElapsedTimerStartStopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ELAPSED_TIMER_START_STOP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElapsedTimerStartStopTestVtable {
    pub destroy: unsafe fn(*mut ElapsedTimerStartStopTest),
    pub delete: unsafe fn(*mut ElapsedTimerStartStopTest),
    pub set_up: unsafe fn(*mut ElapsedTimerStartStopTest),
    pub tear_down: unsafe fn(*mut ElapsedTimerStartStopTest),
    pub test_body: unsafe fn(*mut ElapsedTimerStartStopTest),
    pub setup: unsafe fn(*mut ElapsedTimerStartStopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ELAPSED_TIMER_START_STOP_TEST_VTABLE: rt::Const<(rt::VTable<ElapsedTimerStartStopTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ElapsedTimerStartStopTestVtable {
            destroy: ElapsedTimerStartStopTest::destroy,
            delete: |p0| unsafe {
                ElapsedTimerStartStopTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ElapsedTimerStartStopTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElapsedTimerStartStopArgsTest {
    pub base: Test,
}

impl ElapsedTimerStartStopArgsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let wait_time = TimeDelta::from_milliseconds(100);
        let mut timer1 = ElapsedTimer::new();
        let mut timer2 = ElapsedTimer::new();
        let mut now = TimeTicks::now();
        ElapsedTimer::start_with_now(&raw mut timer1, now);
        ElapsedTimer::start_with_now(&raw mut timer2, now);
        sleep(wait_time);
        now = TimeTicks::now();
        let mut delta1 = timer1.elapsed_with_now(now);
        sleep(wait_time);
        let mut delta2 = timer2.elapsed_with_now(now);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_time_delta(
                &raw mut gtest_ar,
                c"delta1".as_ptr(),
                c"delta2".as_ptr(),
                &raw const delta1,
                &raw const delta2,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        445,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        sleep(wait_time);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_time_delta(
                &raw mut gtest_ar,
                c"delta1".as_ptr(),
                c"timer2.Elapsed()".as_ptr(),
                &raw const delta1,
                &ElapsedTimer::elapsed(&raw const timer2),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        447,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let now2 = TimeTicks::now();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_time_delta(
                &raw mut gtest_ar,
                c"timer1.Elapsed(now)".as_ptr(),
                c"timer1.Elapsed(now2)".as_ptr(),
                &timer1.elapsed_with_now(now),
                &timer1.elapsed_with_now(now2),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        450,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_time_delta(
                &raw mut gtest_ar,
                c"delta1".as_ptr(),
                c"timer1.Elapsed(now2)".as_ptr(),
                &raw const delta1,
                &timer1.elapsed_with_now(now2),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        451,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_time_delta(
                &raw mut gtest_ar,
                c"delta2".as_ptr(),
                c"timer2.Elapsed(now2)".as_ptr(),
                &raw const delta2,
                &timer2.elapsed_with_now(now2),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        452,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_time_delta(
                &raw mut gtest_ar,
                c"timer1.Elapsed(now2)".as_ptr(),
                c"timer2.Elapsed(now2)".as_ptr(),
                &timer1.elapsed_with_now(now2),
                &timer2.elapsed_with_now(now2),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        453,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        now = TimeTicks::now();
        ElapsedTimer::pause_with_now(&raw mut timer1, now);
        ElapsedTimer::pause_with_now(&raw mut timer2, now);
        sleep(wait_time);
        now = TimeTicks::now();
        ElapsedTimer::resume_with_now(&raw mut timer1, now);
        sleep(wait_time);
        ElapsedTimer::resume_with_now(&raw mut timer2, now);
        delta1 = timer1.elapsed_with_now(now);
        sleep(wait_time);
        delta2 = timer2.elapsed_with_now(now);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_time_delta(
                &raw mut gtest_ar,
                c"delta1".as_ptr(),
                c"delta2".as_ptr(),
                &raw const delta1,
                &raw const delta2,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        476,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        ElapsedTimer::stop(&raw mut timer1);
        ElapsedTimer::stop(&raw mut timer2);
    }
}

pub static ELAPSED_TIMER_START_STOP_ARGS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_elapsed_timer_start_stop_args_test_test_info() {
    *ELAPSED_TIMER_START_STOP_ARGS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrElapsedTimerStartStopArgsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ElapsedTimer".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StartStopArgs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    425,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                425,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                425,
            ),
            UniquePtrElapsedTimerStartStopArgsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ElapsedTimerStartStopArgsTest>>(
                    TestFactoryImplVtable::<ElapsedTimerStartStopArgsTest>::new_elapsed_timer_start_stop_args_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ElapsedTimerStartStopArgsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ELAPSED_TIMER_START_STOP_ARGS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElapsedTimerStartStopArgsTestVtable {
    pub destroy: unsafe fn(*mut ElapsedTimerStartStopArgsTest),
    pub delete: unsafe fn(*mut ElapsedTimerStartStopArgsTest),
    pub set_up: unsafe fn(*mut ElapsedTimerStartStopArgsTest),
    pub tear_down: unsafe fn(*mut ElapsedTimerStartStopArgsTest),
    pub test_body: unsafe fn(*mut ElapsedTimerStartStopArgsTest),
    pub setup: unsafe fn(*mut ElapsedTimerStartStopArgsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ELAPSED_TIMER_START_STOP_ARGS_TEST_VTABLE: rt::Const<(rt::VTable<ElapsedTimerStartStopArgsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ElapsedTimerStartStopArgsTestVtable {
            destroy: ElapsedTimerStartStopArgsTest::destroy,
            delete: |p0| unsafe {
                ElapsedTimerStartStopArgsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ElapsedTimerStartStopArgsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTicksThreadNowTest {
    pub base: Test,
}

impl ThreadTicksThreadNowTest {
    pub unsafe fn test_body(this: *mut Self) {
        if ThreadTicks::is_supported() {
            let mut end = TimeTicks::new();
            let begin = TimeTicks::now();
            let mut end_thread = ThreadTicks::new();
            let begin_thread = ThreadTicks::now();
            let mut delta = TimeDelta::new();
            // Make sure that ThreadNow value is non-zero.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_gt_thread_ticks(
                    &raw mut gtest_ar,
                    c"begin_thread".as_ptr(),
                    c"ThreadTicks()".as_ptr(),
                    &raw const begin_thread,
                    &ThreadTicks::new(),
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
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            496,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            let mut iterations_count: i32 = 0;
            let limit_ms: i32 = 10;
            let limit_us = limit_ms * 1000;
            // Some systems have low resolution thread timers, this code makes sure
            // that thread time has progressed by at least one tick.
            // Limit waiting to 10ms to prevent infinite loops.
            while ThreadTicks::now().base.eq(begin_thread.base)
                && TimeDelta::in_microseconds(&TimeTicks::now().base.sub(begin)) < limit_us as isize
            {}
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_gt_thread_ticks(
                    &raw mut gtest_ar,
                    c"ThreadTicks::Now()".as_ptr(),
                    c"begin_thread".as_ptr(),
                    &ThreadTicks::now(),
                    &raw const begin_thread,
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
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            515,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            loop {
                // Sleep for 10 milliseconds to get the thread de-scheduled.
                OS::sleep(TimeDelta::from_milliseconds(limit_ms as isize));
                end_thread = ThreadTicks::now();
                end = TimeTicks::now();
                delta = end.base.sub(begin);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    iterations_count = iterations_count.wrapping_add(1);
                    cmp_helper_le_i32_i32(
                        &raw mut gtest_ar,
                        c"++iterations_count".as_ptr(),
                        c"2".as_ptr(),
                        &raw const iterations_count,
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
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                                523,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                if TimeDelta::in_microseconds(&raw const delta) >= limit_us as isize {
                    break;
                }
            } // Make sure that the OS did sleep for at least 10 ms.
            let delta_thread = end_thread.base.sub(begin_thread);
            // Make sure that some thread time have elapsed.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_gt_isize_i32(
                    &raw mut gtest_ar,
                    c"delta_thread.InMicroseconds()".as_ptr(),
                    c"0".as_ptr(),
                    &TimeDelta::in_microseconds(&raw const delta_thread),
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
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            528,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // But the thread time is at least 9ms less than clock time.
            let difference = delta.sub(delta_thread);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_isize(
                    &raw mut gtest_ar,
                    c"difference.InMicroseconds()".as_ptr(),
                    c"limit_us * 9 / 10".as_ptr(),
                    &TimeDelta::in_microseconds(&raw const difference),
                    &(limit_us * 9 / 10),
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
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            531,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static THREAD_TICKS_THREAD_NOW_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_thread_ticks_thread_now_test_test_info() {
    *THREAD_TICKS_THREAD_NOW_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrThreadTicksThreadNowTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTicks".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"ThreadNow".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        489,
                    );
                    t_2.live()
                },
                get_test_type_id(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                    489,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                    489,
                ),
                UniquePtrThreadTicksThreadNowTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTicksThreadNowTest>>(
                        TestFactoryImplVtable::<ThreadTicksThreadNowTest>::new_thread_ticks_thread_now_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ThreadTicksThreadNowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const THREAD_TICKS_THREAD_NOW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTicksThreadNowTestVtable {
    pub destroy: unsafe fn(*mut ThreadTicksThreadNowTest),
    pub delete: unsafe fn(*mut ThreadTicksThreadNowTest),
    pub set_up: unsafe fn(*mut ThreadTicksThreadNowTest),
    pub tear_down: unsafe fn(*mut ThreadTicksThreadNowTest),
    pub test_body: unsafe fn(*mut ThreadTicksThreadNowTest),
    pub setup: unsafe fn(*mut ThreadTicksThreadNowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TICKS_THREAD_NOW_TEST_VTABLE: rt::Const<(rt::VTable<ThreadTicksThreadNowTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadTicksThreadNowTestVtable {
            destroy: ThreadTicksThreadNowTest::destroy,
            delete: |p0| unsafe {
                ThreadTicksThreadNowTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ThreadTicksThreadNowTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
