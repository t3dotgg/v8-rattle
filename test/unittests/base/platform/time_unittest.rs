// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/platform/time-unittest.cc

use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4,
    __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_ff42_cff42, make_unique_T_712, unique_ptr_09aa, unique_ptr_1552, unique_ptr_1d01, unique_ptr_2665,
    unique_ptr_3400, unique_ptr_3a9a, unique_ptr_64b7, unique_ptr_8024, unique_ptr_TestFactoryImpl_Time_JsTime_Test,
    unique_ptr_TestFactoryImpl_Time_Max_Test, unique_ptr_b033, unique_ptr_b425, unique_ptr_cc6b, unique_ptr_e6a2,
    unique_ptr_f0e2,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::{ThreadTicks, Time, TimeBase, TimeDelta, TimeTicks, op_add, op_add_TimeTicks_ref};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGE_TimeDelta_TimeDelta, CmpHelperGE_TimeTicks_TimeTicks, CmpHelperGE_isize_i32,
    CmpHelperGT_ThreadTicks_ThreadTicks, CmpHelperGT_TimeDelta_TimeDelta, CmpHelperGT_Time_Time, CmpHelperGT_isize_i32,
    CmpHelperLE_TimeDelta_TimeDelta, CmpHelperLE_i32_i32, CmpHelperLT_TimeDelta_TimeDelta,
    CmpHelperNE_TimeDelta_TimeDelta, CmpHelperNE_isize_isize,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, CmpHelperFloatingPointEQ_f64, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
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
pub struct TimeDelta_ZeroMinMax_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDelta_ZeroMinMax_Test_vtable {
    pub destroy: unsafe fn(*mut TimeDelta_ZeroMinMax_Test),
    pub delete: unsafe fn(*mut TimeDelta_ZeroMinMax_Test),
    pub SetUp: unsafe fn(*mut TimeDelta_ZeroMinMax_Test),
    pub TearDown: unsafe fn(*mut TimeDelta_ZeroMinMax_Test),
    pub TestBody: unsafe fn(*mut TimeDelta_ZeroMinMax_Test),
    pub Setup: unsafe fn(*mut TimeDelta_ZeroMinMax_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TimeDelta_ZeroMinMax_Test_VTABLE: rt::Const<(rt::VTable<TimeDelta_ZeroMinMax_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TimeDelta_ZeroMinMax_Test_vtable {
            destroy: TimeDelta_ZeroMinMax_Test::dtor,
            delete: |p0| unsafe {
                TimeDelta_ZeroMinMax_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TimeDelta_ZeroMinMax_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TimeDelta_ZeroMinMax_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let kMax = TimeDelta { delta_: isize::MAX };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"kMax".as_ptr(),
                c"TimeDelta::FromDays(100 * 365)".as_ptr(),
                &raw const kMax,
                &TimeDelta::FromDays(100 * 365),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let kMin = TimeDelta { delta_: isize::MIN };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"kMin".as_ptr(),
                c"TimeDelta::FromDays(-100 * 365)".as_ptr(),
                &raw const kMin,
                &TimeDelta::FromDays(-100 * 365),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TimeDelta_ZeroMinMax_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TimeDelta_ZeroMinMax_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TimeDelta_ZeroMinMax_Test_test_info_() {
    *TimeDelta_ZeroMinMax_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2665);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TimeDelta".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ZeroMinMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                27,
            ),
            unique_ptr_2665::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TimeDelta_ZeroMinMax_Test>>(TestFactoryImpl::<
                    TimeDelta_ZeroMinMax_Test,
                >::internal_new_00592(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TimeDelta_ZeroMinMax_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDelta_MaxConversions_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDelta_MaxConversions_Test_vtable {
    pub destroy: unsafe fn(*mut TimeDelta_MaxConversions_Test),
    pub delete: unsafe fn(*mut TimeDelta_MaxConversions_Test),
    pub SetUp: unsafe fn(*mut TimeDelta_MaxConversions_Test),
    pub TearDown: unsafe fn(*mut TimeDelta_MaxConversions_Test),
    pub TestBody: unsafe fn(*mut TimeDelta_MaxConversions_Test),
    pub Setup: unsafe fn(*mut TimeDelta_MaxConversions_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TimeDelta_MaxConversions_Test_VTABLE: rt::Const<(rt::VTable<TimeDelta_MaxConversions_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TimeDelta_MaxConversions_Test_vtable {
            destroy: TimeDelta_MaxConversions_Test::dtor,
            delete: |p0| unsafe {
                TimeDelta_MaxConversions_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TimeDelta_MaxConversions_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TimeDelta_MaxConversions_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // static_assert also confirms constexpr works as intended.
        let kMax = TimeDelta { delta_: isize::MAX };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kMax.InDays()".as_ptr(),
                c"std::numeric_limits<int>::max()".as_ptr(),
                &TimeDelta::InDays(&raw const kMax),
                &i32::MAX,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kMax.InHours()".as_ptr(),
                c"std::numeric_limits<int>::max()".as_ptr(),
                &TimeDelta::InHours(&raw const kMax),
                &i32::MAX,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kMax.InMinutes()".as_ptr(),
                c"std::numeric_limits<int>::max()".as_ptr(),
                &TimeDelta::InMinutes(&raw const kMax),
                &i32::MAX,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"kMax.InSecondsF()".as_ptr(),
                c"std::numeric_limits<double>::infinity()".as_ptr(),
                &TimeDelta::InSecondsF(&raw const kMax),
                &f64::INFINITY,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"kMax.InSeconds()".as_ptr(),
                c"std::numeric_limits<int64_t>::max()".as_ptr(),
                TimeDelta::InSeconds(&raw const kMax),
                isize::MAX,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"kMax.InMillisecondsF()".as_ptr(),
                c"std::numeric_limits<double>::infinity()".as_ptr(),
                &TimeDelta::InMillisecondsF(&raw const kMax),
                &f64::INFINITY,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"kMax.InMilliseconds()".as_ptr(),
                c"std::numeric_limits<int64_t>::max()".as_ptr(),
                TimeDelta::InMilliseconds(&raw const kMax),
                isize::MAX,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"kMax.InMillisecondsRoundedUp()".as_ptr(),
                c"std::numeric_limits<int64_t>::max()".as_ptr(),
                TimeDelta::InMillisecondsRoundedUp(&raw const kMax),
                isize::MAX,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        // TODO(v8-team): Import overflow support from Chromium's base.

        // EXPECT_TRUE(TimeDelta::FromDays(std::numeric_limits<int>::max()).IsMax());

        // EXPECT_TRUE(
        //     TimeDelta::FromHours(std::numeric_limits<int>::max()).IsMax());

        // EXPECT_TRUE(
        //     TimeDelta::FromMinutes(std::numeric_limits<int>::max()).IsMax());

        // constexpr int64_t max_int = std::numeric_limits<int64_t>::max();
        // constexpr int64_t min_int = std::numeric_limits<int64_t>::min();

        // EXPECT_TRUE(
        //     TimeDelta::FromSeconds(max_int / Time::kMicrosecondsPerSecond + 1)
        //         .IsMax());

        // EXPECT_TRUE(TimeDelta::FromMilliseconds(
        //                 max_int / Time::kMillisecondsPerSecond + 1)
        //                 .IsMax());

        // EXPECT_TRUE(TimeDelta::FromMicroseconds(max_int).IsMax());

        // EXPECT_TRUE(
        //     TimeDelta::FromSeconds(min_int / Time::kMicrosecondsPerSecond - 1)
        //         .IsMin());

        // EXPECT_TRUE(TimeDelta::FromMilliseconds(
        //                 min_int / Time::kMillisecondsPerSecond - 1)
        //                 .IsMin());

        // EXPECT_TRUE(TimeDelta::FromMicroseconds(min_int).IsMin());

        // EXPECT_TRUE(
        //     TimeDelta::FromMicroseconds(std::numeric_limits<int64_t>::min())
        //         .IsMin());
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TimeDelta_MaxConversions_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TimeDelta_MaxConversions_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TimeDelta_MaxConversions_Test_test_info_() {
    *TimeDelta_MaxConversions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a9a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TimeDelta".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MaxConversions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                44,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                44,
            ),
            unique_ptr_3a9a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TimeDelta_MaxConversions_Test>>(TestFactoryImpl::<
                    TimeDelta_MaxConversions_Test,
                >::internal_new_93a51(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TimeDelta_MaxConversions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDelta_NumericOperators_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDelta_NumericOperators_Test_vtable {
    pub destroy: unsafe fn(*mut TimeDelta_NumericOperators_Test),
    pub delete: unsafe fn(*mut TimeDelta_NumericOperators_Test),
    pub SetUp: unsafe fn(*mut TimeDelta_NumericOperators_Test),
    pub TearDown: unsafe fn(*mut TimeDelta_NumericOperators_Test),
    pub TestBody: unsafe fn(*mut TimeDelta_NumericOperators_Test),
    pub Setup: unsafe fn(*mut TimeDelta_NumericOperators_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TimeDelta_NumericOperators_Test_VTABLE: rt::Const<(rt::VTable<TimeDelta_NumericOperators_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TimeDelta_NumericOperators_Test_vtable {
            destroy: TimeDelta_NumericOperators_Test::dtor,
            delete: |p0| unsafe {
                TimeDelta_NumericOperators_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TimeDelta_NumericOperators_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TimeDelta_NumericOperators_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let i: i32 = 2;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(2000)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) * i)".as_ptr(),
                &TimeDelta::FromMilliseconds(2000),
                &TimeDelta::FromMilliseconds(1000).op_mul(i as isize),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(500)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) / i)".as_ptr(),
                &TimeDelta::FromMilliseconds(500),
                &TimeDelta::FromMilliseconds(1000).op_div(i as isize),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(2000)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) *= i)".as_ptr(),
                &TimeDelta::FromMilliseconds(2000),
                TimeDelta::op_mul_assign(&mut TimeDelta::FromMilliseconds(1000), i as isize),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(500)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) /= i)".as_ptr(),
                &TimeDelta::FromMilliseconds(500),
                TimeDelta::op_div_assign(&mut TimeDelta::FromMilliseconds(1000), i as isize),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        let i64_: isize = 2;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(2000)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) * i64)".as_ptr(),
                &TimeDelta::FromMilliseconds(2000),
                &TimeDelta::FromMilliseconds(1000).op_mul(i64_),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(500)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) / i64)".as_ptr(),
                &TimeDelta::FromMilliseconds(500),
                &TimeDelta::FromMilliseconds(1000).op_div(i64_),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(2000)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) *= i64)".as_ptr(),
                &TimeDelta::FromMilliseconds(2000),
                TimeDelta::op_mul_assign(&mut TimeDelta::FromMilliseconds(1000), i64_),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(500)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) /= i64)".as_ptr(),
                &TimeDelta::FromMilliseconds(500),
                TimeDelta::op_div_assign(&mut TimeDelta::FromMilliseconds(1000), i64_),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        114,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(2000)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) * 2)".as_ptr(),
                &TimeDelta::FromMilliseconds(2000),
                &TimeDelta::FromMilliseconds(1000).op_mul(2),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(500)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) / 2)".as_ptr(),
                &TimeDelta::FromMilliseconds(500),
                &TimeDelta::FromMilliseconds(1000).op_div(2),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(2000)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) *= 2)".as_ptr(),
                &TimeDelta::FromMilliseconds(2000),
                TimeDelta::op_mul_assign(&mut TimeDelta::FromMilliseconds(1000), 2),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(500)".as_ptr(),
                c"(TimeDelta::FromMilliseconds(1000) /= 2)".as_ptr(),
                &TimeDelta::FromMilliseconds(500),
                TimeDelta::op_div_assign(&mut TimeDelta::FromMilliseconds(1000), 2),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TimeDelta_NumericOperators_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TimeDelta_NumericOperators_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TimeDelta_NumericOperators_Test_test_info_() {
    *TimeDelta_NumericOperators_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f0e2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TimeDelta".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NumericOperators".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                95,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                95,
            ),
            unique_ptr_f0e2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TimeDelta_NumericOperators_Test>>(TestFactoryImpl::<
                    TimeDelta_NumericOperators_Test,
                >::internal_new_0b9ac(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TimeDelta_NumericOperators_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

/// TODO(v8-team): Import support for overflow from Chromium's base.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDelta_DISABLED_Overflows_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDelta_DISABLED_Overflows_Test_vtable {
    pub destroy: unsafe fn(*mut TimeDelta_DISABLED_Overflows_Test),
    pub delete: unsafe fn(*mut TimeDelta_DISABLED_Overflows_Test),
    pub SetUp: unsafe fn(*mut TimeDelta_DISABLED_Overflows_Test),
    pub TearDown: unsafe fn(*mut TimeDelta_DISABLED_Overflows_Test),
    pub TestBody: unsafe fn(*mut TimeDelta_DISABLED_Overflows_Test),
    pub Setup: unsafe fn(*mut TimeDelta_DISABLED_Overflows_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TimeDelta_DISABLED_Overflows_Test_VTABLE: rt::Const<
    (rt::VTable<TimeDelta_DISABLED_Overflows_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TimeDelta_DISABLED_Overflows_Test_vtable {
        destroy: TimeDelta_DISABLED_Overflows_Test::dtor,
        delete: |p0| unsafe {
            TimeDelta_DISABLED_Overflows_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TimeDelta_DISABLED_Overflows_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TimeDelta_DISABLED_Overflows_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Some sanity checks. static_assert's used were possible to verify constexpr
        // evaluation at the same time.
        let large_delta = TimeDelta::Max().op_sub(TimeDelta::FromMilliseconds(1));
        let large_negative = large_delta.op_neg();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"TimeDelta()".as_ptr(),
                c"large_negative".as_ptr(),
                &TimeDelta::new(),
                &raw const large_negative,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(large_delta.IsMax()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        138,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"large_delta.IsMax()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(large_negative.op_neg().IsMin()),
                expected_result: false,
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
                            __data_: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        139,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(-large_negative).IsMin()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        let kOneSecond = TimeDelta::FromSeconds(1);
        // Test +, -, * and / operators.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(large_delta.op_add(kOneSecond).IsMax()),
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
                            __data_: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        143,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(large_delta + kOneSecond).IsMax()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(large_negative.op_add(kOneSecond.op_neg()).IsMin()),
                expected_result: true,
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
                            __data_: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        144,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(large_negative + (-kOneSecond)).IsMin()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(large_negative.op_sub(kOneSecond).IsMin()),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        145,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(large_negative - kOneSecond).IsMin()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(large_delta.op_sub(kOneSecond.op_neg()).IsMax()),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        146,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(large_delta - (-kOneSecond)).IsMax()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(large_delta.op_mul(2).IsMax()),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        147,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(large_delta * 2).IsMax()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(large_delta.op_mul(-2).IsMin()),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, basic_string<i8>);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        148,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(large_delta * -2).IsMin()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        // Test +=, -=, *= and /= operators.
        let mut delta = large_delta;
        TimeDelta::op_add_assign(&raw mut delta, kOneSecond);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(delta.IsMax()),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, basic_string<i8>);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        153,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"delta.IsMax()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        delta = large_negative;
        TimeDelta::op_add_assign(&raw mut delta, kOneSecond.op_neg());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(delta.IsMin()),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, basic_string<i8>);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        156,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(delta).IsMin()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        delta = large_negative;
        TimeDelta::op_sub_assign(&raw mut delta, kOneSecond);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(delta.IsMin()),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, basic_string<i8>);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        160,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(delta).IsMin()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
        delta = large_delta;
        TimeDelta::op_sub_assign(&raw mut delta, kOneSecond.op_neg());
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(delta.IsMax()),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, basic_string<i8>);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        163,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"delta.IsMax()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        delta = large_delta;
        TimeDelta::op_mul_assign(&raw mut delta, 2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(delta.IsMax()),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, basic_string<i8>);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        167,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"delta.IsMax()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        // Test operations with Time and TimeTicks.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(op_add(large_delta, Time::Now()).base.IsMax()),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_59, Message);
                    rt::temp!(t_62, basic_string<i8>);
                    rt::temp!(t_61, AssertHelper);
                    Message::ctor(t_59.p());
                    let a_60 = t_59.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_61.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        170,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_62.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(large_delta + Time::Now()).IsMax()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_62.live()
                        }),
                    );
                    AssertHelper::op_assign(t_61.live(), a_60);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    op_add_TimeTicks_ref(large_delta, TimeTicks::Now()).base.IsMax(),
                ),
                expected_result: true,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_65, Message);
                    rt::temp!(t_68, basic_string<i8>);
                    rt::temp!(t_67, AssertHelper);
                    Message::ctor(t_65.p());
                    let a_66 = t_65.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_67.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        171,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_68.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(large_delta + TimeTicks::Now()).IsMax()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_68.live()
                        }),
                    );
                    AssertHelper::op_assign(t_67.live(), a_66);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    Time::Now().base.time_internal_op_add_TimeDelta_const_a10ed(large_delta).base.IsMax(),
                ),
                expected_result: true,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_69, Message);
                    rt::temp!(t_72, basic_string<i8>);
                    rt::temp!(t_71, AssertHelper);
                    Message::ctor(t_69.p());
                    let a_70 = t_69.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_71.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        172,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_72.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(Time::Now() + large_delta).IsMax()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_72.live()
                        }),
                    );
                    AssertHelper::op_assign(t_71.live(), a_70);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    TimeTicks::Now().base.time_internal_op_add_TimeDelta_const_e8bf3(large_delta).base.IsMax(),
                ),
                expected_result: true,
            };
            let _gtest_are__17 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_76, basic_string<i8>);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_75.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        173,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_76.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(TimeTicks::Now() + large_delta).IsMax()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_76.live()
                        }),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
            }
        }
        let time_now = Time::Now();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"kOneSecond".as_ptr(),
                c"(time_now + kOneSecond) - time_now".as_ptr(),
                &raw const kOneSecond,
                &time_now.base.time_internal_op_add_TimeDelta_const_a10ed(kOneSecond).base.op_sub(time_now),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_77, Message);
                    rt::temp!(t_79, AssertHelper);
                    Message::ctor(t_77.p());
                    let a_78 = t_77.live() as *const Message;
                    AssertHelper::ctor(
                        t_79.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_79.live(), a_78);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"-kOneSecond".as_ptr(),
                c"(time_now - kOneSecond) - time_now".as_ptr(),
                &kOneSecond.op_neg(),
                &time_now.base.time_internal_op_sub_TimeDelta_const_ee9ac(kOneSecond).base.op_sub(time_now),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_80, Message);
                    rt::temp!(t_82, AssertHelper);
                    Message::ctor(t_80.p());
                    let a_81 = t_80.live() as *const Message;
                    AssertHelper::ctor(
                        t_82.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_82.live(), a_81);
                }
            }
        }
        let ticks_now = TimeTicks::Now();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"-kOneSecond".as_ptr(),
                c"(ticks_now - kOneSecond) - ticks_now".as_ptr(),
                &kOneSecond.op_neg(),
                &ticks_now.base.time_internal_op_sub_TimeDelta_const_5745c(kOneSecond).base.op_sub_TimeTicks(ticks_now),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_83, Message);
                    rt::temp!(t_85, AssertHelper);
                    Message::ctor(t_83.p());
                    let a_84 = t_83.live() as *const Message;
                    AssertHelper::ctor(
                        t_85.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_85.live(), a_84);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"kOneSecond".as_ptr(),
                c"(ticks_now + kOneSecond) - ticks_now".as_ptr(),
                &raw const kOneSecond,
                &ticks_now.base.time_internal_op_add_TimeDelta_const_e8bf3(kOneSecond).base.op_sub_TimeTicks(ticks_now),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_86, Message);
                    rt::temp!(t_88, AssertHelper);
                    Message::ctor(t_86.p());
                    let a_87 = t_86.live() as *const Message;
                    AssertHelper::ctor(
                        t_88.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_88.live(), a_87);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TimeDelta_DISABLED_Overflows_Test_VTABLE.0.0.slots as *const rt::Table;
        // TODO(v8-team): Import support for overflow from Chromium's base.
    }
}

pub static TimeDelta_DISABLED_Overflows_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TimeDelta_DISABLED_Overflows_Test_test_info_() {
    *TimeDelta_DISABLED_Overflows_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e6a2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TimeDelta".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DISABLED_Overflows".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                127,
            ),
            unique_ptr_e6a2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TimeDelta_DISABLED_Overflows_Test>>(TestFactoryImpl::<
                    TimeDelta_DISABLED_Overflows_Test,
                >::internal_new_af65d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TimeDelta_DISABLED_Overflows_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDelta_FromAndIn_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDelta_FromAndIn_Test_vtable {
    pub destroy: unsafe fn(*mut TimeDelta_FromAndIn_Test),
    pub delete: unsafe fn(*mut TimeDelta_FromAndIn_Test),
    pub SetUp: unsafe fn(*mut TimeDelta_FromAndIn_Test),
    pub TearDown: unsafe fn(*mut TimeDelta_FromAndIn_Test),
    pub TestBody: unsafe fn(*mut TimeDelta_FromAndIn_Test),
    pub Setup: unsafe fn(*mut TimeDelta_FromAndIn_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TimeDelta_FromAndIn_Test_VTABLE: rt::Const<(rt::VTable<TimeDelta_FromAndIn_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TimeDelta_FromAndIn_Test_vtable {
            destroy: TimeDelta_FromAndIn_Test::dtor,
            delete: |p0| unsafe {
                TimeDelta_FromAndIn_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TimeDelta_FromAndIn_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TimeDelta_FromAndIn_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"TimeDelta::FromDays(2)".as_ptr(),
                c"TimeDelta::FromHours(48)".as_ptr(),
                &TimeDelta::FromDays(2),
                &TimeDelta::FromHours(48),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"TimeDelta::FromHours(3)".as_ptr(),
                c"TimeDelta::FromMinutes(180)".as_ptr(),
                &TimeDelta::FromHours(3),
                &TimeDelta::FromMinutes(180),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"TimeDelta::FromMinutes(2)".as_ptr(),
                c"TimeDelta::FromSeconds(120)".as_ptr(),
                &TimeDelta::FromMinutes(2),
                &TimeDelta::FromSeconds(120),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"TimeDelta::FromSeconds(2)".as_ptr(),
                c"TimeDelta::FromMilliseconds(2000)".as_ptr(),
                &TimeDelta::FromSeconds(2),
                &TimeDelta::FromMilliseconds(2000),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"TimeDelta::FromMilliseconds(2)".as_ptr(),
                c"TimeDelta::FromMicroseconds(2000)".as_ptr(),
                &TimeDelta::FromMilliseconds(2),
                &TimeDelta::FromMicroseconds(2000),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"static_cast<int>(13)".as_ptr(),
                c"TimeDelta::FromDays(13).InDays()".as_ptr(),
                &13,
                &TimeDelta::InDays(&TimeDelta::FromDays(13)),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"static_cast<int>(13)".as_ptr(),
                c"TimeDelta::FromHours(13).InHours()".as_ptr(),
                &13,
                &TimeDelta::InHours(&TimeDelta::FromHours(13)),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        191,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"static_cast<int>(13)".as_ptr(),
                c"TimeDelta::FromMinutes(13).InMinutes()".as_ptr(),
                &13,
                &TimeDelta::InMinutes(&TimeDelta::FromMinutes(13)),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"static_cast<int64_t>(13)".as_ptr(),
                c"TimeDelta::FromSeconds(13).InSeconds()".as_ptr(),
                13,
                TimeDelta::InSeconds(&TimeDelta::FromSeconds(13)),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        193,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(
                &raw mut gtest_ar,
                c"13.0".as_ptr(),
                c"TimeDelta::FromSeconds(13).InSecondsF()".as_ptr(),
                13.0,
                TimeDelta::InSecondsF(&TimeDelta::FromSeconds(13)),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"static_cast<int64_t>(13)".as_ptr(),
                c"TimeDelta::FromMilliseconds(13).InMilliseconds()".as_ptr(),
                13,
                TimeDelta::InMilliseconds(&TimeDelta::FromMilliseconds(13)),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        196,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(
                &raw mut gtest_ar,
                c"13.0".as_ptr(),
                c"TimeDelta::FromMilliseconds(13).InMillisecondsF()".as_ptr(),
                13.0,
                TimeDelta::InMillisecondsF(&TimeDelta::FromMilliseconds(13)),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        197,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"static_cast<int64_t>(13)".as_ptr(),
                c"TimeDelta::FromMicroseconds(13).InMicroseconds()".as_ptr(),
                13,
                TimeDelta::InMicroseconds(&TimeDelta::FromMicroseconds(13)),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        199,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TimeDelta_FromAndIn_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TimeDelta_FromAndIn_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TimeDelta_FromAndIn_Test_test_info_() {
    *TimeDelta_FromAndIn_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1d01);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TimeDelta".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FromAndIn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                184,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                184,
            ),
            unique_ptr_1d01::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TimeDelta_FromAndIn_Test>>(TestFactoryImpl::<
                    TimeDelta_FromAndIn_Test,
                >::internal_new_cbb46(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TimeDelta_FromAndIn_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Time_Max_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Time_Max_Test_vtable {
    pub destroy: unsafe fn(*mut Time_Max_Test),
    pub delete: unsafe fn(*mut Time_Max_Test),
    pub SetUp: unsafe fn(*mut Time_Max_Test),
    pub TearDown: unsafe fn(*mut Time_Max_Test),
    pub TestBody: unsafe fn(*mut Time_Max_Test),
    pub Setup: unsafe fn(*mut Time_Max_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Time_Max_Test_VTABLE: rt::Const<(rt::VTable<Time_Max_Test_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Time_Max_Test_vtable {
        destroy: Time_Max_Test::dtor,
        delete: |p0| unsafe {
            Time_Max_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Time_Max_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Time_Max_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let max = TimeBase::<Time>::Max();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(max.base.IsMax()),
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
                            __data_: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        215,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"max.IsMax()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Time_Time(
                &raw mut gtest_ar,
                c"max".as_ptr(),
                c"Time::Max()".as_ptr(),
                &raw const max,
                &TimeBase::<Time>::Max(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        216,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_Time_Time(
                &raw mut gtest_ar,
                c"max".as_ptr(),
                c"Time::Now()".as_ptr(),
                &raw const max,
                &Time::Now(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        217,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_Time_Time(&raw mut gtest_ar, c"max".as_ptr(), c"Time()".as_ptr(), &raw const max, &Time::new());
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Time_Max_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Time_Max_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Time_Max_Test_test_info_() {
    *Time_Max_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_TestFactoryImpl_Time_Max_Test);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Time".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Max".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                213,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                213,
            ),
            unique_ptr_TestFactoryImpl_Time_Max_Test::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Time_Max_Test>>(
                    TestFactoryImpl::<Time_Max_Test>::internal_new_77100(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Time_Max_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Time_MaxConversions_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Time_MaxConversions_Test_vtable {
    pub destroy: unsafe fn(*mut Time_MaxConversions_Test),
    pub delete: unsafe fn(*mut Time_MaxConversions_Test),
    pub SetUp: unsafe fn(*mut Time_MaxConversions_Test),
    pub TearDown: unsafe fn(*mut Time_MaxConversions_Test),
    pub TestBody: unsafe fn(*mut Time_MaxConversions_Test),
    pub Setup: unsafe fn(*mut Time_MaxConversions_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Time_MaxConversions_Test_VTABLE: rt::Const<(rt::VTable<Time_MaxConversions_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Time_MaxConversions_Test_vtable {
            destroy: Time_MaxConversions_Test::dtor,
            delete: |p0| unsafe {
                Time_MaxConversions_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Time_MaxConversions_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Time_MaxConversions_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let t = TimeBase::<Time>::Max();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare(
                &raw mut gtest_ar,
                c"std::numeric_limits<int64_t>::max()".as_ptr(),
                c"t.ToInternalValue()".as_ptr(),
                isize::MAX,
                t.base.ToInternalValue(),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Time_MaxConversions_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Time_MaxConversions_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Time_MaxConversions_Test_test_info_() {
    *Time_MaxConversions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_64b7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Time".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MaxConversions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                221,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                221,
            ),
            unique_ptr_64b7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Time_MaxConversions_Test>>(TestFactoryImpl::<
                    Time_MaxConversions_Test,
                >::internal_new_63ec6(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Time_MaxConversions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Time_JsTime_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Time_JsTime_Test_vtable {
    pub destroy: unsafe fn(*mut Time_JsTime_Test),
    pub delete: unsafe fn(*mut Time_JsTime_Test),
    pub SetUp: unsafe fn(*mut Time_JsTime_Test),
    pub TearDown: unsafe fn(*mut Time_JsTime_Test),
    pub TestBody: unsafe fn(*mut Time_JsTime_Test),
    pub Setup: unsafe fn(*mut Time_JsTime_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Time_JsTime_Test_VTABLE: rt::Const<(rt::VTable<Time_JsTime_Test_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Time_JsTime_Test_vtable {
        destroy: Time_JsTime_Test::dtor,
        delete: |p0| unsafe {
            Time_JsTime_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Time_JsTime_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Time_JsTime_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let t = Time::FromJsTime(700000.3);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(
                &raw mut gtest_ar,
                c"700000.3".as_ptr(),
                c"t.ToJsTime()".as_ptr(),
                700000.3,
                Time::ToJsTime(&raw const t),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        257,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Time_JsTime_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Time_JsTime_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Time_JsTime_Test_test_info_() {
    *Time_JsTime_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_TestFactoryImpl_Time_JsTime_Test);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Time".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JsTime".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                255,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                255,
            ),
            unique_ptr_TestFactoryImpl_Time_JsTime_Test::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Time_JsTime_Test>>(
                    TestFactoryImpl::<Time_JsTime_Test>::internal_new_670be(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Time_JsTime_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Time_Timespec_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Time_Timespec_Test_vtable {
    pub destroy: unsafe fn(*mut Time_Timespec_Test),
    pub delete: unsafe fn(*mut Time_Timespec_Test),
    pub SetUp: unsafe fn(*mut Time_Timespec_Test),
    pub TearDown: unsafe fn(*mut Time_Timespec_Test),
    pub TestBody: unsafe fn(*mut Time_Timespec_Test),
    pub Setup: unsafe fn(*mut Time_Timespec_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Time_Timespec_Test_VTABLE: rt::Const<(rt::VTable<Time_Timespec_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Time_Timespec_Test_vtable {
            destroy: Time_Timespec_Test::dtor,
            delete: |p0| unsafe {
                Time_Timespec_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Time_Timespec_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Time_Timespec_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let null = Time::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(null.base.IsNull()),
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
                            __data_: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        264,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"null.IsNull()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Time_Time(
                &raw mut gtest_ar,
                c"null".as_ptr(),
                c"Time::FromTimespec(null.ToTimespec())".as_ptr(),
                &raw const null,
                &Time::FromTimespec(Time::ToTimespec(&raw const null)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        265,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let now = Time::Now();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Time_Time(
                &raw mut gtest_ar,
                c"now".as_ptr(),
                c"Time::FromTimespec(now.ToTimespec())".as_ptr(),
                &raw const now,
                &Time::FromTimespec(Time::ToTimespec(&raw const now)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        267,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let now_sys = Time::NowFromSystemTime();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Time_Time(
                &raw mut gtest_ar,
                c"now_sys".as_ptr(),
                c"Time::FromTimespec(now_sys.ToTimespec())".as_ptr(),
                &raw const now_sys,
                &Time::FromTimespec(Time::ToTimespec(&raw const now_sys)),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        269,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        let unix_epoch = Time::UnixEpoch();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Time_Time(
                &raw mut gtest_ar,
                c"unix_epoch".as_ptr(),
                c"Time::FromTimespec(unix_epoch.ToTimespec())".as_ptr(),
                &raw const unix_epoch,
                &Time::FromTimespec(Time::ToTimespec(&raw const unix_epoch)),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        271,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        let max = TimeBase::<Time>::Max();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(max.base.IsMax()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        273,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"max.IsMax()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Time_Time(
                &raw mut gtest_ar,
                c"max".as_ptr(),
                c"Time::FromTimespec(max.ToTimespec())".as_ptr(),
                &raw const max,
                &Time::FromTimespec(Time::ToTimespec(&raw const max)),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        274,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Time_Timespec_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Time_Timespec_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Time_Timespec_Test_test_info_() {
    *Time_Timespec_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1552);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Time".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Timespec".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                262,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                262,
            ),
            unique_ptr_1552::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Time_Timespec_Test>>(TestFactoryImpl::<
                    Time_Timespec_Test,
                >::internal_new_4e700(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Time_Timespec_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Time_Timeval_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Time_Timeval_Test_vtable {
    pub destroy: unsafe fn(*mut Time_Timeval_Test),
    pub delete: unsafe fn(*mut Time_Timeval_Test),
    pub SetUp: unsafe fn(*mut Time_Timeval_Test),
    pub TearDown: unsafe fn(*mut Time_Timeval_Test),
    pub TestBody: unsafe fn(*mut Time_Timeval_Test),
    pub Setup: unsafe fn(*mut Time_Timeval_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Time_Timeval_Test_VTABLE: rt::Const<(rt::VTable<Time_Timeval_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Time_Timeval_Test_vtable {
            destroy: Time_Timeval_Test::dtor,
            delete: |p0| unsafe {
                Time_Timeval_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Time_Timeval_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Time_Timeval_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let null = Time::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(null.base.IsNull()),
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
                            __data_: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        280,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"null.IsNull()".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Time_Time(
                &raw mut gtest_ar,
                c"null".as_ptr(),
                c"Time::FromTimeval(null.ToTimeval())".as_ptr(),
                &raw const null,
                &Time::FromTimeval(Time::ToTimeval(&raw const null)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        281,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let now = Time::Now();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Time_Time(
                &raw mut gtest_ar,
                c"now".as_ptr(),
                c"Time::FromTimeval(now.ToTimeval())".as_ptr(),
                &raw const now,
                &Time::FromTimeval(Time::ToTimeval(&raw const now)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        283,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let now_sys = Time::NowFromSystemTime();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Time_Time(
                &raw mut gtest_ar,
                c"now_sys".as_ptr(),
                c"Time::FromTimeval(now_sys.ToTimeval())".as_ptr(),
                &raw const now_sys,
                &Time::FromTimeval(Time::ToTimeval(&raw const now_sys)),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        285,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        let unix_epoch = Time::UnixEpoch();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Time_Time(
                &raw mut gtest_ar,
                c"unix_epoch".as_ptr(),
                c"Time::FromTimeval(unix_epoch.ToTimeval())".as_ptr(),
                &raw const unix_epoch,
                &Time::FromTimeval(Time::ToTimeval(&raw const unix_epoch)),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        287,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        let max = TimeBase::<Time>::Max();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(max.base.IsMax()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        289,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"max.IsMax()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Time_Time(
                &raw mut gtest_ar,
                c"max".as_ptr(),
                c"Time::FromTimeval(max.ToTimeval())".as_ptr(),
                &raw const max,
                &Time::FromTimeval(Time::ToTimeval(&raw const max)),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        290,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Time_Timeval_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Time_Timeval_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Time_Timeval_Test_test_info_() {
    *Time_Timeval_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b033);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Time".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Timeval".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                278,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                278,
            ),
            unique_ptr_b033::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Time_Timeval_Test>>(
                    TestFactoryImpl::<Time_Timeval_Test>::internal_new_f20c1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Time_Timeval_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub unsafe fn ResolutionTest_Time(Now: Option<unsafe fn() -> Time>, target_granularity: TimeDelta) {
    // We're trying to measure that intervals increment in a VERY small amount
    // of time -- according to the specified target granularity. Unfortunately,
    // if we happen to have a context switch in the middle of our test, the
    // context switch could easily exceed our limit. So, we iterate on this
    // several times. As long as we're able to detect the fine-granularity
    // timers at least once, then the test has succeeded.
    let mut timer = ElapsedTimer::new();
    ElapsedTimer::Start(&raw mut timer);
    let mut delta = TimeDelta::new();
    loop {
        let start: Time = rt::known(Now)();
        let mut now = start;
        // Loop until we can detect that the clock has changed. Non-HighRes timers
        // will increment in chunks, i.e. 15ms. By spinning until we see a clock
        // change, we detect the minimum time between measurements.
        loop {
            now = rt::known(Now)();
            delta = now.base.op_sub(start);
            if !__Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
                now.base.op_cmp(start.base),
                _CmpUnspecifiedParam { _empty: 0 },
            ) {
                break;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_isize_isize(
                &raw mut gtest_ar,
                c"static_cast<int64_t>(0)".as_ptr(),
                c"delta.InMicroseconds()".as_ptr(),
                &0,
                &TimeDelta::InMicroseconds(&raw const delta),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        337,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        if !(__Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(
            delta.op_cmp(target_granularity),
            _CmpUnspecifiedParam { _empty: 0 },
        ) && !ElapsedTimer::HasExpired(&raw const timer, ResolutionTest_kExpirationTimeout))
        {
            break;
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        CmpHelperLE_TimeDelta_TimeDelta(
            &raw mut gtest_ar,
            c"delta".as_ptr(),
            c"target_granularity".as_ptr(),
            &raw const delta,
            &raw const target_granularity,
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
                    c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                    339,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
}

pub unsafe fn ResolutionTest_TimeTicks(Now: Option<unsafe fn() -> TimeTicks>, target_granularity: TimeDelta) {
    // We're trying to measure that intervals increment in a VERY small amount
    // of time -- according to the specified target granularity. Unfortunately,
    // if we happen to have a context switch in the middle of our test, the
    // context switch could easily exceed our limit. So, we iterate on this
    // several times. As long as we're able to detect the fine-granularity
    // timers at least once, then the test has succeeded.
    let mut timer = ElapsedTimer::new();
    ElapsedTimer::Start(&raw mut timer);
    let mut delta = TimeDelta::new();
    loop {
        let start: TimeTicks = rt::known(Now)();
        let mut now = start;
        // Loop until we can detect that the clock has changed. Non-HighRes timers
        // will increment in chunks, i.e. 15ms. By spinning until we see a clock
        // change, we detect the minimum time between measurements.
        loop {
            now = rt::known(Now)();
            delta = now.base.op_sub_TimeTicks(start);
            if !__Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
                now.base.op_cmp(start.base),
                _CmpUnspecifiedParam { _empty: 0 },
            ) {
                break;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_isize_isize(
                &raw mut gtest_ar,
                c"static_cast<int64_t>(0)".as_ptr(),
                c"delta.InMicroseconds()".as_ptr(),
                &0,
                &TimeDelta::InMicroseconds(&raw const delta),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        337,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        if !(__Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(
            delta.op_cmp(target_granularity),
            _CmpUnspecifiedParam { _empty: 0 },
        ) && !ElapsedTimer::HasExpired(&raw const timer, ResolutionTest_kExpirationTimeout))
        {
            break;
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        CmpHelperLE_TimeDelta_TimeDelta(
            &raw mut gtest_ar,
            c"delta".as_ptr(),
            c"target_granularity".as_ptr(),
            &raw const delta,
            &raw const target_granularity,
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
                    c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                    339,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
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
pub const ResolutionTest_kExpirationTimeout: TimeDelta = TimeDelta { delta_: 1000000 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Time_NowResolution_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Time_NowResolution_Test_vtable {
    pub destroy: unsafe fn(*mut Time_NowResolution_Test),
    pub delete: unsafe fn(*mut Time_NowResolution_Test),
    pub SetUp: unsafe fn(*mut Time_NowResolution_Test),
    pub TearDown: unsafe fn(*mut Time_NowResolution_Test),
    pub TestBody: unsafe fn(*mut Time_NowResolution_Test),
    pub Setup: unsafe fn(*mut Time_NowResolution_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Time_NowResolution_Test_VTABLE: rt::Const<(rt::VTable<Time_NowResolution_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Time_NowResolution_Test_vtable {
            destroy: Time_NowResolution_Test::dtor,
            delete: |p0| unsafe {
                Time_NowResolution_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Time_NowResolution_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Time_NowResolution_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // We assume that Time::Now() has at least 16ms resolution.
        ResolutionTest_Time(Some(Time::Now), Time_NowResolution_Test_TestBody_kTargetGranularity);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Time_NowResolution_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Time_NowResolution_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Time_NowResolution_Test_test_info_() {
    *Time_NowResolution_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cc6b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Time".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NowResolution".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                345,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                345,
            ),
            unique_ptr_cc6b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Time_NowResolution_Test>>(TestFactoryImpl::<
                    Time_NowResolution_Test,
                >::internal_new_d9afc(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Time_NowResolution_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

/// We assume that Time::Now() has at least 16ms resolution.
pub const Time_NowResolution_Test_TestBody_kTargetGranularity: TimeDelta = TimeDelta { delta_: 16000 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeTicks_NowResolution_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeTicks_NowResolution_Test_vtable {
    pub destroy: unsafe fn(*mut TimeTicks_NowResolution_Test),
    pub delete: unsafe fn(*mut TimeTicks_NowResolution_Test),
    pub SetUp: unsafe fn(*mut TimeTicks_NowResolution_Test),
    pub TearDown: unsafe fn(*mut TimeTicks_NowResolution_Test),
    pub TestBody: unsafe fn(*mut TimeTicks_NowResolution_Test),
    pub Setup: unsafe fn(*mut TimeTicks_NowResolution_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TimeTicks_NowResolution_Test_VTABLE: rt::Const<(rt::VTable<TimeTicks_NowResolution_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TimeTicks_NowResolution_Test_vtable {
            destroy: TimeTicks_NowResolution_Test::dtor,
            delete: |p0| unsafe {
                TimeTicks_NowResolution_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TimeTicks_NowResolution_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TimeTicks_NowResolution_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // TimeTicks::Now() is documented as having "no worse than one microsecond"
        // resolution. Unless !TimeTicks::IsHighResolution() in which case the clock
        // could be as coarse as ~15.6ms.
        let kTargetGranularity: TimeDelta = if TimeTicks::IsHighResolution() {
            TimeDelta::FromMicroseconds(1)
        } else {
            TimeDelta::FromMilliseconds(16)
        };
        ResolutionTest_TimeTicks(Some(TimeTicks::Now), kTargetGranularity);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TimeTicks_NowResolution_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TimeTicks_NowResolution_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TimeTicks_NowResolution_Test_test_info_() {
    *TimeTicks_NowResolution_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_09aa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TimeTicks".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NowResolution".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                352,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                352,
            ),
            unique_ptr_09aa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TimeTicks_NowResolution_Test>>(TestFactoryImpl::<
                    TimeTicks_NowResolution_Test,
                >::internal_new_c4909(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TimeTicks_NowResolution_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeTicks_IsMonotonic_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeTicks_IsMonotonic_Test_vtable {
    pub destroy: unsafe fn(*mut TimeTicks_IsMonotonic_Test),
    pub delete: unsafe fn(*mut TimeTicks_IsMonotonic_Test),
    pub SetUp: unsafe fn(*mut TimeTicks_IsMonotonic_Test),
    pub TearDown: unsafe fn(*mut TimeTicks_IsMonotonic_Test),
    pub TestBody: unsafe fn(*mut TimeTicks_IsMonotonic_Test),
    pub Setup: unsafe fn(*mut TimeTicks_IsMonotonic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TimeTicks_IsMonotonic_Test_VTABLE: rt::Const<(rt::VTable<TimeTicks_IsMonotonic_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TimeTicks_IsMonotonic_Test_vtable {
            destroy: TimeTicks_IsMonotonic_Test::dtor,
            delete: |p0| unsafe {
                TimeTicks_IsMonotonic_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TimeTicks_IsMonotonic_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TimeTicks_IsMonotonic_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut previous_ticks = TimeTicks::new();
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::Start(&raw mut timer);
        while !ElapsedTimer::HasExpired(&raw const timer, TimeDelta::FromMilliseconds(100)) {
            let ticks = TimeTicks::Now();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_TimeTicks_TimeTicks(
                    &raw mut gtest_ar,
                    c"ticks".as_ptr(),
                    c"previous_ticks".as_ptr(),
                    &raw const ticks,
                    &raw const previous_ticks,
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
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            368,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_isize_i32(
                    &raw mut gtest_ar,
                    c"(ticks - previous_ticks).InMicroseconds()".as_ptr(),
                    c"0".as_ptr(),
                    &TimeDelta::InMicroseconds(&ticks.base.op_sub_TimeTicks(previous_ticks)),
                    &0,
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
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            369,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            previous_ticks = ticks;
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TimeTicks_IsMonotonic_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TimeTicks_IsMonotonic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TimeTicks_IsMonotonic_Test_test_info_() {
    *TimeTicks_IsMonotonic_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8024);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TimeTicks".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsMonotonic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                362,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                362,
            ),
            unique_ptr_8024::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TimeTicks_IsMonotonic_Test>>(TestFactoryImpl::<
                    TimeTicks_IsMonotonic_Test,
                >::internal_new_1eb91(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TimeTicks_IsMonotonic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub unsafe fn Sleep(wait_time: TimeDelta) {
    let mut waiter = ElapsedTimer::new();
    ElapsedTimer::Start(&raw mut waiter);
    while !ElapsedTimer::HasExpired(&raw const waiter, wait_time) {
        OS::Sleep(TimeDelta::FromMilliseconds(1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElapsedTimer_StartStop_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElapsedTimer_StartStop_Test_vtable {
    pub destroy: unsafe fn(*mut ElapsedTimer_StartStop_Test),
    pub delete: unsafe fn(*mut ElapsedTimer_StartStop_Test),
    pub SetUp: unsafe fn(*mut ElapsedTimer_StartStop_Test),
    pub TearDown: unsafe fn(*mut ElapsedTimer_StartStop_Test),
    pub TestBody: unsafe fn(*mut ElapsedTimer_StartStop_Test),
    pub Setup: unsafe fn(*mut ElapsedTimer_StartStop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ElapsedTimer_StartStop_Test_VTABLE: rt::Const<(rt::VTable<ElapsedTimer_StartStop_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ElapsedTimer_StartStop_Test_vtable {
            destroy: ElapsedTimer_StartStop_Test::dtor,
            delete: |p0| unsafe {
                ElapsedTimer_StartStop_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ElapsedTimer_StartStop_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ElapsedTimer_StartStop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ElapsedTimer_StartStop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let wait_time = TimeDelta::FromMilliseconds(100);
        let noise = TimeDelta::FromMilliseconds(200);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::Start(&raw mut timer);
        Sleep(wait_time);
        let mut delta = ElapsedTimer::Elapsed(&raw const timer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"delta".as_ptr(),
                c"wait_time".as_ptr(),
                &raw const delta,
                &raw const wait_time,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"delta".as_ptr(),
                c"wait_time + noise".as_ptr(),
                &raw const delta,
                &wait_time.op_add(noise),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        397,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        ElapsedTimer::Pause(&raw mut timer);
        Sleep(wait_time);
        ElapsedTimer::Resume(&raw mut timer);
        delta = ElapsedTimer::Elapsed(&raw const timer);
        ElapsedTimer::Pause(&raw mut timer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"delta".as_ptr(),
                c"wait_time".as_ptr(),
                &raw const delta,
                &raw const wait_time,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        410,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"delta".as_ptr(),
                c"wait_time + noise".as_ptr(),
                &raw const delta,
                &wait_time.op_add(noise),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        411,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        Sleep(wait_time);
        ElapsedTimer::Resume(&raw mut timer);
        delta = ElapsedTimer::Elapsed(&raw const timer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"delta".as_ptr(),
                c"wait_time".as_ptr(),
                &raw const delta,
                &raw const wait_time,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        418,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"delta".as_ptr(),
                c"wait_time + noise".as_ptr(),
                &raw const delta,
                &wait_time.op_add(noise),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        419,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        ElapsedTimer::Stop(&raw mut timer);
    }
}

pub static ElapsedTimer_StartStop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ElapsedTimer_StartStop_Test_test_info_() {
    *ElapsedTimer_StartStop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b425);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ElapsedTimer".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StartStop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                384,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                384,
            ),
            unique_ptr_b425::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ElapsedTimer_StartStop_Test>>(TestFactoryImpl::<
                    ElapsedTimer_StartStop_Test,
                >::internal_new_a295d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ElapsedTimer_StartStop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElapsedTimer_StartStopArgs_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElapsedTimer_StartStopArgs_Test_vtable {
    pub destroy: unsafe fn(*mut ElapsedTimer_StartStopArgs_Test),
    pub delete: unsafe fn(*mut ElapsedTimer_StartStopArgs_Test),
    pub SetUp: unsafe fn(*mut ElapsedTimer_StartStopArgs_Test),
    pub TearDown: unsafe fn(*mut ElapsedTimer_StartStopArgs_Test),
    pub TestBody: unsafe fn(*mut ElapsedTimer_StartStopArgs_Test),
    pub Setup: unsafe fn(*mut ElapsedTimer_StartStopArgs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ElapsedTimer_StartStopArgs_Test_VTABLE: rt::Const<(rt::VTable<ElapsedTimer_StartStopArgs_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ElapsedTimer_StartStopArgs_Test_vtable {
            destroy: ElapsedTimer_StartStopArgs_Test::dtor,
            delete: |p0| unsafe {
                ElapsedTimer_StartStopArgs_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ElapsedTimer_StartStopArgs_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ElapsedTimer_StartStopArgs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ElapsedTimer_StartStopArgs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let wait_time = TimeDelta::FromMilliseconds(100);
        let mut timer1 = ElapsedTimer::new();
        let mut timer2 = ElapsedTimer::new();
        let mut now = TimeTicks::Now();
        ElapsedTimer::Start_TimeTicks(&raw mut timer1, now);
        ElapsedTimer::Start_TimeTicks(&raw mut timer2, now);
        Sleep(wait_time);
        now = TimeTicks::Now();
        let mut delta1 = timer1.Elapsed_TimeTicks(now);
        Sleep(wait_time);
        let mut delta2 = timer2.Elapsed_TimeTicks(now);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"delta1".as_ptr(),
                c"delta2".as_ptr(),
                &raw const delta1,
                &raw const delta2,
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        445,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Sleep(wait_time);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"delta1".as_ptr(),
                c"timer2.Elapsed()".as_ptr(),
                &raw const delta1,
                &ElapsedTimer::Elapsed(&raw const timer2),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        447,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let now2 = TimeTicks::Now();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"timer1.Elapsed(now)".as_ptr(),
                c"timer1.Elapsed(now2)".as_ptr(),
                &timer1.Elapsed_TimeTicks(now),
                &timer1.Elapsed_TimeTicks(now2),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        450,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"delta1".as_ptr(),
                c"timer1.Elapsed(now2)".as_ptr(),
                &raw const delta1,
                &timer1.Elapsed_TimeTicks(now2),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        451,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"delta2".as_ptr(),
                c"timer2.Elapsed(now2)".as_ptr(),
                &raw const delta2,
                &timer2.Elapsed_TimeTicks(now2),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        452,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"timer1.Elapsed(now2)".as_ptr(),
                c"timer2.Elapsed(now2)".as_ptr(),
                &timer1.Elapsed_TimeTicks(now2),
                &timer2.Elapsed_TimeTicks(now2),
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
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        453,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        now = TimeTicks::Now();
        ElapsedTimer::Pause_TimeTicks(&raw mut timer1, now);
        ElapsedTimer::Pause_TimeTicks(&raw mut timer2, now);
        Sleep(wait_time);
        now = TimeTicks::Now();
        ElapsedTimer::Resume_TimeTicks(&raw mut timer1, now);
        Sleep(wait_time);
        ElapsedTimer::Resume_TimeTicks(&raw mut timer2, now);
        delta1 = timer1.Elapsed_TimeTicks(now);
        Sleep(wait_time);
        delta2 = timer2.Elapsed_TimeTicks(now);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_TimeDelta_TimeDelta(
                &raw mut gtest_ar,
                c"delta1".as_ptr(),
                c"delta2".as_ptr(),
                &raw const delta1,
                &raw const delta2,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                        476,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        ElapsedTimer::Stop(&raw mut timer1);
        ElapsedTimer::Stop(&raw mut timer2);
    }
}

pub static ElapsedTimer_StartStopArgs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ElapsedTimer_StartStopArgs_Test_test_info_() {
    *ElapsedTimer_StartStopArgs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3400);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ElapsedTimer".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StartStopArgs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                425,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                425,
            ),
            unique_ptr_3400::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ElapsedTimer_StartStopArgs_Test>>(TestFactoryImpl::<
                    ElapsedTimer_StartStopArgs_Test,
                >::internal_new_67dbf(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ElapsedTimer_StartStopArgs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTicks_ThreadNow_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTicks_ThreadNow_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTicks_ThreadNow_Test),
    pub delete: unsafe fn(*mut ThreadTicks_ThreadNow_Test),
    pub SetUp: unsafe fn(*mut ThreadTicks_ThreadNow_Test),
    pub TearDown: unsafe fn(*mut ThreadTicks_ThreadNow_Test),
    pub TestBody: unsafe fn(*mut ThreadTicks_ThreadNow_Test),
    pub Setup: unsafe fn(*mut ThreadTicks_ThreadNow_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTicks_ThreadNow_Test_VTABLE: rt::Const<(rt::VTable<ThreadTicks_ThreadNow_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadTicks_ThreadNow_Test_vtable {
            destroy: ThreadTicks_ThreadNow_Test::dtor,
            delete: |p0| unsafe {
                ThreadTicks_ThreadNow_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ThreadTicks_ThreadNow_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ThreadTicks_ThreadNow_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if ThreadTicks::IsSupported() {
            let mut end = TimeTicks::new();
            let begin = TimeTicks::Now();
            let mut end_thread = ThreadTicks::new();
            let begin_thread = ThreadTicks::Now();
            let mut delta = TimeDelta::new();
            // Make sure that ThreadNow value is non-zero.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGT_ThreadTicks_ThreadTicks(
                    &raw mut gtest_ar,
                    c"begin_thread".as_ptr(),
                    c"ThreadTicks()".as_ptr(),
                    &raw const begin_thread,
                    &ThreadTicks::new(),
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
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            496,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            let mut iterations_count: i32 = 0;
            let limit_ms: i32 = 10;
            let limit_us = limit_ms.wrapping_mul(1000);
            // Some systems have low resolution thread timers, this code makes sure
            // that thread time has progressed by at least one tick.
            // Limit waiting to 10ms to prevent infinite loops.
            while ThreadTicks::Now().base.op_eq(begin_thread.base)
                && TimeDelta::InMicroseconds(&TimeTicks::Now().base.op_sub_TimeTicks(begin)) < limit_us as isize
            {
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGT_ThreadTicks_ThreadTicks(
                    &raw mut gtest_ar,
                    c"ThreadTicks::Now()".as_ptr(),
                    c"begin_thread".as_ptr(),
                    &ThreadTicks::Now(),
                    &raw const begin_thread,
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
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            515,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            loop {
                // Sleep for 10 milliseconds to get the thread de-scheduled.
                OS::Sleep(TimeDelta::FromMilliseconds(limit_ms as isize));
                end_thread = ThreadTicks::Now();
                end = TimeTicks::Now();
                delta = end.base.op_sub_TimeTicks(begin);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    iterations_count = iterations_count.wrapping_add(1);
                    CmpHelperLE_i32_i32(
                        &raw mut gtest_ar,
                        c"++iterations_count".as_ptr(),
                        c"2".as_ptr(),
                        &raw const iterations_count,
                        &2,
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
                                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                                523,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_9.live(), a_8);
                        }
                    }
                }
                if TimeDelta::InMicroseconds(&raw const delta) >= limit_us as isize {
                    break;
                }
            } // Make sure that the OS did sleep for at least 10 ms.
            let delta_thread = end_thread.base.op_sub_ThreadTicks(begin_thread);
            // Make sure that some thread time have elapsed.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGT_isize_i32(
                    &raw mut gtest_ar,
                    c"delta_thread.InMicroseconds()".as_ptr(),
                    c"0".as_ptr(),
                    &TimeDelta::InMicroseconds(&raw const delta_thread),
                    &0,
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
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            528,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            // But the thread time is at least 9ms less than clock time.
            let difference = delta.op_sub(delta_thread);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_isize_i32(
                    &raw mut gtest_ar,
                    c"difference.InMicroseconds()".as_ptr(),
                    c"limit_us * 9 / 10".as_ptr(),
                    &TimeDelta::InMicroseconds(&raw const difference),
                    &(limit_us.wrapping_mul(9) / 10),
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
                            c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                            531,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ThreadTicks_ThreadNow_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadTicks_ThreadNow_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadTicks_ThreadNow_Test_test_info_() {
    *ThreadTicks_ThreadNow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ff42_cff42);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadTicks".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ThreadNow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                489,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/time-unittest.cc".as_ptr(),
                489,
            ),
            __Cr_unique_ptr_ff42_cff42::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadTicks_ThreadNow_Test>>(TestFactoryImpl::<
                    ThreadTicks_ThreadNow_Test,
                >::internal_new_20ce5(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTicks_ThreadNow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
