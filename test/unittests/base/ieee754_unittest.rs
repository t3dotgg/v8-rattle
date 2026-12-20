// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/ieee754-unittest.cc

use crate::lib::memory::{
    UniquePtrIeee754AcosTest, UniquePtrIeee754AcoshTest, UniquePtrIeee754AsinTest, UniquePtrIeee754AsinhTest,
    UniquePtrIeee754Atan2Test, UniquePtrIeee754AtanTest, UniquePtrIeee754AtanhTest, UniquePtrIeee754CbrtTest,
    UniquePtrIeee754CosTest, UniquePtrIeee754CoshTest, UniquePtrIeee754ExpTest, UniquePtrIeee754Expm1Test,
    UniquePtrIeee754Log10Test, UniquePtrIeee754Log1pTest, UniquePtrIeee754Log2Test, UniquePtrIeee754LogTest,
    UniquePtrIeee754SinTest, UniquePtrIeee754SinhTest, UniquePtrIeee754TanTest, UniquePtrIeee754TanhTest, allocator,
    make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::ieee754::{
    acos, acosh, asin, asinh, atan, atan2, atanh, cbrt, cos, cosh, exp, expm1, log, log10, log1p, log2, sin, sinh, tan,
    tanh,
};
use crate::src::base::overflowing_math::divide_f64;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_f64, cmp_helper_le_f64,
};
use crate::testing::gmock_support::{BitEqMatcherP, IsNaNMatcher, bit_eq, is_nan};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_floating_point_eq,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};

pub const E: f64 = 2.718281828459045;

pub static E_STATIC: rt::Const<f64> = rt::Const::new(E);

pub const PI: f64 = 3.141592653589793;

pub const TWO120: f64 = 1.329227995784916e+36;

pub const INFINITY: f64 = f64::INFINITY;

pub static INFINITY_STATIC: rt::Const<f64> = rt::Const::new(INFINITY);

pub const Q_NAN: f64 = f64::NAN;

pub const S_NAN: f64 = f64::from_bits(0x7FF4000000000000);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754AcosTest {
    pub base: Test,
}

impl Ieee754AcosTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"acos(kInfinity)".as_ptr(),
                &acos(INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"acos(-kInfinity)".as_ptr(),
                &acos(-INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        32,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"acos(kQNaN)".as_ptr(),
                &acos(Q_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"acos(kSNaN)".as_ptr(),
                &acos(S_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(&raw mut gtest_ar, c"0.0".as_ptr(), c"acos(1.0)".as_ptr(), &0.0, &acos(1.0));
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        36,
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
        rt::temp!(t_4, UniquePtrIeee754AcosTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Ieee754".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Acos".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    30,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                30,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                30,
            ),
            UniquePtrIeee754AcosTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Ieee754AcosTest>>(TestFactoryImplVtable::<
                    Ieee754AcosTest,
                >::new_ieee754_acos_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Ieee754AcosTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const IEEE754_ACOS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754AcosTestVtable {
    pub destroy: unsafe fn(*mut Ieee754AcosTest),
    pub delete: unsafe fn(*mut Ieee754AcosTest),
    pub set_up: unsafe fn(*mut Ieee754AcosTest),
    pub tear_down: unsafe fn(*mut Ieee754AcosTest),
    pub test_body: unsafe fn(*mut Ieee754AcosTest),
    pub setup: unsafe fn(*mut Ieee754AcosTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IEEE754_ACOS_TEST_VTABLE: rt::Const<(rt::VTable<Ieee754AcosTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Ieee754AcosTestVtable {
        destroy: Ieee754AcosTest::destroy,
        delete: |p0| unsafe {
            Ieee754AcosTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Ieee754AcosTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754AcoshTest {
    pub base: Test,
}

impl Ieee754AcoshTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Tests for acosh for exceptional values
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"kInfinity".as_ptr(),
                c"acosh(kInfinity)".as_ptr(),
                INFINITY_STATIC.p(),
                &acosh(INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"acosh(-kInfinity)".as_ptr(),
                &acosh(-INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"acosh(kQNaN)".as_ptr(),
                &acosh(Q_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"acosh(kSNaN)".as_ptr(),
                &acosh(S_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"acosh(0.9)".as_ptr(),
                &acosh(0.9),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test basic acosh functionality
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"0.0".as_ptr(),
                c"acosh(1.0)".as_ptr(),
                &0.0,
                &acosh(1.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // acosh(1.5) = log((sqrt(5)+3)/2), case 1 < x < 2
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"0.9624236501192069e0".as_ptr(),
                c"acosh(1.5)".as_ptr(),
                &0.9624236501192069e0,
                &acosh(1.5),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // acosh(4) = log(sqrt(15)+4), case 2 < x < 2^28
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"2.0634370688955608e0".as_ptr(),
                c"acosh(4.0)".as_ptr(),
                &2.0634370688955608e0,
                &acosh(4.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // acosh(2^50), case 2^28 < x
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"35.35050620855721e0".as_ptr(),
                c"acosh(1125899906842624.0)".as_ptr(),
                &35.35050620855721e0,
                &acosh(1125899906842624.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // acosh(most-positive-float), no overflow
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"710.4758600739439e0".as_ptr(),
                c"acosh(1.7976931348623157e308)".as_ptr(),
                &710.4758600739439e0,
                &acosh(f64::MAX),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static IEEE754_ACOSH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ieee754_acosh_test_test_info() {
    *IEEE754_ACOSH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIeee754AcoshTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Ieee754".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Acosh".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    39,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                39,
            ),
            UniquePtrIeee754AcoshTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Ieee754AcoshTest>>(TestFactoryImplVtable::<
                    Ieee754AcoshTest,
                >::new_ieee754_acosh_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Ieee754AcoshTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const IEEE754_ACOSH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754AcoshTestVtable {
    pub destroy: unsafe fn(*mut Ieee754AcoshTest),
    pub delete: unsafe fn(*mut Ieee754AcoshTest),
    pub set_up: unsafe fn(*mut Ieee754AcoshTest),
    pub tear_down: unsafe fn(*mut Ieee754AcoshTest),
    pub test_body: unsafe fn(*mut Ieee754AcoshTest),
    pub setup: unsafe fn(*mut Ieee754AcoshTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IEEE754_ACOSH_TEST_VTABLE: rt::Const<(rt::VTable<Ieee754AcoshTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Ieee754AcoshTestVtable {
        destroy: Ieee754AcoshTest::destroy,
        delete: |p0| unsafe {
            Ieee754AcoshTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Ieee754AcoshTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754AsinTest {
    pub base: Test,
}

impl Ieee754AsinTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"asin(kInfinity)".as_ptr(),
                &asin(INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"asin(-kInfinity)".as_ptr(),
                &asin(-INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"asin(kQNaN)".as_ptr(),
                &asin(Q_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"asin(kSNaN)".as_ptr(),
                &asin(S_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<BitEqMatcherP<f64>>::call::<f64, BitEqMatcherP<f64>, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<BitEqMatcherP<f64>>(bit_eq::<f64>(0.0)),
                c"asin(0.0)".as_ptr(),
                &asin(0.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<BitEqMatcherP<f64>>::call::<f64, BitEqMatcherP<f64>, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<BitEqMatcherP<f64>>(bit_eq::<f64>(-0.0)),
                c"asin(-0.0)".as_ptr(),
                &asin(-0.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static IEEE754_ASIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ieee754_asin_test_test_info() {
    *IEEE754_ASIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIeee754AsinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Ieee754".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Asin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    59,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                59,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                59,
            ),
            UniquePtrIeee754AsinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Ieee754AsinTest>>(TestFactoryImplVtable::<
                    Ieee754AsinTest,
                >::new_ieee754_asin_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Ieee754AsinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const IEEE754_ASIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754AsinTestVtable {
    pub destroy: unsafe fn(*mut Ieee754AsinTest),
    pub delete: unsafe fn(*mut Ieee754AsinTest),
    pub set_up: unsafe fn(*mut Ieee754AsinTest),
    pub tear_down: unsafe fn(*mut Ieee754AsinTest),
    pub test_body: unsafe fn(*mut Ieee754AsinTest),
    pub setup: unsafe fn(*mut Ieee754AsinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IEEE754_ASIN_TEST_VTABLE: rt::Const<(rt::VTable<Ieee754AsinTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Ieee754AsinTestVtable {
        destroy: Ieee754AsinTest::destroy,
        delete: |p0| unsafe {
            Ieee754AsinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Ieee754AsinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754AsinhTest {
    pub base: Test,
}

impl Ieee754AsinhTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Tests for asinh for exceptional values
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"kInfinity".as_ptr(),
                c"asinh(kInfinity)".as_ptr(),
                INFINITY_STATIC.p(),
                &asinh(INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        71,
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
                c"-kInfinity".as_ptr(),
                c"asinh(-kInfinity)".as_ptr(),
                &-INFINITY,
                &asinh(-INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"asin(kQNaN)".as_ptr(),
                &asin(Q_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"asin(kSNaN)".as_ptr(),
                &asin(S_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test basic asinh functionality
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<BitEqMatcherP<f64>>::call::<f64, BitEqMatcherP<f64>, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<BitEqMatcherP<f64>>(bit_eq::<f64>(0.0)),
                c"asinh(0.0)".as_ptr(),
                &asinh(0.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        77,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<BitEqMatcherP<f64>>::call::<f64, BitEqMatcherP<f64>, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<BitEqMatcherP<f64>>(bit_eq::<f64>(-0.0)),
                c"asinh(-0.0)".as_ptr(),
                &asinh(-0.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // asinh(2^-29) = 2^-29, case |x| < 2^-28, where acosh(x) = x
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"1.862645149230957e-9".as_ptr(),
                c"asinh(1.862645149230957e-9)".as_ptr(),
                &1.862645149230957e-9,
                &asinh(1.862645149230957e-9),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // asinh(-2^-29) = -2^-29, case |x| < 2^-28, where acosh(x) = x
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"-1.862645149230957e-9".as_ptr(),
                c"asinh(-1.862645149230957e-9)".as_ptr(),
                &-1.862645149230957e-9,
                &asinh(-1.862645149230957e-9),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // asinh(2^-28), case 2 > |x| >= 2^-28
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"3.725290298461914e-9".as_ptr(),
                c"asinh(3.725290298461914e-9)".as_ptr(),
                &3.725290298461914e-9,
                &asinh(3.725290298461914e-9),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // asinh(-2^-28), case 2 > |x| >= 2^-28
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"-3.725290298461914e-9".as_ptr(),
                c"asinh(-3.725290298461914e-9)".as_ptr(),
                &-3.725290298461914e-9,
                &asinh(-3.725290298461914e-9),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // asinh(1), case 2 > |x| > 2^-28
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"0.881373587019543e0".as_ptr(),
                c"asinh(1.0)".as_ptr(),
                &0.881373587019543e0,
                &asinh(1.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // asinh(-1), case 2 > |x| > 2^-28
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"-0.881373587019543e0".as_ptr(),
                c"asinh(-1.0)".as_ptr(),
                &-0.881373587019543e0,
                &asinh(-1.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // asinh(5), case 2^28 > |x| > 2
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"2.3124383412727525e0".as_ptr(),
                c"asinh(5.0)".as_ptr(),
                &2.3124383412727525e0,
                &asinh(5.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        92,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // asinh(-5), case 2^28 > |x| > 2
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"-2.3124383412727525e0".as_ptr(),
                c"asinh(-5.0)".as_ptr(),
                &-2.3124383412727525e0,
                &asinh(-5.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // asinh(2^28), case 2^28 > |x|
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"20.101268236238415e0".as_ptr(),
                c"asinh(268435456.0)".as_ptr(),
                &20.101268236238415e0,
                &asinh(268435456.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // asinh(-2^28), case 2^28 > |x|
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"-20.101268236238415e0".as_ptr(),
                c"asinh(-268435456.0)".as_ptr(),
                &-20.101268236238415e0,
                &asinh(-268435456.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // asinh(<most-positive-float>), no overflow
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"710.4758600739439e0".as_ptr(),
                c"asinh(1.7976931348623157e308)".as_ptr(),
                &710.4758600739439e0,
                &asinh(f64::MAX),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // asinh(-<most-positive-float>), no overflow
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"-710.4758600739439e0".as_ptr(),
                c"asinh(-1.7976931348623157e308)".as_ptr(),
                &-710.4758600739439e0,
                &asinh(-f64::MAX),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static IEEE754_ASINH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ieee754_asinh_test_test_info() {
    *IEEE754_ASINH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIeee754AsinhTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Ieee754".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Asinh".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                69,
            ),
            UniquePtrIeee754AsinhTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Ieee754AsinhTest>>(TestFactoryImplVtable::<
                    Ieee754AsinhTest,
                >::new_ieee754_asinh_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Ieee754AsinhTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const IEEE754_ASINH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754AsinhTestVtable {
    pub destroy: unsafe fn(*mut Ieee754AsinhTest),
    pub delete: unsafe fn(*mut Ieee754AsinhTest),
    pub set_up: unsafe fn(*mut Ieee754AsinhTest),
    pub tear_down: unsafe fn(*mut Ieee754AsinhTest),
    pub test_body: unsafe fn(*mut Ieee754AsinhTest),
    pub setup: unsafe fn(*mut Ieee754AsinhTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IEEE754_ASINH_TEST_VTABLE: rt::Const<(rt::VTable<Ieee754AsinhTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Ieee754AsinhTestVtable {
        destroy: Ieee754AsinhTest::destroy,
        delete: |p0| unsafe {
            Ieee754AsinhTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Ieee754AsinhTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754AtanTest {
    pub base: Test,
}

impl Ieee754AtanTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"atan(kQNaN)".as_ptr(),
                &atan(Q_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"atan(kSNaN)".as_ptr(),
                &atan(S_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<BitEqMatcherP<f64>>::call::<f64, BitEqMatcherP<f64>, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<BitEqMatcherP<f64>>(bit_eq::<f64>(-0.0)),
                c"atan(-0.0)".as_ptr(),
                &atan(-0.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<BitEqMatcherP<f64>>::call::<f64, BitEqMatcherP<f64>, 0, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<BitEqMatcherP<f64>>(bit_eq::<f64>(0.0)),
                c"atan(0.0)".as_ptr(),
                &atan(0.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        109,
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
                c"1.5707963267948966".as_ptr(),
                c"atan(kInfinity)".as_ptr(),
                1.5707963267948966,
                atan(INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        110,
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
                c"-1.5707963267948966".as_ptr(),
                c"atan(-kInfinity)".as_ptr(),
                -1.5707963267948966,
                atan(-INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static IEEE754_ATAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ieee754_atan_test_test_info() {
    *IEEE754_ATAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIeee754AtanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Ieee754".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Atan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    105,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                105,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                105,
            ),
            UniquePtrIeee754AtanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Ieee754AtanTest>>(TestFactoryImplVtable::<
                    Ieee754AtanTest,
                >::new_ieee754_atan_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Ieee754AtanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const IEEE754_ATAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754AtanTestVtable {
    pub destroy: unsafe fn(*mut Ieee754AtanTest),
    pub delete: unsafe fn(*mut Ieee754AtanTest),
    pub set_up: unsafe fn(*mut Ieee754AtanTest),
    pub tear_down: unsafe fn(*mut Ieee754AtanTest),
    pub test_body: unsafe fn(*mut Ieee754AtanTest),
    pub setup: unsafe fn(*mut Ieee754AtanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IEEE754_ATAN_TEST_VTABLE: rt::Const<(rt::VTable<Ieee754AtanTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Ieee754AtanTestVtable {
        destroy: Ieee754AtanTest::destroy,
        delete: |p0| unsafe {
            Ieee754AtanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Ieee754AtanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754Atan2Test {
    pub base: Test,
}

impl Ieee754Atan2Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"atan2(kQNaN, kQNaN)".as_ptr(),
                &atan2(Q_NAN, Q_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        115,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"atan2(kQNaN, kSNaN)".as_ptr(),
                &atan2(Q_NAN, S_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"atan2(kSNaN, kQNaN)".as_ptr(),
                &atan2(S_NAN, Q_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"atan2(kSNaN, kSNaN)".as_ptr(),
                &atan2(S_NAN, S_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        118,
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
                c"0.7853981633974483".as_ptr(),
                c"atan2(kInfinity, kInfinity)".as_ptr(),
                0.7853981633974483,
                atan2(INFINITY, INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        119,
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
                c"2.356194490192345".as_ptr(),
                c"atan2(kInfinity, -kInfinity)".as_ptr(),
                2.356194490192345,
                atan2(INFINITY, -INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        120,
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
                c"-0.7853981633974483".as_ptr(),
                c"atan2(-kInfinity, kInfinity)".as_ptr(),
                -0.7853981633974483,
                atan2(-INFINITY, INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        121,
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
                c"-2.356194490192345".as_ptr(),
                c"atan2(-kInfinity, -kInfinity)".as_ptr(),
                -2.356194490192345,
                atan2(-INFINITY, -INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        122,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static IEEE754_ATAN2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ieee754_atan2_test_test_info() {
    *IEEE754_ATAN2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIeee754Atan2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Ieee754".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Atan2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    114,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                114,
            ),
            UniquePtrIeee754Atan2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Ieee754Atan2Test>>(TestFactoryImplVtable::<
                    Ieee754Atan2Test,
                >::new_ieee754_atan2_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Ieee754Atan2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const IEEE754_ATAN2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754Atan2TestVtable {
    pub destroy: unsafe fn(*mut Ieee754Atan2Test),
    pub delete: unsafe fn(*mut Ieee754Atan2Test),
    pub set_up: unsafe fn(*mut Ieee754Atan2Test),
    pub tear_down: unsafe fn(*mut Ieee754Atan2Test),
    pub test_body: unsafe fn(*mut Ieee754Atan2Test),
    pub setup: unsafe fn(*mut Ieee754Atan2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IEEE754_ATAN2_TEST_VTABLE: rt::Const<(rt::VTable<Ieee754Atan2TestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Ieee754Atan2TestVtable {
        destroy: Ieee754Atan2Test::destroy,
        delete: |p0| unsafe {
            Ieee754Atan2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Ieee754Atan2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754AtanhTest {
    pub base: Test,
}

impl Ieee754AtanhTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"atanh(kQNaN)".as_ptr(),
                &atanh(Q_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"atanh(kSNaN)".as_ptr(),
                &atanh(S_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"atanh(kInfinity)".as_ptr(),
                &atanh(INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        128,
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
                c"kInfinity".as_ptr(),
                c"atanh(1)".as_ptr(),
                INFINITY_STATIC.p(),
                &atanh(1.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        129,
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
                c"-kInfinity".as_ptr(),
                c"atanh(-1)".as_ptr(),
                &-INFINITY,
                &atanh(-1.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        130,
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
                c"0.54930614433405478".as_ptr(),
                c"atanh(0.5)".as_ptr(),
                0.54930614433405478,
                atanh(0.5),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static IEEE754_ATANH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ieee754_atanh_test_test_info() {
    *IEEE754_ATANH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIeee754AtanhTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Ieee754".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Atanh".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    125,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                125,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                125,
            ),
            UniquePtrIeee754AtanhTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Ieee754AtanhTest>>(TestFactoryImplVtable::<
                    Ieee754AtanhTest,
                >::new_ieee754_atanh_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Ieee754AtanhTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const IEEE754_ATANH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754AtanhTestVtable {
    pub destroy: unsafe fn(*mut Ieee754AtanhTest),
    pub delete: unsafe fn(*mut Ieee754AtanhTest),
    pub set_up: unsafe fn(*mut Ieee754AtanhTest),
    pub tear_down: unsafe fn(*mut Ieee754AtanhTest),
    pub test_body: unsafe fn(*mut Ieee754AtanhTest),
    pub setup: unsafe fn(*mut Ieee754AtanhTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IEEE754_ATANH_TEST_VTABLE: rt::Const<(rt::VTable<Ieee754AtanhTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Ieee754AtanhTestVtable {
        destroy: Ieee754AtanhTest::destroy,
        delete: |p0| unsafe {
            Ieee754AtanhTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Ieee754AtanhTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754CosTest {
    pub base: Test,
}

impl Ieee754CosTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test values mentioned in the ECMA_SCRIPT spec.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"cos(kQNaN)".as_ptr(),
                &cos(Q_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"cos(kSNaN)".as_ptr(),
                &cos(S_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"cos(kInfinity)".as_ptr(),
                &cos(INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"cos(-kInfinity)".as_ptr(),
                &cos(-INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Tests for cos for |x| < pi/4
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"1.0".as_ptr(),
                c"1 / cos(-0.0)".as_ptr(),
                &1.0,
                &(1.0 / cos(-0.0)),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        142,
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
                c"1.0".as_ptr(),
                c"1 / cos(0.0)".as_ptr(),
                &1.0,
                &(1.0 / cos(0.0)),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        143,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // cos(x) = 1 for |x| < 2^-27
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, f64>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"cos(2.3283064365386963e-10)".as_ptr(),
                &1,
                &cos(2.3283064365386963e-10),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, f64>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"cos(-2.3283064365386963e-10)".as_ptr(),
                &1,
                &cos(-2.3283064365386963e-10),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test KERNELCOS for |x| < 0.3.
        // cos(pi/20) = sqrt(sqrt(2)*sqrt(sqrt(5)+5)+4)/2^(3/2)
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"0.9876883405951378".as_ptr(),
                c"cos(0.15707963267948966)".as_ptr(),
                &0.9876883405951378,
                &cos(0.15707963267948966),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test KERNELCOS for x ~= 0.78125
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"0.7100335477927638".as_ptr(),
                c"cos(0.7812504768371582)".as_ptr(),
                &0.7100335477927638,
                &cos(0.7812504768371582),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        151,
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
                c"0.7100338835660797".as_ptr(),
                c"cos(0.78125)".as_ptr(),
                &0.7100338835660797,
                &cos(0.78125),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        152,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test KERNELCOS for |x| > 0.3.
        // cos(pi/8) = sqrt(sqrt(2)+1)/2^(3/4)
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"0.9238795325112867".as_ptr(),
                c"cos(0.39269908169872414)".as_ptr(),
                &0.9238795325112867,
                &cos(0.39269908169872414),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test KERNELTAN for |x| < 0.67434.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"0.9238795325112867".as_ptr(),
                c"cos(-0.39269908169872414)".as_ptr(),
                &0.9238795325112867,
                &cos(-0.39269908169872414),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        157,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Tests for cos.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, f64>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"cos(3.725290298461914e-9)".as_ptr(),
                &1,
                &cos(3.725290298461914e-9),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Cover different code paths in KERNELCOS.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"0.9689124217106447".as_ptr(),
                c"cos(0.25)".as_ptr(),
                &0.9689124217106447,
                &cos(0.25),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        162,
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
                c"0.8775825618903728".as_ptr(),
                c"cos(0.5)".as_ptr(),
                &0.8775825618903728,
                &cos(0.5),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        163,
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
                c"0.7073882691671998".as_ptr(),
                c"cos(0.785)".as_ptr(),
                &0.7073882691671998,
                &cos(0.785),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test that cos(Math.PI/2) != 0 since Math.PI is not exact.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"6.123233995736766e-17".as_ptr(),
                c"cos(1.5707963267948966)".as_ptr(),
                &6.123233995736766e-17,
                &cos(1.5707963267948966),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test cos for various phases.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"0.7071067811865474".as_ptr(),
                c"cos(7.0 / 4 * kPI)".as_ptr(),
                &0.7071067811865474,
                &cos(7.0 / 4.0 * PI),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        168,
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
                c"0.7071067811865477".as_ptr(),
                c"cos(9.0 / 4 * kPI)".as_ptr(),
                &0.7071067811865477,
                &cos(9.0 / 4.0 * PI),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        169,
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
                c"-0.7071067811865467".as_ptr(),
                c"cos(11.0 / 4 * kPI)".as_ptr(),
                &-0.7071067811865467,
                &cos(11.0 / 4.0 * PI),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        170,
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
                c"-0.7071067811865471".as_ptr(),
                c"cos(13.0 / 4 * kPI)".as_ptr(),
                &-0.7071067811865471,
                &cos(13.0 / 4.0 * PI),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        171,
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
                c"0.9367521275331447".as_ptr(),
                c"cos(1000000.0)".as_ptr(),
                &0.9367521275331447,
                &cos(1000000.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        172,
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
                c"-3.435757038074824e-12".as_ptr(),
                c"cos(1048575.0 / 2 * kPI)".as_ptr(),
                &-3.435757038074824e-12,
                &cos(1048575.0 / 2.0 * PI),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test Hayne-Panek reduction.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"-0.9258790228548379e0".as_ptr(),
                c"cos(kTwo120)".as_ptr(),
                &-0.9258790228548379e0,
                &cos(TWO120),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        176,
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
                c"-0.9258790228548379e0".as_ptr(),
                c"cos(-kTwo120)".as_ptr(),
                &-0.9258790228548379e0,
                &cos(-TWO120),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static IEEE754_COS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ieee754_cos_test_test_info() {
    *IEEE754_COS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIeee754CosTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Ieee754".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Cos".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    134,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                134,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                134,
            ),
            UniquePtrIeee754CosTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Ieee754CosTest>>(
                    TestFactoryImplVtable::<Ieee754CosTest>::new_ieee754_cos_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Ieee754CosTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const IEEE754_COS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754CosTestVtable {
    pub destroy: unsafe fn(*mut Ieee754CosTest),
    pub delete: unsafe fn(*mut Ieee754CosTest),
    pub set_up: unsafe fn(*mut Ieee754CosTest),
    pub tear_down: unsafe fn(*mut Ieee754CosTest),
    pub test_body: unsafe fn(*mut Ieee754CosTest),
    pub setup: unsafe fn(*mut Ieee754CosTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IEEE754_COS_TEST_VTABLE: rt::Const<(rt::VTable<Ieee754CosTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Ieee754CosTestVtable {
        destroy: Ieee754CosTest::destroy,
        delete: |p0| unsafe {
            Ieee754CosTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Ieee754CosTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754SinTest {
    pub base: Test,
}

impl Ieee754SinTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test values mentioned in the ECMA_SCRIPT spec.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"sin(kQNaN)".as_ptr(),
                &sin(Q_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"sin(kSNaN)".as_ptr(),
                &sin(S_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        183,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"sin(kInfinity)".as_ptr(),
                &sin(INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"sin(-kInfinity)".as_ptr(),
                &sin(-INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Tests for sin for |x| < pi/4
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"-kInfinity".as_ptr(),
                c"Divide(1.0, sin(-0.0))".as_ptr(),
                &-INFINITY,
                &divide_f64(1.0, sin(-0.0)),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        188,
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
                c"kInfinity".as_ptr(),
                c"Divide(1.0, sin(0.0))".as_ptr(),
                INFINITY_STATIC.p(),
                &divide_f64(1.0, sin(0.0)),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // sin(x) = x for x < 2^-27
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"2.3283064365386963e-10".as_ptr(),
                c"sin(2.3283064365386963e-10)".as_ptr(),
                &2.3283064365386963e-10,
                &sin(2.3283064365386963e-10),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        191,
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
                c"-2.3283064365386963e-10".as_ptr(),
                c"sin(-2.3283064365386963e-10)".as_ptr(),
                &-2.3283064365386963e-10,
                &sin(-2.3283064365386963e-10),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // sin(pi/8) = sqrt(sqrt(2)-1)/2^(3/4)
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"0.3826834323650898".as_ptr(),
                c"sin(0.39269908169872414)".as_ptr(),
                &0.3826834323650898,
                &sin(0.39269908169872414),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        194,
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
                c"-0.3826834323650898".as_ptr(),
                c"sin(-0.39269908169872414)".as_ptr(),
                &-0.3826834323650898,
                &sin(-0.39269908169872414),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Tests for sin.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"0.479425538604203".as_ptr(),
                c"sin(0.5)".as_ptr(),
                &0.479425538604203,
                &sin(0.5),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        198,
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
                c"-0.479425538604203".as_ptr(),
                c"sin(-0.5)".as_ptr(),
                &-0.479425538604203,
                &sin(-0.5),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        199,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, f64>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"sin(kPI / 2.0)".as_ptr(),
                &1,
                &sin(PI / 2.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, f64>(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"sin(-kPI / 2.0)".as_ptr(),
                &-1,
                &sin(-PI / 2.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        201,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test that sin(Math.PI) != 0 since Math.PI is not exact.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"1.2246467991473532e-16".as_ptr(),
                c"sin(kPI)".as_ptr(),
                &1.2246467991473532e-16,
                &sin(PI),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        203,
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
                c"-7.047032979958965e-14".as_ptr(),
                c"sin(2200.0 * kPI)".as_ptr(),
                &-7.047032979958965e-14,
                &sin(2200.0 * PI),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        204,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test sin for various phases.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"-0.7071067811865477".as_ptr(),
                c"sin(7.0 / 4.0 * kPI)".as_ptr(),
                &-0.7071067811865477,
                &sin(7.0 / 4.0 * PI),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        206,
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
                c"0.7071067811865474".as_ptr(),
                c"sin(9.0 / 4.0 * kPI)".as_ptr(),
                &0.7071067811865474,
                &sin(9.0 / 4.0 * PI),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        207,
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
                c"0.7071067811865483".as_ptr(),
                c"sin(11.0 / 4.0 * kPI)".as_ptr(),
                &0.7071067811865483,
                &sin(11.0 / 4.0 * PI),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        208,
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
                c"-0.7071067811865479".as_ptr(),
                c"sin(13.0 / 4.0 * kPI)".as_ptr(),
                &-0.7071067811865479,
                &sin(13.0 / 4.0 * PI),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        209,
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
                c"-3.2103381051568376e-11".as_ptr(),
                c"sin(1048576.0 / 4 * kPI)".as_ptr(),
                &-3.2103381051568376e-11,
                &sin(1048576.0 / 4.0 * PI),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        210,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test Hayne-Panek reduction.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"0.377820109360752e0".as_ptr(),
                c"sin(kTwo120)".as_ptr(),
                &0.377820109360752e0,
                &sin(TWO120),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        213,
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
                c"-0.377820109360752e0".as_ptr(),
                c"sin(-kTwo120)".as_ptr(),
                &-0.377820109360752e0,
                &sin(-TWO120),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        214,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static IEEE754_SIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ieee754_sin_test_test_info() {
    *IEEE754_SIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIeee754SinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Ieee754".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Sin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    180,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                180,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                180,
            ),
            UniquePtrIeee754SinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Ieee754SinTest>>(
                    TestFactoryImplVtable::<Ieee754SinTest>::new_ieee754_sin_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Ieee754SinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const IEEE754_SIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754SinTestVtable {
    pub destroy: unsafe fn(*mut Ieee754SinTest),
    pub delete: unsafe fn(*mut Ieee754SinTest),
    pub set_up: unsafe fn(*mut Ieee754SinTest),
    pub tear_down: unsafe fn(*mut Ieee754SinTest),
    pub test_body: unsafe fn(*mut Ieee754SinTest),
    pub setup: unsafe fn(*mut Ieee754SinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IEEE754_SIN_TEST_VTABLE: rt::Const<(rt::VTable<Ieee754SinTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Ieee754SinTestVtable {
        destroy: Ieee754SinTest::destroy,
        delete: |p0| unsafe {
            Ieee754SinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Ieee754SinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754CoshTest {
    pub base: Test,
}

impl Ieee754CoshTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test values mentioned in the ECMA_SCRIPT spec.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"cosh(kQNaN)".as_ptr(),
                &cosh(Q_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"cosh(kSNaN)".as_ptr(),
                &cosh(S_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<f64>::call_2::<f64, true>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<f64>(INFINITY),
                c"cosh(kInfinity)".as_ptr(),
                &cosh(INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        221,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<f64>::call_2::<f64, true>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<f64>(INFINITY),
                c"cosh(-kInfinity)".as_ptr(),
                &cosh(-INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, f64>(&raw mut gtest_ar, c"1".as_ptr(), c"cosh(0.0)".as_ptr(), &1, &cosh(0.0));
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, f64>(&raw mut gtest_ar, c"1".as_ptr(), c"cosh(-0.0)".as_ptr(), &1, &cosh(-0.0));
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        224,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static IEEE754_COSH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ieee754_cosh_test_test_info() {
    *IEEE754_COSH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIeee754CoshTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Ieee754".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Cosh".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    217,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                217,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                217,
            ),
            UniquePtrIeee754CoshTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Ieee754CoshTest>>(TestFactoryImplVtable::<
                    Ieee754CoshTest,
                >::new_ieee754_cosh_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Ieee754CoshTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const IEEE754_COSH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754CoshTestVtable {
    pub destroy: unsafe fn(*mut Ieee754CoshTest),
    pub delete: unsafe fn(*mut Ieee754CoshTest),
    pub set_up: unsafe fn(*mut Ieee754CoshTest),
    pub tear_down: unsafe fn(*mut Ieee754CoshTest),
    pub test_body: unsafe fn(*mut Ieee754CoshTest),
    pub setup: unsafe fn(*mut Ieee754CoshTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IEEE754_COSH_TEST_VTABLE: rt::Const<(rt::VTable<Ieee754CoshTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Ieee754CoshTestVtable {
        destroy: Ieee754CoshTest::destroy,
        delete: |p0| unsafe {
            Ieee754CoshTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Ieee754CoshTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754ExpTest {
    pub base: Test,
}

impl Ieee754ExpTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"exp(kQNaN)".as_ptr(),
                &exp(Q_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"exp(kSNaN)".as_ptr(),
                &exp(S_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        229,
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
                c"0.0".as_ptr(),
                c"exp(-kInfinity)".as_ptr(),
                &0.0,
                &exp(-INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        230,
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
                c"0.0".as_ptr(),
                c"exp(-1000)".as_ptr(),
                &0.0,
                &exp(-1e03),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        231,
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
                c"0.0".as_ptr(),
                c"exp(-745.1332191019412)".as_ptr(),
                &0.0,
                &exp(-745.1332191019412),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        232,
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
                c"2.2250738585072626e-308".as_ptr(),
                c"exp(-708.39641853226408)".as_ptr(),
                &2.2250738585072626e-308,
                &exp(-708.39641853226408),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        233,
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
                c"3.307553003638408e-308".as_ptr(),
                c"exp(-708.0)".as_ptr(),
                &3.307553003638408e-308,
                &exp(-708.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        234,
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
                c"4.9406564584124654e-324".as_ptr(),
                c"exp(-7.45133219101941108420e+02)".as_ptr(),
                &4.9406564584124654e-324,
                &exp(-7.45133219101941108420e+02),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        235,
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
                c"0.36787944117144233".as_ptr(),
                c"exp(-1.0)".as_ptr(),
                &0.36787944117144233,
                &exp(-1.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(&raw mut gtest_ar, c"1.0".as_ptr(), c"exp(-0.0)".as_ptr(), &1.0, &exp(-0.0));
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(&raw mut gtest_ar, c"1.0".as_ptr(), c"exp(0.0)".as_ptr(), &1.0, &exp(0.0));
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        238,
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
                c"1.0".as_ptr(),
                c"exp(2.2250738585072014e-308)".as_ptr(),
                &1.0,
                &exp(f64::MIN_POSITIVE),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test that exp(x) is monotonic near 1.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_f64(
                &raw mut gtest_ar,
                c"exp(1.0)".as_ptr(),
                c"exp(0.9999999999999999)".as_ptr(),
                &exp(1.0),
                &exp(0.9999999999999999),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_f64(
                &raw mut gtest_ar,
                c"exp(1.0)".as_ptr(),
                c"exp(1.0000000000000002)".as_ptr(),
                &exp(1.0),
                &exp(1.0000000000000002),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        243,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test that we produce the correctly rounded result for 1.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"kE".as_ptr(),
                c"exp(1.0)".as_ptr(),
                E_STATIC.p(),
                &exp(1.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        246,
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
                c"7.38905609893065e0".as_ptr(),
                c"exp(2.0)".as_ptr(),
                &7.38905609893065e0,
                &exp(2.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        248,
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
                c"1.7976931348622732e308".as_ptr(),
                c"exp(7.09782712893383973096e+02)".as_ptr(),
                &1.7976931348622732e308,
                &exp(7.09782712893383973096e+02),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        249,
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
                c"2.6881171418161356e+43".as_ptr(),
                c"exp(100.0)".as_ptr(),
                &2.6881171418161356e+43,
                &exp(100.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        250,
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
                c"8.218407461554972e+307".as_ptr(),
                c"exp(709.0)".as_ptr(),
                &8.218407461554972e+307,
                &exp(709.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        251,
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
                c"1.7968190737295725e308".as_ptr(),
                c"exp(709.7822265625e0)".as_ptr(),
                &1.7968190737295725e308,
                &exp(709.7822265625e0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        252,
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
                c"kInfinity".as_ptr(),
                c"exp(709.7827128933841e0)".as_ptr(),
                INFINITY_STATIC.p(),
                &exp(709.7827128933841e0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        253,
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
                c"kInfinity".as_ptr(),
                c"exp(710.0)".as_ptr(),
                INFINITY_STATIC.p(),
                &exp(710.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        254,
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
                c"kInfinity".as_ptr(),
                c"exp(1000.0)".as_ptr(),
                INFINITY_STATIC.p(),
                &exp(1000.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        255,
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
                c"kInfinity".as_ptr(),
                c"exp(kInfinity)".as_ptr(),
                INFINITY_STATIC.p(),
                &exp(INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        256,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static IEEE754_EXP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ieee754_exp_test_test_info() {
    *IEEE754_EXP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIeee754ExpTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Ieee754".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Exp".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    227,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                227,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                227,
            ),
            UniquePtrIeee754ExpTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Ieee754ExpTest>>(
                    TestFactoryImplVtable::<Ieee754ExpTest>::new_ieee754_exp_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Ieee754ExpTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const IEEE754_EXP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754ExpTestVtable {
    pub destroy: unsafe fn(*mut Ieee754ExpTest),
    pub delete: unsafe fn(*mut Ieee754ExpTest),
    pub set_up: unsafe fn(*mut Ieee754ExpTest),
    pub tear_down: unsafe fn(*mut Ieee754ExpTest),
    pub test_body: unsafe fn(*mut Ieee754ExpTest),
    pub setup: unsafe fn(*mut Ieee754ExpTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IEEE754_EXP_TEST_VTABLE: rt::Const<(rt::VTable<Ieee754ExpTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Ieee754ExpTestVtable {
        destroy: Ieee754ExpTest::destroy,
        delete: |p0| unsafe {
            Ieee754ExpTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Ieee754ExpTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754Expm1Test {
    pub base: Test,
}

impl Ieee754Expm1Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"expm1(kQNaN)".as_ptr(),
                &expm1(Q_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        260,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"expm1(kSNaN)".as_ptr(),
                &expm1(S_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        261,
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
                c"-1.0".as_ptr(),
                c"expm1(-kInfinity)".as_ptr(),
                &-1.0,
                &expm1(-INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        262,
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
                c"kInfinity".as_ptr(),
                c"expm1(kInfinity)".as_ptr(),
                INFINITY_STATIC.p(),
                &expm1(INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        263,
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
                c"0.0".as_ptr(),
                c"expm1(-0.0)".as_ptr(),
                &0.0,
                &expm1(-0.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        264,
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
                c"0.0".as_ptr(),
                c"expm1(0.0)".as_ptr(),
                &0.0,
                &expm1(0.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        265,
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
                c"1.7182818284590453".as_ptr(),
                c"expm1(1.0)".as_ptr(),
                &1.7182818284590453,
                &expm1(1.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        266,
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
                c"2.6881171418161356e+43".as_ptr(),
                c"expm1(100.0)".as_ptr(),
                &2.6881171418161356e+43,
                &expm1(100.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        267,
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
                c"8.218407461554972e+307".as_ptr(),
                c"expm1(709.0)".as_ptr(),
                &8.218407461554972e+307,
                &expm1(709.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        268,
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
                c"kInfinity".as_ptr(),
                c"expm1(710.0)".as_ptr(),
                INFINITY_STATIC.p(),
                &expm1(710.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        269,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static IEEE754_EXPM1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ieee754_expm1_test_test_info() {
    *IEEE754_EXPM1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIeee754Expm1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Ieee754".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Expm1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    259,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                259,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                259,
            ),
            UniquePtrIeee754Expm1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Ieee754Expm1Test>>(TestFactoryImplVtable::<
                    Ieee754Expm1Test,
                >::new_ieee754_expm1_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Ieee754Expm1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const IEEE754_EXPM1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754Expm1TestVtable {
    pub destroy: unsafe fn(*mut Ieee754Expm1Test),
    pub delete: unsafe fn(*mut Ieee754Expm1Test),
    pub set_up: unsafe fn(*mut Ieee754Expm1Test),
    pub tear_down: unsafe fn(*mut Ieee754Expm1Test),
    pub test_body: unsafe fn(*mut Ieee754Expm1Test),
    pub setup: unsafe fn(*mut Ieee754Expm1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IEEE754_EXPM1_TEST_VTABLE: rt::Const<(rt::VTable<Ieee754Expm1TestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Ieee754Expm1TestVtable {
        destroy: Ieee754Expm1Test::destroy,
        delete: |p0| unsafe {
            Ieee754Expm1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Ieee754Expm1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754LogTest {
    pub base: Test,
}

impl Ieee754LogTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"log(kQNaN)".as_ptr(),
                &log(Q_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        273,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"log(kSNaN)".as_ptr(),
                &log(S_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        274,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"log(-kInfinity)".as_ptr(),
                &log(-INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        275,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"log(-1.0)".as_ptr(),
                &log(-1.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        276,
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
                c"-kInfinity".as_ptr(),
                c"log(-0.0)".as_ptr(),
                &-INFINITY,
                &log(-0.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        277,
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
                c"-kInfinity".as_ptr(),
                c"log(0.0)".as_ptr(),
                &-INFINITY,
                &log(0.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        278,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(&raw mut gtest_ar, c"0.0".as_ptr(), c"log(1.0)".as_ptr(), &0.0, &log(1.0));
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        279,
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
                c"kInfinity".as_ptr(),
                c"log(kInfinity)".as_ptr(),
                INFINITY_STATIC.p(),
                &log(INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        280,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test that log(E) produces the correctly rounded result.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(&raw mut gtest_ar, c"1.0".as_ptr(), c"log(kE)".as_ptr(), &1.0, &log(E));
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        283,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static IEEE754_LOG_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ieee754_log_test_test_info() {
    *IEEE754_LOG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIeee754LogTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Ieee754".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Log".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    272,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                272,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                272,
            ),
            UniquePtrIeee754LogTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Ieee754LogTest>>(
                    TestFactoryImplVtable::<Ieee754LogTest>::new_ieee754_log_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Ieee754LogTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const IEEE754_LOG_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754LogTestVtable {
    pub destroy: unsafe fn(*mut Ieee754LogTest),
    pub delete: unsafe fn(*mut Ieee754LogTest),
    pub set_up: unsafe fn(*mut Ieee754LogTest),
    pub tear_down: unsafe fn(*mut Ieee754LogTest),
    pub test_body: unsafe fn(*mut Ieee754LogTest),
    pub setup: unsafe fn(*mut Ieee754LogTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IEEE754_LOG_TEST_VTABLE: rt::Const<(rt::VTable<Ieee754LogTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Ieee754LogTestVtable {
        destroy: Ieee754LogTest::destroy,
        delete: |p0| unsafe {
            Ieee754LogTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Ieee754LogTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754Log1pTest {
    pub base: Test,
}

impl Ieee754Log1pTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"log1p(kQNaN)".as_ptr(),
                &log1p(Q_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        287,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"log1p(kSNaN)".as_ptr(),
                &log1p(S_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        288,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"log1p(-kInfinity)".as_ptr(),
                &log1p(-INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        289,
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
                c"-kInfinity".as_ptr(),
                c"log1p(-1.0)".as_ptr(),
                &-INFINITY,
                &log1p(-1.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        290,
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
                c"0.0".as_ptr(),
                c"log1p(0.0)".as_ptr(),
                &0.0,
                &log1p(0.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        291,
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
                c"-0.0".as_ptr(),
                c"log1p(-0.0)".as_ptr(),
                &-0.0,
                &log1p(-0.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        292,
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
                c"kInfinity".as_ptr(),
                c"log1p(kInfinity)".as_ptr(),
                INFINITY_STATIC.p(),
                &log1p(INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        293,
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
                c"6.9756137364252422e-03".as_ptr(),
                c"log1p(0.007)".as_ptr(),
                &6.9756137364252422e-03,
                &log1p(0.007),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        294,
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
                c"709.782712893384".as_ptr(),
                c"log1p(1.7976931348623157e308)".as_ptr(),
                &709.782712893384,
                &log1p(f64::MAX),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        295,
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
                c"2.7755575615628914e-17".as_ptr(),
                c"log1p(2.7755575615628914e-17)".as_ptr(),
                &2.7755575615628914e-17,
                &log1p(2.7755575615628914e-17),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        296,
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
                c"9.313225741817976e-10".as_ptr(),
                c"log1p(9.313225746154785e-10)".as_ptr(),
                &9.313225741817976e-10,
                &log1p(9.313225746154785e-10),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        297,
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
                c"-0.2876820724517809".as_ptr(),
                c"log1p(-0.25)".as_ptr(),
                &-0.2876820724517809,
                &log1p(-0.25),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        298,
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
                c"0.22314355131420976".as_ptr(),
                c"log1p(0.25)".as_ptr(),
                &0.22314355131420976,
                &log1p(0.25),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        299,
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
                c"2.3978952727983707".as_ptr(),
                c"log1p(10)".as_ptr(),
                &2.3978952727983707,
                &log1p(1e01),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        300,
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
                c"36.841361487904734".as_ptr(),
                c"log1p(10e15)".as_ptr(),
                &36.841361487904734,
                &log1p(10e15),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        301,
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
                c"37.08337388996168".as_ptr(),
                c"log1p(12738099905822720)".as_ptr(),
                &37.08337388996168,
                &log1p(1.273809990582272e16),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        302,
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
                c"37.08336444902049".as_ptr(),
                c"log1p(12737979646738432)".as_ptr(),
                &37.08336444902049,
                &log1p(12737979646738432.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        303,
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
                c"1.3862943611198906".as_ptr(),
                c"log1p(3)".as_ptr(),
                &1.3862943611198906,
                &log1p(3.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        304,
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
                c"1.3862945995384413".as_ptr(),
                c"log1p(3 + 9.5367431640625e-7)".as_ptr(),
                &1.3862945995384413,
                &log1p(3.0 + 9.5367431640625e-7),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        305,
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
                c"0.5596157879354227".as_ptr(),
                c"log1p(0.75)".as_ptr(),
                &0.5596157879354227,
                &log1p(0.75),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        306,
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
                c"0.8109302162163288".as_ptr(),
                c"log1p(1.25)".as_ptr(),
                &0.8109302162163288,
                &log1p(1.25),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        307,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static IEEE754_LOG1P_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ieee754_log1p_test_test_info() {
    *IEEE754_LOG1P_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIeee754Log1pTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Ieee754".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Log1p".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    286,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                286,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                286,
            ),
            UniquePtrIeee754Log1pTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Ieee754Log1pTest>>(TestFactoryImplVtable::<
                    Ieee754Log1pTest,
                >::new_ieee754_log1p_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Ieee754Log1pTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const IEEE754_LOG1P_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754Log1pTestVtable {
    pub destroy: unsafe fn(*mut Ieee754Log1pTest),
    pub delete: unsafe fn(*mut Ieee754Log1pTest),
    pub set_up: unsafe fn(*mut Ieee754Log1pTest),
    pub tear_down: unsafe fn(*mut Ieee754Log1pTest),
    pub test_body: unsafe fn(*mut Ieee754Log1pTest),
    pub setup: unsafe fn(*mut Ieee754Log1pTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IEEE754_LOG1P_TEST_VTABLE: rt::Const<(rt::VTable<Ieee754Log1pTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Ieee754Log1pTestVtable {
        destroy: Ieee754Log1pTest::destroy,
        delete: |p0| unsafe {
            Ieee754Log1pTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Ieee754Log1pTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754Log2Test {
    pub base: Test,
}

impl Ieee754Log2Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"log2(kQNaN)".as_ptr(),
                &log2(Q_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"log2(kSNaN)".as_ptr(),
                &log2(S_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        312,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"log2(-kInfinity)".as_ptr(),
                &log2(-INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        313,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"log2(-1.0)".as_ptr(),
                &log2(-1.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        314,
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
                c"-kInfinity".as_ptr(),
                c"log2(0.0)".as_ptr(),
                &-INFINITY,
                &log2(0.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        315,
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
                c"-kInfinity".as_ptr(),
                c"log2(-0.0)".as_ptr(),
                &-INFINITY,
                &log2(-0.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        316,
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
                c"kInfinity".as_ptr(),
                c"log2(kInfinity)".as_ptr(),
                INFINITY_STATIC.p(),
                &log2(INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        317,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static IEEE754_LOG2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ieee754_log2_test_test_info() {
    *IEEE754_LOG2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIeee754Log2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Ieee754".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Log2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    310,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                310,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                310,
            ),
            UniquePtrIeee754Log2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Ieee754Log2Test>>(TestFactoryImplVtable::<
                    Ieee754Log2Test,
                >::new_ieee754_log2_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Ieee754Log2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const IEEE754_LOG2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754Log2TestVtable {
    pub destroy: unsafe fn(*mut Ieee754Log2Test),
    pub delete: unsafe fn(*mut Ieee754Log2Test),
    pub set_up: unsafe fn(*mut Ieee754Log2Test),
    pub tear_down: unsafe fn(*mut Ieee754Log2Test),
    pub test_body: unsafe fn(*mut Ieee754Log2Test),
    pub setup: unsafe fn(*mut Ieee754Log2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IEEE754_LOG2_TEST_VTABLE: rt::Const<(rt::VTable<Ieee754Log2TestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Ieee754Log2TestVtable {
        destroy: Ieee754Log2Test::destroy,
        delete: |p0| unsafe {
            Ieee754Log2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Ieee754Log2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754Log10Test {
    pub base: Test,
}

impl Ieee754Log10Test {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"log10(kQNaN)".as_ptr(),
                &log10(Q_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        321,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"log10(kSNaN)".as_ptr(),
                &log10(S_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        322,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"log10(-kInfinity)".as_ptr(),
                &log10(-INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        323,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"log10(-1.0)".as_ptr(),
                &log10(-1.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        324,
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
                c"-kInfinity".as_ptr(),
                c"log10(0.0)".as_ptr(),
                &-INFINITY,
                &log10(0.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        325,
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
                c"-kInfinity".as_ptr(),
                c"log10(-0.0)".as_ptr(),
                &-INFINITY,
                &log10(-0.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        326,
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
                c"kInfinity".as_ptr(),
                c"log10(kInfinity)".as_ptr(),
                INFINITY_STATIC.p(),
                &log10(INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        327,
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
                c"3.0".as_ptr(),
                c"log10(1000.0)".as_ptr(),
                &3.0,
                &log10(1000.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        328,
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
                c"14.0".as_ptr(),
                c"log10(100000000000000)".as_ptr(),
                &14.0,
                &log10(1e14),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        329,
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
                c"3.7389561269540406".as_ptr(),
                c"log10(5482.2158)".as_ptr(),
                &3.7389561269540406,
                &log10(5482.2158),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        330,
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
                c"14.661551142893833".as_ptr(),
                c"log10(458723662312872.125782332587)".as_ptr(),
                &14.661551142893833,
                &log10(458723662312872.125782332587),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        331,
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
                c"-0.9083828622192334".as_ptr(),
                c"log10(0.12348583358871)".as_ptr(),
                &-0.9083828622192334,
                &log10(0.12348583358871),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        332,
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
                c"5.0".as_ptr(),
                c"log10(100000.0)".as_ptr(),
                &5.0,
                &log10(100000.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        333,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static IEEE754_LOG10_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ieee754_log10_test_test_info() {
    *IEEE754_LOG10_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIeee754Log10Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"Ieee754".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Log10".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    320,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                320,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                320,
            ),
            UniquePtrIeee754Log10Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Ieee754Log10Test>>(TestFactoryImplVtable::<
                    Ieee754Log10Test,
                >::new_ieee754_log10_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Ieee754Log10Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const IEEE754_LOG10_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754Log10TestVtable {
    pub destroy: unsafe fn(*mut Ieee754Log10Test),
    pub delete: unsafe fn(*mut Ieee754Log10Test),
    pub set_up: unsafe fn(*mut Ieee754Log10Test),
    pub tear_down: unsafe fn(*mut Ieee754Log10Test),
    pub test_body: unsafe fn(*mut Ieee754Log10Test),
    pub setup: unsafe fn(*mut Ieee754Log10Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IEEE754_LOG10_TEST_VTABLE: rt::Const<(rt::VTable<Ieee754Log10TestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Ieee754Log10TestVtable {
        destroy: Ieee754Log10Test::destroy,
        delete: |p0| unsafe {
            Ieee754Log10Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Ieee754Log10Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754CbrtTest {
    pub base: Test,
}

impl Ieee754CbrtTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"cbrt(kQNaN)".as_ptr(),
                &cbrt(Q_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        337,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"cbrt(kSNaN)".as_ptr(),
                &cbrt(S_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        338,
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
                c"kInfinity".as_ptr(),
                c"cbrt(kInfinity)".as_ptr(),
                INFINITY_STATIC.p(),
                &cbrt(INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        339,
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
                c"-kInfinity".as_ptr(),
                c"cbrt(-kInfinity)".as_ptr(),
                &-INFINITY,
                &cbrt(-INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        340,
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
                c"1.4422495703074083".as_ptr(),
                c"cbrt(3)".as_ptr(),
                &1.4422495703074083,
                &cbrt(3.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        341,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, f64>(
                &raw mut gtest_ar,
                c"100".as_ptr(),
                c"cbrt(100 * 100 * 100)".as_ptr(),
                &100,
                &cbrt((100i32 * 100 * 100) as f64),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        342,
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
                c"46.415888336127786".as_ptr(),
                c"cbrt(100000)".as_ptr(),
                &46.415888336127786,
                &cbrt(1e05),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        343,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static IEEE754_CBRT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ieee754_cbrt_test_test_info() {
    *IEEE754_CBRT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIeee754CbrtTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Ieee754".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Cbrt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    336,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                336,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                336,
            ),
            UniquePtrIeee754CbrtTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Ieee754CbrtTest>>(TestFactoryImplVtable::<
                    Ieee754CbrtTest,
                >::new_ieee754_cbrt_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Ieee754CbrtTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const IEEE754_CBRT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754CbrtTestVtable {
    pub destroy: unsafe fn(*mut Ieee754CbrtTest),
    pub delete: unsafe fn(*mut Ieee754CbrtTest),
    pub set_up: unsafe fn(*mut Ieee754CbrtTest),
    pub tear_down: unsafe fn(*mut Ieee754CbrtTest),
    pub test_body: unsafe fn(*mut Ieee754CbrtTest),
    pub setup: unsafe fn(*mut Ieee754CbrtTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IEEE754_CBRT_TEST_VTABLE: rt::Const<(rt::VTable<Ieee754CbrtTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Ieee754CbrtTestVtable {
        destroy: Ieee754CbrtTest::destroy,
        delete: |p0| unsafe {
            Ieee754CbrtTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Ieee754CbrtTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754SinhTest {
    pub base: Test,
}

impl Ieee754SinhTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test values mentioned in the ECMA_SCRIPT spec.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"sinh(kQNaN)".as_ptr(),
                &sinh(Q_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        348,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"sinh(kSNaN)".as_ptr(),
                &sinh(S_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        349,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<f64>::call_2::<f64, true>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<f64>(INFINITY),
                c"sinh(kInfinity)".as_ptr(),
                &sinh(INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        350,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<f64>::call_2::<f64, true>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<f64>(-INFINITY),
                c"sinh(-kInfinity)".as_ptr(),
                &sinh(-INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        351,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(&raw mut gtest_ar, c"0.0".as_ptr(), c"sinh(0.0)".as_ptr(), &0.0, &sinh(0.0));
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        352,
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
                c"-0.0".as_ptr(),
                c"sinh(-0.0)".as_ptr(),
                &-0.0,
                &sinh(-0.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        353,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static IEEE754_SINH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ieee754_sinh_test_test_info() {
    *IEEE754_SINH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIeee754SinhTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Ieee754".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Sinh".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    346,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                346,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                346,
            ),
            UniquePtrIeee754SinhTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Ieee754SinhTest>>(TestFactoryImplVtable::<
                    Ieee754SinhTest,
                >::new_ieee754_sinh_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Ieee754SinhTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const IEEE754_SINH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754SinhTestVtable {
    pub destroy: unsafe fn(*mut Ieee754SinhTest),
    pub delete: unsafe fn(*mut Ieee754SinhTest),
    pub set_up: unsafe fn(*mut Ieee754SinhTest),
    pub tear_down: unsafe fn(*mut Ieee754SinhTest),
    pub test_body: unsafe fn(*mut Ieee754SinhTest),
    pub setup: unsafe fn(*mut Ieee754SinhTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IEEE754_SINH_TEST_VTABLE: rt::Const<(rt::VTable<Ieee754SinhTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Ieee754SinhTestVtable {
        destroy: Ieee754SinhTest::destroy,
        delete: |p0| unsafe {
            Ieee754SinhTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Ieee754SinhTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754TanTest {
    pub base: Test,
}

impl Ieee754TanTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test values mentioned in the ECMA_SCRIPT spec.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"tan(kQNaN)".as_ptr(),
                &tan(Q_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        358,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"tan(kSNaN)".as_ptr(),
                &tan(S_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        359,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"tan(kInfinity)".as_ptr(),
                &tan(INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        360,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"tan(-kInfinity)".as_ptr(),
                &tan(-INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Tests for tan for |x| < pi/4
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"kInfinity".as_ptr(),
                c"Divide(1.0, tan(0.0))".as_ptr(),
                INFINITY_STATIC.p(),
                &divide_f64(1.0, tan(0.0)),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        364,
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
                c"-kInfinity".as_ptr(),
                c"Divide(1.0, tan(-0.0))".as_ptr(),
                &-INFINITY,
                &divide_f64(1.0, tan(-0.0)),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        365,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // tan(x) = x for |x| < 2^-28
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"2.3283064365386963e-10".as_ptr(),
                c"tan(2.3283064365386963e-10)".as_ptr(),
                &2.3283064365386963e-10,
                &tan(2.3283064365386963e-10),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        367,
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
                c"-2.3283064365386963e-10".as_ptr(),
                c"tan(-2.3283064365386963e-10)".as_ptr(),
                &-2.3283064365386963e-10,
                &tan(-2.3283064365386963e-10),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        368,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test KERNELTAN for |x| > 0.67434.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"0.8211418015898941".as_ptr(),
                c"tan(11.0 / 16.0)".as_ptr(),
                &0.8211418015898941,
                &tan(11.0 / 16.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        370,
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
                c"-0.8211418015898941".as_ptr(),
                c"tan(-11.0 / 16.0)".as_ptr(),
                &-0.8211418015898941,
                &tan(-11.0 / 16.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        371,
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
                c"0.41421356237309503".as_ptr(),
                c"tan(0.39269908169872414)".as_ptr(),
                &0.41421356237309503,
                &tan(0.39269908169872414),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        372,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // crbug/427468
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"0.7993357819992383".as_ptr(),
                c"tan(0.6743358)".as_ptr(),
                &0.7993357819992383,
                &tan(0.6743358),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        374,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Tests for tan.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"3.725290298461914e-9".as_ptr(),
                c"tan(3.725290298461914e-9)".as_ptr(),
                &3.725290298461914e-9,
                &tan(3.725290298461914e-9),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        377,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test that tan(PI/2) != Infinity since PI is not exact.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"1.633123935319537e16".as_ptr(),
                c"tan(kPI / 2)".as_ptr(),
                &1.633123935319537e16,
                &tan(PI / 2.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        379,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Cover different code paths in KERNELTAN (tangent and cotangent)
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"0.5463024898437905".as_ptr(),
                c"tan(0.5)".as_ptr(),
                &0.5463024898437905,
                &tan(0.5),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        381,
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
                c"2.0000000000000027".as_ptr(),
                c"tan(1.107148717794091)".as_ptr(),
                &2.0000000000000027,
                &tan(1.107148717794091),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        382,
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
                c"-1.0000000000000004".as_ptr(),
                c"tan(7.0 / 4.0 * kPI)".as_ptr(),
                &-1.0000000000000004,
                &tan(7.0 / 4.0 * PI),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        383,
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
                c"0.9999999999999994".as_ptr(),
                c"tan(9.0 / 4.0 * kPI)".as_ptr(),
                &0.9999999999999994,
                &tan(9.0 / 4.0 * PI),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        384,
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
                c"-6.420676210313675e-11".as_ptr(),
                c"tan(1048576.0 / 2.0 * kPI)".as_ptr(),
                &-6.420676210313675e-11,
                &tan(1048576.0 / 2.0 * PI),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        385,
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
                c"2.910566692924059e11".as_ptr(),
                c"tan(1048575.0 / 2.0 * kPI)".as_ptr(),
                &2.910566692924059e11,
                &tan(1048575.0 / 2.0 * PI),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        386,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test Hayne-Panek reduction.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"-0.40806638884180424e0".as_ptr(),
                c"tan(kTwo120)".as_ptr(),
                &-0.40806638884180424e0,
                &tan(TWO120),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        389,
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
                c"0.40806638884180424e0".as_ptr(),
                c"tan(-kTwo120)".as_ptr(),
                &0.40806638884180424e0,
                &tan(-TWO120),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        390,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static IEEE754_TAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ieee754_tan_test_test_info() {
    *IEEE754_TAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIeee754TanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Ieee754".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Tan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    356,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                356,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                356,
            ),
            UniquePtrIeee754TanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Ieee754TanTest>>(
                    TestFactoryImplVtable::<Ieee754TanTest>::new_ieee754_tan_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Ieee754TanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const IEEE754_TAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754TanTestVtable {
    pub destroy: unsafe fn(*mut Ieee754TanTest),
    pub delete: unsafe fn(*mut Ieee754TanTest),
    pub set_up: unsafe fn(*mut Ieee754TanTest),
    pub tear_down: unsafe fn(*mut Ieee754TanTest),
    pub test_body: unsafe fn(*mut Ieee754TanTest),
    pub setup: unsafe fn(*mut Ieee754TanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IEEE754_TAN_TEST_VTABLE: rt::Const<(rt::VTable<Ieee754TanTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Ieee754TanTestVtable {
        destroy: Ieee754TanTest::destroy,
        delete: |p0| unsafe {
            Ieee754TanTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Ieee754TanTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754TanhTest {
    pub base: Test,
}

impl Ieee754TanhTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test values mentioned in the ECMA_SCRIPT spec.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"tanh(kQNaN)".as_ptr(),
                &tanh(Q_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        395,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<IsNaNMatcher>::call_2::<f64, false>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<IsNaNMatcher>(is_nan()),
                c"tanh(kSNaN)".as_ptr(),
                &tanh(S_NAN),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<i32>::call_2::<f64, true>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<i32>(1),
                c"tanh(kInfinity)".as_ptr(),
                &tanh(INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        397,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<i32>::call_2::<f64, true>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<i32>(-1),
                c"tanh(-kInfinity)".as_ptr(),
                &tanh(-INFINITY),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        398,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(&raw mut gtest_ar, c"0.0".as_ptr(), c"tanh(0.0)".as_ptr(), &0.0, &tanh(0.0));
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        399,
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
                c"-0.0".as_ptr(),
                c"tanh(-0.0)".as_ptr(),
                &-0.0,
                &tanh(-0.0),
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
                        c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                        400,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static IEEE754_TANH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ieee754_tanh_test_test_info() {
    *IEEE754_TANH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIeee754TanhTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Ieee754".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Tanh".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    393,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                393,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".as_ptr(),
                393,
            ),
            UniquePtrIeee754TanhTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<Ieee754TanhTest>>(TestFactoryImplVtable::<
                    Ieee754TanhTest,
                >::new_ieee754_tanh_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Ieee754TanhTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const IEEE754_TANH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754TanhTestVtable {
    pub destroy: unsafe fn(*mut Ieee754TanhTest),
    pub delete: unsafe fn(*mut Ieee754TanhTest),
    pub set_up: unsafe fn(*mut Ieee754TanhTest),
    pub tear_down: unsafe fn(*mut Ieee754TanhTest),
    pub test_body: unsafe fn(*mut Ieee754TanhTest),
    pub setup: unsafe fn(*mut Ieee754TanhTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IEEE754_TANH_TEST_VTABLE: rt::Const<(rt::VTable<Ieee754TanhTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Ieee754TanhTestVtable {
        destroy: Ieee754TanhTest::destroy,
        delete: |p0| unsafe {
            Ieee754TanhTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: Ieee754TanhTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
