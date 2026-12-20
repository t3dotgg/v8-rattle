// Copyright 2011 the V8 project authors. All rights reserved.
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
// From test/unittests/base/bignum-dtoa-unittest.cc

use crate::imports::strcmp;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_4428, unique_ptr_5d3d, unique_ptr_93c6, unique_ptr_ce4e,
};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::numbers::bignum_dtoa::{BIGNUM_DTOA_FIXED, BIGNUM_DTOA_PRECISION, BIGNUM_DTOA_SHORTEST, BignumDtoa};
use crate::src::base::numbers::double::Double;
use crate::src::base::vector::base_Vector_02473;
use crate::src::copies::base::logging::CmpGEImpl_i32_i32;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_Test;
use crate::test_::unittests::gay_fixed::PrecomputedFixedRepresentations;
use crate::test_::unittests::gay_precision::PrecomputedPrecisionRepresentations;
use crate::test_::unittests::gay_shortest::PrecomputedShortestRepresentations;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

/// Removes trailing '0' digits (modifies {representation}). Can create an empty
/// string if all digits are 0.
pub unsafe fn TrimRepresentation(representation: *mut i8) {
    let mut len: usize = rt::strlen(representation);
    while len > 0 && *representation.add(len.wrapping_sub(1)) as u8 == b'0' {
        len = len.wrapping_sub(1);
    }
    *representation.add(len) = 0;
}

pub const kBufferSize: i32 = 100;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumDtoaTest_BignumDtoaVariousDoubles_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumDtoaTest_BignumDtoaVariousDoubles_Test_vtable {
    pub destroy: unsafe fn(*mut BignumDtoaTest_BignumDtoaVariousDoubles_Test),
    pub delete: unsafe fn(*mut BignumDtoaTest_BignumDtoaVariousDoubles_Test),
    pub SetUp: unsafe fn(*mut BignumDtoaTest_BignumDtoaVariousDoubles_Test),
    pub TearDown: unsafe fn(*mut BignumDtoaTest_BignumDtoaVariousDoubles_Test),
    pub TestBody: unsafe fn(*mut BignumDtoaTest_BignumDtoaVariousDoubles_Test),
    pub Setup: unsafe fn(*mut BignumDtoaTest_BignumDtoaVariousDoubles_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BignumDtoaTest_BignumDtoaVariousDoubles_Test_VTABLE: rt::Const<(
    rt::VTable<BignumDtoaTest_BignumDtoaVariousDoubles_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BignumDtoaTest_BignumDtoaVariousDoubles_Test_vtable {
        destroy: BignumDtoaTest_BignumDtoaVariousDoubles_Test::dtor,
        delete: |p0| unsafe {
            BignumDtoaTest_BignumDtoaVariousDoubles_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BignumDtoaTest_BignumDtoaVariousDoubles_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BignumDtoaTest_BignumDtoaVariousDoubles_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const BignumDtoaTest_BignumDtoaVariousDoubles_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer_container, [i8; kBufferSize as usize]);
        let buffer = base_Vector_02473::<i8>::new_T_usize(buffer_container as *mut i8, kBufferSize as usize);
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        BignumDtoa(
            1.0,
            BIGNUM_DTOA_SHORTEST,
            0,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        BignumDtoa(
            1.0,
            BIGNUM_DTOA_FIXED,
            3,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = CmpGEImpl_i32_i32(3, length.wrapping_sub(point));
        rt::check!(_cmp, V8_Fatal, c"3 >= length - point");
        TrimRepresentation(buffer.begin());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        BignumDtoa(
            1.0,
            BIGNUM_DTOA_PRECISION,
            3,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = CmpGEImpl_i32_i32(3, length);
        rt::check!(_cmp, V8_Fatal, c"3 >= length");
        TrimRepresentation(buffer.begin());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        BignumDtoa(
            1.5,
            BIGNUM_DTOA_SHORTEST,
            0,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"15".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"15\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        BignumDtoa(
            1.5,
            BIGNUM_DTOA_FIXED,
            10,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = CmpGEImpl_i32_i32(10, length.wrapping_sub(point));
        rt::check!(_cmp, V8_Fatal, c"10 >= length - point");
        TrimRepresentation(buffer.begin());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"15".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"15\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        BignumDtoa(
            1.5,
            BIGNUM_DTOA_PRECISION,
            10,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = CmpGEImpl_i32_i32(10, length);
        rt::check!(_cmp, V8_Fatal, c"10 >= length");
        TrimRepresentation(buffer.begin());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"15".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"15\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        let min_double: f64 = 5e-324;
        BignumDtoa(
            min_double,
            BIGNUM_DTOA_SHORTEST,
            0,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"5".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"5\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-323, point);
        rt::check!(_cmp, V8_Fatal, c"-323 == point");
        BignumDtoa(
            min_double,
            BIGNUM_DTOA_FIXED,
            5,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = CmpGEImpl_i32_i32(5, length.wrapping_sub(point));
        rt::check!(_cmp, V8_Fatal, c"5 >= length - point");
        TrimRepresentation(buffer.begin());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(rt::EMPTY.as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"\", buffer.begin())");
        BignumDtoa(
            min_double,
            BIGNUM_DTOA_PRECISION,
            5,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = CmpGEImpl_i32_i32(5, length);
        rt::check!(_cmp, V8_Fatal, c"5 >= length");
        TrimRepresentation(buffer.begin());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"49407".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"49407\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-323, point);
        rt::check!(_cmp, V8_Fatal, c"-323 == point");
        let max_double: f64 = f64::MAX;
        BignumDtoa(
            max_double,
            BIGNUM_DTOA_SHORTEST,
            0,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"17976931348623157".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"17976931348623157\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(309, point);
        rt::check!(_cmp, V8_Fatal, c"309 == point");
        BignumDtoa(
            max_double,
            BIGNUM_DTOA_PRECISION,
            7,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = CmpGEImpl_i32_i32(7, length);
        rt::check!(_cmp, V8_Fatal, c"7 >= length");
        TrimRepresentation(buffer.begin());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1797693".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1797693\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(309, point);
        rt::check!(_cmp, V8_Fatal, c"309 == point");
        BignumDtoa(
            4294967272.0,
            BIGNUM_DTOA_SHORTEST,
            0,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"4294967272".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"4294967272\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(10, point);
        rt::check!(_cmp, V8_Fatal, c"10 == point");
        BignumDtoa(
            4294967272.0,
            BIGNUM_DTOA_FIXED,
            5,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"429496727200000".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"429496727200000\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(10, point);
        rt::check!(_cmp, V8_Fatal, c"10 == point");
        BignumDtoa(
            4294967272.0,
            BIGNUM_DTOA_PRECISION,
            14,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = CmpGEImpl_i32_i32(14, length);
        rt::check!(_cmp, V8_Fatal, c"14 >= length");
        TrimRepresentation(buffer.begin());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"4294967272".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"4294967272\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(10, point);
        rt::check!(_cmp, V8_Fatal, c"10 == point");
        BignumDtoa(
            4.1855804968213567e298,
            BIGNUM_DTOA_SHORTEST,
            0,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"4185580496821357".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"4185580496821357\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(299, point);
        rt::check!(_cmp, V8_Fatal, c"299 == point");
        BignumDtoa(
            4.1855804968213567e298,
            BIGNUM_DTOA_PRECISION,
            20,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = CmpGEImpl_i32_i32(20, length);
        rt::check!(_cmp, V8_Fatal, c"20 >= length");
        TrimRepresentation(buffer.begin());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"41855804968213567225".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"41855804968213567225\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(299, point);
        rt::check!(_cmp, V8_Fatal, c"299 == point");
        BignumDtoa(
            5.5626846462680035e-309,
            BIGNUM_DTOA_SHORTEST,
            0,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"5562684646268003".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"5562684646268003\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-308, point);
        rt::check!(_cmp, V8_Fatal, c"-308 == point");
        BignumDtoa(
            5.5626846462680035e-309,
            BIGNUM_DTOA_PRECISION,
            1,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = CmpGEImpl_i32_i32(1, length);
        rt::check!(_cmp, V8_Fatal, c"1 >= length");
        TrimRepresentation(buffer.begin());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"6".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"6\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-308, point);
        rt::check!(_cmp, V8_Fatal, c"-308 == point");
        BignumDtoa(
            2147483648.0,
            BIGNUM_DTOA_SHORTEST,
            0,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"2147483648".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"2147483648\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(10, point);
        rt::check!(_cmp, V8_Fatal, c"10 == point");
        BignumDtoa(
            2147483648.0,
            BIGNUM_DTOA_FIXED,
            2,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = CmpGEImpl_i32_i32(2, length.wrapping_sub(point));
        rt::check!(_cmp, V8_Fatal, c"2 >= length - point");
        TrimRepresentation(buffer.begin());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"2147483648".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"2147483648\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(10, point);
        rt::check!(_cmp, V8_Fatal, c"10 == point");
        BignumDtoa(
            2147483648.0,
            BIGNUM_DTOA_PRECISION,
            5,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = CmpGEImpl_i32_i32(5, length);
        rt::check!(_cmp, V8_Fatal, c"5 >= length");
        TrimRepresentation(buffer.begin());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"21475".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"21475\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(10, point);
        rt::check!(_cmp, V8_Fatal, c"10 == point");
        BignumDtoa(
            3.5844466002796428e+298,
            BIGNUM_DTOA_SHORTEST,
            0,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"35844466002796428".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"35844466002796428\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(299, point);
        rt::check!(_cmp, V8_Fatal, c"299 == point");
        BignumDtoa(
            3.5844466002796428e+298,
            BIGNUM_DTOA_PRECISION,
            10,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = CmpGEImpl_i32_i32(10, length);
        rt::check!(_cmp, V8_Fatal, c"10 >= length");
        TrimRepresentation(buffer.begin());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"35844466".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"35844466\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(299, point);
        rt::check!(_cmp, V8_Fatal, c"299 == point");
        let smallest_normal64: usize = 0x0010_0000_0000_0000;
        let mut v = Double::new_usize(smallest_normal64).value();
        BignumDtoa(
            v,
            BIGNUM_DTOA_SHORTEST,
            0,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"22250738585072014".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"22250738585072014\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-307, point);
        rt::check!(_cmp, V8_Fatal, c"-307 == point");
        BignumDtoa(
            v,
            BIGNUM_DTOA_PRECISION,
            20,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = CmpGEImpl_i32_i32(20, length);
        rt::check!(_cmp, V8_Fatal, c"20 >= length");
        TrimRepresentation(buffer.begin());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"22250738585072013831".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"22250738585072013831\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-307, point);
        rt::check!(_cmp, V8_Fatal, c"-307 == point");
        let largest_denormal64: usize = 0x000F_FFFF_FFFF_FFFF;
        v = Double::new_usize(largest_denormal64).value();
        BignumDtoa(
            v,
            BIGNUM_DTOA_SHORTEST,
            0,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"2225073858507201".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"2225073858507201\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-307, point);
        rt::check!(_cmp, V8_Fatal, c"-307 == point");
        BignumDtoa(
            v,
            BIGNUM_DTOA_PRECISION,
            20,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = CmpGEImpl_i32_i32(20, length);
        rt::check!(_cmp, V8_Fatal, c"20 >= length");
        TrimRepresentation(buffer.begin());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"2225073858507200889".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"2225073858507200889\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-307, point);
        rt::check!(_cmp, V8_Fatal, c"-307 == point");
        BignumDtoa(
            4128420500802942e-24,
            BIGNUM_DTOA_SHORTEST,
            0,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"4128420500802942".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"4128420500802942\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-8, point);
        rt::check!(_cmp, V8_Fatal, c"-8 == point");
        v = 3.9292015898194142585311918e-10;
        BignumDtoa(
            v,
            BIGNUM_DTOA_SHORTEST,
            0,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"39292015898194143".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"39292015898194143\", buffer.begin())");
        v = 4194304.0;
        BignumDtoa(
            v,
            BIGNUM_DTOA_FIXED,
            5,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = CmpGEImpl_i32_i32(5, length.wrapping_sub(point));
        rt::check!(_cmp, V8_Fatal, c"5 >= length - point");
        TrimRepresentation(buffer.begin());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"4194304".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"4194304\", buffer.begin())");
        v = 3.3161339052167390562200598e-237;
        BignumDtoa(
            v,
            BIGNUM_DTOA_PRECISION,
            19,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = CmpGEImpl_i32_i32(19, length);
        rt::check!(_cmp, V8_Fatal, c"19 >= length");
        TrimRepresentation(buffer.begin());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"3316133905216739056".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"3316133905216739056\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-236, point);
        rt::check!(_cmp, V8_Fatal, c"-236 == point");
        v = 7.9885183916008099497815232e+191;
        BignumDtoa(
            v,
            BIGNUM_DTOA_PRECISION,
            4,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = CmpGEImpl_i32_i32(4, length);
        rt::check!(_cmp, V8_Fatal, c"4 >= length");
        TrimRepresentation(buffer.begin());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"7989".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"7989\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(192, point);
        rt::check!(_cmp, V8_Fatal, c"192 == point");
        v = 1.0000000000000012800000000e+17;
        BignumDtoa(
            v,
            BIGNUM_DTOA_FIXED,
            1,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        );
        let _cmp = CmpGEImpl_i32_i32(1, length.wrapping_sub(point));
        rt::check!(_cmp, V8_Fatal, c"1 >= length - point");
        TrimRepresentation(buffer.begin());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"100000000000000128".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"100000000000000128\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(18, point);
        rt::check!(_cmp, V8_Fatal, c"18 == point");
    }
}

pub static BignumDtoaTest_BignumDtoaVariousDoubles_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BignumDtoaTest_BignumDtoaVariousDoubles_Test_test_info_() {
    *BignumDtoaTest_BignumDtoaVariousDoubles_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4428);
        string::ctor_0(t_1.p(), c"BignumDtoaTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BignumDtoaVariousDoubles".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bignum-dtoa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    55,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bignum-dtoa-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bignum-dtoa-unittest.cc".as_ptr(),
                55,
            ),
            unique_ptr_4428::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BignumDtoaTest_BignumDtoaVariousDoubles_Test>>(
                    TestFactoryImpl::<BignumDtoaTest_BignumDtoaVariousDoubles_Test>::internal_new_8a9c5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BignumDtoaTest_BignumDtoaVariousDoubles_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumDtoaTest_BignumDtoaGayShortest_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumDtoaTest_BignumDtoaGayShortest_Test_vtable {
    pub destroy: unsafe fn(*mut BignumDtoaTest_BignumDtoaGayShortest_Test),
    pub delete: unsafe fn(*mut BignumDtoaTest_BignumDtoaGayShortest_Test),
    pub SetUp: unsafe fn(*mut BignumDtoaTest_BignumDtoaGayShortest_Test),
    pub TearDown: unsafe fn(*mut BignumDtoaTest_BignumDtoaGayShortest_Test),
    pub TestBody: unsafe fn(*mut BignumDtoaTest_BignumDtoaGayShortest_Test),
    pub Setup: unsafe fn(*mut BignumDtoaTest_BignumDtoaGayShortest_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BignumDtoaTest_BignumDtoaGayShortest_Test_VTABLE: rt::Const<(
    rt::VTable<BignumDtoaTest_BignumDtoaGayShortest_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BignumDtoaTest_BignumDtoaGayShortest_Test_vtable {
        destroy: BignumDtoaTest_BignumDtoaGayShortest_Test::dtor,
        delete: |p0| unsafe {
            BignumDtoaTest_BignumDtoaGayShortest_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BignumDtoaTest_BignumDtoaGayShortest_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BignumDtoaTest_BignumDtoaGayShortest_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BignumDtoaTest_BignumDtoaGayShortest_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer_container, [i8; kBufferSize as usize]);
        let buffer = base_Vector_02473::<i8>::new_T_usize(buffer_container as *mut i8, kBufferSize as usize);
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        let precomputed = PrecomputedShortestRepresentations();
        let mut i: i32 = 0;
        while i < precomputed.length() {
            let current_test = *precomputed.op_index(i as usize);
            let v = current_test.v;
            BignumDtoa(
                v,
                BIGNUM_DTOA_SHORTEST,
                0,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point,
            );
            let _cmp = base_CmpEQImpl_T_T_424_52daf(current_test.decimal_point, point);
            rt::check!(_cmp, V8_Fatal, c"current_test.decimal_point == point");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(current_test.representation, buffer.begin()));
            rt::check!(_cmp, V8_Fatal, c"0 == strcmp(current_test.representation, buffer.begin())");
            i = i.wrapping_add(1);
        }
    }
}

pub static BignumDtoaTest_BignumDtoaGayShortest_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BignumDtoaTest_BignumDtoaGayShortest_Test_test_info_() {
    *BignumDtoaTest_BignumDtoaGayShortest_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ce4e);
            string::ctor_0(t_1.p(), c"BignumDtoaTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"BignumDtoaGayShortest".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/base/bignum-dtoa-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        247,
                    );
                    t_2.live()
                },
                GetTypeId_Test(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/bignum-dtoa-unittest.cc".as_ptr(),
                    247,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/bignum-dtoa-unittest.cc".as_ptr(),
                    247,
                ),
                unique_ptr_ce4e::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<BignumDtoaTest_BignumDtoaGayShortest_Test>>(
                        TestFactoryImpl::<BignumDtoaTest_BignumDtoaGayShortest_Test>::internal_new_bf804(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl BignumDtoaTest_BignumDtoaGayShortest_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumDtoaTest_BignumDtoaGayFixed_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumDtoaTest_BignumDtoaGayFixed_Test_vtable {
    pub destroy: unsafe fn(*mut BignumDtoaTest_BignumDtoaGayFixed_Test),
    pub delete: unsafe fn(*mut BignumDtoaTest_BignumDtoaGayFixed_Test),
    pub SetUp: unsafe fn(*mut BignumDtoaTest_BignumDtoaGayFixed_Test),
    pub TearDown: unsafe fn(*mut BignumDtoaTest_BignumDtoaGayFixed_Test),
    pub TestBody: unsafe fn(*mut BignumDtoaTest_BignumDtoaGayFixed_Test),
    pub Setup: unsafe fn(*mut BignumDtoaTest_BignumDtoaGayFixed_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BignumDtoaTest_BignumDtoaGayFixed_Test_VTABLE: rt::Const<(
    rt::VTable<BignumDtoaTest_BignumDtoaGayFixed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BignumDtoaTest_BignumDtoaGayFixed_Test_vtable {
        destroy: BignumDtoaTest_BignumDtoaGayFixed_Test::dtor,
        delete: |p0| unsafe {
            BignumDtoaTest_BignumDtoaGayFixed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BignumDtoaTest_BignumDtoaGayFixed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BignumDtoaTest_BignumDtoaGayFixed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BignumDtoaTest_BignumDtoaGayFixed_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer_container, [i8; kBufferSize as usize]);
        let buffer = base_Vector_02473::<i8>::new_T_usize(buffer_container as *mut i8, kBufferSize as usize);
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        let precomputed = PrecomputedFixedRepresentations();
        let mut i: i32 = 0;
        while i < precomputed.length() {
            let current_test = *precomputed.op_index(i as usize);
            let v = current_test.v;
            let number_digits = current_test.number_digits;
            BignumDtoa(
                v,
                BIGNUM_DTOA_FIXED,
                number_digits,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point,
            );
            let _cmp = base_CmpEQImpl_T_T_424_52daf(current_test.decimal_point, point);
            rt::check!(_cmp, V8_Fatal, c"current_test.decimal_point == point");
            let _cmp = CmpGEImpl_i32_i32(number_digits, length.wrapping_sub(point));
            rt::check!(_cmp, V8_Fatal, c"number_digits >= length - point");
            TrimRepresentation(buffer.begin());
            let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(current_test.representation, buffer.begin()));
            rt::check!(_cmp, V8_Fatal, c"0 == strcmp(current_test.representation, buffer.begin())");
            i = i.wrapping_add(1);
        }
    }
}

pub static BignumDtoaTest_BignumDtoaGayFixed_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BignumDtoaTest_BignumDtoaGayFixed_Test_test_info_() {
    *BignumDtoaTest_BignumDtoaGayFixed_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_93c6);
            string::ctor_0(t_1.p(), c"BignumDtoaTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"BignumDtoaGayFixed".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/base/bignum-dtoa-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        264,
                    );
                    t_2.live()
                },
                GetTypeId_Test(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/bignum-dtoa-unittest.cc".as_ptr(),
                    264,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/bignum-dtoa-unittest.cc".as_ptr(),
                    264,
                ),
                unique_ptr_93c6::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<BignumDtoaTest_BignumDtoaGayFixed_Test>>(
                        TestFactoryImpl::<BignumDtoaTest_BignumDtoaGayFixed_Test>::internal_new_b0caa(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl BignumDtoaTest_BignumDtoaGayFixed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumDtoaTest_BignumDtoaGayPrecision_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumDtoaTest_BignumDtoaGayPrecision_Test_vtable {
    pub destroy: unsafe fn(*mut BignumDtoaTest_BignumDtoaGayPrecision_Test),
    pub delete: unsafe fn(*mut BignumDtoaTest_BignumDtoaGayPrecision_Test),
    pub SetUp: unsafe fn(*mut BignumDtoaTest_BignumDtoaGayPrecision_Test),
    pub TearDown: unsafe fn(*mut BignumDtoaTest_BignumDtoaGayPrecision_Test),
    pub TestBody: unsafe fn(*mut BignumDtoaTest_BignumDtoaGayPrecision_Test),
    pub Setup: unsafe fn(*mut BignumDtoaTest_BignumDtoaGayPrecision_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BignumDtoaTest_BignumDtoaGayPrecision_Test_VTABLE: rt::Const<(
    rt::VTable<BignumDtoaTest_BignumDtoaGayPrecision_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BignumDtoaTest_BignumDtoaGayPrecision_Test_vtable {
        destroy: BignumDtoaTest_BignumDtoaGayPrecision_Test::dtor,
        delete: |p0| unsafe {
            BignumDtoaTest_BignumDtoaGayPrecision_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BignumDtoaTest_BignumDtoaGayPrecision_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BignumDtoaTest_BignumDtoaGayPrecision_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BignumDtoaTest_BignumDtoaGayPrecision_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer_container, [i8; kBufferSize as usize]);
        let buffer = base_Vector_02473::<i8>::new_T_usize(buffer_container as *mut i8, kBufferSize as usize);
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        let precomputed = PrecomputedPrecisionRepresentations();
        let mut i: i32 = 0;
        while i < precomputed.length() {
            let current_test = *precomputed.op_index(i as usize);
            let v = current_test.v;
            let number_digits = current_test.number_digits;
            BignumDtoa(
                v,
                BIGNUM_DTOA_PRECISION,
                number_digits,
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                &raw mut length,
                &raw mut point,
            );
            let _cmp = base_CmpEQImpl_T_T_424_52daf(current_test.decimal_point, point);
            rt::check!(_cmp, V8_Fatal, c"current_test.decimal_point == point");
            let _cmp = CmpGEImpl_i32_i32(number_digits, length);
            rt::check!(_cmp, V8_Fatal, c"number_digits >= length");
            TrimRepresentation(buffer.begin());
            let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(current_test.representation, buffer.begin()));
            rt::check!(_cmp, V8_Fatal, c"0 == strcmp(current_test.representation, buffer.begin())");
            i = i.wrapping_add(1);
        }
    }
}

pub static BignumDtoaTest_BignumDtoaGayPrecision_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BignumDtoaTest_BignumDtoaGayPrecision_Test_test_info_() {
    *BignumDtoaTest_BignumDtoaGayPrecision_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5d3d);
        string::ctor_0(t_1.p(), c"BignumDtoaTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BignumDtoaGayPrecision".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bignum-dtoa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    284,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bignum-dtoa-unittest.cc".as_ptr(),
                284,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bignum-dtoa-unittest.cc".as_ptr(),
                284,
            ),
            unique_ptr_5d3d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BignumDtoaTest_BignumDtoaGayPrecision_Test>>(
                    TestFactoryImpl::<BignumDtoaTest_BignumDtoaGayPrecision_Test>::internal_new_3b887(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BignumDtoaTest_BignumDtoaGayPrecision_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
