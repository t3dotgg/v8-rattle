// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/numbers/bigint-unittest.cc

use std::ptr;
use crate::imports::nan;
use crate::lib::memory::{UniquePtrBigIntWithIsolateCompareToDoubleTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::base::logging::check_eq;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::numbers::conversions::bigint_literal_isolate;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::objects::ComparisonResult;
use crate::src::objects::smi::Smi;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::InternalTestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn compare(x: DirectHandle<BigInt>, value: f64, expected: ComparisonResult) {
    check_eq!(expected, BigInt::compare_to_double(x, value), c"expected == BigInt::CompareToDouble(x, value)");
}

pub unsafe fn new_from_int(isolate: Ptr<Isolate>, value: i32) -> DirectHandle<BigInt> {
    let smi_value = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(value), isolate);
    DirectHandle::from_handle(
        BigInt::from_number(isolate, DirectHandle::from_direct_handle_smi(smi_value)).to_handle_checked(),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntWithIsolateCompareToDoubleTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(BigIntWithIsolateCompareToDoubleTest, base: InternalTestWithIsolate);

impl BigIntWithIsolateCompareToDoubleTest {
    pub unsafe fn test_body(&self) {
        let zero = new_from_int(self.isolate(), 0);
        let one = new_from_int(self.isolate(), 1);
        let minus_one = new_from_int(self.isolate(), -1);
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
        let four = new_from_int(self.isolate(), 4);
        let minus_five = new_from_int(self.isolate(), -5);
        compare(four, 3.9, ComparisonResult::GreaterThan);
        compare(four, 1.5, ComparisonResult::GreaterThan);
        compare(four, 8.0, ComparisonResult::LessThan);
        compare(four, 16.0, ComparisonResult::LessThan);
        compare(minus_five, -4.9, ComparisonResult::LessThan);
        compare(minus_five, -4.0, ComparisonResult::LessThan);
        compare(minus_five, -25.0, ComparisonResult::GreaterThan);
        // Same bit length, difference in first digit.
        let big_double: f64 = 4428155326412785451008.0;
        let mut big = <DirectHandle<BigInt>>::from_handle(
            bigint_literal_isolate(self.isolate(), c"0xF10D00000000000000".p()).to_handle_checked(),
        );
        compare(big, big_double, ComparisonResult::GreaterThan);
        big = <DirectHandle<BigInt>>::from_handle(
            bigint_literal_isolate(self.isolate(), c"0xE00D00000000000000".p()).to_handle_checked(),
        );
        compare(big, big_double, ComparisonResult::LessThan);
        let other_double: f64 = -13758438578910658560.0;
        let mut other = <DirectHandle<BigInt>>::from_handle(
            bigint_literal_isolate(self.isolate(), c"-0xBEEFC1FE00000000".p()).to_handle_checked(),
        );
        compare(other, other_double, ComparisonResult::GreaterThan);
        other = <DirectHandle<BigInt>>::from_handle(
            bigint_literal_isolate(self.isolate(), c"-0xBEEFCBFE00000000".p()).to_handle_checked(),
        );
        compare(other, other_double, ComparisonResult::LessThan);
        // Same bit length, difference in non-first digit.
        big = <DirectHandle<BigInt>>::from_handle(
            bigint_literal_isolate(self.isolate(), c"0xF00D00000000000001".p()).to_handle_checked(),
        );
        compare(big, big_double, ComparisonResult::GreaterThan);
        big = <DirectHandle<BigInt>>::from_handle(
            bigint_literal_isolate(self.isolate(), c"0xF00A00000000000000".p()).to_handle_checked(),
        );
        compare(big, big_double, ComparisonResult::LessThan);
        other = <DirectHandle<BigInt>>::from_handle(
            bigint_literal_isolate(self.isolate(), c"-0xBEEFCAFE00000001".p()).to_handle_checked(),
        );
        compare(other, other_double, ComparisonResult::LessThan);
        // Same bit length, difference in fractional part.
        compare(one, 1.5, ComparisonResult::LessThan);
        compare(minus_one, -1.25, ComparisonResult::GreaterThan);
        big = new_from_int(self.isolate(), 0xF00D00);
        compare(big, 15731968.125, ComparisonResult::LessThan);
        compare(big, 15731967.875, ComparisonResult::GreaterThan);
        big = <DirectHandle<BigInt>>::from_handle(
            bigint_literal_isolate(self.isolate(), c"0x123456789AB".p()).to_handle_checked(),
        );
        compare(big, 1250999896491.125, ComparisonResult::LessThan);
        // Equality!
        compare(one, 1.0, ComparisonResult::Equal);
        compare(minus_one, -1.0, ComparisonResult::Equal);
        big = <DirectHandle<BigInt>>::from_handle(
            bigint_literal_isolate(self.isolate(), c"0xF00D00000000000000".p()).to_handle_checked(),
        );
        compare(big, big_double, ComparisonResult::Equal);
        compare(
            DirectHandle::from_handle(
                bigint_literal_isolate(self.isolate(), c"0x10000000000000".p()).to_handle_checked(),
            ),
            4503599627370496.0,
            ComparisonResult::Equal,
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BigIntWithIsolate".p(), rt::zeroed!(allocator<i8>))).0), c"CompareToDouble".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/numbers/bigint-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 30)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/numbers/bigint-unittest.cc".p(), 30), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/numbers/bigint-unittest.cc".p(), 30), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBigIntWithIsolateCompareToDoubleTest>(TestFactoryImpl::<BigIntWithIsolateCompareToDoubleTest>::new_bigint_with_isolate_compare_to_double_test())).0).release().cast())
    };
}

impl BigIntWithIsolateCompareToDoubleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BIGINT_WITH_ISOLATE_COMPARE_TO_DOUBLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: BigIntWithIsolateCompareToDoubleTestVtable {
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
