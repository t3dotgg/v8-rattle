// Copyright 2010 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From test/unittests/base/fixed-dtoa-unittest.cc

use crate::imports::strcmp;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_b187, unique_ptr_c2e6};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::numbers::fixed_dtoa::FastFixedDtoa;
use crate::src::base::vector::base_Vector_02473;
use crate::src::copies::base::logging::CmpGEImpl_i32_i32;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_Test;
use crate::test_::unittests::gay_fixed::PrecomputedFixedRepresentations;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub const kBufferSize: i32 = 500;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedDtoaTest_FastFixedVariousDoubles_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedDtoaTest_FastFixedVariousDoubles_Test_vtable {
    pub destroy: unsafe fn(*mut FixedDtoaTest_FastFixedVariousDoubles_Test),
    pub delete: unsafe fn(*mut FixedDtoaTest_FastFixedVariousDoubles_Test),
    pub SetUp: unsafe fn(*mut FixedDtoaTest_FastFixedVariousDoubles_Test),
    pub TearDown: unsafe fn(*mut FixedDtoaTest_FastFixedVariousDoubles_Test),
    pub TestBody: unsafe fn(*mut FixedDtoaTest_FastFixedVariousDoubles_Test),
    pub Setup: unsafe fn(*mut FixedDtoaTest_FastFixedVariousDoubles_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FixedDtoaTest_FastFixedVariousDoubles_Test_VTABLE: rt::Const<(
    rt::VTable<FixedDtoaTest_FastFixedVariousDoubles_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixedDtoaTest_FastFixedVariousDoubles_Test_vtable {
        destroy: FixedDtoaTest_FastFixedVariousDoubles_Test::dtor,
        delete: |p0| unsafe {
            FixedDtoaTest_FastFixedVariousDoubles_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FixedDtoaTest_FastFixedVariousDoubles_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FixedDtoaTest_FastFixedVariousDoubles_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FixedDtoaTest_FastFixedVariousDoubles_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer_container, [i8; kBufferSize as usize]);
        let buffer = base_Vector_02473::<i8>::new_T_usize(buffer_container as *mut i8, kBufferSize as usize);
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        rt::check!(
            FastFixedDtoa(
                1.0,
                1,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(1.0, 1, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                1.0,
                15,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(1.0, 15, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                1.0,
                0,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(1.0, 0, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                4294967295.0,
                5,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0xFFFFFFFF, 5, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"4294967295".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"4294967295\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(10, point);
        rt::check!(_cmp, V8_Fatal, c"10 == point");
        rt::check!(
            FastFixedDtoa(
                4294967296.0,
                5,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(4294967296.0, 5, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"4294967296".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"4294967296\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(10, point);
        rt::check!(_cmp, V8_Fatal, c"10 == point");
        rt::check!(
            FastFixedDtoa(
                1e21,
                5,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(1e21, 5, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        // CHECK_EQ(22, point);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(22, point);
        rt::check!(_cmp, V8_Fatal, c"22 == point");
        rt::check!(
            FastFixedDtoa(
                999999999999999868928.00,
                2,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(999999999999999868928.00, 2, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"999999999999999868928".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"999999999999999868928\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(21, point);
        rt::check!(_cmp, V8_Fatal, c"21 == point");
        rt::check!(
            FastFixedDtoa(
                6.9999999999999989514240000e+21,
                5,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(6.9999999999999989514240000e+21, 5, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"6999999999999998951424".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"6999999999999998951424\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(22, point);
        rt::check!(_cmp, V8_Fatal, c"22 == point");
        rt::check!(
            FastFixedDtoa(
                1.5,
                5,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(1.5, 5, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"15".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"15\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                1.55,
                5,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(1.55, 5, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"155".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"155\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                1.55,
                1,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(1.55, 1, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"16".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"16\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                1.00000001,
                15,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(1.00000001, 15, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"100000001".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"100000001\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                0.1,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.1, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, point);
        rt::check!(_cmp, V8_Fatal, c"0 == point");
        rt::check!(
            FastFixedDtoa(
                0.01,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.01, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-1, point);
        rt::check!(_cmp, V8_Fatal, c"-1 == point");
        rt::check!(
            FastFixedDtoa(
                0.001,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.001, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-2, point);
        rt::check!(_cmp, V8_Fatal, c"-2 == point");
        rt::check!(
            FastFixedDtoa(
                0.0001,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.0001, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-3, point);
        rt::check!(_cmp, V8_Fatal, c"-3 == point");
        rt::check!(
            FastFixedDtoa(
                0.00001,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.00001, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-4, point);
        rt::check!(_cmp, V8_Fatal, c"-4 == point");
        rt::check!(
            FastFixedDtoa(
                0.000001,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.000001, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-5, point);
        rt::check!(_cmp, V8_Fatal, c"-5 == point");
        rt::check!(
            FastFixedDtoa(
                0.0000001,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.0000001, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-6, point);
        rt::check!(_cmp, V8_Fatal, c"-6 == point");
        rt::check!(
            FastFixedDtoa(
                0.00000001,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.00000001, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-7, point);
        rt::check!(_cmp, V8_Fatal, c"-7 == point");
        rt::check!(
            FastFixedDtoa(
                0.000000001,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.000000001, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-8, point);
        rt::check!(_cmp, V8_Fatal, c"-8 == point");
        rt::check!(
            FastFixedDtoa(
                0.0000000001,
                15,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.0000000001, 15, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-9, point);
        rt::check!(_cmp, V8_Fatal, c"-9 == point");
        rt::check!(
            FastFixedDtoa(
                0.00000000001,
                15,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.00000000001, 15, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-10, point);
        rt::check!(_cmp, V8_Fatal, c"-10 == point");
        rt::check!(
            FastFixedDtoa(
                0.000000000001,
                15,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.000000000001, 15, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-11, point);
        rt::check!(_cmp, V8_Fatal, c"-11 == point");
        rt::check!(
            FastFixedDtoa(
                0.0000000000001,
                15,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.0000000000001, 15, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-12, point);
        rt::check!(_cmp, V8_Fatal, c"-12 == point");
        rt::check!(
            FastFixedDtoa(
                0.00000000000001,
                15,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.00000000000001, 15, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-13, point);
        rt::check!(_cmp, V8_Fatal, c"-13 == point");
        rt::check!(
            FastFixedDtoa(
                0.000000000000001,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.000000000000001, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-14, point);
        rt::check!(_cmp, V8_Fatal, c"-14 == point");
        rt::check!(
            FastFixedDtoa(
                0.0000000000000001,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.0000000000000001, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-15, point);
        rt::check!(_cmp, V8_Fatal, c"-15 == point");
        rt::check!(
            FastFixedDtoa(
                0.00000000000000001,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.00000000000000001, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-16, point);
        rt::check!(_cmp, V8_Fatal, c"-16 == point");
        rt::check!(
            FastFixedDtoa(
                0.000000000000000001,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.000000000000000001, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-17, point);
        rt::check!(_cmp, V8_Fatal, c"-17 == point");
        rt::check!(
            FastFixedDtoa(
                0.0000000000000000001,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.0000000000000000001, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-18, point);
        rt::check!(_cmp, V8_Fatal, c"-18 == point");
        rt::check!(
            FastFixedDtoa(
                0.00000000000000000001,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.00000000000000000001, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-19, point);
        rt::check!(_cmp, V8_Fatal, c"-19 == point");
        rt::check!(
            FastFixedDtoa(
                0.10000000004,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.10000000004, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, point);
        rt::check!(_cmp, V8_Fatal, c"0 == point");
        rt::check!(
            FastFixedDtoa(
                0.01000000004,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.01000000004, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-1, point);
        rt::check!(_cmp, V8_Fatal, c"-1 == point");
        rt::check!(
            FastFixedDtoa(
                0.00100000004,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.00100000004, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-2, point);
        rt::check!(_cmp, V8_Fatal, c"-2 == point");
        rt::check!(
            FastFixedDtoa(
                0.00010000004,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.00010000004, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-3, point);
        rt::check!(_cmp, V8_Fatal, c"-3 == point");
        rt::check!(
            FastFixedDtoa(
                0.00001000004,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.00001000004, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-4, point);
        rt::check!(_cmp, V8_Fatal, c"-4 == point");
        rt::check!(
            FastFixedDtoa(
                0.00000100004,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.00000100004, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-5, point);
        rt::check!(_cmp, V8_Fatal, c"-5 == point");
        rt::check!(
            FastFixedDtoa(
                0.00000010004,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.00000010004, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-6, point);
        rt::check!(_cmp, V8_Fatal, c"-6 == point");
        rt::check!(
            FastFixedDtoa(
                0.00000001004,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.00000001004, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-7, point);
        rt::check!(_cmp, V8_Fatal, c"-7 == point");
        rt::check!(
            FastFixedDtoa(
                0.00000000104,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.00000000104, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-8, point);
        rt::check!(_cmp, V8_Fatal, c"-8 == point");
        rt::check!(
            FastFixedDtoa(
                0.0000000001000004,
                15,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.0000000001000004, 15, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-9, point);
        rt::check!(_cmp, V8_Fatal, c"-9 == point");
        rt::check!(
            FastFixedDtoa(
                0.0000000000100004,
                15,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.0000000000100004, 15, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-10, point);
        rt::check!(_cmp, V8_Fatal, c"-10 == point");
        rt::check!(
            FastFixedDtoa(
                0.0000000000010004,
                15,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.0000000000010004, 15, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-11, point);
        rt::check!(_cmp, V8_Fatal, c"-11 == point");
        rt::check!(
            FastFixedDtoa(
                0.0000000000001004,
                15,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.0000000000001004, 15, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-12, point);
        rt::check!(_cmp, V8_Fatal, c"-12 == point");
        rt::check!(
            FastFixedDtoa(
                0.0000000000000104,
                15,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.0000000000000104, 15, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-13, point);
        rt::check!(_cmp, V8_Fatal, c"-13 == point");
        rt::check!(
            FastFixedDtoa(
                0.000000000000001000004,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.000000000000001000004, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-14, point);
        rt::check!(_cmp, V8_Fatal, c"-14 == point");
        rt::check!(
            FastFixedDtoa(
                0.000000000000000100004,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.000000000000000100004, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-15, point);
        rt::check!(_cmp, V8_Fatal, c"-15 == point");
        rt::check!(
            FastFixedDtoa(
                0.000000000000000010004,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.000000000000000010004, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-16, point);
        rt::check!(_cmp, V8_Fatal, c"-16 == point");
        rt::check!(
            FastFixedDtoa(
                0.000000000000000001004,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.000000000000000001004, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-17, point);
        rt::check!(_cmp, V8_Fatal, c"-17 == point");
        rt::check!(
            FastFixedDtoa(
                0.000000000000000000104,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.000000000000000000104, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-18, point);
        rt::check!(_cmp, V8_Fatal, c"-18 == point");
        rt::check!(
            FastFixedDtoa(
                0.000000000000000000014,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.000000000000000000014, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-19, point);
        rt::check!(_cmp, V8_Fatal, c"-19 == point");
        rt::check!(
            FastFixedDtoa(
                0.10000000006,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.10000000006, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1000000001".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1000000001\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, point);
        rt::check!(_cmp, V8_Fatal, c"0 == point");
        rt::check!(
            FastFixedDtoa(
                0.01000000006,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.01000000006, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"100000001".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"100000001\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-1, point);
        rt::check!(_cmp, V8_Fatal, c"-1 == point");
        rt::check!(
            FastFixedDtoa(
                0.00100000006,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.00100000006, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"10000001".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"10000001\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-2, point);
        rt::check!(_cmp, V8_Fatal, c"-2 == point");
        rt::check!(
            FastFixedDtoa(
                0.00010000006,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.00010000006, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1000001".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1000001\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-3, point);
        rt::check!(_cmp, V8_Fatal, c"-3 == point");
        rt::check!(
            FastFixedDtoa(
                0.00001000006,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.00001000006, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"100001".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"100001\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-4, point);
        rt::check!(_cmp, V8_Fatal, c"-4 == point");
        rt::check!(
            FastFixedDtoa(
                0.00000100006,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.00000100006, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"10001".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"10001\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-5, point);
        rt::check!(_cmp, V8_Fatal, c"-5 == point");
        rt::check!(
            FastFixedDtoa(
                0.00000010006,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.00000010006, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1001".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1001\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-6, point);
        rt::check!(_cmp, V8_Fatal, c"-6 == point");
        rt::check!(
            FastFixedDtoa(
                0.00000001006,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.00000001006, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"101".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"101\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-7, point);
        rt::check!(_cmp, V8_Fatal, c"-7 == point");
        rt::check!(
            FastFixedDtoa(
                0.00000000106,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.00000000106, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"11".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"11\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-8, point);
        rt::check!(_cmp, V8_Fatal, c"-8 == point");
        rt::check!(
            FastFixedDtoa(
                0.0000000001000006,
                15,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.0000000001000006, 15, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"100001".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"100001\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-9, point);
        rt::check!(_cmp, V8_Fatal, c"-9 == point");
        rt::check!(
            FastFixedDtoa(
                0.0000000000100006,
                15,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.0000000000100006, 15, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"10001".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"10001\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-10, point);
        rt::check!(_cmp, V8_Fatal, c"-10 == point");
        rt::check!(
            FastFixedDtoa(
                0.0000000000010006,
                15,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.0000000000010006, 15, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1001".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1001\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-11, point);
        rt::check!(_cmp, V8_Fatal, c"-11 == point");
        rt::check!(
            FastFixedDtoa(
                0.0000000000001006,
                15,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.0000000000001006, 15, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"101".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"101\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-12, point);
        rt::check!(_cmp, V8_Fatal, c"-12 == point");
        rt::check!(
            FastFixedDtoa(
                0.0000000000000106,
                15,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.0000000000000106, 15, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"11".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"11\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-13, point);
        rt::check!(_cmp, V8_Fatal, c"-13 == point");
        rt::check!(
            FastFixedDtoa(
                0.000000000000001000006,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.000000000000001000006, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"100001".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"100001\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-14, point);
        rt::check!(_cmp, V8_Fatal, c"-14 == point");
        rt::check!(
            FastFixedDtoa(
                0.000000000000000100006,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.000000000000000100006, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"10001".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"10001\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-15, point);
        rt::check!(_cmp, V8_Fatal, c"-15 == point");
        rt::check!(
            FastFixedDtoa(
                0.000000000000000010006,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.000000000000000010006, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1001".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1001\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-16, point);
        rt::check!(_cmp, V8_Fatal, c"-16 == point");
        rt::check!(
            FastFixedDtoa(
                0.000000000000000001006,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.000000000000000001006, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"101".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"101\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-17, point);
        rt::check!(_cmp, V8_Fatal, c"-17 == point");
        rt::check!(
            FastFixedDtoa(
                0.000000000000000000106,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.000000000000000000106, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"11".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"11\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-18, point);
        rt::check!(_cmp, V8_Fatal, c"-18 == point");
        rt::check!(
            FastFixedDtoa(
                0.000000000000000000016,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.000000000000000000016, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"2".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"2\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-19, point);
        rt::check!(_cmp, V8_Fatal, c"-19 == point");
        rt::check!(
            FastFixedDtoa(
                0.6,
                0,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.6, 0, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                0.96,
                1,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.96, 1, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                0.996,
                2,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.996, 2, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                0.9996,
                3,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.9996, 3, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                0.99996,
                4,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.99996, 4, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                0.999996,
                5,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.999996, 5, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                0.9999996,
                6,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.9999996, 6, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                0.99999996,
                7,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.99999996, 7, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                0.999999996,
                8,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.999999996, 8, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                0.9999999996,
                9,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.9999999996, 9, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                0.99999999996,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.99999999996, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                0.999999999996,
                11,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.999999999996, 11, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                0.9999999999996,
                12,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.9999999999996, 12, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                0.99999999999996,
                13,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.99999999999996, 13, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                0.999999999999996,
                14,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.999999999999996, 14, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                0.9999999999999996,
                15,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.9999999999999996, 15, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                0.00999999999999996,
                16,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.00999999999999996, 16, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-1, point);
        rt::check!(_cmp, V8_Fatal, c"-1 == point");
        rt::check!(
            FastFixedDtoa(
                0.000999999999999996,
                17,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.000999999999999996, 17, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-2, point);
        rt::check!(_cmp, V8_Fatal, c"-2 == point");
        rt::check!(
            FastFixedDtoa(
                0.0000999999999999996,
                18,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.0000999999999999996, 18, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-3, point);
        rt::check!(_cmp, V8_Fatal, c"-3 == point");
        rt::check!(
            FastFixedDtoa(
                0.00000999999999999996,
                19,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.00000999999999999996, 19, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-4, point);
        rt::check!(_cmp, V8_Fatal, c"-4 == point");
        rt::check!(
            FastFixedDtoa(
                0.000000999999999999996,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.000000999999999999996, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-5, point);
        rt::check!(_cmp, V8_Fatal, c"-5 == point");
        rt::check!(
            FastFixedDtoa(
                323423.234234,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(323423.234234, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"323423234234".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"323423234234\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(6, point);
        rt::check!(_cmp, V8_Fatal, c"6 == point");
        rt::check!(
            FastFixedDtoa(
                12345678.901234,
                4,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(12345678.901234, 4, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"123456789012".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"123456789012\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(8, point);
        rt::check!(_cmp, V8_Fatal, c"8 == point");
        rt::check!(
            FastFixedDtoa(
                98765.432109,
                5,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(98765.432109, 5, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"9876543211".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"9876543211\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(5, point);
        rt::check!(_cmp, V8_Fatal, c"5 == point");
        rt::check!(
            FastFixedDtoa(
                42.0,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(42, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"42".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"42\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, point);
        rt::check!(_cmp, V8_Fatal, c"2 == point");
        rt::check!(
            FastFixedDtoa(
                0.5,
                0,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(0.5, 0, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        rt::check!(
            FastFixedDtoa(
                1e-23,
                10,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(1e-23, 10, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(rt::EMPTY.as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-10, point);
        rt::check!(_cmp, V8_Fatal, c"-10 == point");
        rt::check!(
            FastFixedDtoa(
                1e-123,
                2,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(1e-123, 2, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(rt::EMPTY.as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-2, point);
        rt::check!(_cmp, V8_Fatal, c"-2 == point");
        rt::check!(
            FastFixedDtoa(
                1e-123,
                0,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(1e-123, 0, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(rt::EMPTY.as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, point);
        rt::check!(_cmp, V8_Fatal, c"0 == point");
        rt::check!(
            FastFixedDtoa(
                1e-23,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(1e-23, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(rt::EMPTY.as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-20, point);
        rt::check!(_cmp, V8_Fatal, c"-20 == point");
        rt::check!(
            FastFixedDtoa(
                1e-21,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(1e-21, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(rt::EMPTY.as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-20, point);
        rt::check!(_cmp, V8_Fatal, c"-20 == point");
        rt::check!(
            FastFixedDtoa(
                1e-22,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(1e-22, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(rt::EMPTY.as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-20, point);
        rt::check!(_cmp, V8_Fatal, c"-20 == point");
        rt::check!(
            FastFixedDtoa(
                6e-21,
                20,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(6e-21, 20, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-19, point);
        rt::check!(_cmp, V8_Fatal, c"-19 == point");
        rt::check!(
            FastFixedDtoa(
                9.1193616301674545152000000e+19,
                0,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(9.1193616301674545152000000e+19, 0, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"91193616301674545152".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"91193616301674545152\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(20, point);
        rt::check!(_cmp, V8_Fatal, c"20 == point");
        rt::check!(
            FastFixedDtoa(
                4.8184662102767651659096515e-04,
                19,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(4.8184662102767651659096515e-04, 19, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"4818466210276765".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"4818466210276765\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-3, point);
        rt::check!(_cmp, V8_Fatal, c"-3 == point");
        rt::check!(
            FastFixedDtoa(
                1.9023164229540652612705182e-23,
                8,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(1.9023164229540652612705182e-23, 8, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(rt::EMPTY.as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-8, point);
        rt::check!(_cmp, V8_Fatal, c"-8 == point");
        rt::check!(
            FastFixedDtoa(
                1000000000000000128.0,
                0,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point
            ),
            V8_Fatal,
            c"FastFixedDtoa(1000000000000000128.0, 0, buffer, &length, &point)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1000000000000000128".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1000000000000000128\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(19, point);
        rt::check!(_cmp, V8_Fatal, c"19 == point");
    }
}

pub static FixedDtoaTest_FastFixedVariousDoubles_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FixedDtoaTest_FastFixedVariousDoubles_Test_test_info_() {
    *FixedDtoaTest_FastFixedVariousDoubles_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c2e6);
        string::ctor_0(t_1.p(), c"FixedDtoaTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FastFixedVariousDoubles".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/fixed-dtoa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    42,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/fixed-dtoa-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/fixed-dtoa-unittest.cc".as_ptr(),
                42,
            ),
            unique_ptr_c2e6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FixedDtoaTest_FastFixedVariousDoubles_Test>>(
                    TestFactoryImpl::<FixedDtoaTest_FastFixedVariousDoubles_Test>::internal_new_91499(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FixedDtoaTest_FastFixedVariousDoubles_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedDtoaTest_FastFixedDtoaGayFixed_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedDtoaTest_FastFixedDtoaGayFixed_Test_vtable {
    pub destroy: unsafe fn(*mut FixedDtoaTest_FastFixedDtoaGayFixed_Test),
    pub delete: unsafe fn(*mut FixedDtoaTest_FastFixedDtoaGayFixed_Test),
    pub SetUp: unsafe fn(*mut FixedDtoaTest_FastFixedDtoaGayFixed_Test),
    pub TearDown: unsafe fn(*mut FixedDtoaTest_FastFixedDtoaGayFixed_Test),
    pub TestBody: unsafe fn(*mut FixedDtoaTest_FastFixedDtoaGayFixed_Test),
    pub Setup: unsafe fn(*mut FixedDtoaTest_FastFixedDtoaGayFixed_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FixedDtoaTest_FastFixedDtoaGayFixed_Test_VTABLE: rt::Const<(
    rt::VTable<FixedDtoaTest_FastFixedDtoaGayFixed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FixedDtoaTest_FastFixedDtoaGayFixed_Test_vtable {
        destroy: FixedDtoaTest_FastFixedDtoaGayFixed_Test::dtor,
        delete: |p0| unsafe {
            FixedDtoaTest_FastFixedDtoaGayFixed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FixedDtoaTest_FastFixedDtoaGayFixed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FixedDtoaTest_FastFixedDtoaGayFixed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FixedDtoaTest_FastFixedDtoaGayFixed_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer_container, [i8; kBufferSize as usize]);
        let buffer = base_Vector_02473::<i8>::new_T_usize(buffer_container as *mut i8, kBufferSize as usize);
        let mut status = false;
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        let precomputed = PrecomputedFixedRepresentations();
        let mut i: i32 = 0;
        while i < precomputed.length() {
            let current_test = *precomputed.op_index(i as usize);
            let v = current_test.v;
            let number_digits = current_test.number_digits;
            status = FastFixedDtoa(
                v,
                number_digits,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point,
            );
            rt::check!(status, V8_Fatal, c"status");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(current_test.decimal_point, point);
            rt::check!(_cmp, V8_Fatal, c"current_test.decimal_point == point");
            let _cmp = CmpGEImpl_i32_i32(number_digits, length.wrapping_sub(point));
            rt::check!(_cmp, V8_Fatal, c"number_digits >= length - point");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(current_test.representation, buffer.begin()));
            rt::check!(_cmp, V8_Fatal, c"0 == strcmp(current_test.representation, buffer.begin())");
            i = i.wrapping_add(1);
        }
    }
}

pub static FixedDtoaTest_FastFixedDtoaGayFixed_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FixedDtoaTest_FastFixedDtoaGayFixed_Test_test_info_() {
    *FixedDtoaTest_FastFixedDtoaGayFixed_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_b187);
            string::ctor_0(t_1.p(), c"FixedDtoaTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"FastFixedDtoaGayFixed".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/base/fixed-dtoa-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        490,
                    );
                    t_2.live()
                },
                GetTypeId_Test(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/fixed-dtoa-unittest.cc".as_ptr(),
                    490,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/fixed-dtoa-unittest.cc".as_ptr(),
                    490,
                ),
                unique_ptr_b187::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<FixedDtoaTest_FastFixedDtoaGayFixed_Test>>(
                        TestFactoryImpl::<FixedDtoaTest_FastFixedDtoaGayFixed_Test>::internal_new_9ea9c(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl FixedDtoaTest_FastFixedDtoaGayFixed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
