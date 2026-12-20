// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/numbers/bigint-unittest.cc

use crate::imports::nan;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_1e79_81e79, make_unique_T_712};
use crate::lib::string::string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_100d3};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::numbers::conversions::BigIntLiteral_Isolate;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::objects::{ComparisonResult, Object, comparison_result};
use crate::src::objects::smi::Smi;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::internal_GetTypeId_TestWithIsolate_417_06a64;
use crate::test_::unittests::test_utils::{
    WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolate, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn Compare(x: DirectHandle<BigInt>, value: f64, expected: ComparisonResult) {
    let _cmp = base_CmpEQImpl_T_T_424_100d3(expected, BigInt::CompareToDouble(x, value));
    rt::check!(_cmp, V8_Fatal, c"expected == BigInt::CompareToDouble(x, value)");
}

pub unsafe fn NewFromInt(isolate: *mut Isolate, value: i32) -> DirectHandle<BigInt> {
    let smi_value = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(value), isolate);
    DirectHandle::<BigInt>::internal_new_T_674_f08ef(
        BigInt::FromNumber(isolate, DirectHandle::<Object>::new_T_669::<Smi>(smi_value)).ToHandleChecked(),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntWithIsolate_CompareToDouble_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BigIntWithIsolate_CompareToDouble_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let zero = NewFromInt(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            0,
        );
        let one = NewFromInt(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            1,
        );
        let minus_one = NewFromInt(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            -1,
        );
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
        let four = NewFromInt(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            4,
        );
        let minus_five = NewFromInt(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            -5,
        );
        Compare(four, 3.9, comparison_result::kGreaterThan);
        Compare(four, 1.5, comparison_result::kGreaterThan);
        Compare(four, 8.0, comparison_result::kLessThan);
        Compare(four, 16.0, comparison_result::kLessThan);
        Compare(minus_five, -4.9, comparison_result::kLessThan);
        Compare(minus_five, -4.0, comparison_result::kLessThan);
        Compare(minus_five, -25.0, comparison_result::kGreaterThan);
        // Same bit length, difference in first digit.
        let big_double: f64 = 4428155326412785451008.0;
        let mut big = DirectHandle::<BigInt>::internal_new_T_674_f08ef(
            BigIntLiteral_Isolate(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                c"0xF10D00000000000000".as_ptr(),
            )
            .ToHandleChecked(),
        );
        Compare(big, big_double, comparison_result::kGreaterThan);
        big = DirectHandle::<BigInt>::internal_new_T_674_f08ef(
            BigIntLiteral_Isolate(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                c"0xE00D00000000000000".as_ptr(),
            )
            .ToHandleChecked(),
        );
        Compare(big, big_double, comparison_result::kLessThan);
        let other_double: f64 = -13758438578910658560.0;
        let mut other = DirectHandle::<BigInt>::internal_new_T_674_f08ef(
            BigIntLiteral_Isolate(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                c"-0xBEEFC1FE00000000".as_ptr(),
            )
            .ToHandleChecked(),
        );
        Compare(other, other_double, comparison_result::kGreaterThan);
        other = DirectHandle::<BigInt>::internal_new_T_674_f08ef(
            BigIntLiteral_Isolate(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                c"-0xBEEFCBFE00000000".as_ptr(),
            )
            .ToHandleChecked(),
        );
        Compare(other, other_double, comparison_result::kLessThan);
        // Same bit length, difference in non-first digit.
        big = DirectHandle::<BigInt>::internal_new_T_674_f08ef(
            BigIntLiteral_Isolate(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                c"0xF00D00000000000001".as_ptr(),
            )
            .ToHandleChecked(),
        );
        Compare(big, big_double, comparison_result::kGreaterThan);
        big = DirectHandle::<BigInt>::internal_new_T_674_f08ef(
            BigIntLiteral_Isolate(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                c"0xF00A00000000000000".as_ptr(),
            )
            .ToHandleChecked(),
        );
        Compare(big, big_double, comparison_result::kLessThan);
        other = DirectHandle::<BigInt>::internal_new_T_674_f08ef(
            BigIntLiteral_Isolate(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                c"-0xBEEFCAFE00000001".as_ptr(),
            )
            .ToHandleChecked(),
        );
        Compare(other, other_double, comparison_result::kLessThan);
        // Same bit length, difference in fractional part.
        Compare(one, 1.5, comparison_result::kLessThan);
        Compare(minus_one, -1.25, comparison_result::kGreaterThan);
        big = NewFromInt(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            0xF00D00,
        );
        Compare(big, 15731968.125, comparison_result::kLessThan);
        Compare(big, 15731967.875, comparison_result::kGreaterThan);
        big = DirectHandle::<BigInt>::internal_new_T_674_f08ef(
            BigIntLiteral_Isolate(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                c"0x123456789AB".as_ptr(),
            )
            .ToHandleChecked(),
        );
        Compare(big, 1250999896491.125, comparison_result::kLessThan);
        // Equality!
        Compare(one, 1.0, comparison_result::kEqual);
        Compare(minus_one, -1.0, comparison_result::kEqual);
        big = DirectHandle::<BigInt>::internal_new_T_674_f08ef(
            BigIntLiteral_Isolate(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                c"0xF00D00000000000000".as_ptr(),
            )
            .ToHandleChecked(),
        );
        Compare(big, big_double, comparison_result::kEqual);
        Compare(
            DirectHandle::<BigInt>::internal_new_T_674_f08ef(
                BigIntLiteral_Isolate(
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                    c"0x10000000000000".as_ptr(),
                )
                .ToHandleChecked(),
            ),
            4503599627370496.0,
            comparison_result::kEqual,
        );
    }
}

pub static BigIntWithIsolate_CompareToDouble_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BigIntWithIsolate_CompareToDouble_Test_test_info_() {
    *BigIntWithIsolate_CompareToDouble_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_1e79_81e79);
            string::ctor_0(t_1.p(), c"BigIntWithIsolate".as_ptr(), rt::zeroed!(allocator<i8>));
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
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        30,
                    );
                    t_2.live()
                },
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/numbers/bigint-unittest.cc".as_ptr(),
                    30,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/numbers/bigint-unittest.cc".as_ptr(),
                    30,
                ),
                __Cr_unique_ptr_1e79_81e79::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<BigIntWithIsolate_CompareToDouble_Test>>(
                        TestFactoryImpl::<BigIntWithIsolate_CompareToDouble_Test>::internal_new_b1151(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl BigIntWithIsolate_CompareToDouble_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
