// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/platform/time-unittest.cc

use std::ptr;
use crate::lib::compare::{CmpUnspecifiedParam, gt_strong_ordering_2, le_2};
use crate::lib::memory::{
    UniquePtrElapsedTimerStartStopArgsTest, UniquePtrElapsedTimerStartStopTest, UniquePtrThreadTicksThreadNowTest,
    UniquePtrTimeDeltaDISABLEDOverflowsTest, UniquePtrTimeDeltaFromAndInTest, UniquePtrTimeDeltaMaxConversionsTest,
    UniquePtrTimeDeltaNumericOperatorsTest, UniquePtrTimeDeltaZeroMinMaxTest, UniquePtrTimeJsTimeTest,
    UniquePtrTimeMaxConversionsTest, UniquePtrTimeMaxTest, UniquePtrTimeNowResolutionTest,
    UniquePtrTimeTicksIsMonotonicTest, UniquePtrTimeTicksNowResolutionTest, UniquePtrTimeTimespecTest,
    UniquePtrTimeTimevalTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::{ThreadTicks, Time, TimeBase, TimeDelta, TimeTicks, add, add_time_ticks};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_isize, cmp_helper_ge_time_ticks, cmp_helper_gt_isize_i32, cmp_helper_gt_thread_ticks,
    cmp_helper_gt_time, cmp_helper_gt_time_delta, cmp_helper_le_i32_i32, cmp_helper_le_time_delta,
    cmp_helper_lt_time_delta, cmp_helper_ne_isize, cmp_helper_ne_time_delta,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_double_eq, expect_double_eq_2,
    expect_eq, expect_eq_2, expect_false, expect_ge, expect_lt, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDeltaZeroMinMaxTest {
    pub base: Test,
}

rt::derives!(TimeDeltaZeroMinMaxTest, base: Test);

impl TimeDeltaZeroMinMaxTest {
    pub unsafe fn test_body(&self) {
        let max = TimeDelta { delta: isize::MAX };
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_gt_time_delta(c"kMax".p(), c"TimeDelta::FromDays(100 * 365)".p(), max.p(), Ptr::to(&mut TimeDelta::from_days(100 * 365))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".p(),
                        34,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let min = TimeDelta { delta: isize::MIN };
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_time_delta(c"kMin".p(), c"TimeDelta::FromDays(-100 * 365)".p(), min.p(), Ptr::to(&mut TimeDelta::from_days(-100 * 365))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/platform/time-unittest.cc".p(),
                    40,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TimeDelta".p(), rt::zeroed!(allocator<i8>))).0),
            c"ZeroMinMax".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/time-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    27,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                27,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                27,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTimeDeltaZeroMinMaxTest>(TestFactoryImpl::<
                    TimeDeltaZeroMinMaxTest,
                >::new_time_delta_zero_min_max_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TimeDeltaZeroMinMaxTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TIME_DELTA_ZERO_MIN_MAX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TimeDeltaZeroMinMaxTestVtable {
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
pub struct TimeDeltaMaxConversionsTest {
    pub base: Test,
}

rt::derives!(TimeDeltaMaxConversionsTest, base: Test);

impl TimeDeltaMaxConversionsTest {
    pub unsafe fn test_body(&self) {
        // static_assert also confirms constexpr works as intended.
        let max = TimeDelta { delta: isize::MAX };
        expect_eq!(
            Ptr::to(&mut max.in_days()),
            Ptr::to(&mut i32::MAX),
            i32,
            i32,
            c"kMax.InDays()",
            c"std::numeric_limits<int>::max()",
            c"../../test/unittests/base/platform/time-unittest.cc",
            47
        );
        expect_eq!(
            Ptr::to(&mut max.in_hours()),
            Ptr::to(&mut i32::MAX),
            i32,
            i32,
            c"kMax.InHours()",
            c"std::numeric_limits<int>::max()",
            c"../../test/unittests/base/platform/time-unittest.cc",
            48
        );
        expect_eq!(
            Ptr::to(&mut max.in_minutes()),
            Ptr::to(&mut i32::MAX),
            i32,
            i32,
            c"kMax.InMinutes()",
            c"std::numeric_limits<int>::max()",
            c"../../test/unittests/base/platform/time-unittest.cc",
            49
        );
        expect_eq!(
            Ptr::to(&mut max.in_seconds_f()),
            Ptr::to(&mut f64::INFINITY),
            f64,
            f64,
            c"kMax.InSecondsF()",
            c"std::numeric_limits<double>::infinity()",
            c"../../test/unittests/base/platform/time-unittest.cc",
            50
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"kMax.InSeconds()".p(), c"std::numeric_limits<int64_t>::max()".p(), max.in_seconds(), isize::MAX));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".p(),
                        51,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut max.in_milliseconds_f()),
            Ptr::to(&mut f64::INFINITY),
            f64,
            f64,
            c"kMax.InMillisecondsF()",
            c"std::numeric_limits<double>::infinity()",
            c"../../test/unittests/base/platform/time-unittest.cc",
            52
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"kMax.InMilliseconds()".p(), c"std::numeric_limits<int64_t>::max()".p(), max.in_milliseconds(), isize::MAX));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".p(),
                        53,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"kMax.InMillisecondsRoundedUp()".p(), c"std::numeric_limits<int64_t>::max()".p(), max.in_milliseconds_rounded_up(), isize::MAX));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".p(),
                        55,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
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

pub static TIME_DELTA_MAX_CONVERSIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_time_delta_max_conversions_test_test_info() {
    *TIME_DELTA_MAX_CONVERSIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TimeDelta".p(), rt::zeroed!(allocator<i8>))).0),
            c"MaxConversions".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/time-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    44,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                44,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                44,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTimeDeltaMaxConversionsTest>(
                    TestFactoryImpl::<TimeDeltaMaxConversionsTest>::new_time_delta_max_conversions_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TimeDeltaMaxConversionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TIME_DELTA_MAX_CONVERSIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TimeDeltaMaxConversionsTestVtable {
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
pub struct TimeDeltaNumericOperatorsTest {
    pub base: Test,
}

rt::derives!(TimeDeltaNumericOperatorsTest, base: Test);

impl TimeDeltaNumericOperatorsTest {
    pub unsafe fn test_body(&self) {
        let i: i32 = 2;
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(2000)),
            Ptr::to(&mut TimeDelta::from_milliseconds(1000).mul(i as isize)),
            TimeDelta,
            TimeDelta,
            c"TimeDelta::FromMilliseconds(2000)",
            c"(TimeDelta::FromMilliseconds(1000) * i)",
            c"../../test/unittests/base/platform/time-unittest.cc",
            98
        );
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(500)),
            Ptr::to(&mut TimeDelta::from_milliseconds(1000).div(i as isize)),
            TimeDelta,
            TimeDelta,
            c"TimeDelta::FromMilliseconds(500)",
            c"(TimeDelta::FromMilliseconds(1000) / i)",
            c"../../test/unittests/base/platform/time-unittest.cc",
            100
        );
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(2000)),
            Ptr::to(&mut TimeDelta::from_milliseconds(1000)).mul_assign(i as isize),
            TimeDelta,
            TimeDelta,
            c"TimeDelta::FromMilliseconds(2000)",
            c"(TimeDelta::FromMilliseconds(1000) *= i)",
            c"../../test/unittests/base/platform/time-unittest.cc",
            102
        );
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(500)),
            Ptr::to(&mut TimeDelta::from_milliseconds(1000)).div_assign(i as isize),
            TimeDelta,
            TimeDelta,
            c"TimeDelta::FromMilliseconds(500)",
            c"(TimeDelta::FromMilliseconds(1000) /= i)",
            c"../../test/unittests/base/platform/time-unittest.cc",
            104
        );
        let i64_: isize = 2;
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(2000)),
            Ptr::to(&mut TimeDelta::from_milliseconds(1000).mul(i64_)),
            TimeDelta,
            TimeDelta,
            c"TimeDelta::FromMilliseconds(2000)",
            c"(TimeDelta::FromMilliseconds(1000) * i64)",
            c"../../test/unittests/base/platform/time-unittest.cc",
            108
        );
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(500)),
            Ptr::to(&mut TimeDelta::from_milliseconds(1000).div(i64_)),
            TimeDelta,
            TimeDelta,
            c"TimeDelta::FromMilliseconds(500)",
            c"(TimeDelta::FromMilliseconds(1000) / i64)",
            c"../../test/unittests/base/platform/time-unittest.cc",
            110
        );
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(2000)),
            Ptr::to(&mut TimeDelta::from_milliseconds(1000)).mul_assign(i64_),
            TimeDelta,
            TimeDelta,
            c"TimeDelta::FromMilliseconds(2000)",
            c"(TimeDelta::FromMilliseconds(1000) *= i64)",
            c"../../test/unittests/base/platform/time-unittest.cc",
            112
        );
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(500)),
            Ptr::to(&mut TimeDelta::from_milliseconds(1000)).div_assign(i64_),
            TimeDelta,
            TimeDelta,
            c"TimeDelta::FromMilliseconds(500)",
            c"(TimeDelta::FromMilliseconds(1000) /= i64)",
            c"../../test/unittests/base/platform/time-unittest.cc",
            114
        );
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(2000)),
            Ptr::to(&mut TimeDelta::from_milliseconds(1000).mul(2)),
            TimeDelta,
            TimeDelta,
            c"TimeDelta::FromMilliseconds(2000)",
            c"(TimeDelta::FromMilliseconds(1000) * 2)",
            c"../../test/unittests/base/platform/time-unittest.cc",
            117
        );
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(500)),
            Ptr::to(&mut TimeDelta::from_milliseconds(1000).div(2)),
            TimeDelta,
            TimeDelta,
            c"TimeDelta::FromMilliseconds(500)",
            c"(TimeDelta::FromMilliseconds(1000) / 2)",
            c"../../test/unittests/base/platform/time-unittest.cc",
            119
        );
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(2000)),
            Ptr::to(&mut TimeDelta::from_milliseconds(1000)).mul_assign(2),
            TimeDelta,
            TimeDelta,
            c"TimeDelta::FromMilliseconds(2000)",
            c"(TimeDelta::FromMilliseconds(1000) *= 2)",
            c"../../test/unittests/base/platform/time-unittest.cc",
            121
        );
        expect_eq_2!(
            Ptr::to(&mut TimeDelta::from_milliseconds(500)),
            Ptr::to(&mut TimeDelta::from_milliseconds(1000)).div_assign(2),
            TimeDelta,
            TimeDelta,
            c"TimeDelta::FromMilliseconds(500)",
            c"(TimeDelta::FromMilliseconds(1000) /= 2)",
            c"../../test/unittests/base/platform/time-unittest.cc",
            123
        );
    }
}

pub static TIME_DELTA_NUMERIC_OPERATORS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_time_delta_numeric_operators_test_test_info() {
    *TIME_DELTA_NUMERIC_OPERATORS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TimeDelta".p(), rt::zeroed!(allocator<i8>))).0),
            c"NumericOperators".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/time-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    95,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                95,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                95,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTimeDeltaNumericOperatorsTest>(
                    TestFactoryImpl::<TimeDeltaNumericOperatorsTest>::new_time_delta_numeric_operators_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TimeDeltaNumericOperatorsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TIME_DELTA_NUMERIC_OPERATORS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TimeDeltaNumericOperatorsTestVtable {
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

/// TODO(v8-team): Import support for overflow from Chromium's base.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDeltaDISABLEDOverflowsTest {
    pub base: Test,
}

rt::derives!(TimeDeltaDISABLEDOverflowsTest, base: Test);

impl TimeDeltaDISABLEDOverflowsTest {
    pub unsafe fn test_body(&self) {
        // Some sanity checks. static_assert's used were possible to verify constexpr
        // evaluation at the same time.
        let large_delta = TimeDelta::max().sub(TimeDelta::from_milliseconds(1));
        let large_negative = large_delta.neg();
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_gt_time_delta(c"TimeDelta()".p(), c"large_negative".p(), Ptr::to(&mut TimeDelta::new()), large_negative.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".p(),
                        137,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_false!(
            large_delta.is_max(),
            c"../../test/unittests/base/platform/time-unittest.cc",
            c"large_delta.IsMax()",
            138
        );
        expect_false!(
            large_negative.neg().is_min(),
            c"../../test/unittests/base/platform/time-unittest.cc",
            c"(-large_negative).IsMin()",
            139
        );
        let one_second = TimeDelta::from_seconds(1);
        // Test +, -, * and / operators.
        expect_true!(
            large_delta.add(one_second).is_max(),
            c"../../test/unittests/base/platform/time-unittest.cc",
            c"(large_delta + kOneSecond).IsMax()",
            143
        );
        expect_true!(
            large_negative.add(one_second.neg()).is_min(),
            c"../../test/unittests/base/platform/time-unittest.cc",
            c"(large_negative + (-kOneSecond)).IsMin()",
            144
        );
        expect_true!(
            large_negative.sub(one_second).is_min(),
            c"../../test/unittests/base/platform/time-unittest.cc",
            c"(large_negative - kOneSecond).IsMin()",
            145
        );
        expect_true!(
            large_delta.sub(one_second.neg()).is_max(),
            c"../../test/unittests/base/platform/time-unittest.cc",
            c"(large_delta - (-kOneSecond)).IsMax()",
            146
        );
        expect_true!(
            large_delta.mul(2).is_max(),
            c"../../test/unittests/base/platform/time-unittest.cc",
            c"(large_delta * 2).IsMax()",
            147
        );
        expect_true!(
            large_delta.mul(-2).is_min(),
            c"../../test/unittests/base/platform/time-unittest.cc",
            c"(large_delta * -2).IsMin()",
            148
        );
        // Test +=, -=, *= and /= operators.
        let mut delta = large_delta;
        delta.add_assign(one_second);
        expect_true!(delta.is_max(), c"../../test/unittests/base/platform/time-unittest.cc", c"delta.IsMax()", 153);
        delta = large_negative;
        delta.add_assign(one_second.neg());
        expect_true!(delta.is_min(), c"../../test/unittests/base/platform/time-unittest.cc", c"(delta).IsMin()", 156);
        delta = large_negative;
        delta.sub_assign(one_second);
        expect_true!(delta.is_min(), c"../../test/unittests/base/platform/time-unittest.cc", c"(delta).IsMin()", 160);
        delta = large_delta;
        delta.sub_assign(one_second.neg());
        expect_true!(delta.is_max(), c"../../test/unittests/base/platform/time-unittest.cc", c"delta.IsMax()", 163);
        delta = large_delta;
        delta.mul_assign(2);
        expect_true!(delta.is_max(), c"../../test/unittests/base/platform/time-unittest.cc", c"delta.IsMax()", 167);
        // Test operations with Time and TimeTicks.
        expect_true!(
            add(large_delta, Time::now()).is_max(),
            c"../../test/unittests/base/platform/time-unittest.cc",
            c"(large_delta + Time::Now()).IsMax()",
            170
        );
        expect_true!(
            add_time_ticks(large_delta, TimeTicks::now()).is_max(),
            c"../../test/unittests/base/platform/time-unittest.cc",
            c"(large_delta + TimeTicks::Now()).IsMax()",
            171
        );
        expect_true!(
            Time::now().add(large_delta).is_max(),
            c"../../test/unittests/base/platform/time-unittest.cc",
            c"(Time::Now() + large_delta).IsMax()",
            172
        );
        expect_true!(
            TimeTicks::now().add(large_delta).is_max(),
            c"../../test/unittests/base/platform/time-unittest.cc",
            c"(TimeTicks::Now() + large_delta).IsMax()",
            173
        );
        let time_now = Time::now();
        expect_eq!(
            one_second.p(),
            Ptr::to(&mut time_now.add(one_second).sub(time_now)),
            TimeDelta,
            TimeDelta,
            c"kOneSecond",
            c"(time_now + kOneSecond) - time_now",
            c"../../test/unittests/base/platform/time-unittest.cc",
            176
        );
        expect_eq!(
            Ptr::to(&mut one_second.neg()),
            Ptr::to(&mut time_now.sub_time_delta(one_second).sub(time_now)),
            TimeDelta,
            TimeDelta,
            c"-kOneSecond",
            c"(time_now - kOneSecond) - time_now",
            c"../../test/unittests/base/platform/time-unittest.cc",
            177
        );
        let ticks_now = TimeTicks::now();
        expect_eq!(
            Ptr::to(&mut one_second.neg()),
            Ptr::to(&mut ticks_now.sub_time_delta(one_second).sub(ticks_now)),
            TimeDelta,
            TimeDelta,
            c"-kOneSecond",
            c"(ticks_now - kOneSecond) - ticks_now",
            c"../../test/unittests/base/platform/time-unittest.cc",
            180
        );
        expect_eq_2!(
            one_second.p(),
            Ptr::to(&mut ticks_now.add(one_second).sub(ticks_now)),
            TimeDelta,
            TimeDelta,
            c"kOneSecond",
            c"(ticks_now + kOneSecond) - ticks_now",
            c"../../test/unittests/base/platform/time-unittest.cc",
            181
        );
    }
}

pub static TIME_DELTA_DISABLED_OVERFLOWS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_time_delta_disabled_overflows_test_test_info() {
    *TIME_DELTA_DISABLED_OVERFLOWS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TimeDelta".p(), rt::zeroed!(allocator<i8>))).0),
            c"DISABLED_Overflows".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/time-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    127,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                127,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                127,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTimeDeltaDISABLEDOverflowsTest>(
                    TestFactoryImpl::<TimeDeltaDISABLEDOverflowsTest>::new_time_delta_disabled_overflows_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TimeDeltaDISABLEDOverflowsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TIME_DELTA_DISABLED_OVERFLOWS_TEST_VTABLE));
        // TODO(v8-team): Import support for overflow from Chromium's base.
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TimeDeltaDISABLEDOverflowsTestVtable {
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
pub struct TimeDeltaFromAndInTest {
    pub base: Test,
}

rt::derives!(TimeDeltaFromAndInTest, base: Test);

impl TimeDeltaFromAndInTest {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_days(2)),
            Ptr::to(&mut TimeDelta::from_hours(48)),
            TimeDelta,
            TimeDelta,
            c"TimeDelta::FromDays(2)",
            c"TimeDelta::FromHours(48)",
            c"../../test/unittests/base/platform/time-unittest.cc",
            185
        );
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_hours(3)),
            Ptr::to(&mut TimeDelta::from_minutes(180)),
            TimeDelta,
            TimeDelta,
            c"TimeDelta::FromHours(3)",
            c"TimeDelta::FromMinutes(180)",
            c"../../test/unittests/base/platform/time-unittest.cc",
            186
        );
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_minutes(2)),
            Ptr::to(&mut TimeDelta::from_seconds(120)),
            TimeDelta,
            TimeDelta,
            c"TimeDelta::FromMinutes(2)",
            c"TimeDelta::FromSeconds(120)",
            c"../../test/unittests/base/platform/time-unittest.cc",
            187
        );
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_seconds(2)),
            Ptr::to(&mut TimeDelta::from_milliseconds(2000)),
            TimeDelta,
            TimeDelta,
            c"TimeDelta::FromSeconds(2)",
            c"TimeDelta::FromMilliseconds(2000)",
            c"../../test/unittests/base/platform/time-unittest.cc",
            188
        );
        expect_eq!(
            Ptr::to(&mut TimeDelta::from_milliseconds(2)),
            Ptr::to(&mut TimeDelta::from_microseconds(2000)),
            TimeDelta,
            TimeDelta,
            c"TimeDelta::FromMilliseconds(2)",
            c"TimeDelta::FromMicroseconds(2000)",
            c"../../test/unittests/base/platform/time-unittest.cc",
            189
        );
        expect_eq!(
            Ptr::to(&mut 13),
            Ptr::to(&mut TimeDelta::from_days(13).in_days()),
            i32,
            i32,
            c"static_cast<int>(13)",
            c"TimeDelta::FromDays(13).InDays()",
            c"../../test/unittests/base/platform/time-unittest.cc",
            190
        );
        expect_eq!(
            Ptr::to(&mut 13),
            Ptr::to(&mut TimeDelta::from_hours(13).in_hours()),
            i32,
            i32,
            c"static_cast<int>(13)",
            c"TimeDelta::FromHours(13).InHours()",
            c"../../test/unittests/base/platform/time-unittest.cc",
            191
        );
        expect_eq!(
            Ptr::to(&mut 13),
            Ptr::to(&mut TimeDelta::from_minutes(13).in_minutes()),
            i32,
            i32,
            c"static_cast<int>(13)",
            c"TimeDelta::FromMinutes(13).InMinutes()",
            c"../../test/unittests/base/platform/time-unittest.cc",
            192
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"static_cast<int64_t>(13)".p(), c"TimeDelta::FromSeconds(13).InSeconds()".p(), 13, TimeDelta::from_seconds(13).in_seconds()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".p(),
                        193,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_double_eq!(
            13.0,
            TimeDelta::from_seconds(13).in_seconds_f(),
            c"13.0",
            c"TimeDelta::FromSeconds(13).InSecondsF()",
            c"../../test/unittests/base/platform/time-unittest.cc",
            194
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"static_cast<int64_t>(13)".p(), c"TimeDelta::FromMilliseconds(13).InMilliseconds()".p(), 13, TimeDelta::from_milliseconds(13).in_milliseconds()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".p(),
                        196,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_double_eq!(
            13.0,
            TimeDelta::from_milliseconds(13).in_milliseconds_f(),
            c"13.0",
            c"TimeDelta::FromMilliseconds(13).InMillisecondsF()",
            c"../../test/unittests/base/platform/time-unittest.cc",
            197
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"static_cast<int64_t>(13)".p(), c"TimeDelta::FromMicroseconds(13).InMicroseconds()".p(), 13, TimeDelta::from_microseconds(13).in_microseconds()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/platform/time-unittest.cc".p(),
                    199,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TIME_DELTA_FROM_AND_IN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_time_delta_from_and_in_test_test_info() {
    *TIME_DELTA_FROM_AND_IN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TimeDelta".p(), rt::zeroed!(allocator<i8>))).0),
            c"FromAndIn".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/time-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    184,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                184,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                184,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTimeDeltaFromAndInTest>(TestFactoryImpl::<
                    TimeDeltaFromAndInTest,
                >::new_time_delta_from_and_in_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TimeDeltaFromAndInTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TIME_DELTA_FROM_AND_IN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TimeDeltaFromAndInTestVtable {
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
pub struct TimeMaxTest {
    pub base: Test,
}

rt::derives!(TimeMaxTest, base: Test);

impl TimeMaxTest {
    pub unsafe fn test_body(&self) {
        let max = TimeBase::<Time>::max();
        expect_true!(max.is_max(), c"../../test/unittests/base/platform/time-unittest.cc", c"max.IsMax()", 215);
        expect_eq!(
            max.p(),
            Ptr::to(&mut TimeBase::<Time>::max()),
            Time,
            Time,
            c"max",
            c"Time::Max()",
            c"../../test/unittests/base/platform/time-unittest.cc",
            216
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_gt_time(c"max".p(), c"Time::Now()".p(), max.p(), Ptr::to(&mut Time::now())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".p(),
                        217,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_gt_time(c"max".p(), c"Time()".p(), max.p(), Ptr::to(&mut Time::new())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/platform/time-unittest.cc".p(),
                    218,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TIME_MAX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_time_max_test_test_info() {
    *TIME_MAX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Time".p(), rt::zeroed!(allocator<i8>))).0),
            c"Max".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/time-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    213,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                213,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                213,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTimeMaxTest>(
                    TestFactoryImpl::<TimeMaxTest>::new_time_max_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TimeMaxTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TIME_MAX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TimeMaxTestVtable {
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
pub struct TimeMaxConversionsTest {
    pub base: Test,
}

rt::derives!(TimeMaxConversionsTest, base: Test);

impl TimeMaxConversionsTest {
    pub unsafe fn test_body(&self) {
        let t = TimeBase::<Time>::max();
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_isize(c"std::numeric_limits<int64_t>::max()".p(), c"t.ToInternalValue()".p(), isize::MAX, t.to_internal_value()));
        if !gtest_ar.to_bool() {
            rt::object!(t_2 = Message::construct());
            rt::object!(
                t_3 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/platform/time-unittest.cc".p(),
                    223,
                    gtest_ar.failure_message()
                )
            );
            t_3.assign(t_2);
        }
    }
}

pub static TIME_MAX_CONVERSIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_time_max_conversions_test_test_info() {
    *TIME_MAX_CONVERSIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Time".p(), rt::zeroed!(allocator<i8>))).0),
            c"MaxConversions".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/time-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    221,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                221,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                221,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTimeMaxConversionsTest>(TestFactoryImpl::<
                    TimeMaxConversionsTest,
                >::new_time_max_conversions_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TimeMaxConversionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TIME_MAX_CONVERSIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TimeMaxConversionsTestVtable {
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
pub struct TimeJsTimeTest {
    pub base: Test,
}

rt::derives!(TimeJsTimeTest, base: Test);

impl TimeJsTimeTest {
    pub unsafe fn test_body(&self) {
        let t = Time::from_js_time(700000.3);
        expect_double_eq_2!(
            700000.3,
            t.to_js_time(),
            c"700000.3",
            c"t.ToJsTime()",
            c"../../test/unittests/base/platform/time-unittest.cc",
            257
        );
    }
}

pub static TIME_JS_TIME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_time_js_time_test_test_info() {
    *TIME_JS_TIME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Time".p(), rt::zeroed!(allocator<i8>))).0),
            c"JsTime".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/time-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    255,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                255,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                255,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTimeJsTimeTest>(
                    TestFactoryImpl::<TimeJsTimeTest>::new_time_js_time_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TimeJsTimeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TIME_JS_TIME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TimeJsTimeTestVtable {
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
pub struct TimeTimespecTest {
    pub base: Test,
}

rt::derives!(TimeTimespecTest, base: Test);

impl TimeTimespecTest {
    pub unsafe fn test_body(&self) {
        let null = Time::new();
        expect_true!(null.is_null(), c"../../test/unittests/base/platform/time-unittest.cc", c"null.IsNull()", 264);
        expect_eq!(
            null.p(),
            Ptr::to(&mut Time::from_timespec(null.to_timespec())),
            Time,
            Time,
            c"null",
            c"Time::FromTimespec(null.ToTimespec())",
            c"../../test/unittests/base/platform/time-unittest.cc",
            265
        );
        let now = Time::now();
        expect_eq!(
            now.p(),
            Ptr::to(&mut Time::from_timespec(now.to_timespec())),
            Time,
            Time,
            c"now",
            c"Time::FromTimespec(now.ToTimespec())",
            c"../../test/unittests/base/platform/time-unittest.cc",
            267
        );
        let now_sys = Time::now_from_system_time();
        expect_eq!(
            now_sys.p(),
            Ptr::to(&mut Time::from_timespec(now_sys.to_timespec())),
            Time,
            Time,
            c"now_sys",
            c"Time::FromTimespec(now_sys.ToTimespec())",
            c"../../test/unittests/base/platform/time-unittest.cc",
            269
        );
        let unix_epoch = Time::unix_epoch();
        expect_eq!(
            unix_epoch.p(),
            Ptr::to(&mut Time::from_timespec(unix_epoch.to_timespec())),
            Time,
            Time,
            c"unix_epoch",
            c"Time::FromTimespec(unix_epoch.ToTimespec())",
            c"../../test/unittests/base/platform/time-unittest.cc",
            271
        );
        let max = TimeBase::<Time>::max();
        expect_true!(max.is_max(), c"../../test/unittests/base/platform/time-unittest.cc", c"max.IsMax()", 273);
        expect_eq_2!(
            max.p(),
            Ptr::to(&mut Time::from_timespec(max.to_timespec())),
            Time,
            Time,
            c"max",
            c"Time::FromTimespec(max.ToTimespec())",
            c"../../test/unittests/base/platform/time-unittest.cc",
            274
        );
    }
}

pub static TIME_TIMESPEC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_time_timespec_test_test_info() {
    *TIME_TIMESPEC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Time".p(), rt::zeroed!(allocator<i8>))).0),
            c"Timespec".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/time-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    262,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                262,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                262,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTimeTimespecTest>(
                    TestFactoryImpl::<TimeTimespecTest>::new_time_timespec_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TimeTimespecTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TIME_TIMESPEC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TimeTimespecTestVtable {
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
pub struct TimeTimevalTest {
    pub base: Test,
}

rt::derives!(TimeTimevalTest, base: Test);

impl TimeTimevalTest {
    pub unsafe fn test_body(&self) {
        let null = Time::new();
        expect_true!(null.is_null(), c"../../test/unittests/base/platform/time-unittest.cc", c"null.IsNull()", 280);
        expect_eq!(
            null.p(),
            Ptr::to(&mut Time::from_timeval(null.to_timeval())),
            Time,
            Time,
            c"null",
            c"Time::FromTimeval(null.ToTimeval())",
            c"../../test/unittests/base/platform/time-unittest.cc",
            281
        );
        let now = Time::now();
        expect_eq!(
            now.p(),
            Ptr::to(&mut Time::from_timeval(now.to_timeval())),
            Time,
            Time,
            c"now",
            c"Time::FromTimeval(now.ToTimeval())",
            c"../../test/unittests/base/platform/time-unittest.cc",
            283
        );
        let now_sys = Time::now_from_system_time();
        expect_eq!(
            now_sys.p(),
            Ptr::to(&mut Time::from_timeval(now_sys.to_timeval())),
            Time,
            Time,
            c"now_sys",
            c"Time::FromTimeval(now_sys.ToTimeval())",
            c"../../test/unittests/base/platform/time-unittest.cc",
            285
        );
        let unix_epoch = Time::unix_epoch();
        expect_eq!(
            unix_epoch.p(),
            Ptr::to(&mut Time::from_timeval(unix_epoch.to_timeval())),
            Time,
            Time,
            c"unix_epoch",
            c"Time::FromTimeval(unix_epoch.ToTimeval())",
            c"../../test/unittests/base/platform/time-unittest.cc",
            287
        );
        let max = TimeBase::<Time>::max();
        expect_true!(max.is_max(), c"../../test/unittests/base/platform/time-unittest.cc", c"max.IsMax()", 289);
        expect_eq_2!(
            max.p(),
            Ptr::to(&mut Time::from_timeval(max.to_timeval())),
            Time,
            Time,
            c"max",
            c"Time::FromTimeval(max.ToTimeval())",
            c"../../test/unittests/base/platform/time-unittest.cc",
            290
        );
    }
}

pub static TIME_TIMEVAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_time_timeval_test_test_info() {
    *TIME_TIMEVAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Time".p(), rt::zeroed!(allocator<i8>))).0),
            c"Timeval".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/time-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    278,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                278,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                278,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTimeTimevalTest>(
                    TestFactoryImpl::<TimeTimevalTest>::new_time_timeval_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TimeTimevalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TIME_TIMEVAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: TimeTimevalTestVtable {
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

pub unsafe fn resolution_test_time(now: Option<unsafe fn() -> Time>, target_granularity: TimeDelta) {
    // We're trying to measure that intervals increment in a VERY small amount
    // of time -- according to the specified target granularity. Unfortunately,
    // if we happen to have a context switch in the middle of our test, the
    // context switch could easily exceed our limit. So, we iterate on this
    // several times. As long as we're able to detect the fine-granularity
    // timers at least once, then the test has succeeded.
    let timer = ElapsedTimer::new();
    timer.start();
    let mut delta = TimeDelta::new();
    loop {
        {
            let start: Time = rt::known(now)();
            let mut now_2 = start;
            // Loop until we can detect that the clock has changed. Non-HighRes timers
            // will increment in chunks, i.e. 15ms. By spinning until we see a clock
            // change, we detect the minimum time between measurements.
            loop {
                now_2 = rt::known(now)();
                delta = now_2.sub(start);
                if !le_2(now_2.cmp(start.base), CmpUnspecifiedParam { _empty: 0 }) {
                    break;
                }
            }
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_isize(c"static_cast<int64_t>(0)".p(), c"delta.InMicroseconds()".p(), Ptr::to(&mut 0), Ptr::to(&mut delta.in_microseconds())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".p(),
                        337,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !(gt_strong_ordering_2(delta.cmp(target_granularity), CmpUnspecifiedParam { _empty: 0 })
            && !timer.has_expired(EXPIRATION_TIMEOUT))
        {
            break;
        }
    }
    rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_time_delta(c"delta".p(), c"target_granularity".p(), delta.p(), target_granularity.p()));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                339,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

pub unsafe fn resolution_test_time_ticks(now: Option<unsafe fn() -> TimeTicks>, target_granularity: TimeDelta) {
    // We're trying to measure that intervals increment in a VERY small amount
    // of time -- according to the specified target granularity. Unfortunately,
    // if we happen to have a context switch in the middle of our test, the
    // context switch could easily exceed our limit. So, we iterate on this
    // several times. As long as we're able to detect the fine-granularity
    // timers at least once, then the test has succeeded.
    let timer = ElapsedTimer::new();
    timer.start();
    let mut delta = TimeDelta::new();
    loop {
        {
            let start: TimeTicks = rt::known(now)();
            let mut now_2 = start;
            // Loop until we can detect that the clock has changed. Non-HighRes timers
            // will increment in chunks, i.e. 15ms. By spinning until we see a clock
            // change, we detect the minimum time between measurements.
            loop {
                now_2 = rt::known(now)();
                delta = now_2.sub(start);
                if !le_2(now_2.cmp(start.base), CmpUnspecifiedParam { _empty: 0 }) {
                    break;
                }
            }
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_isize(c"static_cast<int64_t>(0)".p(), c"delta.InMicroseconds()".p(), Ptr::to(&mut 0), Ptr::to(&mut delta.in_microseconds())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".p(),
                        337,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !(gt_strong_ordering_2(delta.cmp(target_granularity), CmpUnspecifiedParam { _empty: 0 })
            && !timer.has_expired(EXPIRATION_TIMEOUT))
        {
            break;
        }
    }
    rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_time_delta(c"delta".p(), c"target_granularity".p(), delta.p(), target_granularity.p()));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                339,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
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

rt::derives!(TimeNowResolutionTest, base: Test);

impl TimeNowResolutionTest {
    pub unsafe fn test_body(&self) {
        // We assume that Time::now() has at least 16ms resolution.
        resolution_test_time(Some(Time::now), TARGET_GRANULARITY);
    }
}

pub static TIME_NOW_RESOLUTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_time_now_resolution_test_test_info() {
    *TIME_NOW_RESOLUTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Time".p(), rt::zeroed!(allocator<i8>))).0),
            c"NowResolution".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/time-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    345,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                345,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                345,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTimeNowResolutionTest>(TestFactoryImpl::<
                    TimeNowResolutionTest,
                >::new_time_now_resolution_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

/// We assume that Time::now() has at least 16ms resolution.
pub const TARGET_GRANULARITY: TimeDelta = TimeDelta { delta: 16000 };

impl TimeNowResolutionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TIME_NOW_RESOLUTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TimeNowResolutionTestVtable {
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
pub struct TimeTicksNowResolutionTest {
    pub base: Test,
}

rt::derives!(TimeTicksNowResolutionTest, base: Test);

impl TimeTicksNowResolutionTest {
    pub unsafe fn test_body(&self) {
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

pub static TIME_TICKS_NOW_RESOLUTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_time_ticks_now_resolution_test_test_info() {
    *TIME_TICKS_NOW_RESOLUTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TimeTicks".p(), rt::zeroed!(allocator<i8>))).0),
            c"NowResolution".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/time-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    352,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                352,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                352,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTimeTicksNowResolutionTest>(
                    TestFactoryImpl::<TimeTicksNowResolutionTest>::new_time_ticks_now_resolution_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TimeTicksNowResolutionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TIME_TICKS_NOW_RESOLUTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TimeTicksNowResolutionTestVtable {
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
pub struct TimeTicksIsMonotonicTest {
    pub base: Test,
}

rt::derives!(TimeTicksIsMonotonicTest, base: Test);

impl TimeTicksIsMonotonicTest {
    pub unsafe fn test_body(&self) {
        let mut previous_ticks = TimeTicks::new();
        let timer = ElapsedTimer::new();
        timer.start();
        while !timer.has_expired(TimeDelta::from_milliseconds(100)) {
            let ticks = TimeTicks::now();
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_time_ticks(c"ticks".p(), c"previous_ticks".p(), ticks.p(), previous_ticks.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/platform/time-unittest.cc".p(),
                            368,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_ge!(
                Ptr::to(&mut ticks.sub(previous_ticks).in_microseconds()),
                Ptr::to(&mut 0),
                c"(ticks - previous_ticks).InMicroseconds()",
                c"0",
                c"../../test/unittests/base/platform/time-unittest.cc",
                369
            );
            previous_ticks = ticks;
        }
    }
}

pub static TIME_TICKS_IS_MONOTONIC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_time_ticks_is_monotonic_test_test_info() {
    *TIME_TICKS_IS_MONOTONIC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TimeTicks".p(), rt::zeroed!(allocator<i8>))).0),
            c"IsMonotonic".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/time-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    362,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                362,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                362,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTimeTicksIsMonotonicTest>(TestFactoryImpl::<
                    TimeTicksIsMonotonicTest,
                >::new_time_ticks_is_monotonic_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TimeTicksIsMonotonicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TIME_TICKS_IS_MONOTONIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: TimeTicksIsMonotonicTestVtable {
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

pub unsafe fn sleep(wait_time: TimeDelta) {
    let waiter = ElapsedTimer::new();
    waiter.start();
    while !waiter.has_expired(wait_time) {
        OS::sleep(TimeDelta::from_milliseconds(1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElapsedTimerStartStopTest {
    pub base: Test,
}

rt::derives!(ElapsedTimerStartStopTest, base: Test);

impl ElapsedTimerStartStopTest {
    pub unsafe fn test_body(&self) {
        let wait_time = TimeDelta::from_milliseconds(100);
        let noise = TimeDelta::from_milliseconds(200);
        let timer = ElapsedTimer::new();
        rt::dcheck!(!timer.is_started());
        timer.start();
        rt::dcheck!(timer.is_started());
        sleep(wait_time);
        let mut delta = timer.elapsed();
        rt::dcheck!(timer.is_started());
        expect_ge!(delta.p(), wait_time.p(), c"delta", c"wait_time", 396);
        expect_lt!(delta.p(), Ptr::to(&mut wait_time.add(noise)), 397);
        // DCHECK(!timer.IsPaused());
        timer.pause();
        // DCHECK(timer.IsPaused());
        sleep(wait_time);
        timer.resume();
        rt::dcheck!(timer.is_started());
        delta = timer.elapsed();
        // DCHECK(!timer.IsPaused());
        timer.pause();
        // DCHECK(timer.IsPaused());
        expect_ge!(delta.p(), wait_time.p(), c"delta", c"wait_time", 410);
        expect_lt!(delta.p(), Ptr::to(&mut wait_time.add(noise)), 411);
        sleep(wait_time);
        timer.resume();
        // DCHECK(!timer.IsPaused());
        rt::dcheck!(timer.is_started());
        delta = timer.elapsed();
        expect_ge!(delta.p(), wait_time.p(), c"delta", c"wait_time", 418);
        expect_lt!(delta.p(), Ptr::to(&mut wait_time.add(noise)), 419);
        timer.stop();
        rt::dcheck!(!timer.is_started());
    }
}

pub static ELAPSED_TIMER_START_STOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_elapsed_timer_start_stop_test_test_info() {
    *ELAPSED_TIMER_START_STOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ElapsedTimer".p(), rt::zeroed!(allocator<i8>))).0),
            c"StartStop".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/time-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    384,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                384,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                384,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrElapsedTimerStartStopTest>(
                    TestFactoryImpl::<ElapsedTimerStartStopTest>::new_elapsed_timer_start_stop_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ElapsedTimerStartStopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ELAPSED_TIMER_START_STOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: ElapsedTimerStartStopTestVtable {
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
pub struct ElapsedTimerStartStopArgsTest {
    pub base: Test,
}

rt::derives!(ElapsedTimerStartStopArgsTest, base: Test);

impl ElapsedTimerStartStopArgsTest {
    pub unsafe fn test_body(&self) {
        let wait_time = TimeDelta::from_milliseconds(100);
        let timer1 = ElapsedTimer::new();
        let timer2 = ElapsedTimer::new();
        rt::dcheck!(!timer1.is_started());
        rt::dcheck!(!timer2.is_started());
        let mut now = TimeTicks::now();
        timer1.start_with_now(now);
        timer2.start_with_now(now);
        rt::dcheck!(timer1.is_started());
        rt::dcheck!(timer2.is_started());
        sleep(wait_time);
        now = TimeTicks::now();
        let mut delta1 = timer1.elapsed_with_now(now);
        sleep(wait_time);
        let mut delta2 = timer2.elapsed_with_now(now);
        rt::dcheck!(timer1.is_started());
        rt::dcheck!(timer2.is_started());
        expect_ge!(delta1.p(), delta2.p(), c"delta1", c"delta2", 445);
        sleep(wait_time);
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_time_delta(c"delta1".p(), c"timer2.Elapsed()".p(), delta1.p(), Ptr::to(&mut timer2.elapsed())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".p(),
                        447,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let now2 = TimeTicks::now();
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_time_delta(c"timer1.Elapsed(now)".p(), c"timer1.Elapsed(now2)".p(), Ptr::to(&mut timer1.elapsed_with_now(now)), Ptr::to(&mut timer1.elapsed_with_now(now2))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".p(),
                        450,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_time_delta(c"delta1".p(), c"timer1.Elapsed(now2)".p(), delta1.p(), Ptr::to(&mut timer1.elapsed_with_now(now2))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".p(),
                        451,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_time_delta(c"delta2".p(), c"timer2.Elapsed(now2)".p(), delta2.p(), Ptr::to(&mut timer2.elapsed_with_now(now2))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".p(),
                        452,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_ge!(
            Ptr::to(&mut timer1.elapsed_with_now(now2)),
            Ptr::to(&mut timer2.elapsed_with_now(now2)),
            c"timer1.Elapsed(now2)",
            c"timer2.Elapsed(now2)",
            453
        );
        now = TimeTicks::now();
        timer1.pause_with_now(now);
        timer2.pause_with_now(now);
        // DCHECK(timer1.IsPaused());
        // DCHECK(timer2.IsPaused());
        sleep(wait_time);
        now = TimeTicks::now();
        timer1.resume_with_now(now);
        // DCHECK(!timer1.IsPaused());
        // DCHECK(timer2.IsPaused());
        sleep(wait_time);
        timer2.resume_with_now(now);
        // DCHECK(!timer1.IsPaused());
        // DCHECK(!timer2.IsPaused());
        rt::dcheck!(timer1.is_started());
        rt::dcheck!(timer2.is_started());
        delta1 = timer1.elapsed_with_now(now);
        sleep(wait_time);
        delta2 = timer2.elapsed_with_now(now);
        expect_ge!(delta1.p(), delta2.p(), c"delta1", c"delta2", 476);
        timer1.stop();
        timer2.stop();
        rt::dcheck!(!timer1.is_started());
        rt::dcheck!(!timer2.is_started());
    }
}

pub static ELAPSED_TIMER_START_STOP_ARGS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_elapsed_timer_start_stop_args_test_test_info() {
    *ELAPSED_TIMER_START_STOP_ARGS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ElapsedTimer".p(), rt::zeroed!(allocator<i8>))).0),
            c"StartStopArgs".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/time-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    425,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                425,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                425,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrElapsedTimerStartStopArgsTest>(
                    TestFactoryImpl::<ElapsedTimerStartStopArgsTest>::new_elapsed_timer_start_stop_args_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ElapsedTimerStartStopArgsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ELAPSED_TIMER_START_STOP_ARGS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: ElapsedTimerStartStopArgsTestVtable {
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
pub struct ThreadTicksThreadNowTest {
    pub base: Test,
}

rt::derives!(ThreadTicksThreadNowTest, base: Test);

impl ThreadTicksThreadNowTest {
    pub unsafe fn test_body(&self) {
        if ThreadTicks::is_supported() {
            let mut end = TimeTicks::new();
            let begin = TimeTicks::now();
            let mut end_thread = ThreadTicks::new();
            let begin_thread = ThreadTicks::now();
            let mut delta = TimeDelta::new();
            // Make sure that ThreadNow value is non-zero.
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_gt_thread_ticks(c"begin_thread".p(), c"ThreadTicks()".p(), begin_thread.p(), Ptr::to(&mut ThreadTicks::new())));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/platform/time-unittest.cc".p(),
                            496,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            let mut iterations_count: i32 = 0;
            let limit_ms: i32 = 10;
            let limit_us = limit_ms * 1000;
            // Some systems have low resolution thread timers, this code makes sure
            // that thread time has progressed by at least one tick.
            // Limit waiting to 10ms to prevent infinite loops.
            while ThreadTicks::now().eq(begin_thread.base)
                && TimeTicks::now().sub(begin).in_microseconds() < limit_us as isize
            {}
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_gt_thread_ticks(c"ThreadTicks::Now()".p(), c"begin_thread".p(), Ptr::to(&mut ThreadTicks::now()), begin_thread.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/platform/time-unittest.cc".p(),
                            515,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            loop {
                {
                    // Sleep for 10 milliseconds to get the thread de-scheduled.
                    OS::sleep(TimeDelta::from_milliseconds(limit_ms as isize));
                    end_thread = ThreadTicks::now();
                    end = TimeTicks::now();
                    delta = end.sub(begin);
                    let mut gtest_ar = rt::room!(AssertionResult);
                    iterations_count = iterations_count.wrapping_add(1);
                    cmp_helper_le_i32_i32(
                        gtest_ar.p(),
                        c"++iterations_count".p(),
                        c"2".p(),
                        iterations_count.p(),
                        Ptr::to(&mut 2),
                    );
                    let _gtest_ar = rt::guard(gtest_ar.p());
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                                523,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                if delta.in_microseconds() >= limit_us as isize {
                    break;
                }
            } // Make sure that the OS did sleep for at least 10 ms.
            let delta_thread = end_thread.sub(begin_thread);
            // Make sure that some thread time have elapsed.
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_gt_isize_i32(c"delta_thread.InMicroseconds()".p(), c"0".p(), Ptr::to(&mut delta_thread.in_microseconds()), Ptr::to(&mut 0)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/platform/time-unittest.cc".p(),
                            528,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // But the thread time is at least 9ms less than clock time.
            let difference = delta.sub(delta_thread);
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_isize(c"difference.InMicroseconds()".p(), c"limit_us * 9 / 10".p(), Ptr::to(&mut difference.in_microseconds()), Ptr::to(&mut (limit_us * 9 / 10))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".p(),
                        531,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }
}

pub static THREAD_TICKS_THREAD_NOW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_thread_ticks_thread_now_test_test_info() {
    *THREAD_TICKS_THREAD_NOW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTicks".p(), rt::zeroed!(allocator<i8>))).0),
            c"ThreadNow".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/time-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    489,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                489,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/time-unittest.cc".p(),
                489,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrThreadTicksThreadNowTest>(TestFactoryImpl::<
                    ThreadTicksThreadNowTest,
                >::new_thread_ticks_thread_now_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ThreadTicksThreadNowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREAD_TICKS_THREAD_NOW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: ThreadTicksThreadNowTestVtable {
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
