// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/ieee754-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrIeee754AcosTest, UniquePtrIeee754AcoshTest, UniquePtrIeee754AsinTest, UniquePtrIeee754AsinhTest,
    UniquePtrIeee754Atan2Test, UniquePtrIeee754AtanTest, UniquePtrIeee754AtanhTest, UniquePtrIeee754CbrtTest,
    UniquePtrIeee754CosTest, UniquePtrIeee754CoshTest, UniquePtrIeee754ExpTest, UniquePtrIeee754Expm1Test,
    UniquePtrIeee754Log10Test, UniquePtrIeee754Log1pTest, UniquePtrIeee754Log2Test, UniquePtrIeee754LogTest,
    UniquePtrIeee754SinTest, UniquePtrIeee754SinhTest, UniquePtrIeee754TanTest, UniquePtrIeee754TanhTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::src::base::ieee754::{
    acos, acosh, asin, asinh, atan, atan2, atanh, cbrt, cos, cosh, exp, expm1, log, log10, log1p, log2, sin, sinh, tan,
    tanh,
};
use crate::src::copies::base::overflowing_math::divide_f64;
use crate::test_::unittests::copies::lib::tuple::TupleF64;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_f64, cmp_helper_le_f64,
};
use crate::testing::gmock_support::{bit_eq, is_nan};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    expect_that, expect_that_2, expect_that_5, make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_double_eq, expect_double_eq_2, expect_eq,
    expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(Ieee754AcosTest, base: Test);

impl Ieee754AcosTest {
    pub unsafe fn test_body(&self) {
        expect_that!(
            Ptr::to(&mut acos(INFINITY)),
            is_nan(),
            f64,
            c"acos(kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            31
        );
        expect_that!(
            Ptr::to(&mut acos(-INFINITY)),
            is_nan(),
            f64,
            c"acos(-kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            32
        );
        expect_that!(
            Ptr::to(&mut acos(Q_NAN)),
            is_nan(),
            f64,
            c"acos(kQNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            33
        );
        expect_that!(
            Ptr::to(&mut acos(S_NAN)),
            is_nan(),
            f64,
            c"acos(kSNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            34
        );
        expect_eq_2!(
            Ptr::to(&mut 0.0),
            Ptr::to(&mut acos(1.0)),
            f64,
            f64,
            c"0.0",
            c"acos(1.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            36
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Ieee754".p(), rt::zeroed!(allocator<i8>))).0),
            c"Acos".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/ieee754-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    30,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                30,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                30,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIeee754AcosTest>(
                    TestFactoryImpl::<Ieee754AcosTest>::new_ieee754_acos_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl Ieee754AcosTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(IEEE754_ACOS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: Ieee754AcosTestVtable {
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
pub struct Ieee754AcoshTest {
    pub base: Test,
}

rt::derives!(Ieee754AcoshTest, base: Test);

impl Ieee754AcoshTest {
    pub unsafe fn test_body(&self) {
        // Tests for acosh for exceptional values
        expect_eq!(
            INFINITY_STATIC.p(),
            Ptr::to(&mut acosh(INFINITY)),
            f64,
            f64,
            c"kInfinity",
            c"acosh(kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            41
        );
        expect_that!(
            Ptr::to(&mut acosh(-INFINITY)),
            is_nan(),
            f64,
            c"acosh(-kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            42
        );
        expect_that!(
            Ptr::to(&mut acosh(Q_NAN)),
            is_nan(),
            f64,
            c"acosh(kQNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            43
        );
        expect_that!(
            Ptr::to(&mut acosh(S_NAN)),
            is_nan(),
            f64,
            c"acosh(kSNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            44
        );
        expect_that!(
            Ptr::to(&mut acosh(0.9)),
            is_nan(),
            f64,
            c"acosh(0.9)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            45
        );
        // Test basic acosh functionality
        expect_eq!(
            Ptr::to(&mut 0.0),
            Ptr::to(&mut acosh(1.0)),
            f64,
            f64,
            c"0.0",
            c"acosh(1.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            48
        );
        // acosh(1.5) = log((sqrt(5)+3)/2), case 1 < x < 2
        expect_eq!(
            Ptr::to(&mut 0.9624236501192069e0),
            Ptr::to(&mut acosh(1.5)),
            f64,
            f64,
            c"0.9624236501192069e0",
            c"acosh(1.5)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            50
        );
        // acosh(4) = log(sqrt(15)+4), case 2 < x < 2^28
        expect_eq!(
            Ptr::to(&mut 2.0634370688955608e0),
            Ptr::to(&mut acosh(4.0)),
            f64,
            f64,
            c"2.0634370688955608e0",
            c"acosh(4.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            52
        );
        // acosh(2^50), case 2^28 < x
        expect_eq!(
            Ptr::to(&mut 35.35050620855721e0),
            Ptr::to(&mut acosh(1125899906842624.0)),
            f64,
            f64,
            c"35.35050620855721e0",
            c"acosh(1125899906842624.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            54
        );
        // acosh(most-positive-float), no overflow
        expect_eq_2!(
            Ptr::to(&mut 710.4758600739439e0),
            Ptr::to(&mut acosh(f64::MAX)),
            f64,
            f64,
            c"710.4758600739439e0",
            c"acosh(1.7976931348623157e308)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            56
        );
    }
}

pub static IEEE754_ACOSH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ieee754_acosh_test_test_info() {
    *IEEE754_ACOSH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Ieee754".p(), rt::zeroed!(allocator<i8>))).0),
            c"Acosh".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/ieee754-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    39,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                39,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                39,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIeee754AcoshTest>(
                    TestFactoryImpl::<Ieee754AcoshTest>::new_ieee754_acosh_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl Ieee754AcoshTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(IEEE754_ACOSH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: Ieee754AcoshTestVtable {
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
pub struct Ieee754AsinTest {
    pub base: Test,
}

rt::derives!(Ieee754AsinTest, base: Test);

impl Ieee754AsinTest {
    pub unsafe fn test_body(&self) {
        expect_that!(
            Ptr::to(&mut asin(INFINITY)),
            is_nan(),
            f64,
            c"asin(kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            60
        );
        expect_that!(
            Ptr::to(&mut asin(-INFINITY)),
            is_nan(),
            f64,
            c"asin(-kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            61
        );
        expect_that!(
            Ptr::to(&mut asin(Q_NAN)),
            is_nan(),
            f64,
            c"asin(kQNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            62
        );
        expect_that!(
            Ptr::to(&mut asin(S_NAN)),
            is_nan(),
            f64,
            c"asin(kSNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            63
        );
        expect_that_2!(
            Ptr::to(&mut asin(0.0)),
            bit_eq::<f64, TupleF64>(0.0),
            f64,
            c"asin(0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            65
        );
        expect_that_5!(
            Ptr::to(&mut asin(-0.0)),
            bit_eq::<f64, TupleF64>(-0.0),
            f64,
            c"asin(-0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            66
        );
    }
}

pub static IEEE754_ASIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ieee754_asin_test_test_info() {
    *IEEE754_ASIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Ieee754".p(), rt::zeroed!(allocator<i8>))).0),
            c"Asin".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/ieee754-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    59,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                59,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                59,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIeee754AsinTest>(
                    TestFactoryImpl::<Ieee754AsinTest>::new_ieee754_asin_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl Ieee754AsinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(IEEE754_ASIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: Ieee754AsinTestVtable {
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
pub struct Ieee754AsinhTest {
    pub base: Test,
}

rt::derives!(Ieee754AsinhTest, base: Test);

impl Ieee754AsinhTest {
    pub unsafe fn test_body(&self) {
        // Tests for asinh for exceptional values
        expect_eq!(
            INFINITY_STATIC.p(),
            Ptr::to(&mut asinh(INFINITY)),
            f64,
            f64,
            c"kInfinity",
            c"asinh(kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            71
        );
        expect_eq!(
            Ptr::to(&mut -INFINITY),
            Ptr::to(&mut asinh(-INFINITY)),
            f64,
            f64,
            c"-kInfinity",
            c"asinh(-kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            72
        );
        expect_that!(
            Ptr::to(&mut asin(Q_NAN)),
            is_nan(),
            f64,
            c"asin(kQNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            73
        );
        expect_that!(
            Ptr::to(&mut asin(S_NAN)),
            is_nan(),
            f64,
            c"asin(kSNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            74
        );
        // Test basic asinh functionality
        expect_that_2!(
            Ptr::to(&mut asinh(0.0)),
            bit_eq::<f64, TupleF64>(0.0),
            f64,
            c"asinh(0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            77
        );
        expect_that_2!(
            Ptr::to(&mut asinh(-0.0)),
            bit_eq::<f64, TupleF64>(-0.0),
            f64,
            c"asinh(-0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            78
        );
        // asinh(2^-29) = 2^-29, case |x| < 2^-28, where acosh(x) = x
        expect_eq!(
            Ptr::to(&mut 1.862645149230957e-9),
            Ptr::to(&mut asinh(1.862645149230957e-9)),
            f64,
            f64,
            c"1.862645149230957e-9",
            c"asinh(1.862645149230957e-9)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            80
        );
        // asinh(-2^-29) = -2^-29, case |x| < 2^-28, where acosh(x) = x
        expect_eq!(
            Ptr::to(&mut -1.862645149230957e-9),
            Ptr::to(&mut asinh(-1.862645149230957e-9)),
            f64,
            f64,
            c"-1.862645149230957e-9",
            c"asinh(-1.862645149230957e-9)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            82
        );
        // asinh(2^-28), case 2 > |x| >= 2^-28
        expect_eq!(
            Ptr::to(&mut 3.725290298461914e-9),
            Ptr::to(&mut asinh(3.725290298461914e-9)),
            f64,
            f64,
            c"3.725290298461914e-9",
            c"asinh(3.725290298461914e-9)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            84
        );
        // asinh(-2^-28), case 2 > |x| >= 2^-28
        expect_eq!(
            Ptr::to(&mut -3.725290298461914e-9),
            Ptr::to(&mut asinh(-3.725290298461914e-9)),
            f64,
            f64,
            c"-3.725290298461914e-9",
            c"asinh(-3.725290298461914e-9)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            86
        );
        // asinh(1), case 2 > |x| > 2^-28
        expect_eq!(
            Ptr::to(&mut 0.881373587019543e0),
            Ptr::to(&mut asinh(1.0)),
            f64,
            f64,
            c"0.881373587019543e0",
            c"asinh(1.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            88
        );
        // asinh(-1), case 2 > |x| > 2^-28
        expect_eq!(
            Ptr::to(&mut -0.881373587019543e0),
            Ptr::to(&mut asinh(-1.0)),
            f64,
            f64,
            c"-0.881373587019543e0",
            c"asinh(-1.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            90
        );
        // asinh(5), case 2^28 > |x| > 2
        expect_eq!(
            Ptr::to(&mut 2.3124383412727525e0),
            Ptr::to(&mut asinh(5.0)),
            f64,
            f64,
            c"2.3124383412727525e0",
            c"asinh(5.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            92
        );
        // asinh(-5), case 2^28 > |x| > 2
        expect_eq!(
            Ptr::to(&mut -2.3124383412727525e0),
            Ptr::to(&mut asinh(-5.0)),
            f64,
            f64,
            c"-2.3124383412727525e0",
            c"asinh(-5.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            94
        );
        // asinh(2^28), case 2^28 > |x|
        expect_eq!(
            Ptr::to(&mut 20.101268236238415e0),
            Ptr::to(&mut asinh(268435456.0)),
            f64,
            f64,
            c"20.101268236238415e0",
            c"asinh(268435456.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            96
        );
        // asinh(-2^28), case 2^28 > |x|
        expect_eq!(
            Ptr::to(&mut -20.101268236238415e0),
            Ptr::to(&mut asinh(-268435456.0)),
            f64,
            f64,
            c"-20.101268236238415e0",
            c"asinh(-268435456.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            98
        );
        // asinh(<most-positive-float>), no overflow
        expect_eq!(
            Ptr::to(&mut 710.4758600739439e0),
            Ptr::to(&mut asinh(f64::MAX)),
            f64,
            f64,
            c"710.4758600739439e0",
            c"asinh(1.7976931348623157e308)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            100
        );
        // asinh(-<most-positive-float>), no overflow
        expect_eq_2!(
            Ptr::to(&mut -710.4758600739439e0),
            Ptr::to(&mut asinh(-f64::MAX)),
            f64,
            f64,
            c"-710.4758600739439e0",
            c"asinh(-1.7976931348623157e308)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            102
        );
    }
}

pub static IEEE754_ASINH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ieee754_asinh_test_test_info() {
    *IEEE754_ASINH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Ieee754".p(), rt::zeroed!(allocator<i8>))).0),
            c"Asinh".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/ieee754-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    69,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                69,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                69,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIeee754AsinhTest>(
                    TestFactoryImpl::<Ieee754AsinhTest>::new_ieee754_asinh_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl Ieee754AsinhTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(IEEE754_ASINH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: Ieee754AsinhTestVtable {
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
pub struct Ieee754AtanTest {
    pub base: Test,
}

rt::derives!(Ieee754AtanTest, base: Test);

impl Ieee754AtanTest {
    pub unsafe fn test_body(&self) {
        expect_that!(
            Ptr::to(&mut atan(Q_NAN)),
            is_nan(),
            f64,
            c"atan(kQNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            106
        );
        expect_that!(
            Ptr::to(&mut atan(S_NAN)),
            is_nan(),
            f64,
            c"atan(kSNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            107
        );
        expect_that_2!(
            Ptr::to(&mut atan(-0.0)),
            bit_eq::<f64, TupleF64>(-0.0),
            f64,
            c"atan(-0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            108
        );
        expect_that_2!(
            Ptr::to(&mut atan(0.0)),
            bit_eq::<f64, TupleF64>(0.0),
            f64,
            c"atan(0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            109
        );
        expect_double_eq!(
            1.5707963267948966,
            atan(INFINITY),
            c"1.5707963267948966",
            c"atan(kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            110
        );
        expect_double_eq_2!(
            -1.5707963267948966,
            atan(-INFINITY),
            c"-1.5707963267948966",
            c"atan(-kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            111
        );
    }
}

pub static IEEE754_ATAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ieee754_atan_test_test_info() {
    *IEEE754_ATAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Ieee754".p(), rt::zeroed!(allocator<i8>))).0),
            c"Atan".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/ieee754-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    105,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                105,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                105,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIeee754AtanTest>(
                    TestFactoryImpl::<Ieee754AtanTest>::new_ieee754_atan_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl Ieee754AtanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(IEEE754_ATAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: Ieee754AtanTestVtable {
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
pub struct Ieee754Atan2Test {
    pub base: Test,
}

rt::derives!(Ieee754Atan2Test, base: Test);

impl Ieee754Atan2Test {
    pub unsafe fn test_body(&self) {
        expect_that!(
            Ptr::to(&mut atan2(Q_NAN, Q_NAN)),
            is_nan(),
            f64,
            c"atan2(kQNaN, kQNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            115
        );
        expect_that!(
            Ptr::to(&mut atan2(Q_NAN, S_NAN)),
            is_nan(),
            f64,
            c"atan2(kQNaN, kSNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            116
        );
        expect_that!(
            Ptr::to(&mut atan2(S_NAN, Q_NAN)),
            is_nan(),
            f64,
            c"atan2(kSNaN, kQNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            117
        );
        expect_that!(
            Ptr::to(&mut atan2(S_NAN, S_NAN)),
            is_nan(),
            f64,
            c"atan2(kSNaN, kSNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            118
        );
        expect_double_eq!(
            0.7853981633974483,
            atan2(INFINITY, INFINITY),
            c"0.7853981633974483",
            c"atan2(kInfinity, kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            119
        );
        expect_double_eq!(
            2.356194490192345,
            atan2(INFINITY, -INFINITY),
            c"2.356194490192345",
            c"atan2(kInfinity, -kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            120
        );
        expect_double_eq!(
            -0.7853981633974483,
            atan2(-INFINITY, INFINITY),
            c"-0.7853981633974483",
            c"atan2(-kInfinity, kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            121
        );
        expect_double_eq_2!(
            -2.356194490192345,
            atan2(-INFINITY, -INFINITY),
            c"-2.356194490192345",
            c"atan2(-kInfinity, -kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            122
        );
    }
}

pub static IEEE754_ATAN2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ieee754_atan2_test_test_info() {
    *IEEE754_ATAN2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Ieee754".p(), rt::zeroed!(allocator<i8>))).0),
            c"Atan2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/ieee754-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    114,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                114,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                114,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIeee754Atan2Test>(
                    TestFactoryImpl::<Ieee754Atan2Test>::new_ieee754_atan2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl Ieee754Atan2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(IEEE754_ATAN2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: Ieee754Atan2TestVtable {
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
pub struct Ieee754AtanhTest {
    pub base: Test,
}

rt::derives!(Ieee754AtanhTest, base: Test);

impl Ieee754AtanhTest {
    pub unsafe fn test_body(&self) {
        expect_that!(
            Ptr::to(&mut atanh(Q_NAN)),
            is_nan(),
            f64,
            c"atanh(kQNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            126
        );
        expect_that!(
            Ptr::to(&mut atanh(S_NAN)),
            is_nan(),
            f64,
            c"atanh(kSNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            127
        );
        expect_that!(
            Ptr::to(&mut atanh(INFINITY)),
            is_nan(),
            f64,
            c"atanh(kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            128
        );
        expect_eq!(
            INFINITY_STATIC.p(),
            Ptr::to(&mut atanh(1.0)),
            f64,
            f64,
            c"kInfinity",
            c"atanh(1)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            129
        );
        expect_eq!(
            Ptr::to(&mut -INFINITY),
            Ptr::to(&mut atanh(-1.0)),
            f64,
            f64,
            c"-kInfinity",
            c"atanh(-1)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            130
        );
        expect_double_eq_2!(
            0.54930614433405478,
            atanh(0.5),
            c"0.54930614433405478",
            c"atanh(0.5)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            131
        );
    }
}

pub static IEEE754_ATANH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ieee754_atanh_test_test_info() {
    *IEEE754_ATANH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Ieee754".p(), rt::zeroed!(allocator<i8>))).0),
            c"Atanh".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/ieee754-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    125,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                125,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                125,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIeee754AtanhTest>(
                    TestFactoryImpl::<Ieee754AtanhTest>::new_ieee754_atanh_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl Ieee754AtanhTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(IEEE754_ATANH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: Ieee754AtanhTestVtable {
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
pub struct Ieee754CosTest {
    pub base: Test,
}

rt::derives!(Ieee754CosTest, base: Test);

impl Ieee754CosTest {
    pub unsafe fn test_body(&self) {
        // Test values mentioned in the ECMAScript spec.
        expect_that!(
            Ptr::to(&mut cos(Q_NAN)),
            is_nan(),
            f64,
            c"cos(kQNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            136
        );
        expect_that!(
            Ptr::to(&mut cos(S_NAN)),
            is_nan(),
            f64,
            c"cos(kSNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            137
        );
        expect_that!(
            Ptr::to(&mut cos(INFINITY)),
            is_nan(),
            f64,
            c"cos(kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            138
        );
        expect_that!(
            Ptr::to(&mut cos(-INFINITY)),
            is_nan(),
            f64,
            c"cos(-kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            139
        );
        // Tests for cos for |x| < pi/4
        expect_eq!(
            Ptr::to(&mut 1.0),
            Ptr::to(&mut (1.0 / cos(-0.0))),
            f64,
            f64,
            c"1.0",
            c"1 / cos(-0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            142
        );
        expect_eq!(
            Ptr::to(&mut 1.0),
            Ptr::to(&mut (1.0 / cos(0.0))),
            f64,
            f64,
            c"1.0",
            c"1 / cos(0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            143
        );
        // cos(x) = 1 for |x| < 2^-27
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut cos(2.3283064365386963e-10)),
            i32,
            f64,
            c"1",
            c"cos(2.3283064365386963e-10)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            145
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut cos(-2.3283064365386963e-10)),
            i32,
            f64,
            c"1",
            c"cos(-2.3283064365386963e-10)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            146
        );
        // Test KERNELCOS for |x| < 0.3.
        // cos(pi/20) = sqrt(sqrt(2)*sqrt(sqrt(5)+5)+4)/2^(3/2)
        expect_eq!(
            Ptr::to(&mut 0.9876883405951378),
            Ptr::to(&mut cos(0.15707963267948966)),
            f64,
            f64,
            c"0.9876883405951378",
            c"cos(0.15707963267948966)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            149
        );
        // Test KERNELCOS for x ~= 0.78125
        expect_eq!(
            Ptr::to(&mut 0.7100335477927638),
            Ptr::to(&mut cos(0.7812504768371582)),
            f64,
            f64,
            c"0.7100335477927638",
            c"cos(0.7812504768371582)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            151
        );
        expect_eq!(
            Ptr::to(&mut 0.7100338835660797),
            Ptr::to(&mut cos(0.78125)),
            f64,
            f64,
            c"0.7100338835660797",
            c"cos(0.78125)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            152
        );
        // Test KERNELCOS for |x| > 0.3.
        // cos(pi/8) = sqrt(sqrt(2)+1)/2^(3/4)
        expect_eq!(
            Ptr::to(&mut 0.9238795325112867),
            Ptr::to(&mut cos(0.39269908169872414)),
            f64,
            f64,
            c"0.9238795325112867",
            c"cos(0.39269908169872414)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            155
        );
        // Test KERNELTAN for |x| < 0.67434.
        expect_eq!(
            Ptr::to(&mut 0.9238795325112867),
            Ptr::to(&mut cos(-0.39269908169872414)),
            f64,
            f64,
            c"0.9238795325112867",
            c"cos(-0.39269908169872414)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            157
        );
        // Tests for cos.
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut cos(3.725290298461914e-9)),
            i32,
            f64,
            c"1",
            c"cos(3.725290298461914e-9)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            160
        );
        // Cover different code paths in KERNELCOS.
        expect_eq!(
            Ptr::to(&mut 0.9689124217106447),
            Ptr::to(&mut cos(0.25)),
            f64,
            f64,
            c"0.9689124217106447",
            c"cos(0.25)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            162
        );
        expect_eq!(
            Ptr::to(&mut 0.8775825618903728),
            Ptr::to(&mut cos(0.5)),
            f64,
            f64,
            c"0.8775825618903728",
            c"cos(0.5)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            163
        );
        expect_eq!(
            Ptr::to(&mut 0.7073882691671998),
            Ptr::to(&mut cos(0.785)),
            f64,
            f64,
            c"0.7073882691671998",
            c"cos(0.785)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            164
        );
        // Test that cos(Math.PI/2) != 0 since Math.PI is not exact.
        expect_eq!(
            Ptr::to(&mut 6.123233995736766e-17),
            Ptr::to(&mut cos(1.5707963267948966)),
            f64,
            f64,
            c"6.123233995736766e-17",
            c"cos(1.5707963267948966)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            166
        );
        // Test cos for various phases.
        expect_eq!(
            Ptr::to(&mut 0.7071067811865474),
            Ptr::to(&mut cos(7.0 / 4.0 * PI)),
            f64,
            f64,
            c"0.7071067811865474",
            c"cos(7.0 / 4 * kPI)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            168
        );
        expect_eq!(
            Ptr::to(&mut 0.7071067811865477),
            Ptr::to(&mut cos(9.0 / 4.0 * PI)),
            f64,
            f64,
            c"0.7071067811865477",
            c"cos(9.0 / 4 * kPI)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            169
        );
        expect_eq!(
            Ptr::to(&mut -0.7071067811865467),
            Ptr::to(&mut cos(11.0 / 4.0 * PI)),
            f64,
            f64,
            c"-0.7071067811865467",
            c"cos(11.0 / 4 * kPI)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            170
        );
        expect_eq!(
            Ptr::to(&mut -0.7071067811865471),
            Ptr::to(&mut cos(13.0 / 4.0 * PI)),
            f64,
            f64,
            c"-0.7071067811865471",
            c"cos(13.0 / 4 * kPI)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            171
        );
        expect_eq!(
            Ptr::to(&mut 0.9367521275331447),
            Ptr::to(&mut cos(1000000.0)),
            f64,
            f64,
            c"0.9367521275331447",
            c"cos(1000000.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            172
        );
        expect_eq!(
            Ptr::to(&mut -3.435757038074824e-12),
            Ptr::to(&mut cos(1048575.0 / 2.0 * PI)),
            f64,
            f64,
            c"-3.435757038074824e-12",
            c"cos(1048575.0 / 2 * kPI)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            173
        );
        // Test Hayne-Panek reduction.
        expect_eq!(
            Ptr::to(&mut -0.9258790228548379e0),
            Ptr::to(&mut cos(TWO120)),
            f64,
            f64,
            c"-0.9258790228548379e0",
            c"cos(kTwo120)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            176
        );
        expect_eq_2!(
            Ptr::to(&mut -0.9258790228548379e0),
            Ptr::to(&mut cos(-TWO120)),
            f64,
            f64,
            c"-0.9258790228548379e0",
            c"cos(-kTwo120)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            177
        );
    }
}

pub static IEEE754_COS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ieee754_cos_test_test_info() {
    *IEEE754_COS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Ieee754".p(), rt::zeroed!(allocator<i8>))).0),
            c"Cos".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/ieee754-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    134,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                134,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                134,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIeee754CosTest>(
                    TestFactoryImpl::<Ieee754CosTest>::new_ieee754_cos_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl Ieee754CosTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(IEEE754_COS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: Ieee754CosTestVtable {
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
pub struct Ieee754SinTest {
    pub base: Test,
}

rt::derives!(Ieee754SinTest, base: Test);

impl Ieee754SinTest {
    pub unsafe fn test_body(&self) {
        // Test values mentioned in the ECMAScript spec.
        expect_that!(
            Ptr::to(&mut sin(Q_NAN)),
            is_nan(),
            f64,
            c"sin(kQNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            182
        );
        expect_that!(
            Ptr::to(&mut sin(S_NAN)),
            is_nan(),
            f64,
            c"sin(kSNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            183
        );
        expect_that!(
            Ptr::to(&mut sin(INFINITY)),
            is_nan(),
            f64,
            c"sin(kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            184
        );
        expect_that!(
            Ptr::to(&mut sin(-INFINITY)),
            is_nan(),
            f64,
            c"sin(-kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            185
        );
        // Tests for sin for |x| < pi/4
        expect_eq!(
            Ptr::to(&mut -INFINITY),
            Ptr::to(&mut divide_f64(1.0, sin(-0.0))),
            f64,
            f64,
            c"-kInfinity",
            c"Divide(1.0, sin(-0.0))",
            c"../../test/unittests/base/ieee754-unittest.cc",
            188
        );
        expect_eq!(
            INFINITY_STATIC.p(),
            Ptr::to(&mut divide_f64(1.0, sin(0.0))),
            f64,
            f64,
            c"kInfinity",
            c"Divide(1.0, sin(0.0))",
            c"../../test/unittests/base/ieee754-unittest.cc",
            189
        );
        // sin(x) = x for x < 2^-27
        expect_eq!(
            Ptr::to(&mut 2.3283064365386963e-10),
            Ptr::to(&mut sin(2.3283064365386963e-10)),
            f64,
            f64,
            c"2.3283064365386963e-10",
            c"sin(2.3283064365386963e-10)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            191
        );
        expect_eq!(
            Ptr::to(&mut -2.3283064365386963e-10),
            Ptr::to(&mut sin(-2.3283064365386963e-10)),
            f64,
            f64,
            c"-2.3283064365386963e-10",
            c"sin(-2.3283064365386963e-10)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            192
        );
        // sin(pi/8) = sqrt(sqrt(2)-1)/2^(3/4)
        expect_eq!(
            Ptr::to(&mut 0.3826834323650898),
            Ptr::to(&mut sin(0.39269908169872414)),
            f64,
            f64,
            c"0.3826834323650898",
            c"sin(0.39269908169872414)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            194
        );
        expect_eq!(
            Ptr::to(&mut -0.3826834323650898),
            Ptr::to(&mut sin(-0.39269908169872414)),
            f64,
            f64,
            c"-0.3826834323650898",
            c"sin(-0.39269908169872414)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            195
        );
        // Tests for sin.
        expect_eq!(
            Ptr::to(&mut 0.479425538604203),
            Ptr::to(&mut sin(0.5)),
            f64,
            f64,
            c"0.479425538604203",
            c"sin(0.5)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            198
        );
        expect_eq!(
            Ptr::to(&mut -0.479425538604203),
            Ptr::to(&mut sin(-0.5)),
            f64,
            f64,
            c"-0.479425538604203",
            c"sin(-0.5)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            199
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut sin(PI / 2.0)),
            i32,
            f64,
            c"1",
            c"sin(kPI / 2.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            200
        );
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut sin(-PI / 2.0)),
            i32,
            f64,
            c"-1",
            c"sin(-kPI / 2.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            201
        );
        // Test that sin(Math.PI) != 0 since Math.PI is not exact.
        expect_eq!(
            Ptr::to(&mut 1.2246467991473532e-16),
            Ptr::to(&mut sin(PI)),
            f64,
            f64,
            c"1.2246467991473532e-16",
            c"sin(kPI)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            203
        );
        expect_eq!(
            Ptr::to(&mut -7.047032979958965e-14),
            Ptr::to(&mut sin(2200.0 * PI)),
            f64,
            f64,
            c"-7.047032979958965e-14",
            c"sin(2200.0 * kPI)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            204
        );
        // Test sin for various phases.
        expect_eq!(
            Ptr::to(&mut -0.7071067811865477),
            Ptr::to(&mut sin(7.0 / 4.0 * PI)),
            f64,
            f64,
            c"-0.7071067811865477",
            c"sin(7.0 / 4.0 * kPI)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            206
        );
        expect_eq!(
            Ptr::to(&mut 0.7071067811865474),
            Ptr::to(&mut sin(9.0 / 4.0 * PI)),
            f64,
            f64,
            c"0.7071067811865474",
            c"sin(9.0 / 4.0 * kPI)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            207
        );
        expect_eq!(
            Ptr::to(&mut 0.7071067811865483),
            Ptr::to(&mut sin(11.0 / 4.0 * PI)),
            f64,
            f64,
            c"0.7071067811865483",
            c"sin(11.0 / 4.0 * kPI)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            208
        );
        expect_eq!(
            Ptr::to(&mut -0.7071067811865479),
            Ptr::to(&mut sin(13.0 / 4.0 * PI)),
            f64,
            f64,
            c"-0.7071067811865479",
            c"sin(13.0 / 4.0 * kPI)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            209
        );
        expect_eq!(
            Ptr::to(&mut -3.2103381051568376e-11),
            Ptr::to(&mut sin(1048576.0 / 4.0 * PI)),
            f64,
            f64,
            c"-3.2103381051568376e-11",
            c"sin(1048576.0 / 4 * kPI)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            210
        );
        // Test Hayne-Panek reduction.
        expect_eq!(
            Ptr::to(&mut 0.377820109360752e0),
            Ptr::to(&mut sin(TWO120)),
            f64,
            f64,
            c"0.377820109360752e0",
            c"sin(kTwo120)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            213
        );
        expect_eq_2!(
            Ptr::to(&mut -0.377820109360752e0),
            Ptr::to(&mut sin(-TWO120)),
            f64,
            f64,
            c"-0.377820109360752e0",
            c"sin(-kTwo120)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            214
        );
    }
}

pub static IEEE754_SIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ieee754_sin_test_test_info() {
    *IEEE754_SIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Ieee754".p(), rt::zeroed!(allocator<i8>))).0),
            c"Sin".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/ieee754-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    180,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                180,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                180,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIeee754SinTest>(
                    TestFactoryImpl::<Ieee754SinTest>::new_ieee754_sin_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl Ieee754SinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(IEEE754_SIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: Ieee754SinTestVtable {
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
pub struct Ieee754CoshTest {
    pub base: Test,
}

rt::derives!(Ieee754CoshTest, base: Test);

impl Ieee754CoshTest {
    pub unsafe fn test_body(&self) {
        // Test values mentioned in the ECMAScript spec.
        expect_that!(
            Ptr::to(&mut cosh(Q_NAN)),
            is_nan(),
            f64,
            c"cosh(kQNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            219
        );
        expect_that!(
            Ptr::to(&mut cosh(S_NAN)),
            is_nan(),
            f64,
            c"cosh(kSNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            220
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(INFINITY).call_3::<f64, true>(c"cosh(kInfinity)".p(), Ptr::to(&mut cosh(INFINITY))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/ieee754-unittest.cc".p(),
                        221,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(INFINITY).call_3::<f64, true>(c"cosh(-kInfinity)".p(), Ptr::to(&mut cosh(-INFINITY))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/ieee754-unittest.cc".p(),
                        222,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut cosh(0.0)),
            i32,
            f64,
            c"1",
            c"cosh(0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            223
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut cosh(-0.0)),
            i32,
            f64,
            c"1",
            c"cosh(-0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            224
        );
    }
}

pub static IEEE754_COSH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ieee754_cosh_test_test_info() {
    *IEEE754_COSH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Ieee754".p(), rt::zeroed!(allocator<i8>))).0),
            c"Cosh".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/ieee754-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    217,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                217,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                217,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIeee754CoshTest>(
                    TestFactoryImpl::<Ieee754CoshTest>::new_ieee754_cosh_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl Ieee754CoshTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(IEEE754_COSH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: Ieee754CoshTestVtable {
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
pub struct Ieee754ExpTest {
    pub base: Test,
}

rt::derives!(Ieee754ExpTest, base: Test);

impl Ieee754ExpTest {
    pub unsafe fn test_body(&self) {
        expect_that!(
            Ptr::to(&mut exp(Q_NAN)),
            is_nan(),
            f64,
            c"exp(kQNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            228
        );
        expect_that!(
            Ptr::to(&mut exp(S_NAN)),
            is_nan(),
            f64,
            c"exp(kSNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            229
        );
        expect_eq!(
            Ptr::to(&mut 0.0),
            Ptr::to(&mut exp(-INFINITY)),
            f64,
            f64,
            c"0.0",
            c"exp(-kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            230
        );
        expect_eq!(
            Ptr::to(&mut 0.0),
            Ptr::to(&mut exp(-1e03)),
            f64,
            f64,
            c"0.0",
            c"exp(-1000)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            231
        );
        expect_eq!(
            Ptr::to(&mut 0.0),
            Ptr::to(&mut exp(-745.1332191019412)),
            f64,
            f64,
            c"0.0",
            c"exp(-745.1332191019412)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            232
        );
        expect_eq!(
            Ptr::to(&mut 2.2250738585072626e-308),
            Ptr::to(&mut exp(-708.39641853226408)),
            f64,
            f64,
            c"2.2250738585072626e-308",
            c"exp(-708.39641853226408)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            233
        );
        expect_eq!(
            Ptr::to(&mut 3.307553003638408e-308),
            Ptr::to(&mut exp(-708.0)),
            f64,
            f64,
            c"3.307553003638408e-308",
            c"exp(-708.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            234
        );
        expect_eq!(
            Ptr::to(&mut 4.9406564584124654e-324),
            Ptr::to(&mut exp(-7.45133219101941108420e+02)),
            f64,
            f64,
            c"4.9406564584124654e-324",
            c"exp(-7.45133219101941108420e+02)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            235
        );
        expect_eq!(
            Ptr::to(&mut 0.36787944117144233),
            Ptr::to(&mut exp(-1.0)),
            f64,
            f64,
            c"0.36787944117144233",
            c"exp(-1.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            236
        );
        expect_eq!(
            Ptr::to(&mut 1.0),
            Ptr::to(&mut exp(-0.0)),
            f64,
            f64,
            c"1.0",
            c"exp(-0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            237
        );
        expect_eq!(
            Ptr::to(&mut 1.0),
            Ptr::to(&mut exp(0.0)),
            f64,
            f64,
            c"1.0",
            c"exp(0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            238
        );
        expect_eq!(
            Ptr::to(&mut 1.0),
            Ptr::to(&mut exp(f64::MIN_POSITIVE)),
            f64,
            f64,
            c"1.0",
            c"exp(2.2250738585072014e-308)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            239
        );
        // Test that exp(x) is monotonic near 1.
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_f64(c"exp(1.0)".p(), c"exp(0.9999999999999999)".p(), Ptr::to(&mut exp(1.0)), Ptr::to(&mut exp(0.9999999999999999))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/ieee754-unittest.cc".p(),
                        242,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_f64(c"exp(1.0)".p(), c"exp(1.0000000000000002)".p(), Ptr::to(&mut exp(1.0)), Ptr::to(&mut exp(1.0000000000000002))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/ieee754-unittest.cc".p(),
                        243,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Test that we produce the correctly rounded result for 1.
        expect_eq!(
            E_STATIC.p(),
            Ptr::to(&mut exp(1.0)),
            f64,
            f64,
            c"kE",
            c"exp(1.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            246
        );
        expect_eq!(
            Ptr::to(&mut 7.38905609893065e0),
            Ptr::to(&mut exp(2.0)),
            f64,
            f64,
            c"7.38905609893065e0",
            c"exp(2.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            248
        );
        expect_eq!(
            Ptr::to(&mut 1.7976931348622732e308),
            Ptr::to(&mut exp(7.09782712893383973096e+02)),
            f64,
            f64,
            c"1.7976931348622732e308",
            c"exp(7.09782712893383973096e+02)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            249
        );
        expect_eq!(
            Ptr::to(&mut 2.6881171418161356e+43),
            Ptr::to(&mut exp(100.0)),
            f64,
            f64,
            c"2.6881171418161356e+43",
            c"exp(100.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            250
        );
        expect_eq!(
            Ptr::to(&mut 8.218407461554972e+307),
            Ptr::to(&mut exp(709.0)),
            f64,
            f64,
            c"8.218407461554972e+307",
            c"exp(709.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            251
        );
        expect_eq!(
            Ptr::to(&mut 1.7968190737295725e308),
            Ptr::to(&mut exp(709.7822265625e0)),
            f64,
            f64,
            c"1.7968190737295725e308",
            c"exp(709.7822265625e0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            252
        );
        expect_eq!(
            INFINITY_STATIC.p(),
            Ptr::to(&mut exp(709.7827128933841e0)),
            f64,
            f64,
            c"kInfinity",
            c"exp(709.7827128933841e0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            253
        );
        expect_eq!(
            INFINITY_STATIC.p(),
            Ptr::to(&mut exp(710.0)),
            f64,
            f64,
            c"kInfinity",
            c"exp(710.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            254
        );
        expect_eq!(
            INFINITY_STATIC.p(),
            Ptr::to(&mut exp(1000.0)),
            f64,
            f64,
            c"kInfinity",
            c"exp(1000.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            255
        );
        expect_eq_2!(
            INFINITY_STATIC.p(),
            Ptr::to(&mut exp(INFINITY)),
            f64,
            f64,
            c"kInfinity",
            c"exp(kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            256
        );
    }
}

pub static IEEE754_EXP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ieee754_exp_test_test_info() {
    *IEEE754_EXP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Ieee754".p(), rt::zeroed!(allocator<i8>))).0),
            c"Exp".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/ieee754-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    227,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                227,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                227,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIeee754ExpTest>(
                    TestFactoryImpl::<Ieee754ExpTest>::new_ieee754_exp_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl Ieee754ExpTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(IEEE754_EXP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: Ieee754ExpTestVtable {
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
pub struct Ieee754Expm1Test {
    pub base: Test,
}

rt::derives!(Ieee754Expm1Test, base: Test);

impl Ieee754Expm1Test {
    pub unsafe fn test_body(&self) {
        expect_that!(
            Ptr::to(&mut expm1(Q_NAN)),
            is_nan(),
            f64,
            c"expm1(kQNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            260
        );
        expect_that!(
            Ptr::to(&mut expm1(S_NAN)),
            is_nan(),
            f64,
            c"expm1(kSNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            261
        );
        expect_eq!(
            Ptr::to(&mut -1.0),
            Ptr::to(&mut expm1(-INFINITY)),
            f64,
            f64,
            c"-1.0",
            c"expm1(-kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            262
        );
        expect_eq!(
            INFINITY_STATIC.p(),
            Ptr::to(&mut expm1(INFINITY)),
            f64,
            f64,
            c"kInfinity",
            c"expm1(kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            263
        );
        expect_eq!(
            Ptr::to(&mut 0.0),
            Ptr::to(&mut expm1(-0.0)),
            f64,
            f64,
            c"0.0",
            c"expm1(-0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            264
        );
        expect_eq!(
            Ptr::to(&mut 0.0),
            Ptr::to(&mut expm1(0.0)),
            f64,
            f64,
            c"0.0",
            c"expm1(0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            265
        );
        expect_eq!(
            Ptr::to(&mut 1.7182818284590453),
            Ptr::to(&mut expm1(1.0)),
            f64,
            f64,
            c"1.7182818284590453",
            c"expm1(1.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            266
        );
        expect_eq!(
            Ptr::to(&mut 2.6881171418161356e+43),
            Ptr::to(&mut expm1(100.0)),
            f64,
            f64,
            c"2.6881171418161356e+43",
            c"expm1(100.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            267
        );
        expect_eq!(
            Ptr::to(&mut 8.218407461554972e+307),
            Ptr::to(&mut expm1(709.0)),
            f64,
            f64,
            c"8.218407461554972e+307",
            c"expm1(709.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            268
        );
        expect_eq_2!(
            INFINITY_STATIC.p(),
            Ptr::to(&mut expm1(710.0)),
            f64,
            f64,
            c"kInfinity",
            c"expm1(710.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            269
        );
    }
}

pub static IEEE754_EXPM1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ieee754_expm1_test_test_info() {
    *IEEE754_EXPM1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Ieee754".p(), rt::zeroed!(allocator<i8>))).0),
            c"Expm1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/ieee754-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    259,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                259,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                259,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIeee754Expm1Test>(
                    TestFactoryImpl::<Ieee754Expm1Test>::new_ieee754_expm1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl Ieee754Expm1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(IEEE754_EXPM1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: Ieee754Expm1TestVtable {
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
pub struct Ieee754LogTest {
    pub base: Test,
}

rt::derives!(Ieee754LogTest, base: Test);

impl Ieee754LogTest {
    pub unsafe fn test_body(&self) {
        expect_that!(
            Ptr::to(&mut log(Q_NAN)),
            is_nan(),
            f64,
            c"log(kQNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            273
        );
        expect_that!(
            Ptr::to(&mut log(S_NAN)),
            is_nan(),
            f64,
            c"log(kSNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            274
        );
        expect_that!(
            Ptr::to(&mut log(-INFINITY)),
            is_nan(),
            f64,
            c"log(-kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            275
        );
        expect_that!(
            Ptr::to(&mut log(-1.0)),
            is_nan(),
            f64,
            c"log(-1.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            276
        );
        expect_eq!(
            Ptr::to(&mut -INFINITY),
            Ptr::to(&mut log(-0.0)),
            f64,
            f64,
            c"-kInfinity",
            c"log(-0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            277
        );
        expect_eq!(
            Ptr::to(&mut -INFINITY),
            Ptr::to(&mut log(0.0)),
            f64,
            f64,
            c"-kInfinity",
            c"log(0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            278
        );
        expect_eq!(
            Ptr::to(&mut 0.0),
            Ptr::to(&mut log(1.0)),
            f64,
            f64,
            c"0.0",
            c"log(1.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            279
        );
        expect_eq!(
            INFINITY_STATIC.p(),
            Ptr::to(&mut log(INFINITY)),
            f64,
            f64,
            c"kInfinity",
            c"log(kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            280
        );
        // Test that log(E) produces the correctly rounded result.
        expect_eq_2!(
            Ptr::to(&mut 1.0),
            Ptr::to(&mut log(E)),
            f64,
            f64,
            c"1.0",
            c"log(kE)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            283
        );
    }
}

pub static IEEE754_LOG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ieee754_log_test_test_info() {
    *IEEE754_LOG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Ieee754".p(), rt::zeroed!(allocator<i8>))).0),
            c"Log".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/ieee754-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    272,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                272,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                272,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIeee754LogTest>(
                    TestFactoryImpl::<Ieee754LogTest>::new_ieee754_log_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl Ieee754LogTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(IEEE754_LOG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: Ieee754LogTestVtable {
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
pub struct Ieee754Log1pTest {
    pub base: Test,
}

rt::derives!(Ieee754Log1pTest, base: Test);

impl Ieee754Log1pTest {
    pub unsafe fn test_body(&self) {
        expect_that!(
            Ptr::to(&mut log1p(Q_NAN)),
            is_nan(),
            f64,
            c"log1p(kQNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            287
        );
        expect_that!(
            Ptr::to(&mut log1p(S_NAN)),
            is_nan(),
            f64,
            c"log1p(kSNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            288
        );
        expect_that!(
            Ptr::to(&mut log1p(-INFINITY)),
            is_nan(),
            f64,
            c"log1p(-kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            289
        );
        expect_eq!(
            Ptr::to(&mut -INFINITY),
            Ptr::to(&mut log1p(-1.0)),
            f64,
            f64,
            c"-kInfinity",
            c"log1p(-1.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            290
        );
        expect_eq!(
            Ptr::to(&mut 0.0),
            Ptr::to(&mut log1p(0.0)),
            f64,
            f64,
            c"0.0",
            c"log1p(0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            291
        );
        expect_eq!(
            Ptr::to(&mut -0.0),
            Ptr::to(&mut log1p(-0.0)),
            f64,
            f64,
            c"-0.0",
            c"log1p(-0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            292
        );
        expect_eq!(
            INFINITY_STATIC.p(),
            Ptr::to(&mut log1p(INFINITY)),
            f64,
            f64,
            c"kInfinity",
            c"log1p(kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            293
        );
        expect_eq!(
            Ptr::to(&mut 6.9756137364252422e-03),
            Ptr::to(&mut log1p(0.007)),
            f64,
            f64,
            c"6.9756137364252422e-03",
            c"log1p(0.007)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            294
        );
        expect_eq!(
            Ptr::to(&mut 709.782712893384),
            Ptr::to(&mut log1p(f64::MAX)),
            f64,
            f64,
            c"709.782712893384",
            c"log1p(1.7976931348623157e308)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            295
        );
        expect_eq!(
            Ptr::to(&mut 2.7755575615628914e-17),
            Ptr::to(&mut log1p(2.7755575615628914e-17)),
            f64,
            f64,
            c"2.7755575615628914e-17",
            c"log1p(2.7755575615628914e-17)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            296
        );
        expect_eq!(
            Ptr::to(&mut 9.313225741817976e-10),
            Ptr::to(&mut log1p(9.313225746154785e-10)),
            f64,
            f64,
            c"9.313225741817976e-10",
            c"log1p(9.313225746154785e-10)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            297
        );
        expect_eq!(
            Ptr::to(&mut -0.2876820724517809),
            Ptr::to(&mut log1p(-0.25)),
            f64,
            f64,
            c"-0.2876820724517809",
            c"log1p(-0.25)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            298
        );
        expect_eq!(
            Ptr::to(&mut 0.22314355131420976),
            Ptr::to(&mut log1p(0.25)),
            f64,
            f64,
            c"0.22314355131420976",
            c"log1p(0.25)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            299
        );
        expect_eq!(
            Ptr::to(&mut 2.3978952727983707),
            Ptr::to(&mut log1p(1e01)),
            f64,
            f64,
            c"2.3978952727983707",
            c"log1p(10)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            300
        );
        expect_eq!(
            Ptr::to(&mut 36.841361487904734),
            Ptr::to(&mut log1p(10e15)),
            f64,
            f64,
            c"36.841361487904734",
            c"log1p(10e15)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            301
        );
        expect_eq!(
            Ptr::to(&mut 37.08337388996168),
            Ptr::to(&mut log1p(1.273809990582272e16)),
            f64,
            f64,
            c"37.08337388996168",
            c"log1p(12738099905822720)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            302
        );
        expect_eq!(
            Ptr::to(&mut 37.08336444902049),
            Ptr::to(&mut log1p(12737979646738432.0)),
            f64,
            f64,
            c"37.08336444902049",
            c"log1p(12737979646738432)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            303
        );
        expect_eq!(
            Ptr::to(&mut 1.3862943611198906),
            Ptr::to(&mut log1p(3.0)),
            f64,
            f64,
            c"1.3862943611198906",
            c"log1p(3)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            304
        );
        expect_eq!(
            Ptr::to(&mut 1.3862945995384413),
            Ptr::to(&mut log1p(3.0 + 9.5367431640625e-7)),
            f64,
            f64,
            c"1.3862945995384413",
            c"log1p(3 + 9.5367431640625e-7)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            305
        );
        expect_eq!(
            Ptr::to(&mut 0.5596157879354227),
            Ptr::to(&mut log1p(0.75)),
            f64,
            f64,
            c"0.5596157879354227",
            c"log1p(0.75)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            306
        );
        expect_eq_2!(
            Ptr::to(&mut 0.8109302162163288),
            Ptr::to(&mut log1p(1.25)),
            f64,
            f64,
            c"0.8109302162163288",
            c"log1p(1.25)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            307
        );
    }
}

pub static IEEE754_LOG1P_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ieee754_log1p_test_test_info() {
    *IEEE754_LOG1P_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Ieee754".p(), rt::zeroed!(allocator<i8>))).0),
            c"Log1p".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/ieee754-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    286,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                286,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                286,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIeee754Log1pTest>(
                    TestFactoryImpl::<Ieee754Log1pTest>::new_ieee754_log1p_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl Ieee754Log1pTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(IEEE754_LOG1P_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: Ieee754Log1pTestVtable {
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
pub struct Ieee754Log2Test {
    pub base: Test,
}

rt::derives!(Ieee754Log2Test, base: Test);

impl Ieee754Log2Test {
    pub unsafe fn test_body(&self) {
        expect_that!(
            Ptr::to(&mut log2(Q_NAN)),
            is_nan(),
            f64,
            c"log2(kQNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            311
        );
        expect_that!(
            Ptr::to(&mut log2(S_NAN)),
            is_nan(),
            f64,
            c"log2(kSNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            312
        );
        expect_that!(
            Ptr::to(&mut log2(-INFINITY)),
            is_nan(),
            f64,
            c"log2(-kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            313
        );
        expect_that!(
            Ptr::to(&mut log2(-1.0)),
            is_nan(),
            f64,
            c"log2(-1.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            314
        );
        expect_eq!(
            Ptr::to(&mut -INFINITY),
            Ptr::to(&mut log2(0.0)),
            f64,
            f64,
            c"-kInfinity",
            c"log2(0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            315
        );
        expect_eq!(
            Ptr::to(&mut -INFINITY),
            Ptr::to(&mut log2(-0.0)),
            f64,
            f64,
            c"-kInfinity",
            c"log2(-0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            316
        );
        expect_eq_2!(
            INFINITY_STATIC.p(),
            Ptr::to(&mut log2(INFINITY)),
            f64,
            f64,
            c"kInfinity",
            c"log2(kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            317
        );
    }
}

pub static IEEE754_LOG2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ieee754_log2_test_test_info() {
    *IEEE754_LOG2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Ieee754".p(), rt::zeroed!(allocator<i8>))).0),
            c"Log2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/ieee754-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    310,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                310,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                310,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIeee754Log2Test>(
                    TestFactoryImpl::<Ieee754Log2Test>::new_ieee754_log2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl Ieee754Log2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(IEEE754_LOG2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: Ieee754Log2TestVtable {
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
pub struct Ieee754Log10Test {
    pub base: Test,
}

rt::derives!(Ieee754Log10Test, base: Test);

impl Ieee754Log10Test {
    pub unsafe fn test_body(&self) {
        expect_that!(
            Ptr::to(&mut log10(Q_NAN)),
            is_nan(),
            f64,
            c"log10(kQNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            321
        );
        expect_that!(
            Ptr::to(&mut log10(S_NAN)),
            is_nan(),
            f64,
            c"log10(kSNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            322
        );
        expect_that!(
            Ptr::to(&mut log10(-INFINITY)),
            is_nan(),
            f64,
            c"log10(-kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            323
        );
        expect_that!(
            Ptr::to(&mut log10(-1.0)),
            is_nan(),
            f64,
            c"log10(-1.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            324
        );
        expect_eq!(
            Ptr::to(&mut -INFINITY),
            Ptr::to(&mut log10(0.0)),
            f64,
            f64,
            c"-kInfinity",
            c"log10(0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            325
        );
        expect_eq!(
            Ptr::to(&mut -INFINITY),
            Ptr::to(&mut log10(-0.0)),
            f64,
            f64,
            c"-kInfinity",
            c"log10(-0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            326
        );
        expect_eq!(
            INFINITY_STATIC.p(),
            Ptr::to(&mut log10(INFINITY)),
            f64,
            f64,
            c"kInfinity",
            c"log10(kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            327
        );
        expect_eq!(
            Ptr::to(&mut 3.0),
            Ptr::to(&mut log10(1000.0)),
            f64,
            f64,
            c"3.0",
            c"log10(1000.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            328
        );
        expect_eq!(
            Ptr::to(&mut 14.0),
            Ptr::to(&mut log10(1e14)),
            f64,
            f64,
            c"14.0",
            c"log10(100000000000000)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            329
        );
        expect_eq!(
            Ptr::to(&mut 3.7389561269540406),
            Ptr::to(&mut log10(5482.2158)),
            f64,
            f64,
            c"3.7389561269540406",
            c"log10(5482.2158)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            330
        );
        expect_eq!(
            Ptr::to(&mut 14.661551142893833),
            Ptr::to(&mut log10(458723662312872.125782332587)),
            f64,
            f64,
            c"14.661551142893833",
            c"log10(458723662312872.125782332587)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            331
        );
        expect_eq!(
            Ptr::to(&mut -0.9083828622192334),
            Ptr::to(&mut log10(0.12348583358871)),
            f64,
            f64,
            c"-0.9083828622192334",
            c"log10(0.12348583358871)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            332
        );
        expect_eq_2!(
            Ptr::to(&mut 5.0),
            Ptr::to(&mut log10(100000.0)),
            f64,
            f64,
            c"5.0",
            c"log10(100000.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            333
        );
    }
}

pub static IEEE754_LOG10_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ieee754_log10_test_test_info() {
    *IEEE754_LOG10_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Ieee754".p(), rt::zeroed!(allocator<i8>))).0),
            c"Log10".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/ieee754-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    320,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                320,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                320,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIeee754Log10Test>(
                    TestFactoryImpl::<Ieee754Log10Test>::new_ieee754_log10_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl Ieee754Log10Test {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(IEEE754_LOG10_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: Ieee754Log10TestVtable {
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
pub struct Ieee754CbrtTest {
    pub base: Test,
}

rt::derives!(Ieee754CbrtTest, base: Test);

impl Ieee754CbrtTest {
    pub unsafe fn test_body(&self) {
        expect_that!(
            Ptr::to(&mut cbrt(Q_NAN)),
            is_nan(),
            f64,
            c"cbrt(kQNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            337
        );
        expect_that!(
            Ptr::to(&mut cbrt(S_NAN)),
            is_nan(),
            f64,
            c"cbrt(kSNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            338
        );
        expect_eq!(
            INFINITY_STATIC.p(),
            Ptr::to(&mut cbrt(INFINITY)),
            f64,
            f64,
            c"kInfinity",
            c"cbrt(kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            339
        );
        expect_eq!(
            Ptr::to(&mut -INFINITY),
            Ptr::to(&mut cbrt(-INFINITY)),
            f64,
            f64,
            c"-kInfinity",
            c"cbrt(-kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            340
        );
        expect_eq!(
            Ptr::to(&mut 1.4422495703074083),
            Ptr::to(&mut cbrt(3.0)),
            f64,
            f64,
            c"1.4422495703074083",
            c"cbrt(3)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            341
        );
        expect_eq!(
            Ptr::to(&mut 100),
            Ptr::to(&mut cbrt((100i32 * 100 * 100) as f64)),
            i32,
            f64,
            c"100",
            c"cbrt(100 * 100 * 100)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            342
        );
        expect_eq_2!(
            Ptr::to(&mut 46.415888336127786),
            Ptr::to(&mut cbrt(1e05)),
            f64,
            f64,
            c"46.415888336127786",
            c"cbrt(100000)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            343
        );
    }
}

pub static IEEE754_CBRT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ieee754_cbrt_test_test_info() {
    *IEEE754_CBRT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Ieee754".p(), rt::zeroed!(allocator<i8>))).0),
            c"Cbrt".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/ieee754-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    336,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                336,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                336,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIeee754CbrtTest>(
                    TestFactoryImpl::<Ieee754CbrtTest>::new_ieee754_cbrt_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl Ieee754CbrtTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(IEEE754_CBRT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: Ieee754CbrtTestVtable {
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
pub struct Ieee754SinhTest {
    pub base: Test,
}

rt::derives!(Ieee754SinhTest, base: Test);

impl Ieee754SinhTest {
    pub unsafe fn test_body(&self) {
        // Test values mentioned in the ECMAScript spec.
        expect_that!(
            Ptr::to(&mut sinh(Q_NAN)),
            is_nan(),
            f64,
            c"sinh(kQNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            348
        );
        expect_that!(
            Ptr::to(&mut sinh(S_NAN)),
            is_nan(),
            f64,
            c"sinh(kSNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            349
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(INFINITY).call_3::<f64, true>(c"sinh(kInfinity)".p(), Ptr::to(&mut sinh(INFINITY))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/ieee754-unittest.cc".p(),
                        350,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(-INFINITY).call_3::<f64, true>(c"sinh(-kInfinity)".p(), Ptr::to(&mut sinh(-INFINITY))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/ieee754-unittest.cc".p(),
                        351,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 0.0),
            Ptr::to(&mut sinh(0.0)),
            f64,
            f64,
            c"0.0",
            c"sinh(0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            352
        );
        expect_eq_2!(
            Ptr::to(&mut -0.0),
            Ptr::to(&mut sinh(-0.0)),
            f64,
            f64,
            c"-0.0",
            c"sinh(-0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            353
        );
    }
}

pub static IEEE754_SINH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ieee754_sinh_test_test_info() {
    *IEEE754_SINH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Ieee754".p(), rt::zeroed!(allocator<i8>))).0),
            c"Sinh".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/ieee754-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    346,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                346,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                346,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIeee754SinhTest>(
                    TestFactoryImpl::<Ieee754SinhTest>::new_ieee754_sinh_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl Ieee754SinhTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(IEEE754_SINH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: Ieee754SinhTestVtable {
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
pub struct Ieee754TanTest {
    pub base: Test,
}

rt::derives!(Ieee754TanTest, base: Test);

impl Ieee754TanTest {
    pub unsafe fn test_body(&self) {
        // Test values mentioned in the ECMAScript spec.
        expect_that!(
            Ptr::to(&mut tan(Q_NAN)),
            is_nan(),
            f64,
            c"tan(kQNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            358
        );
        expect_that!(
            Ptr::to(&mut tan(S_NAN)),
            is_nan(),
            f64,
            c"tan(kSNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            359
        );
        expect_that!(
            Ptr::to(&mut tan(INFINITY)),
            is_nan(),
            f64,
            c"tan(kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            360
        );
        expect_that!(
            Ptr::to(&mut tan(-INFINITY)),
            is_nan(),
            f64,
            c"tan(-kInfinity)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            361
        );
        // Tests for tan for |x| < pi/4
        expect_eq!(
            INFINITY_STATIC.p(),
            Ptr::to(&mut divide_f64(1.0, tan(0.0))),
            f64,
            f64,
            c"kInfinity",
            c"Divide(1.0, tan(0.0))",
            c"../../test/unittests/base/ieee754-unittest.cc",
            364
        );
        expect_eq!(
            Ptr::to(&mut -INFINITY),
            Ptr::to(&mut divide_f64(1.0, tan(-0.0))),
            f64,
            f64,
            c"-kInfinity",
            c"Divide(1.0, tan(-0.0))",
            c"../../test/unittests/base/ieee754-unittest.cc",
            365
        );
        // tan(x) = x for |x| < 2^-28
        expect_eq!(
            Ptr::to(&mut 2.3283064365386963e-10),
            Ptr::to(&mut tan(2.3283064365386963e-10)),
            f64,
            f64,
            c"2.3283064365386963e-10",
            c"tan(2.3283064365386963e-10)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            367
        );
        expect_eq!(
            Ptr::to(&mut -2.3283064365386963e-10),
            Ptr::to(&mut tan(-2.3283064365386963e-10)),
            f64,
            f64,
            c"-2.3283064365386963e-10",
            c"tan(-2.3283064365386963e-10)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            368
        );
        // Test KERNELTAN for |x| > 0.67434.
        expect_eq!(
            Ptr::to(&mut 0.8211418015898941),
            Ptr::to(&mut tan(11.0 / 16.0)),
            f64,
            f64,
            c"0.8211418015898941",
            c"tan(11.0 / 16.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            370
        );
        expect_eq!(
            Ptr::to(&mut -0.8211418015898941),
            Ptr::to(&mut tan(-11.0 / 16.0)),
            f64,
            f64,
            c"-0.8211418015898941",
            c"tan(-11.0 / 16.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            371
        );
        expect_eq!(
            Ptr::to(&mut 0.41421356237309503),
            Ptr::to(&mut tan(0.39269908169872414)),
            f64,
            f64,
            c"0.41421356237309503",
            c"tan(0.39269908169872414)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            372
        );
        // crbug/427468
        expect_eq!(
            Ptr::to(&mut 0.7993357819992383),
            Ptr::to(&mut tan(0.6743358)),
            f64,
            f64,
            c"0.7993357819992383",
            c"tan(0.6743358)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            374
        );
        // Tests for tan.
        expect_eq!(
            Ptr::to(&mut 3.725290298461914e-9),
            Ptr::to(&mut tan(3.725290298461914e-9)),
            f64,
            f64,
            c"3.725290298461914e-9",
            c"tan(3.725290298461914e-9)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            377
        );
        // Test that tan(PI/2) != Infinity since PI is not exact.
        expect_eq!(
            Ptr::to(&mut 1.633123935319537e16),
            Ptr::to(&mut tan(PI / 2.0)),
            f64,
            f64,
            c"1.633123935319537e16",
            c"tan(kPI / 2)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            379
        );
        // Cover different code paths in KERNELTAN (tangent and cotangent)
        expect_eq!(
            Ptr::to(&mut 0.5463024898437905),
            Ptr::to(&mut tan(0.5)),
            f64,
            f64,
            c"0.5463024898437905",
            c"tan(0.5)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            381
        );
        expect_eq!(
            Ptr::to(&mut 2.0000000000000027),
            Ptr::to(&mut tan(1.107148717794091)),
            f64,
            f64,
            c"2.0000000000000027",
            c"tan(1.107148717794091)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            382
        );
        expect_eq!(
            Ptr::to(&mut -1.0000000000000004),
            Ptr::to(&mut tan(7.0 / 4.0 * PI)),
            f64,
            f64,
            c"-1.0000000000000004",
            c"tan(7.0 / 4.0 * kPI)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            383
        );
        expect_eq!(
            Ptr::to(&mut 0.9999999999999994),
            Ptr::to(&mut tan(9.0 / 4.0 * PI)),
            f64,
            f64,
            c"0.9999999999999994",
            c"tan(9.0 / 4.0 * kPI)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            384
        );
        expect_eq!(
            Ptr::to(&mut -6.420676210313675e-11),
            Ptr::to(&mut tan(1048576.0 / 2.0 * PI)),
            f64,
            f64,
            c"-6.420676210313675e-11",
            c"tan(1048576.0 / 2.0 * kPI)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            385
        );
        expect_eq!(
            Ptr::to(&mut 2.910566692924059e11),
            Ptr::to(&mut tan(1048575.0 / 2.0 * PI)),
            f64,
            f64,
            c"2.910566692924059e11",
            c"tan(1048575.0 / 2.0 * kPI)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            386
        );
        // Test Hayne-Panek reduction.
        expect_eq!(
            Ptr::to(&mut -0.40806638884180424e0),
            Ptr::to(&mut tan(TWO120)),
            f64,
            f64,
            c"-0.40806638884180424e0",
            c"tan(kTwo120)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            389
        );
        expect_eq_2!(
            Ptr::to(&mut 0.40806638884180424e0),
            Ptr::to(&mut tan(-TWO120)),
            f64,
            f64,
            c"0.40806638884180424e0",
            c"tan(-kTwo120)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            390
        );
    }
}

pub static IEEE754_TAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ieee754_tan_test_test_info() {
    *IEEE754_TAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Ieee754".p(), rt::zeroed!(allocator<i8>))).0),
            c"Tan".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/ieee754-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    356,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                356,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                356,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIeee754TanTest>(
                    TestFactoryImpl::<Ieee754TanTest>::new_ieee754_tan_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl Ieee754TanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(IEEE754_TAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: Ieee754TanTestVtable {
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
pub struct Ieee754TanhTest {
    pub base: Test,
}

rt::derives!(Ieee754TanhTest, base: Test);

impl Ieee754TanhTest {
    pub unsafe fn test_body(&self) {
        // Test values mentioned in the ECMAScript spec.
        expect_that!(
            Ptr::to(&mut tanh(Q_NAN)),
            is_nan(),
            f64,
            c"tanh(kQNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            395
        );
        expect_that!(
            Ptr::to(&mut tanh(S_NAN)),
            is_nan(),
            f64,
            c"tanh(kSNaN)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            396
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher::<i32>(1).call_3::<f64, true>(c"tanh(kInfinity)".p(), Ptr::to(&mut tanh(INFINITY))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/ieee754-unittest.cc".p(),
                        397,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher::<i32>(-1).call_3::<f64, true>(c"tanh(-kInfinity)".p(), Ptr::to(&mut tanh(-INFINITY))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/ieee754-unittest.cc".p(),
                        398,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 0.0),
            Ptr::to(&mut tanh(0.0)),
            f64,
            f64,
            c"0.0",
            c"tanh(0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            399
        );
        expect_eq_2!(
            Ptr::to(&mut -0.0),
            Ptr::to(&mut tanh(-0.0)),
            f64,
            f64,
            c"-0.0",
            c"tanh(-0.0)",
            c"../../test/unittests/base/ieee754-unittest.cc",
            400
        );
    }
}

pub static IEEE754_TANH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ieee754_tanh_test_test_info() {
    *IEEE754_TANH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Ieee754".p(), rt::zeroed!(allocator<i8>))).0),
            c"Tanh".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/ieee754-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    393,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                393,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/ieee754-unittest.cc".p(),
                393,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIeee754TanhTest>(
                    TestFactoryImpl::<Ieee754TanhTest>::new_ieee754_tanh_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl Ieee754TanhTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(IEEE754_TANH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: Ieee754TanhTestVtable {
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
