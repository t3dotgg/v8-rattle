// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/builtins/builtins-math-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::math::{abs_f64, isinf_f64, isnan_f64};
use crate::lib::memory::{
    UniquePtrMathXsumTestBignumVerificationSmokeTest, UniquePtrMathXsumTestFuzzAgainstBignumTest,
    UniquePtrMathXsumTestReproFailureTest, UniquePtrMathXsumTestRoundingEdgeCasesTest,
    UniquePtrMathXsumTestXsumInfMinusInfTest, UniquePtrMathXsumTestXsumInfinityTest,
    UniquePtrMathXsumTestXsumManyAddsTest, UniquePtrMathXsumTestXsumNaNTest, UniquePtrMathXsumTestXsumPreciseSumTest,
    UniquePtrMathXsumTestXsumSimpleSumTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorF64Allocator;
use crate::src::base::logging::{check, check_ge};
use crate::src::base::macros::bit_cast;
use crate::src::base::numbers::bignum::Bignum;
use crate::src::base::numbers::double::Double;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::builtins::builtins_math_xsum::Xsum;
use crate::test_::common::copies::lib::math::pow;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_floating_point_eq,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    FLAGS_GTEST_RANDOM_SEED, get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestXsumSimpleSumTest {
    pub base: Test,
}

impl MathXsumTestXsumSimpleSumTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(acc = Xsum::construct());
        Xsum::add(acc, 1.0);
        Xsum::add(acc, 2.0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"3.0".as_ptr(),
                c"acc.Round()".as_ptr(),
                &3.0,
                &Xsum::round(acc),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                        27,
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
        rt::temp!(t_4, UniquePtrMathXsumTestXsumSimpleSumTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MathXsumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"XsumSimpleSum".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    23,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                23,
            ),
            UniquePtrMathXsumTestXsumSimpleSumTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MathXsumTestXsumSimpleSumTest>>(
                    TestFactoryImplVtable::<MathXsumTestXsumSimpleSumTest>::new_math_xsum_test_xsum_simple_sum_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MathXsumTestXsumSimpleSumTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const MATH_XSUM_TEST_XSUM_SIMPLE_SUM_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestXsumSimpleSumTestVtable {
    pub destroy: unsafe fn(*mut MathXsumTestXsumSimpleSumTest),
    pub delete: unsafe fn(*mut MathXsumTestXsumSimpleSumTest),
    pub set_up: unsafe fn(*mut MathXsumTestXsumSimpleSumTest),
    pub tear_down: unsafe fn(*mut MathXsumTestXsumSimpleSumTest),
    pub test_body: unsafe fn(*mut MathXsumTestXsumSimpleSumTest),
    pub setup: unsafe fn(*mut MathXsumTestXsumSimpleSumTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MATH_XSUM_TEST_XSUM_SIMPLE_SUM_TEST_VTABLE: rt::Const<(rt::VTable<MathXsumTestXsumSimpleSumTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MathXsumTestXsumSimpleSumTestVtable {
            destroy: MathXsumTestXsumSimpleSumTest::destroy,
            delete: |p0| unsafe {
                MathXsumTestXsumSimpleSumTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MathXsumTestXsumSimpleSumTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestXsumPreciseSumTest {
    pub base: Test,
}

impl MathXsumTestXsumPreciseSumTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(acc = Xsum::construct());
        Xsum::add(acc, 1e100);
        Xsum::add(acc, 1.0);
        Xsum::add(acc, -1e100);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"1.0".as_ptr(),
                c"acc.Round()".as_ptr(),
                &1.0,
                &Xsum::round(acc),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MATH_XSUM_TEST_XSUM_PRECISE_SUM_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_math_xsum_test_xsum_precise_sum_test_test_info() {
    *MATH_XSUM_TEST_XSUM_PRECISE_SUM_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMathXsumTestXsumPreciseSumTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MathXsumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"XsumPreciseSum".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    30,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                30,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                30,
            ),
            UniquePtrMathXsumTestXsumPreciseSumTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MathXsumTestXsumPreciseSumTest>>(
                    TestFactoryImplVtable::<MathXsumTestXsumPreciseSumTest>::new_math_xsum_test_xsum_precise_sum_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MathXsumTestXsumPreciseSumTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const MATH_XSUM_TEST_XSUM_PRECISE_SUM_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestXsumPreciseSumTestVtable {
    pub destroy: unsafe fn(*mut MathXsumTestXsumPreciseSumTest),
    pub delete: unsafe fn(*mut MathXsumTestXsumPreciseSumTest),
    pub set_up: unsafe fn(*mut MathXsumTestXsumPreciseSumTest),
    pub tear_down: unsafe fn(*mut MathXsumTestXsumPreciseSumTest),
    pub test_body: unsafe fn(*mut MathXsumTestXsumPreciseSumTest),
    pub setup: unsafe fn(*mut MathXsumTestXsumPreciseSumTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MATH_XSUM_TEST_XSUM_PRECISE_SUM_TEST_VTABLE: rt::Const<(rt::VTable<MathXsumTestXsumPreciseSumTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MathXsumTestXsumPreciseSumTestVtable {
            destroy: MathXsumTestXsumPreciseSumTest::destroy,
            delete: |p0| unsafe {
                MathXsumTestXsumPreciseSumTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MathXsumTestXsumPreciseSumTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestXsumManyAddsTest {
    pub base: Test,
}

impl MathXsumTestXsumManyAddsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(acc = Xsum::construct());
        for _ in 0..1000i32 {
            Xsum::add(acc, 1.0);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"1000.0".as_ptr(),
                c"acc.Round()".as_ptr(),
                &1000.0,
                &Xsum::round(acc),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MATH_XSUM_TEST_XSUM_MANY_ADDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_math_xsum_test_xsum_many_adds_test_test_info() {
    *MATH_XSUM_TEST_XSUM_MANY_ADDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMathXsumTestXsumManyAddsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MathXsumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"XsumManyAdds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    38,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                38,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                38,
            ),
            UniquePtrMathXsumTestXsumManyAddsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MathXsumTestXsumManyAddsTest>>(
                    TestFactoryImplVtable::<MathXsumTestXsumManyAddsTest>::new_math_xsum_test_xsum_many_adds_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MathXsumTestXsumManyAddsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const MATH_XSUM_TEST_XSUM_MANY_ADDS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestXsumManyAddsTestVtable {
    pub destroy: unsafe fn(*mut MathXsumTestXsumManyAddsTest),
    pub delete: unsafe fn(*mut MathXsumTestXsumManyAddsTest),
    pub set_up: unsafe fn(*mut MathXsumTestXsumManyAddsTest),
    pub tear_down: unsafe fn(*mut MathXsumTestXsumManyAddsTest),
    pub test_body: unsafe fn(*mut MathXsumTestXsumManyAddsTest),
    pub setup: unsafe fn(*mut MathXsumTestXsumManyAddsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MATH_XSUM_TEST_XSUM_MANY_ADDS_TEST_VTABLE: rt::Const<(rt::VTable<MathXsumTestXsumManyAddsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MathXsumTestXsumManyAddsTestVtable {
            destroy: MathXsumTestXsumManyAddsTest::destroy,
            delete: |p0| unsafe {
                MathXsumTestXsumManyAddsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MathXsumTestXsumManyAddsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestXsumInfinityTest {
    pub base: Test,
}

impl MathXsumTestXsumInfinityTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(acc = Xsum::construct());
        Xsum::add(acc, f64::INFINITY);
        Xsum::add(acc, 1.0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"std::numeric_limits<double>::infinity()".as_ptr(),
                c"acc.Round()".as_ptr(),
                &f64::INFINITY,
                &Xsum::round(acc),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::local!(acc2 = Xsum::construct());
        Xsum::add(acc2, -f64::INFINITY);
        Xsum::add(acc2, 1.0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"-std::numeric_limits<double>::infinity()".as_ptr(),
                c"acc2.Round()".as_ptr(),
                &-f64::INFINITY,
                &Xsum::round(acc2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MATH_XSUM_TEST_XSUM_INFINITY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_math_xsum_test_xsum_infinity_test_test_info() {
    *MATH_XSUM_TEST_XSUM_INFINITY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMathXsumTestXsumInfinityTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MathXsumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"XsumInfinity".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    46,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                46,
            ),
            UniquePtrMathXsumTestXsumInfinityTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MathXsumTestXsumInfinityTest>>(
                    TestFactoryImplVtable::<MathXsumTestXsumInfinityTest>::new_math_xsum_test_xsum_infinity_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MathXsumTestXsumInfinityTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const MATH_XSUM_TEST_XSUM_INFINITY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestXsumInfinityTestVtable {
    pub destroy: unsafe fn(*mut MathXsumTestXsumInfinityTest),
    pub delete: unsafe fn(*mut MathXsumTestXsumInfinityTest),
    pub set_up: unsafe fn(*mut MathXsumTestXsumInfinityTest),
    pub tear_down: unsafe fn(*mut MathXsumTestXsumInfinityTest),
    pub test_body: unsafe fn(*mut MathXsumTestXsumInfinityTest),
    pub setup: unsafe fn(*mut MathXsumTestXsumInfinityTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MATH_XSUM_TEST_XSUM_INFINITY_TEST_VTABLE: rt::Const<(rt::VTable<MathXsumTestXsumInfinityTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MathXsumTestXsumInfinityTestVtable {
            destroy: MathXsumTestXsumInfinityTest::destroy,
            delete: |p0| unsafe {
                MathXsumTestXsumInfinityTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MathXsumTestXsumInfinityTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestXsumNaNTest {
    pub base: Test,
}

impl MathXsumTestXsumNaNTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(acc = Xsum::construct());
        Xsum::add(acc, f64::NAN);
        Xsum::add(acc, 1.0);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(isnan_f64(Xsum::round(acc))),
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
                            __data: c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        62,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"std::isnan(acc.Round())".as_ptr(),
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
    }
}

pub static MATH_XSUM_TEST_XSUM_NAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_math_xsum_test_xsum_nan_test_test_info() {
    *MATH_XSUM_TEST_XSUM_NAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMathXsumTestXsumNaNTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MathXsumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"XsumNaN".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    58,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                58,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                58,
            ),
            UniquePtrMathXsumTestXsumNaNTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<MathXsumTestXsumNaNTest>>(TestFactoryImplVtable::<
                        MathXsumTestXsumNaNTest,
                    >::new_math_xsum_test_xsum_nan_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MathXsumTestXsumNaNTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const MATH_XSUM_TEST_XSUM_NAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestXsumNaNTestVtable {
    pub destroy: unsafe fn(*mut MathXsumTestXsumNaNTest),
    pub delete: unsafe fn(*mut MathXsumTestXsumNaNTest),
    pub set_up: unsafe fn(*mut MathXsumTestXsumNaNTest),
    pub tear_down: unsafe fn(*mut MathXsumTestXsumNaNTest),
    pub test_body: unsafe fn(*mut MathXsumTestXsumNaNTest),
    pub setup: unsafe fn(*mut MathXsumTestXsumNaNTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MATH_XSUM_TEST_XSUM_NAN_TEST_VTABLE: rt::Const<(rt::VTable<MathXsumTestXsumNaNTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MathXsumTestXsumNaNTestVtable {
            destroy: MathXsumTestXsumNaNTest::destroy,
            delete: |p0| unsafe {
                MathXsumTestXsumNaNTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MathXsumTestXsumNaNTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestXsumInfMinusInfTest {
    pub base: Test,
}

impl MathXsumTestXsumInfMinusInfTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(acc = Xsum::construct());
        Xsum::add(acc, f64::INFINITY);
        Xsum::add(acc, -f64::INFINITY);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(isnan_f64(Xsum::round(acc))),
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
                            __data: c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        69,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"std::isnan(acc.Round())".as_ptr(),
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
    }
}

pub static MATH_XSUM_TEST_XSUM_INF_MINUS_INF_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_math_xsum_test_xsum_inf_minus_inf_test_test_info() {
    *MATH_XSUM_TEST_XSUM_INF_MINUS_INF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMathXsumTestXsumInfMinusInfTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MathXsumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"XsumInfMinusInf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    65,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                65,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                65,
            ),
            UniquePtrMathXsumTestXsumInfMinusInfTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MathXsumTestXsumInfMinusInfTest>>(TestFactoryImplVtable::<MathXsumTestXsumInfMinusInfTest>::new_math_xsum_test_xsum_inf_minus_inf_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MathXsumTestXsumInfMinusInfTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const MATH_XSUM_TEST_XSUM_INF_MINUS_INF_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestXsumInfMinusInfTestVtable {
    pub destroy: unsafe fn(*mut MathXsumTestXsumInfMinusInfTest),
    pub delete: unsafe fn(*mut MathXsumTestXsumInfMinusInfTest),
    pub set_up: unsafe fn(*mut MathXsumTestXsumInfMinusInfTest),
    pub tear_down: unsafe fn(*mut MathXsumTestXsumInfMinusInfTest),
    pub test_body: unsafe fn(*mut MathXsumTestXsumInfMinusInfTest),
    pub setup: unsafe fn(*mut MathXsumTestXsumInfMinusInfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MATH_XSUM_TEST_XSUM_INF_MINUS_INF_TEST_VTABLE: rt::Const<(
    rt::VTable<MathXsumTestXsumInfMinusInfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MathXsumTestXsumInfMinusInfTestVtable {
        destroy: MathXsumTestXsumInfMinusInfTest::destroy,
        delete: |p0| unsafe {
            MathXsumTestXsumInfMinusInfTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MathXsumTestXsumInfMinusInfTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestReproFailureTest {
    pub base: Test,
}

impl MathXsumTestReproFailureTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(acc = Xsum::construct());
        rt::object!(
            inputs = VectorF64Allocator::construct_from_initializer_list(initializer_list::<f64> {
                __begin: &[
                    -1.1442589134409902e+308f64,
                    9.593842098384855e+138,
                    4.494232837155791e+307,
                    -1.3482698511467367e+308,
                    4.494232837155792e+307
                ] as *const [f64; 5] as *const f64,
                __size: 5
            })
        );
        for d in rt::values(VectorF64Allocator::begin(inputs).__i, VectorF64Allocator::end(inputs).__i) {
            Xsum::add(acc, d);
        }
        // Expected: -1.5936821971565685e+308
        let expected: f64 = -1.5936821971565685e+308;
        let result = Xsum::round(acc);
        if result != expected {
            rt::printf(c"Expected: %.20e\n".as_ptr(), rt::va!(expected));
            rt::printf(c"Actual:   %.20e\n".as_ptr(), rt::va!(result));
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"result".as_ptr(),
                &raw const expected,
                &raw const result,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MATH_XSUM_TEST_REPRO_FAILURE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_math_xsum_test_repro_failure_test_test_info() {
    *MATH_XSUM_TEST_REPRO_FAILURE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMathXsumTestReproFailureTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MathXsumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReproFailure".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    72,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                72,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                72,
            ),
            UniquePtrMathXsumTestReproFailureTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MathXsumTestReproFailureTest>>(
                    TestFactoryImplVtable::<MathXsumTestReproFailureTest>::new_math_xsum_test_repro_failure_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MathXsumTestReproFailureTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const MATH_XSUM_TEST_REPRO_FAILURE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestReproFailureTestVtable {
    pub destroy: unsafe fn(*mut MathXsumTestReproFailureTest),
    pub delete: unsafe fn(*mut MathXsumTestReproFailureTest),
    pub set_up: unsafe fn(*mut MathXsumTestReproFailureTest),
    pub tear_down: unsafe fn(*mut MathXsumTestReproFailureTest),
    pub test_body: unsafe fn(*mut MathXsumTestReproFailureTest),
    pub setup: unsafe fn(*mut MathXsumTestReproFailureTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MATH_XSUM_TEST_REPRO_FAILURE_TEST_VTABLE: rt::Const<(rt::VTable<MathXsumTestReproFailureTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MathXsumTestReproFailureTestVtable {
            destroy: MathXsumTestReproFailureTest::destroy,
            delete: |p0| unsafe {
                MathXsumTestReproFailureTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MathXsumTestReproFailureTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestRoundingEdgeCasesTest {
    pub base: Test,
}

impl MathXsumTestRoundingEdgeCasesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test rounding to nearest, ties to even.
        let check = MathXsumTestRoundingEdgeCasesTestTestBodyClosure { _empty: 0 };
        let one: f64 = 1.0;
        let ulp = pow(2.0, -52); // ULP at 1.0
        let half_ulp = pow(2.0, -53);
        let tiny = pow(2.0, -100);
        // Positive ties to even
        // 1.0 (mantissa ...00) + 0.5 ULP -> 1.0 (Round down to even)
        MathXsumTestRoundingEdgeCasesTestTestBodyClosure::call(&raw const check, one, half_ulp, one);
        // (1.0 + ULP) (mantissa ...01) + 0.5 ULP -> 1.0 + 2*ULP (Round up to even)
        MathXsumTestRoundingEdgeCasesTestTestBodyClosure::call(&raw const check, one + ulp, half_ulp, one + 2.0 * ulp);
        // Negative ties to even
        // -1.0 - 0.5 ULP -> -1.0
        MathXsumTestRoundingEdgeCasesTestTestBodyClosure::call(&raw const check, -one, -half_ulp, -one);
        // -(1.0 + ULP) - 0.5 ULP -> -(1.0 + 2*ULP)
        MathXsumTestRoundingEdgeCasesTestTestBodyClosure::call(
            &raw const check,
            -(one + ulp),
            -half_ulp,
            -(one + 2.0 * ulp),
        );
        // Positive with sticky bit (should round away / up)
        // 1.0 + 0.5 ULP + eps -> 1.0 + ULP
        // We can't easily add (half_ulp + tiny) as one double if tiny is too small.
        // Add them separately.
        {
            rt::local!(acc = Xsum::construct());
            Xsum::add(acc, one);
            Xsum::add(acc, half_ulp);
            Xsum::add(acc, tiny);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<f64, f64>(
                    &raw mut gtest_ar,
                    c"one + ulp".as_ptr(),
                    c"acc.Round()".as_ptr(),
                    &(one + ulp),
                    &Xsum::round(acc),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            127,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        // Negative with sticky bit (should round away / down magnitude)
        // -1.0 - 0.5 ULP - eps -> -1.0 - ULP
        {
            rt::local!(acc = Xsum::construct());
            Xsum::add(acc, -one);
            Xsum::add(acc, -half_ulp);
            Xsum::add(acc, -tiny);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<f64, f64>(
                    &raw mut gtest_ar,
                    c"-(one + ulp)".as_ptr(),
                    c"acc.Round()".as_ptr(),
                    &-(one + ulp),
                    &Xsum::round(acc),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            137,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static MATH_XSUM_TEST_ROUNDING_EDGE_CASES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_math_xsum_test_rounding_edge_cases_test_test_info() {
    *MATH_XSUM_TEST_ROUNDING_EDGE_CASES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMathXsumTestRoundingEdgeCasesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MathXsumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RoundingEdgeCases".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    90,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                90,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                90,
            ),
            UniquePtrMathXsumTestRoundingEdgeCasesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MathXsumTestRoundingEdgeCasesTest>>(TestFactoryImplVtable::<MathXsumTestRoundingEdgeCasesTest>::new_math_xsum_test_rounding_edge_cases_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestRoundingEdgeCasesTestTestBodyClosure {
    pub _empty: u8,
}

impl MathXsumTestRoundingEdgeCasesTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, start: f64, add: f64, expected: f64) {
        rt::local!(acc = Xsum::construct());
        Xsum::add(acc, start);
        Xsum::add(acc, add);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"acc.Round()".as_ptr(),
                &raw const expected,
                &Xsum::round(acc),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl::<f64>(
                        Message::shl_i8_array::<8>(
                            Message::shl::<f64>(Message::shl_i8_array::<8>(t.live(), rt::literal(b"Start: \0")), start),
                            rt::literal(b", Add: \0"),
                        ),
                        add,
                    ) as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

impl MathXsumTestRoundingEdgeCasesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const MATH_XSUM_TEST_ROUNDING_EDGE_CASES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestRoundingEdgeCasesTestVtable {
    pub destroy: unsafe fn(*mut MathXsumTestRoundingEdgeCasesTest),
    pub delete: unsafe fn(*mut MathXsumTestRoundingEdgeCasesTest),
    pub set_up: unsafe fn(*mut MathXsumTestRoundingEdgeCasesTest),
    pub tear_down: unsafe fn(*mut MathXsumTestRoundingEdgeCasesTest),
    pub test_body: unsafe fn(*mut MathXsumTestRoundingEdgeCasesTest),
    pub setup: unsafe fn(*mut MathXsumTestRoundingEdgeCasesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MATH_XSUM_TEST_ROUNDING_EDGE_CASES_TEST_VTABLE: rt::Const<(
    rt::VTable<MathXsumTestRoundingEdgeCasesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MathXsumTestRoundingEdgeCasesTestVtable {
        destroy: MathXsumTestRoundingEdgeCasesTest::destroy,
        delete: |p0| unsafe {
            MathXsumTestRoundingEdgeCasesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MathXsumTestRoundingEdgeCasesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Helpers for Verification
//
// Compare implementation against a version using bignums. Original
// implementation by Kevin Gibbons in fuzz.c from xsum.

/// Sufficiently large shift to treat all doubles as integers in Bignum.
pub const SCALE_SHIFT: i32 = 2000;

pub unsafe fn double_to_bignum(val: f64, b: *mut Bignum) {
    if val == 0.0 {
        Bignum::assign_uint64(b, 0);
        return;
    }
    let d = Double::new(val);
    let sig = d.significand();
    let exp = d.exponent();
    let shift = exp.wrapping_add(SCALE_SHIFT);
    check_ge!(shift, 0, c"shift >= 0");
    Bignum::assign_uint64(b, sig);
    Bignum::shift_left(b, shift);
}

/// Converts a Bignum (representing a value * 2^SCALE_SHIFT) to a double,
/// with correct rounding (nearest, ties to even).
pub unsafe fn bignum_to_double(bignum_val: *const Bignum, negative: bool) -> f64 {
    rt::local!(zero = Bignum::construct());
    if Bignum::compare(bignum_val, zero) == 0 {
        return if negative { -0.0 } else { 0.0 };
    }
    rt::local!(buffer, [i8; 2048]);
    let ok = Bignum::to_hex_string(bignum_val, buffer as *mut i8, size_of::<[i8; 2048]>() as i32);
    check!(ok, c"ok");
    let len: usize = rt::strlen(buffer as *const i8);
    let mut first_nz: usize = 0;
    while first_nz < len && *(buffer as *mut i8).add(first_nz) as u8 == b'0' {
        first_nz += 1;
    }
    if first_nz == len {
        return if negative { -0.0 } else { 0.0 };
    }
    let mut first_digit_val: i32 = 0;
    let c = *(buffer as *mut i8).add(first_nz);
    if c >= b'0' as i8 && c <= b'9' as i8 {
        first_digit_val = c as i32 - b'0' as i32;
    } else if c >= b'A' as i8 && c <= b'F' as i8 {
        first_digit_val = c as i32 - b'A' as i32 + 10;
    } else if c >= b'a' as i8 && c <= b'f' as i8 {
        first_digit_val = c as i32 - b'a' as i32 + 10;
    }
    let mut msb_in_digit: i32 = 0;
    if first_digit_val >= 8 {
        msb_in_digit = 3;
    } else if first_digit_val >= 4 {
        msb_in_digit = 2;
    } else if first_digit_val >= 2 {
        msb_in_digit = 1;
    }
    let msb_pos = (len as i32).wrapping_sub(1).wrapping_sub(first_nz as i32).wrapping_mul(4).wrapping_add(msb_in_digit);
    let mut exponent = msb_pos.wrapping_sub(SCALE_SHIFT);
    let mut f: usize = 0;
    let mut bits_filled: i32 = 0;
    f |= (first_digit_val as usize).wrapping_shl(63i32.wrapping_sub(msb_in_digit) as u32);
    bits_filled = bits_filled.wrapping_add(msb_in_digit.wrapping_add(1));
    let mut cur = first_nz.wrapping_add(1);
    while cur < len && bits_filled < 64 {
        let mut hex_val: i32 = 0;
        let ch = *(buffer as *mut i8).add(cur);
        if ch >= b'0' as i8 && ch <= b'9' as i8 {
            hex_val = ch as i32 - b'0' as i32;
        } else if ch >= b'A' as i8 && ch <= b'F' as i8 {
            hex_val = ch as i32 - b'A' as i32 + 10;
        } else if ch >= b'a' as i8 && ch <= b'f' as i8 {
            hex_val = ch as i32 - b'a' as i32 + 10;
        }
        if bits_filled <= 60 {
            f |= (hex_val as usize).wrapping_shl(60i32.wrapping_sub(bits_filled) as u32);
            bits_filled += 4;
        } else {
            let bits_needed: i32 = 64 - bits_filled;
            let bits_unused: i32 = 4 - bits_needed;
            f |= hex_val.wrapping_shr(bits_unused as u32) as usize;
            bits_filled = 64;
        }
        cur += 1;
    }
    let mut sticky = false;
    while cur < len {
        if *(buffer as *mut i8).add(cur) as u8 != b'0' {
            sticky = true;
            break;
        }
        cur += 1;
    }
    let mut mantissa = f >> 11;
    let round_bit = ((f >> 10) & 1) != 0;
    let sticky_bit = sticky || (f & 0x3FF) != 0;
    if round_bit {
        if sticky_bit || (mantissa & 1) != 0 {
            mantissa = mantissa.wrapping_add(1);
            if mantissa >= 1 << 53 {
                mantissa >>= 1;
                exponent = exponent.wrapping_add(1);
            }
        }
    }
    let biased_exp = exponent.wrapping_add(1023);
    if biased_exp >= 2047 {
        return if negative { -f64::INFINITY } else { f64::INFINITY };
    }
    if biased_exp <= 0 {
        return if negative { -0.0 } else { 0.0 };
    }
    let packed_mantissa = mantissa & 0x000F_FFFF_FFFF_FFFF;
    let mut result_bits = ((biased_exp as usize) << 52) | packed_mantissa;
    if negative {
        result_bits |= 0x8000_0000_0000_0000;
    }
    bit_cast::<usize, f64>(&raw const result_bits)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestBignumVerificationSmokeTest {
    pub base: Test,
}

impl MathXsumTestBignumVerificationSmokeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let check_ref = MathXsumTestBignumVerificationSmokeTestTestBodyClosure { _empty: 0 };
        {
            let mut t = rt::room!([f64; 2]);
            rt::temp!(t_2, VectorF64Allocator);
            VectorF64Allocator::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<f64> {
                    __begin: {
                        t = [1.0, 2.0];
                        &raw const t
                    } as *const f64,
                    __size: 2,
                },
            );
            MathXsumTestBignumVerificationSmokeTestTestBodyClosure::call(&raw const check_ref, t_2.live(), 3.0);
        }
        {
            let mut t = rt::room!([f64; 3]);
            rt::temp!(t_2, VectorF64Allocator);
            VectorF64Allocator::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<f64> {
                    __begin: {
                        t = [1e100, 1.0, -1e100];
                        &raw const t
                    } as *const f64,
                    __size: 3,
                },
            );
            MathXsumTestBignumVerificationSmokeTestTestBodyClosure::call(&raw const check_ref, t_2.live(), 1.0);
        }
        {
            let mut t = rt::room!([f64; 2]);
            rt::temp!(t_2, VectorF64Allocator);
            VectorF64Allocator::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<f64> {
                    __begin: {
                        t = [1e100, -1e100];
                        &raw const t
                    } as *const f64,
                    __size: 2,
                },
            );
            MathXsumTestBignumVerificationSmokeTestTestBodyClosure::call(&raw const check_ref, t_2.live(), 0.0);
        }
        {
            let mut t = rt::room!([f64; 2]);
            rt::temp!(t_2, VectorF64Allocator);
            VectorF64Allocator::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<f64> {
                    __begin: {
                        t = [1.1, 2.2];
                        &raw const t
                    } as *const f64,
                    __size: 2,
                },
            );
            MathXsumTestBignumVerificationSmokeTestTestBodyClosure::call(&raw const check_ref, t_2.live(), 1.1 + 2.2);
        }
    }
}

pub static MATH_XSUM_TEST_BIGNUM_VERIFICATION_SMOKE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_math_xsum_test_bignum_verification_smoke_test_test_info() {
    *MATH_XSUM_TEST_BIGNUM_VERIFICATION_SMOKE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMathXsumTestBignumVerificationSmokeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MathXsumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BignumVerificationSmoke".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    271,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                271,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                271,
            ),
            UniquePtrMathXsumTestBignumVerificationSmokeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MathXsumTestBignumVerificationSmokeTest>>(TestFactoryImplVtable::<MathXsumTestBignumVerificationSmokeTest>::new_math_xsum_test_bignum_verification_smoke_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestBignumVerificationSmokeTestTestBodyClosure {
    pub _empty: u8,
}

impl MathXsumTestBignumVerificationSmokeTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, addends: *mut VectorF64Allocator, expected: f64) {
        rt::local!(pos = Bignum::construct());
        rt::local!(neg = Bignum::construct());
        Bignum::assign_uint64(pos, 0);
        Bignum::assign_uint64(neg, 0);
        for d in rt::values(VectorF64Allocator::begin(addends).__i, VectorF64Allocator::end(addends).__i) {
            rt::local!(b = Bignum::construct());
            double_to_bignum(abs_f64(d), b);
            if d >= 0.0 {
                Bignum::add_bignum(pos, b);
            } else {
                Bignum::add_bignum(neg, b);
            }
        }
        let cmp = Bignum::compare(pos, neg);
        let res: f64 = if cmp == 0 {
            0.0
        } else if cmp > 0 {
            rt::local!(diff = Bignum::construct());
            Bignum::assign_bignum(diff, pos);
            Bignum::subtract_bignum(diff, neg);
            bignum_to_double(diff, false)
        } else {
            rt::local!(diff = Bignum::construct());
            Bignum::assign_bignum(diff, neg);
            Bignum::subtract_bignum(diff, pos);
            bignum_to_double(diff, true)
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_floating_point_eq(&raw mut gtest_ar, c"expected".as_ptr(), c"res".as_ptr(), expected, res);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                        300,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

impl MathXsumTestBignumVerificationSmokeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const MATH_XSUM_TEST_BIGNUM_VERIFICATION_SMOKE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestBignumVerificationSmokeTestVtable {
    pub destroy: unsafe fn(*mut MathXsumTestBignumVerificationSmokeTest),
    pub delete: unsafe fn(*mut MathXsumTestBignumVerificationSmokeTest),
    pub set_up: unsafe fn(*mut MathXsumTestBignumVerificationSmokeTest),
    pub tear_down: unsafe fn(*mut MathXsumTestBignumVerificationSmokeTest),
    pub test_body: unsafe fn(*mut MathXsumTestBignumVerificationSmokeTest),
    pub setup: unsafe fn(*mut MathXsumTestBignumVerificationSmokeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MATH_XSUM_TEST_BIGNUM_VERIFICATION_SMOKE_TEST_VTABLE: rt::Const<(
    rt::VTable<MathXsumTestBignumVerificationSmokeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MathXsumTestBignumVerificationSmokeTestVtable {
        destroy: MathXsumTestBignumVerificationSmokeTest::destroy,
        delete: |p0| unsafe {
            MathXsumTestBignumVerificationSmokeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MathXsumTestBignumVerificationSmokeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestFuzzAgainstBignumTest {
    pub base: Test,
}

impl MathXsumTestFuzzAgainstBignumTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*FLAGS_GTEST_RANDOM_SEED.p() as isize));
        rt::local!(pos_sum = Bignum::construct());
        rt::local!(neg_sum = Bignum::construct());
        for _ in 0..1000i32 {
            rt::local!(sacc = Xsum::construct());
            Bignum::assign_uint64(pos_sum, 0);
            Bignum::assign_uint64(neg_sum, 0);
            let count = RandomNumberGenerator::next_int_with_max(rng, 7).wrapping_add(2);
            for _ in 0..count {
                let mut v = bit_cast::<isize, f64>(&RandomNumberGenerator::next_int64(rng));
                if isnan_f64(v) || isinf_f64(v) {
                    v = 0.0;
                }
                Xsum::add(sacc, v);
                rt::local!(term = Bignum::construct());
                double_to_bignum(abs_f64(v), term);
                if v >= 0.0 {
                    Bignum::add_bignum(pos_sum, term);
                } else {
                    Bignum::add_bignum(neg_sum, term);
                }
            }
            let result_s = Xsum::round(sacc);
            let cmp = Bignum::compare(pos_sum, neg_sum);
            let result_ref: f64 = if cmp == 0 {
                0.0
            } else if cmp > 0 {
                rt::local!(diff = Bignum::construct());
                Bignum::assign_bignum(diff, pos_sum);
                Bignum::subtract_bignum(diff, neg_sum);
                bignum_to_double(diff, false)
            } else {
                rt::local!(diff = Bignum::construct());
                Bignum::assign_bignum(diff, neg_sum);
                Bignum::subtract_bignum(diff, pos_sum);
                bignum_to_double(diff, true)
            };
            if abs_f64(result_s) < 1e-300 && abs_f64(result_ref) < 1e-300 {
                continue;
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_floating_point_eq(
                    &raw mut gtest_ar,
                    c"result_s".as_ptr(),
                    c"result_ref".as_ptr(),
                    result_s,
                    result_ref,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            353,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static MATH_XSUM_TEST_FUZZ_AGAINST_BIGNUM_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_math_xsum_test_fuzz_against_bignum_test_test_info() {
    *MATH_XSUM_TEST_FUZZ_AGAINST_BIGNUM_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMathXsumTestFuzzAgainstBignumTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MathXsumTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FuzzAgainstBignum".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    309,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                309,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".as_ptr(),
                309,
            ),
            UniquePtrMathXsumTestFuzzAgainstBignumTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MathXsumTestFuzzAgainstBignumTest>>(TestFactoryImplVtable::<MathXsumTestFuzzAgainstBignumTest>::new_math_xsum_test_fuzz_against_bignum_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MathXsumTestFuzzAgainstBignumTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const MATH_XSUM_TEST_FUZZ_AGAINST_BIGNUM_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestFuzzAgainstBignumTestVtable {
    pub destroy: unsafe fn(*mut MathXsumTestFuzzAgainstBignumTest),
    pub delete: unsafe fn(*mut MathXsumTestFuzzAgainstBignumTest),
    pub set_up: unsafe fn(*mut MathXsumTestFuzzAgainstBignumTest),
    pub tear_down: unsafe fn(*mut MathXsumTestFuzzAgainstBignumTest),
    pub test_body: unsafe fn(*mut MathXsumTestFuzzAgainstBignumTest),
    pub setup: unsafe fn(*mut MathXsumTestFuzzAgainstBignumTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MATH_XSUM_TEST_FUZZ_AGAINST_BIGNUM_TEST_VTABLE: rt::Const<(
    rt::VTable<MathXsumTestFuzzAgainstBignumTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MathXsumTestFuzzAgainstBignumTestVtable {
        destroy: MathXsumTestFuzzAgainstBignumTest::destroy,
        delete: |p0| unsafe {
            MathXsumTestFuzzAgainstBignumTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MathXsumTestFuzzAgainstBignumTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
