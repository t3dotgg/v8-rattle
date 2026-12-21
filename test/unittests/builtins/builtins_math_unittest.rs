// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/builtins/builtins-math-unittest.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::math::{abs_f64, isinf_f64, isnan_f64};
use crate::lib::memory::{
    UniquePtrMathXsumTestBignumVerificationSmokeTest, UniquePtrMathXsumTestFuzzAgainstBignumTest,
    UniquePtrMathXsumTestReproFailureTest, UniquePtrMathXsumTestRoundingEdgeCasesTest,
    UniquePtrMathXsumTestXsumInfMinusInfTest, UniquePtrMathXsumTestXsumInfinityTest,
    UniquePtrMathXsumTestXsumManyAddsTest, UniquePtrMathXsumTestXsumNaNTest, UniquePtrMathXsumTestXsumPreciseSumTest,
    UniquePtrMathXsumTestXsumSimpleSumTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_ge};
use crate::src::base::macros::bit_cast;
use crate::src::base::numbers::bignum::Bignum;
use crate::src::base::numbers::double::Double;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::builtins::builtins_math_xsum::Xsum;
use crate::test_::common::copies::lib::math::pow;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_double_eq_2, expect_eq, expect_eq_2,
    expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::{FLAGS_GTEST_RANDOM_SEED, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestXsumSimpleSumTest {
    pub base: Test,
}

rt::derives!(MathXsumTestXsumSimpleSumTest, base: Test);

impl MathXsumTestXsumSimpleSumTest {
    pub unsafe fn test_body(&self) {
        rt::local!(acc = Xsum::construct());
        (*acc).add(1.0);
        (*acc).add(2.0);
        expect_eq_2!(
            Ptr::to(&mut 3.0),
            Ptr::to(&mut acc.round()),
            f64,
            f64,
            c"3.0",
            c"acc.Round()",
            c"../../test/unittests/builtins/builtins-math-unittest.cc",
            27
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MathXsumTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"XsumSimpleSum".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    23,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                23,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                23,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMathXsumTestXsumSimpleSumTest>(
                    TestFactoryImpl::<MathXsumTestXsumSimpleSumTest>::new_math_xsum_test_xsum_simple_sum_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MathXsumTestXsumSimpleSumTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MATH_XSUM_TEST_XSUM_SIMPLE_SUM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: MathXsumTestXsumSimpleSumTestVtable {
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
pub struct MathXsumTestXsumPreciseSumTest {
    pub base: Test,
}

rt::derives!(MathXsumTestXsumPreciseSumTest, base: Test);

impl MathXsumTestXsumPreciseSumTest {
    pub unsafe fn test_body(&self) {
        rt::local!(acc = Xsum::construct());
        (*acc).add(1e100);
        (*acc).add(1.0);
        (*acc).add(-1e100);
        expect_eq_2!(
            Ptr::to(&mut 1.0),
            Ptr::to(&mut acc.round()),
            f64,
            f64,
            c"1.0",
            c"acc.Round()",
            c"../../test/unittests/builtins/builtins-math-unittest.cc",
            35
        );
    }
}

pub static MATH_XSUM_TEST_XSUM_PRECISE_SUM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_math_xsum_test_xsum_precise_sum_test_test_info() {
    *MATH_XSUM_TEST_XSUM_PRECISE_SUM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MathXsumTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"XsumPreciseSum".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    30,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                30,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                30,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMathXsumTestXsumPreciseSumTest>(
                    TestFactoryImpl::<MathXsumTestXsumPreciseSumTest>::new_math_xsum_test_xsum_precise_sum_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MathXsumTestXsumPreciseSumTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MATH_XSUM_TEST_XSUM_PRECISE_SUM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: MathXsumTestXsumPreciseSumTestVtable {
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
pub struct MathXsumTestXsumManyAddsTest {
    pub base: Test,
}

rt::derives!(MathXsumTestXsumManyAddsTest, base: Test);

impl MathXsumTestXsumManyAddsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(acc = Xsum::construct());
        for _ in 0..1000i32 {
            (*acc).add(1.0);
        }
        expect_eq_2!(
            Ptr::to(&mut 1000.0),
            Ptr::to(&mut acc.round()),
            f64,
            f64,
            c"1000.0",
            c"acc.Round()",
            c"../../test/unittests/builtins/builtins-math-unittest.cc",
            43
        );
    }
}

pub static MATH_XSUM_TEST_XSUM_MANY_ADDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_math_xsum_test_xsum_many_adds_test_test_info() {
    *MATH_XSUM_TEST_XSUM_MANY_ADDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MathXsumTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"XsumManyAdds".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    38,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                38,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                38,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMathXsumTestXsumManyAddsTest>(
                    TestFactoryImpl::<MathXsumTestXsumManyAddsTest>::new_math_xsum_test_xsum_many_adds_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MathXsumTestXsumManyAddsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MATH_XSUM_TEST_XSUM_MANY_ADDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: MathXsumTestXsumManyAddsTestVtable {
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
pub struct MathXsumTestXsumInfinityTest {
    pub base: Test,
}

rt::derives!(MathXsumTestXsumInfinityTest, base: Test);

impl MathXsumTestXsumInfinityTest {
    pub unsafe fn test_body(&self) {
        rt::local!(acc = Xsum::construct());
        (*acc).add(f64::INFINITY);
        (*acc).add(1.0);
        expect_eq!(
            Ptr::to(&mut f64::INFINITY),
            Ptr::to(&mut acc.round()),
            f64,
            f64,
            c"std::numeric_limits<double>::infinity()",
            c"acc.Round()",
            c"../../test/unittests/builtins/builtins-math-unittest.cc",
            50
        );
        rt::local!(acc2 = Xsum::construct());
        (*acc2).add(-f64::INFINITY);
        (*acc2).add(1.0);
        expect_eq_2!(
            Ptr::to(&mut -f64::INFINITY),
            Ptr::to(&mut acc2.round()),
            f64,
            f64,
            c"-std::numeric_limits<double>::infinity()",
            c"acc2.Round()",
            c"../../test/unittests/builtins/builtins-math-unittest.cc",
            55
        );
    }
}

pub static MATH_XSUM_TEST_XSUM_INFINITY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_math_xsum_test_xsum_infinity_test_test_info() {
    *MATH_XSUM_TEST_XSUM_INFINITY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MathXsumTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"XsumInfinity".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    46,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                46,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                46,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMathXsumTestXsumInfinityTest>(
                    TestFactoryImpl::<MathXsumTestXsumInfinityTest>::new_math_xsum_test_xsum_infinity_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MathXsumTestXsumInfinityTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MATH_XSUM_TEST_XSUM_INFINITY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: MathXsumTestXsumInfinityTestVtable {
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
pub struct MathXsumTestXsumNaNTest {
    pub base: Test,
}

rt::derives!(MathXsumTestXsumNaNTest, base: Test);

impl MathXsumTestXsumNaNTest {
    pub unsafe fn test_body(&self) {
        rt::local!(acc = Xsum::construct());
        (*acc).add(f64::NAN);
        (*acc).add(1.0);
        expect_true_2!(
            isnan_f64(acc.round()),
            c"../../test/unittests/builtins/builtins-math-unittest.cc",
            c"std::isnan(acc.Round())",
            62
        );
    }
}

pub static MATH_XSUM_TEST_XSUM_NAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_math_xsum_test_xsum_nan_test_test_info() {
    *MATH_XSUM_TEST_XSUM_NAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MathXsumTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"XsumNaN".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    58,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                58,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                58,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMathXsumTestXsumNaNTest>(TestFactoryImpl::<
                    MathXsumTestXsumNaNTest,
                >::new_math_xsum_test_xsum_nan_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MathXsumTestXsumNaNTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MATH_XSUM_TEST_XSUM_NAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: MathXsumTestXsumNaNTestVtable {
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
pub struct MathXsumTestXsumInfMinusInfTest {
    pub base: Test,
}

rt::derives!(MathXsumTestXsumInfMinusInfTest, base: Test);

impl MathXsumTestXsumInfMinusInfTest {
    pub unsafe fn test_body(&self) {
        rt::local!(acc = Xsum::construct());
        (*acc).add(f64::INFINITY);
        (*acc).add(-f64::INFINITY);
        expect_true_2!(
            isnan_f64(acc.round()),
            c"../../test/unittests/builtins/builtins-math-unittest.cc",
            c"std::isnan(acc.Round())",
            69
        );
    }
}

pub static MATH_XSUM_TEST_XSUM_INF_MINUS_INF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_math_xsum_test_xsum_inf_minus_inf_test_test_info() {
    *MATH_XSUM_TEST_XSUM_INF_MINUS_INF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MathXsumTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"XsumInfMinusInf".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    65,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                65,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                65,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMathXsumTestXsumInfMinusInfTest>(
                    TestFactoryImpl::<MathXsumTestXsumInfMinusInfTest>::new_math_xsum_test_xsum_inf_minus_inf_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MathXsumTestXsumInfMinusInfTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MATH_XSUM_TEST_XSUM_INF_MINUS_INF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: MathXsumTestXsumInfMinusInfTestVtable {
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
pub struct MathXsumTestReproFailureTest {
    pub base: Test,
}

rt::derives!(MathXsumTestReproFailureTest, base: Test);

impl MathXsumTestReproFailureTest {
    pub unsafe fn test_body(&self) {
        rt::local!(acc = Xsum::construct());
        rt::scoped!(vector<f64, allocator<f64>>, inputs = vector::from_initializer_list(initializer_list::<f64>::of(&[-1.1442589134409902e+308, 9.593842098384855e+138, 4.494232837155791e+307, -1.3482698511467367e+308, 4.494232837155792e+307])));
        for d in rt::values(inputs.begin_mut().__i, inputs.end_mut().__i) {
            (*acc).add(d);
        }
        // Expected: -1.5936821971565685e+308
        let expected: f64 = -1.5936821971565685e+308;
        let result = acc.round();
        if result != expected {
            rt::printf(c"Expected: %.20e\n".p(), rt::va!(expected));
            rt::printf(c"Actual:   %.20e\n".p(), rt::va!(result));
        }
        expect_eq_2!(
            expected.p(),
            result.p(),
            f64,
            f64,
            c"expected",
            c"result",
            c"../../test/unittests/builtins/builtins-math-unittest.cc",
            87
        );
    }
}

pub static MATH_XSUM_TEST_REPRO_FAILURE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_math_xsum_test_repro_failure_test_test_info() {
    *MATH_XSUM_TEST_REPRO_FAILURE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MathXsumTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ReproFailure".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    72,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                72,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                72,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMathXsumTestReproFailureTest>(
                    TestFactoryImpl::<MathXsumTestReproFailureTest>::new_math_xsum_test_repro_failure_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MathXsumTestReproFailureTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MATH_XSUM_TEST_REPRO_FAILURE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: MathXsumTestReproFailureTestVtable {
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
pub struct MathXsumTestRoundingEdgeCasesTest {
    pub base: Test,
}

rt::derives!(MathXsumTestRoundingEdgeCasesTest, base: Test);

impl MathXsumTestRoundingEdgeCasesTest {
    pub unsafe fn test_body(&self) {
        // Test rounding to nearest, ties to even.
        let check = |start: f64, add: f64, expected: f64| {
            rt::local!(acc = Xsum::construct());
            (*acc).add(start);
            (*acc).add(add);
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<f64, f64, ()>(c"expected".p(), c"acc.Round()".p(), expected.p(), Ptr::to(&mut acc.round())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b"Start: \0")))
                    .shl(start)
                    .shl_i8_array::<8>(Ptr::new(rt::literal(b", Add: \0")))
                    .shl(add);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                        96,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(a);
            }
        };
        let one: f64 = 1.0;
        let ulp = pow(2.0, -52); // ULP at 1.0
        let half_ulp = pow(2.0, -53);
        let tiny = pow(2.0, -100);
        // Positive ties to even
        // 1.0 (mantissa ...00) + 0.5 ULP -> 1.0 (Round down to even)
        check(one, half_ulp, one);
        // (1.0 + ULP) (mantissa ...01) + 0.5 ULP -> 1.0 + 2*ULP (Round up to even)
        check(one + ulp, half_ulp, one + 2.0 * ulp);
        // Negative ties to even
        // -1.0 - 0.5 ULP -> -1.0
        check(-one, -half_ulp, -one);
        // -(1.0 + ULP) - 0.5 ULP -> -(1.0 + 2*ULP)
        check(-(one + ulp), -half_ulp, -(one + 2.0 * ulp));
        // Positive with sticky bit (should round away / up)
        // 1.0 + 0.5 ULP + eps -> 1.0 + ULP
        // We can't easily add (half_ulp + tiny) as one double if tiny is too small.
        // Add them separately.
        {
            rt::local!(acc = Xsum::construct());
            (*acc).add(one);
            (*acc).add(half_ulp);
            (*acc).add(tiny);
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<f64, f64, ()>(c"one + ulp".p(), c"acc.Round()".p(), Ptr::to(&mut (one + ulp)), Ptr::to(&mut acc.round())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                        127,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Negative with sticky bit (should round away / down magnitude)
        // -1.0 - 0.5 ULP - eps -> -1.0 - ULP
        rt::local!(acc = Xsum::construct());
        (*acc).add(-one);
        (*acc).add(-half_ulp);
        (*acc).add(-tiny);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<f64, f64, ()>(c"-(one + ulp)".p(), c"acc.Round()".p(), Ptr::to(&mut -(one + ulp)), Ptr::to(&mut acc.round())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                    137,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static MATH_XSUM_TEST_ROUNDING_EDGE_CASES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_math_xsum_test_rounding_edge_cases_test_test_info() {
    *MATH_XSUM_TEST_ROUNDING_EDGE_CASES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MathXsumTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RoundingEdgeCases".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    90,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                90,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                90,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMathXsumTestRoundingEdgeCasesTest>(
                    TestFactoryImpl::<MathXsumTestRoundingEdgeCasesTest>::new_math_xsum_test_rounding_edge_cases_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MathXsumTestRoundingEdgeCasesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MATH_XSUM_TEST_ROUNDING_EDGE_CASES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: MathXsumTestRoundingEdgeCasesTestVtable {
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

// Helpers for Verification
//
// Compare implementation against a version using bignums. Original
// implementation by Kevin Gibbons in fuzz.c from xsum.

/// Sufficiently large shift to treat all doubles as integers in Bignum.
pub const SCALE_SHIFT: i32 = 2000;

pub unsafe fn double_to_bignum(val: f64, b: Ptr<Bignum>) {
    if val == 0.0 {
        b.assign_uint64(0);
        return;
    }
    let d = Double::new(val);
    let sig = d.significand();
    let exp = d.exponent();
    let shift = exp.wrapping_add(SCALE_SHIFT);
    check_ge!(shift, 0, c"shift >= 0");
    b.assign_uint64(sig);
    b.shift_left(shift);
}

/// Converts a Bignum (representing a value * 2^SCALE_SHIFT) to a double,
/// with correct rounding (nearest, ties to even).
pub unsafe fn bignum_to_double(bignum_val: Ptr<Bignum>, negative: bool) -> f64 {
    rt::local!(zero = Bignum::construct());
    if Bignum::compare(bignum_val, zero) == 0 {
        return if negative { -0.0 } else { 0.0 };
    }
    rt::local!(buffer, [i8; 2048]);
    let ok = bignum_val.to_hex_string(buffer.cast(), rt::len(buffer) as i32);
    check!(ok, c"ok");
    let len: usize = rt::strlen(buffer.cast::<i8>());
    let mut first_nz: usize = 0;
    while first_nz < len && *buffer.cast::<i8>().add(first_nz) as u8 == b'0' {
        first_nz += 1;
    }
    if first_nz == len {
        return if negative { -0.0 } else { 0.0 };
    }
    let mut first_digit_val: i32 = 0;
    let c = *buffer.cast::<i8>().add(first_nz);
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
        let ch = *buffer.cast::<i8>().add(cur);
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
        if *buffer.cast::<i8>().add(cur) as u8 != b'0' {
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
    bit_cast(result_bits.p())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathXsumTestBignumVerificationSmokeTest {
    pub base: Test,
}

rt::derives!(MathXsumTestBignumVerificationSmokeTest, base: Test);

impl MathXsumTestBignumVerificationSmokeTest {
    pub unsafe fn test_body(&self) {
        let check_ref = |addends: Ptr<vector<f64, allocator<f64>>>, expected: f64| {
            rt::local!(pos = Bignum::construct());
            rt::local!(neg = Bignum::construct());
            pos.assign_uint64(0);
            neg.assign_uint64(0);
            for d in rt::values(addends.begin_mut().__i, addends.end_mut().__i) {
                rt::local!(b = Bignum::construct());
                double_to_bignum(abs_f64(d), b);
                if d >= 0.0 {
                    pos.add_bignum(b);
                } else {
                    neg.add_bignum(b);
                }
            }
            let cmp = Bignum::compare(pos, neg);
            let res: f64 = if cmp == 0 {
                0.0
            } else if cmp > 0 {
                rt::local!(diff = Bignum::construct());
                diff.assign_bignum(pos);
                diff.subtract_bignum(neg);
                bignum_to_double(diff, false)
            } else {
                rt::local!(diff = Bignum::construct());
                diff.assign_bignum(neg);
                diff.subtract_bignum(pos);
                bignum_to_double(diff, true)
            };
            expect_double_eq_2!(
                expected,
                res,
                c"expected",
                c"res",
                c"../../test/unittests/builtins/builtins-math-unittest.cc",
                300
            );
        };
        check_ref(
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::<f64>::of(&[1.0, 2.0]))).0),
            3.0,
        );
        check_ref(
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::<f64>::of(&[1e100, 1.0, -1e100]))).0,
            ),
            1.0,
        );
        check_ref(
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::<f64>::of(&[1e100, -1e100]))).0),
            0.0,
        );
        check_ref(
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::<f64>::of(&[1.1, 2.2]))).0),
            1.1 + 2.2,
        );
    }
}

pub static MATH_XSUM_TEST_BIGNUM_VERIFICATION_SMOKE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_math_xsum_test_bignum_verification_smoke_test_test_info() {
    *MATH_XSUM_TEST_BIGNUM_VERIFICATION_SMOKE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MathXsumTest".p(), rt::zeroed!(allocator<i8>))).0), c"BignumVerificationSmoke".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/builtins/builtins-math-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 271)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/builtins/builtins-math-unittest.cc".p(), 271), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/builtins/builtins-math-unittest.cc".p(), 271), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMathXsumTestBignumVerificationSmokeTest>(TestFactoryImpl::<MathXsumTestBignumVerificationSmokeTest>::new_math_xsum_test_bignum_verification_smoke_test())).0).release().cast())
    };
}

impl MathXsumTestBignumVerificationSmokeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MATH_XSUM_TEST_BIGNUM_VERIFICATION_SMOKE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: MathXsumTestBignumVerificationSmokeTestVtable {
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
pub struct MathXsumTestFuzzAgainstBignumTest {
    pub base: Test,
}

rt::derives!(MathXsumTestFuzzAgainstBignumTest, base: Test);

impl MathXsumTestFuzzAgainstBignumTest {
    pub unsafe fn test_body(&self) {
        rt::local!(rng = RandomNumberGenerator::construct_with_seed(*FLAGS_GTEST_RANDOM_SEED.p() as isize));
        rt::local!(pos_sum = Bignum::construct());
        rt::local!(neg_sum = Bignum::construct());
        for _ in 0..1000i32 {
            rt::local!(sacc = Xsum::construct());
            pos_sum.assign_uint64(0);
            neg_sum.assign_uint64(0);
            let count = rng.next_int_with_max(7).wrapping_add(2);
            for _ in 0..count {
                let mut v = bit_cast::<f64, _>(Ptr::to(&mut rng.next_int64()));
                if isnan_f64(v) || isinf_f64(v) {
                    v = 0.0;
                }
                (*sacc).add(v);
                rt::local!(term = Bignum::construct());
                double_to_bignum(abs_f64(v), term);
                if v >= 0.0 {
                    pos_sum.add_bignum(term);
                } else {
                    neg_sum.add_bignum(term);
                }
            }
            let result_s = sacc.round();
            let cmp = Bignum::compare(pos_sum, neg_sum);
            let result_ref: f64 = if cmp == 0 {
                0.0
            } else if cmp > 0 {
                rt::local!(diff = Bignum::construct());
                diff.assign_bignum(pos_sum);
                diff.subtract_bignum(neg_sum);
                bignum_to_double(diff, false)
            } else {
                rt::local!(diff = Bignum::construct());
                diff.assign_bignum(neg_sum);
                diff.subtract_bignum(pos_sum);
                bignum_to_double(diff, true)
            };
            if abs_f64(result_s) < 1e-300 && abs_f64(result_ref) < 1e-300 {
                continue;
            }
            expect_double_eq_2!(
                result_s,
                result_ref,
                c"result_s",
                c"result_ref",
                c"../../test/unittests/builtins/builtins-math-unittest.cc",
                353
            );
        }
    }
}

pub static MATH_XSUM_TEST_FUZZ_AGAINST_BIGNUM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_math_xsum_test_fuzz_against_bignum_test_test_info() {
    *MATH_XSUM_TEST_FUZZ_AGAINST_BIGNUM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MathXsumTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FuzzAgainstBignum".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    309,
                ))
                .0,
            ),
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                309,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/builtins/builtins-math-unittest.cc".p(),
                309,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMathXsumTestFuzzAgainstBignumTest>(
                    TestFactoryImpl::<MathXsumTestFuzzAgainstBignumTest>::new_math_xsum_test_fuzz_against_bignum_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MathXsumTestFuzzAgainstBignumTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MATH_XSUM_TEST_FUZZ_AGAINST_BIGNUM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: MathXsumTestFuzzAgainstBignumTestVtable {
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
