// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/numbers/bigint-unittest.cc

use crate::imports::nan;
use crate::lib::memory::{UniquePtrBigIntWithIsolateCompareToDoubleTest, allocator, make_unique};
use crate::lib::string::basic_string;
use crate::src::base::logging::v8_fatal;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::numbers::conversions::bigint_literal;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::objects::{ComparisonResult, Object};
use crate::src::objects::smi::Smi;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_comparison_result;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithIsolate, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn compare(x: DirectHandle<BigInt>, value: f64, expected: ComparisonResult) {
    let _cmp = cmp_eq_impl_comparison_result(expected, BigInt::compare_to_double(x, value));
    rt::check!(_cmp, v8_fatal, c"expected == BigInt::CompareToDouble(x, value)");
}

pub unsafe fn new_from_int(isolate: *mut Isolate, value: i32) -> DirectHandle<BigInt> {
    let smi_value = DirectHandle::<Smi>::with_object_smi(Smi::from_int(value), isolate);
    DirectHandle::from_handle(
        BigInt::from_number(isolate, DirectHandle::<Object>::from_direct_handle_smi(smi_value)).to_handle_checked(),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntWithIsolateCompareToDoubleTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl BigIntWithIsolateCompareToDoubleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let zero = new_from_int(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            0,
        );
        let one = new_from_int(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            1,
        );
        let minus_one = new_from_int(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            -1,
        );
        // Non-finite doubles.
        compare(zero, nan(rt::EMPTY.as_ptr()), ComparisonResult::Undefined);
        compare(one, f32::INFINITY as f64, ComparisonResult::LessThan);
        compare(one, -f32::INFINITY as f64, ComparisonResult::GreaterThan);
        // Unequal sign.
        compare(one, -1.0, ComparisonResult::GreaterThan);
        compare(minus_one, 1.0, ComparisonResult::LessThan);
        // Cases involving zero.
        compare(zero, 0.0, ComparisonResult::Equal);
        compare(zero, 0.0, ComparisonResult::Equal);
        compare(one, 0.0, ComparisonResult::GreaterThan);
        compare(minus_one, 0.0, ComparisonResult::LessThan);
        compare(zero, 1.0, ComparisonResult::LessThan);
        compare(zero, -1.0, ComparisonResult::GreaterThan);
        // Small doubles.
        compare(zero, 0.25, ComparisonResult::LessThan);
        compare(one, 0.5, ComparisonResult::GreaterThan);
        compare(one, -0.5, ComparisonResult::GreaterThan);
        compare(zero, -0.25, ComparisonResult::GreaterThan);
        compare(minus_one, -0.5, ComparisonResult::LessThan);
        // Different bit lengths.
        let four = new_from_int(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            4,
        );
        let minus_five = new_from_int(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            -5,
        );
        compare(four, 3.9, ComparisonResult::GreaterThan);
        compare(four, 1.5, ComparisonResult::GreaterThan);
        compare(four, 8.0, ComparisonResult::LessThan);
        compare(four, 16.0, ComparisonResult::LessThan);
        compare(minus_five, -4.9, ComparisonResult::LessThan);
        compare(minus_five, -4.0, ComparisonResult::LessThan);
        compare(minus_five, -25.0, ComparisonResult::GreaterThan);
        // Same bit length, difference in first digit.
        let big_double: f64 = 4428155326412785451008.0;
        let mut big = DirectHandle::<BigInt>::from_handle(
            bigint_literal::<Isolate, Factory>(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                c"0xF10D00000000000000".as_ptr(),
            )
            .to_handle_checked(),
        );
        compare(big, big_double, ComparisonResult::GreaterThan);
        big = DirectHandle::<BigInt>::from_handle(
            bigint_literal::<Isolate, Factory>(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                c"0xE00D00000000000000".as_ptr(),
            )
            .to_handle_checked(),
        );
        compare(big, big_double, ComparisonResult::LessThan);
        let other_double: f64 = -13758438578910658560.0;
        let mut other = DirectHandle::<BigInt>::from_handle(
            bigint_literal::<Isolate, Factory>(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                c"-0xBEEFC1FE00000000".as_ptr(),
            )
            .to_handle_checked(),
        );
        compare(other, other_double, ComparisonResult::GreaterThan);
        other = DirectHandle::<BigInt>::from_handle(
            bigint_literal::<Isolate, Factory>(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                c"-0xBEEFCBFE00000000".as_ptr(),
            )
            .to_handle_checked(),
        );
        compare(other, other_double, ComparisonResult::LessThan);
        // Same bit length, difference in non-first digit.
        big = DirectHandle::<BigInt>::from_handle(
            bigint_literal::<Isolate, Factory>(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                c"0xF00D00000000000001".as_ptr(),
            )
            .to_handle_checked(),
        );
        compare(big, big_double, ComparisonResult::GreaterThan);
        big = DirectHandle::<BigInt>::from_handle(
            bigint_literal::<Isolate, Factory>(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                c"0xF00A00000000000000".as_ptr(),
            )
            .to_handle_checked(),
        );
        compare(big, big_double, ComparisonResult::LessThan);
        other = DirectHandle::<BigInt>::from_handle(
            bigint_literal::<Isolate, Factory>(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                c"-0xBEEFCAFE00000001".as_ptr(),
            )
            .to_handle_checked(),
        );
        compare(other, other_double, ComparisonResult::LessThan);
        // Same bit length, difference in fractional part.
        compare(one, 1.5, ComparisonResult::LessThan);
        compare(minus_one, -1.25, ComparisonResult::GreaterThan);
        big = new_from_int(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            0xF00D00,
        );
        compare(big, 15731968.125, ComparisonResult::LessThan);
        compare(big, 15731967.875, ComparisonResult::GreaterThan);
        big = DirectHandle::<BigInt>::from_handle(
            bigint_literal::<Isolate, Factory>(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                c"0x123456789AB".as_ptr(),
            )
            .to_handle_checked(),
        );
        compare(big, 1250999896491.125, ComparisonResult::LessThan);
        // Equality!
        compare(one, 1.0, ComparisonResult::Equal);
        compare(minus_one, -1.0, ComparisonResult::Equal);
        big = DirectHandle::<BigInt>::from_handle(
            bigint_literal::<Isolate, Factory>(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                c"0xF00D00000000000000".as_ptr(),
            )
            .to_handle_checked(),
        );
        compare(big, big_double, ComparisonResult::Equal);
        compare(
            DirectHandle::<BigInt>::from_handle(
                bigint_literal::<Isolate, Factory>(
                    WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::isolate(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                    c"0x10000000000000".as_ptr(),
                )
                .to_handle_checked(),
            ),
            4503599627370496.0,
            ComparisonResult::Equal,
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBigIntWithIsolateCompareToDoubleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BigIntWithIsolate".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompareToDouble".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/numbers/bigint-unittest.cc".as_ptr(),
                30,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/numbers/bigint-unittest.cc".as_ptr(),
                30,
            ),
            UniquePtrBigIntWithIsolateCompareToDoubleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BigIntWithIsolateCompareToDoubleTest>>(TestFactoryImplVtable::<BigIntWithIsolateCompareToDoubleTest>::new_bigint_with_isolate_compare_to_double_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BigIntWithIsolateCompareToDoubleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const BIGINT_WITH_ISOLATE_COMPARE_TO_DOUBLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntWithIsolateCompareToDoubleTestVtable {
    pub destroy: unsafe fn(*mut BigIntWithIsolateCompareToDoubleTest),
    pub delete: unsafe fn(*mut BigIntWithIsolateCompareToDoubleTest),
    pub set_up: unsafe fn(*mut BigIntWithIsolateCompareToDoubleTest),
    pub tear_down: unsafe fn(*mut BigIntWithIsolateCompareToDoubleTest),
    pub test_body: unsafe fn(*mut BigIntWithIsolateCompareToDoubleTest),
    pub setup: unsafe fn(*mut BigIntWithIsolateCompareToDoubleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIGINT_WITH_ISOLATE_COMPARE_TO_DOUBLE_TEST_VTABLE: rt::Const<(
    rt::VTable<BigIntWithIsolateCompareToDoubleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BigIntWithIsolateCompareToDoubleTestVtable {
        destroy: BigIntWithIsolateCompareToDoubleTest::destroy,
        delete: |p0| unsafe {
            BigIntWithIsolateCompareToDoubleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BigIntWithIsolateCompareToDoubleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
