// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/numbers/bigint-unittest.cc

use crate::imports::nan;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_BigInt, DirectHandle_Object, DirectHandle_Smi};
use crate::src::numbers::conversions::BigIntLiteral_Isolate;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::objects::{ComparisonResult, comparison_result};
use crate::src::objects::smi::Smi;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{__Cr_unique_ptr_1e79_81e79, make_unique_52d2};
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_ComparisonResult_b4ed;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    internal_GetTypeId_TestWithIsolate_417_06a64, internal_SuiteApiResolver_TestWithIsolate_ac8b2,
};
use crate::test_::unittests::test_utils::internal_TestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn Compare(x: DirectHandle_BigInt, value: f64, expected: ComparisonResult) {
    let _cmp = CmpEQImpl_ComparisonResult_b4ed(expected, BigInt::CompareToDouble(x, value));
    rt::check!(_cmp, V8_Fatal, c"expected == BigInt::CompareToDouble(x, value)");
}

pub unsafe fn NewFromInt(isolate: *mut Isolate, value: i32) -> DirectHandle_BigInt {
    let smi_value = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(value), isolate);
    DirectHandle_BigInt::new_BigInt(
        BigInt::FromNumber(isolate, DirectHandle_Object::new_Smi_DirectHandle_Smi(smi_value)).ToHandleChecked(),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntWithIsolate_CompareToDouble_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntWithIsolate_CompareToDouble_Test_vtable {
    pub destroy: unsafe fn(*mut BigIntWithIsolate_CompareToDouble_Test),
    pub delete: unsafe fn(*mut BigIntWithIsolate_CompareToDouble_Test),
    pub SetUp: unsafe fn(*mut BigIntWithIsolate_CompareToDouble_Test),
    pub TearDown: unsafe fn(*mut BigIntWithIsolate_CompareToDouble_Test),
    pub TestBody: unsafe fn(*mut BigIntWithIsolate_CompareToDouble_Test),
    pub Setup: unsafe fn(*mut BigIntWithIsolate_CompareToDouble_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BigIntWithIsolate_CompareToDouble_Test_VTABLE: rt::Const<(
    rt::VTable<BigIntWithIsolate_CompareToDouble_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BigIntWithIsolate_CompareToDouble_Test_vtable {
        destroy: BigIntWithIsolate_CompareToDouble_Test::dtor,
        delete: |p0| unsafe {
            BigIntWithIsolate_CompareToDouble_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BigIntWithIsolate_CompareToDouble_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BigIntWithIsolate_CompareToDouble_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BigIntWithIsolate_CompareToDouble_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let zero = NewFromInt(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate), 0);
        let one = NewFromInt(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate), 1);
        let minus_one = NewFromInt(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate), -1);
        // Non-finite doubles.
        Compare(zero, nan(rt::EMPTY.as_ptr()), comparison_result::kUndefined);
        Compare(one, f32::INFINITY as f64, comparison_result::kLessThan);
        Compare(one, -f32::INFINITY as f64, comparison_result::kGreaterThan);
        // Unequal sign.
        Compare(one, -1.0, comparison_result::kGreaterThan);
        Compare(minus_one, 1.0, comparison_result::kLessThan);
        // Cases involving zero.
        Compare(zero, 0.0, comparison_result::kEqual);
        Compare(zero, 0.0, comparison_result::kEqual);
        Compare(one, 0.0, comparison_result::kGreaterThan);
        Compare(minus_one, 0.0, comparison_result::kLessThan);
        Compare(zero, 1.0, comparison_result::kLessThan);
        Compare(zero, -1.0, comparison_result::kGreaterThan);
        // Small doubles.
        Compare(zero, 0.25, comparison_result::kLessThan);
        Compare(one, 0.5, comparison_result::kGreaterThan);
        Compare(one, -0.5, comparison_result::kGreaterThan);
        Compare(zero, -0.25, comparison_result::kGreaterThan);
        Compare(minus_one, -0.5, comparison_result::kLessThan);
        // Different bit lengths.
        let four = NewFromInt(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate), 4);
        let minus_five = NewFromInt(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate), -5);
        Compare(four, 3.9, comparison_result::kGreaterThan);
        Compare(four, 1.5, comparison_result::kGreaterThan);
        Compare(four, 8.0, comparison_result::kLessThan);
        Compare(four, 16.0, comparison_result::kLessThan);
        Compare(minus_five, -4.9, comparison_result::kLessThan);
        Compare(minus_five, -4.0, comparison_result::kLessThan);
        Compare(minus_five, -25.0, comparison_result::kGreaterThan);
        // Same bit length, difference in first digit.
        let big_double: f64 = 4428155326412785451008.0;
        let mut big = DirectHandle_BigInt::new_BigInt(
            BigIntLiteral_Isolate(
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                c"0xF10D00000000000000".as_ptr(),
            )
            .ToHandleChecked(),
        );
        Compare(big, big_double, comparison_result::kGreaterThan);
        big = DirectHandle_BigInt::new_BigInt(
            BigIntLiteral_Isolate(
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                c"0xE00D00000000000000".as_ptr(),
            )
            .ToHandleChecked(),
        );
        Compare(big, big_double, comparison_result::kLessThan);
        let other_double: f64 = -13758438578910658560.0;
        let mut other = DirectHandle_BigInt::new_BigInt(
            BigIntLiteral_Isolate(
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                c"-0xBEEFC1FE00000000".as_ptr(),
            )
            .ToHandleChecked(),
        );
        Compare(other, other_double, comparison_result::kGreaterThan);
        other = DirectHandle_BigInt::new_BigInt(
            BigIntLiteral_Isolate(
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                c"-0xBEEFCBFE00000000".as_ptr(),
            )
            .ToHandleChecked(),
        );
        Compare(other, other_double, comparison_result::kLessThan);
        // Same bit length, difference in non-first digit.
        big = DirectHandle_BigInt::new_BigInt(
            BigIntLiteral_Isolate(
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                c"0xF00D00000000000001".as_ptr(),
            )
            .ToHandleChecked(),
        );
        Compare(big, big_double, comparison_result::kGreaterThan);
        big = DirectHandle_BigInt::new_BigInt(
            BigIntLiteral_Isolate(
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                c"0xF00A00000000000000".as_ptr(),
            )
            .ToHandleChecked(),
        );
        Compare(big, big_double, comparison_result::kLessThan);
        other = DirectHandle_BigInt::new_BigInt(
            BigIntLiteral_Isolate(
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                c"-0xBEEFCAFE00000001".as_ptr(),
            )
            .ToHandleChecked(),
        );
        Compare(other, other_double, comparison_result::kLessThan);
        // Same bit length, difference in fractional part.
        Compare(one, 1.5, comparison_result::kLessThan);
        Compare(minus_one, -1.25, comparison_result::kGreaterThan);
        big = NewFromInt(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate), 0xF00D00);
        Compare(big, 15731968.125, comparison_result::kLessThan);
        Compare(big, 15731967.875, comparison_result::kGreaterThan);
        big = DirectHandle_BigInt::new_BigInt(
            BigIntLiteral_Isolate(
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                c"0x123456789AB".as_ptr(),
            )
            .ToHandleChecked(),
        );
        Compare(big, 1250999896491.125, comparison_result::kLessThan);
        // Equality!
        Compare(one, 1.0, comparison_result::kEqual);
        Compare(minus_one, -1.0, comparison_result::kEqual);
        big = DirectHandle_BigInt::new_BigInt(
            BigIntLiteral_Isolate(
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                c"0xF00D00000000000000".as_ptr(),
            )
            .ToHandleChecked(),
        );
        Compare(big, big_double, comparison_result::kEqual);
        let two_52 = DirectHandle_BigInt::new_BigInt(
            BigIntLiteral_Isolate(
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                c"0x10000000000000".as_ptr(),
            )
            .ToHandleChecked(),
        );
        Compare(two_52, 4503599627370496.0, comparison_result::kEqual);
    }
}

pub static BigIntWithIsolate_CompareToDouble_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BigIntWithIsolate_CompareToDouble_Test_test_info_() {
    *BigIntWithIsolate_CompareToDouble_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1e79_81e79);
        string::ctor_0(t_1.p(), c"BigIntWithIsolate".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompareToDouble".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/numbers/bigint-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    30,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/numbers/bigint-unittest.cc".as_ptr(),
                30,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/numbers/bigint-unittest.cc".as_ptr(),
                30,
            ),
            __Cr_unique_ptr_1e79_81e79::release({
                *t_4.p() = make_unique_52d2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BigIntWithIsolate_CompareToDouble_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}
