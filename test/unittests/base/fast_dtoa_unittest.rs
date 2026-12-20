// Copyright 2006-2008 the V8 project authors. All rights reserved.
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
// From test/unittests/base/fast-dtoa-unittest.cc

use crate::imports::strcmp;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_7adc_87adc, __Cr_unique_ptr_8962_78962, make_unique_T_712, unique_ptr_44f1, unique_ptr_e717,
};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::numbers::double::Double;
use crate::src::base::numbers::fast_dtoa::{FAST_DTOA_PRECISION, FAST_DTOA_SHORTEST, FastDtoa, kFastDtoaMaximalLength};
use crate::src::base::vector::base_Vector_02473;
use crate::src::copies::base::logging::CmpGEImpl_i32_i32;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_Test;
use crate::test_::unittests::copies::src::base::logging::CmpGTImpl_f64_f64;
use crate::test_::unittests::gay_precision::PrecomputedPrecisionRepresentations;
use crate::test_::unittests::gay_shortest::PrecomputedShortestRepresentations;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub const kBufferSize: i32 = 100;

/// Removes trailing '0' digits (modifies {representation}). Can create an empty
/// string if all digits are 0.
pub unsafe fn TrimRepresentation(representation: *mut i8) {
    let mut len: usize = rt::strlen(representation);
    while len > 0 && *representation.add(len.wrapping_sub(1)) as u8 == b'0' {
        len = len.wrapping_sub(1);
    }
    *representation.add(len) = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastDtoaTest_FastDtoaShortestVariousDoubles_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastDtoaTest_FastDtoaShortestVariousDoubles_Test_vtable {
    pub destroy: unsafe fn(*mut FastDtoaTest_FastDtoaShortestVariousDoubles_Test),
    pub delete: unsafe fn(*mut FastDtoaTest_FastDtoaShortestVariousDoubles_Test),
    pub SetUp: unsafe fn(*mut FastDtoaTest_FastDtoaShortestVariousDoubles_Test),
    pub TearDown: unsafe fn(*mut FastDtoaTest_FastDtoaShortestVariousDoubles_Test),
    pub TestBody: unsafe fn(*mut FastDtoaTest_FastDtoaShortestVariousDoubles_Test),
    pub Setup:
        unsafe fn(*mut FastDtoaTest_FastDtoaShortestVariousDoubles_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FastDtoaTest_FastDtoaShortestVariousDoubles_Test_VTABLE: rt::Const<(
    rt::VTable<FastDtoaTest_FastDtoaShortestVariousDoubles_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FastDtoaTest_FastDtoaShortestVariousDoubles_Test_vtable {
        destroy: FastDtoaTest_FastDtoaShortestVariousDoubles_Test::dtor,
        delete: |p0| unsafe {
            FastDtoaTest_FastDtoaShortestVariousDoubles_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FastDtoaTest_FastDtoaShortestVariousDoubles_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FastDtoaTest_FastDtoaShortestVariousDoubles_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const FastDtoaTest_FastDtoaShortestVariousDoubles_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer_container, [i8; kBufferSize as usize]);
        let buffer = base_Vector_02473::<i8>::new_T_usize(buffer_container as *mut i8, kBufferSize as usize);
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        let min_double: f64 = 5e-324;
        let mut status = FastDtoa(
            min_double,
            FAST_DTOA_SHORTEST,
            0,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        rt::check!(status != 0, V8_Fatal, c"status");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"5".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"5\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-323, point);
        rt::check!(_cmp, V8_Fatal, c"-323 == point");
        let max_double: f64 = f64::MAX;
        status = FastDtoa(
            max_double,
            FAST_DTOA_SHORTEST,
            0,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        rt::check!(status != 0, V8_Fatal, c"status");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"17976931348623157".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"17976931348623157\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(309, point);
        rt::check!(_cmp, V8_Fatal, c"309 == point");
        status = FastDtoa(
            4294967272.0,
            FAST_DTOA_SHORTEST,
            0,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        rt::check!(status != 0, V8_Fatal, c"status");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"4294967272".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"4294967272\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(10, point);
        rt::check!(_cmp, V8_Fatal, c"10 == point");
        status = FastDtoa(
            4.1855804968213567e298,
            FAST_DTOA_SHORTEST,
            0,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        rt::check!(status != 0, V8_Fatal, c"status");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"4185580496821357".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"4185580496821357\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(299, point);
        rt::check!(_cmp, V8_Fatal, c"299 == point");
        status = FastDtoa(
            5.5626846462680035e-309,
            FAST_DTOA_SHORTEST,
            0,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        rt::check!(status != 0, V8_Fatal, c"status");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"5562684646268003".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"5562684646268003\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-308, point);
        rt::check!(_cmp, V8_Fatal, c"-308 == point");
        status = FastDtoa(
            2147483648.0,
            FAST_DTOA_SHORTEST,
            0,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        rt::check!(status != 0, V8_Fatal, c"status");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"2147483648".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"2147483648\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(10, point);
        rt::check!(_cmp, V8_Fatal, c"10 == point");
        status = FastDtoa(
            3.5844466002796428e+298,
            FAST_DTOA_SHORTEST,
            0,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        if status != 0 {
            // Not all FastDtoa variants manage to compute this number.
            let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"35844466002796428".as_ptr(), buffer.begin()));
            rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"35844466002796428\", buffer.begin())");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(299, point);
            rt::check!(_cmp, V8_Fatal, c"299 == point");
        }
        let smallest_normal64: usize = 0x0010_0000_0000_0000;
        let mut v = Double::new_usize(smallest_normal64).value();
        status = FastDtoa(
            v,
            FAST_DTOA_SHORTEST,
            0,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        if status != 0 {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"22250738585072014".as_ptr(), buffer.begin()));
            rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"22250738585072014\", buffer.begin())");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(-307, point);
            rt::check!(_cmp, V8_Fatal, c"-307 == point");
        }
        let largest_denormal64: usize = 0x000F_FFFF_FFFF_FFFF;
        v = Double::new_usize(largest_denormal64).value();
        status = FastDtoa(
            v,
            FAST_DTOA_SHORTEST,
            0,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        if status != 0 {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"2225073858507201".as_ptr(), buffer.begin()));
            rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"2225073858507201\", buffer.begin())");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(-307, point);
            rt::check!(_cmp, V8_Fatal, c"-307 == point");
        }
    }
}

pub static FastDtoaTest_FastDtoaShortestVariousDoubles_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FastDtoaTest_FastDtoaShortestVariousDoubles_Test_test_info_() {
    *FastDtoaTest_FastDtoaShortestVariousDoubles_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8962_78962);
        string::ctor_0(t_1.p(), c"FastDtoaTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FastDtoaShortestVariousDoubles".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/fast-dtoa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    54,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/fast-dtoa-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/fast-dtoa-unittest.cc".as_ptr(),
                54,
            ),
            __Cr_unique_ptr_8962_78962::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FastDtoaTest_FastDtoaShortestVariousDoubles_Test>>(
                    TestFactoryImpl::<FastDtoaTest_FastDtoaShortestVariousDoubles_Test>::internal_new_c0ae2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FastDtoaTest_FastDtoaShortestVariousDoubles_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastDtoaTest_FastDtoaPrecisionVariousDoubles_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastDtoaTest_FastDtoaPrecisionVariousDoubles_Test_vtable {
    pub destroy: unsafe fn(*mut FastDtoaTest_FastDtoaPrecisionVariousDoubles_Test),
    pub delete: unsafe fn(*mut FastDtoaTest_FastDtoaPrecisionVariousDoubles_Test),
    pub SetUp: unsafe fn(*mut FastDtoaTest_FastDtoaPrecisionVariousDoubles_Test),
    pub TearDown: unsafe fn(*mut FastDtoaTest_FastDtoaPrecisionVariousDoubles_Test),
    pub TestBody: unsafe fn(*mut FastDtoaTest_FastDtoaPrecisionVariousDoubles_Test),
    pub Setup:
        unsafe fn(*mut FastDtoaTest_FastDtoaPrecisionVariousDoubles_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FastDtoaTest_FastDtoaPrecisionVariousDoubles_Test_VTABLE: rt::Const<(
    rt::VTable<FastDtoaTest_FastDtoaPrecisionVariousDoubles_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FastDtoaTest_FastDtoaPrecisionVariousDoubles_Test_vtable {
        destroy: FastDtoaTest_FastDtoaPrecisionVariousDoubles_Test::dtor,
        delete: |p0| unsafe {
            FastDtoaTest_FastDtoaPrecisionVariousDoubles_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FastDtoaTest_FastDtoaPrecisionVariousDoubles_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FastDtoaTest_FastDtoaPrecisionVariousDoubles_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const FastDtoaTest_FastDtoaPrecisionVariousDoubles_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer_container, [i8; kBufferSize as usize]);
        let buffer = base_Vector_02473::<i8>::new_T_usize(buffer_container as *mut i8, kBufferSize as usize);
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        let mut status = FastDtoa(
            1.0,
            FAST_DTOA_PRECISION,
            3,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        rt::check!(status != 0, V8_Fatal, c"status");
        let _cmp = CmpGEImpl_i32_i32(3, length);
        rt::check!(_cmp, V8_Fatal, c"3 >= length");
        TrimRepresentation(buffer.begin());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
        rt::check!(_cmp, V8_Fatal, c"1 == point");
        status = FastDtoa(
            1.5,
            FAST_DTOA_PRECISION,
            10,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        if status != 0 {
            let _cmp = CmpGEImpl_i32_i32(10, length);
            rt::check!(_cmp, V8_Fatal, c"10 >= length");
            TrimRepresentation(buffer.begin());
            let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"15".as_ptr(), buffer.begin()));
            rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"15\", buffer.begin())");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(1, point);
            rt::check!(_cmp, V8_Fatal, c"1 == point");
        }
        let min_double: f64 = 5e-324;
        status = FastDtoa(
            min_double,
            FAST_DTOA_PRECISION,
            5,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        rt::check!(status != 0, V8_Fatal, c"status");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"49407".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"49407\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-323, point);
        rt::check!(_cmp, V8_Fatal, c"-323 == point");
        let max_double: f64 = f64::MAX;
        status = FastDtoa(
            max_double,
            FAST_DTOA_PRECISION,
            7,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        rt::check!(status != 0, V8_Fatal, c"status");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"1797693".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"1797693\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(309, point);
        rt::check!(_cmp, V8_Fatal, c"309 == point");
        status = FastDtoa(
            4294967272.0,
            FAST_DTOA_PRECISION,
            14,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        if status != 0 {
            let _cmp = CmpGEImpl_i32_i32(14, length);
            rt::check!(_cmp, V8_Fatal, c"14 >= length");
            TrimRepresentation(buffer.begin());
            let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"4294967272".as_ptr(), buffer.begin()));
            rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"4294967272\", buffer.begin())");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(10, point);
            rt::check!(_cmp, V8_Fatal, c"10 == point");
        }
        status = FastDtoa(
            4.1855804968213567e298,
            FAST_DTOA_PRECISION,
            17,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        rt::check!(status != 0, V8_Fatal, c"status");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"41855804968213567".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"41855804968213567\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(299, point);
        rt::check!(_cmp, V8_Fatal, c"299 == point");
        status = FastDtoa(
            5.5626846462680035e-309,
            FAST_DTOA_PRECISION,
            1,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        rt::check!(status != 0, V8_Fatal, c"status");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"6".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"6\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-308, point);
        rt::check!(_cmp, V8_Fatal, c"-308 == point");
        status = FastDtoa(
            2147483648.0,
            FAST_DTOA_PRECISION,
            5,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        rt::check!(status != 0, V8_Fatal, c"status");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"21475".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"21475\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(10, point);
        rt::check!(_cmp, V8_Fatal, c"10 == point");
        status = FastDtoa(
            3.5844466002796428e+298,
            FAST_DTOA_PRECISION,
            10,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        rt::check!(status != 0, V8_Fatal, c"status");
        let _cmp = CmpGEImpl_i32_i32(10, length);
        rt::check!(_cmp, V8_Fatal, c"10 >= length");
        TrimRepresentation(buffer.begin());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"35844466".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"35844466\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(299, point);
        rt::check!(_cmp, V8_Fatal, c"299 == point");
        let smallest_normal64: usize = 0x0010_0000_0000_0000;
        let mut v = Double::new_usize(smallest_normal64).value();
        status = FastDtoa(
            v,
            FAST_DTOA_PRECISION,
            17,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        rt::check!(status != 0, V8_Fatal, c"status");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"22250738585072014".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"22250738585072014\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-307, point);
        rt::check!(_cmp, V8_Fatal, c"-307 == point");
        let largest_denormal64: usize = 0x000F_FFFF_FFFF_FFFF;
        v = Double::new_usize(largest_denormal64).value();
        status = FastDtoa(
            v,
            FAST_DTOA_PRECISION,
            17,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        rt::check!(status != 0, V8_Fatal, c"status");
        let _cmp = CmpGEImpl_i32_i32(20, length);
        rt::check!(_cmp, V8_Fatal, c"20 >= length");
        TrimRepresentation(buffer.begin());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"22250738585072009".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"22250738585072009\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-307, point);
        rt::check!(_cmp, V8_Fatal, c"-307 == point");
        v = 3.3161339052167390562200598e-237;
        status = FastDtoa(
            v,
            FAST_DTOA_PRECISION,
            18,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        rt::check!(status != 0, V8_Fatal, c"status");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"331613390521673906".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"331613390521673906\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-236, point);
        rt::check!(_cmp, V8_Fatal, c"-236 == point");
        v = 7.9885183916008099497815232e+191;
        status = FastDtoa(
            v,
            FAST_DTOA_PRECISION,
            4,
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        rt::check!(status != 0, V8_Fatal, c"status");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"7989".as_ptr(), buffer.begin()));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"7989\", buffer.begin())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(192, point);
        rt::check!(_cmp, V8_Fatal, c"192 == point");
    }
}

pub static FastDtoaTest_FastDtoaPrecisionVariousDoubles_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FastDtoaTest_FastDtoaPrecisionVariousDoubles_Test_test_info_() {
    *FastDtoaTest_FastDtoaPrecisionVariousDoubles_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_44f1);
        string::ctor_0(t_1.p(), c"FastDtoaTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FastDtoaPrecisionVariousDoubles".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/fast-dtoa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    121,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/fast-dtoa-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/fast-dtoa-unittest.cc".as_ptr(),
                121,
            ),
            unique_ptr_44f1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FastDtoaTest_FastDtoaPrecisionVariousDoubles_Test>>(
                    TestFactoryImpl::<FastDtoaTest_FastDtoaPrecisionVariousDoubles_Test>::internal_new_c05e2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FastDtoaTest_FastDtoaPrecisionVariousDoubles_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastDtoaTest_FastDtoaGayShortest_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastDtoaTest_FastDtoaGayShortest_Test_vtable {
    pub destroy: unsafe fn(*mut FastDtoaTest_FastDtoaGayShortest_Test),
    pub delete: unsafe fn(*mut FastDtoaTest_FastDtoaGayShortest_Test),
    pub SetUp: unsafe fn(*mut FastDtoaTest_FastDtoaGayShortest_Test),
    pub TearDown: unsafe fn(*mut FastDtoaTest_FastDtoaGayShortest_Test),
    pub TestBody: unsafe fn(*mut FastDtoaTest_FastDtoaGayShortest_Test),
    pub Setup: unsafe fn(*mut FastDtoaTest_FastDtoaGayShortest_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FastDtoaTest_FastDtoaGayShortest_Test_VTABLE: rt::Const<(
    rt::VTable<FastDtoaTest_FastDtoaGayShortest_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FastDtoaTest_FastDtoaGayShortest_Test_vtable {
        destroy: FastDtoaTest_FastDtoaGayShortest_Test::dtor,
        delete: |p0| unsafe {
            FastDtoaTest_FastDtoaGayShortest_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FastDtoaTest_FastDtoaGayShortest_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FastDtoaTest_FastDtoaGayShortest_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FastDtoaTest_FastDtoaGayShortest_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer_container, [i8; kBufferSize as usize]);
        let buffer = base_Vector_02473::<i8>::new_T_usize(buffer_container as *mut i8, kBufferSize as usize);
        let mut status = false;
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        let mut succeeded: i32 = 0;
        let mut total: i32 = 0;
        let mut needed_max_length = false;
        let precomputed = PrecomputedShortestRepresentations();
        let mut i: i32 = 0;
        while i < precomputed.length() {
            'next: {
                let current_test = *precomputed.op_index(i as usize);
                total = total.wrapping_add(1);
                let v = current_test.v;
                status = FastDtoa(
                    v,
                    FAST_DTOA_SHORTEST,
                    0,
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                    &raw mut length,
                    &raw mut point,
                );
                let _cmp = CmpGEImpl_i32_i32(kFastDtoaMaximalLength, length);
                rt::check!(_cmp, V8_Fatal, c"kFastDtoaMaximalLength >= length");
                if !status {
                    break 'next;
                }
                if length == kFastDtoaMaximalLength {
                    needed_max_length = true;
                }
                succeeded = succeeded.wrapping_add(1);
                let _cmp = base_CmpEQImpl_T_T_424_52daf(current_test.decimal_point, point);
                rt::check!(_cmp, V8_Fatal, c"current_test.decimal_point == point");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(current_test.representation, buffer.begin()));
                rt::check!(_cmp, V8_Fatal, c"0 == strcmp(current_test.representation, buffer.begin())");
            }
            i = i.wrapping_add(1);
        }
        let _cmp = CmpGTImpl_f64_f64(succeeded as f64 * 1.0 / total as f64, 0.99);
        rt::check!(_cmp, V8_Fatal, c"succeeded * 1.0 / total > 0.99");
        rt::check!(needed_max_length, V8_Fatal, c"needed_max_length");
    }
}

pub static FastDtoaTest_FastDtoaGayShortest_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FastDtoaTest_FastDtoaGayShortest_Test_test_info_() {
    *FastDtoaTest_FastDtoaGayShortest_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e717);
        string::ctor_0(t_1.p(), c"FastDtoaTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FastDtoaGayShortest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/fast-dtoa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    221,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/fast-dtoa-unittest.cc".as_ptr(),
                221,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/fast-dtoa-unittest.cc".as_ptr(),
                221,
            ),
            unique_ptr_e717::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<FastDtoaTest_FastDtoaGayShortest_Test>>(TestFactoryImpl::<
                        FastDtoaTest_FastDtoaGayShortest_Test,
                    >::internal_new_585d0(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FastDtoaTest_FastDtoaGayShortest_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastDtoaTest_FastDtoaGayPrecision_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastDtoaTest_FastDtoaGayPrecision_Test_vtable {
    pub destroy: unsafe fn(*mut FastDtoaTest_FastDtoaGayPrecision_Test),
    pub delete: unsafe fn(*mut FastDtoaTest_FastDtoaGayPrecision_Test),
    pub SetUp: unsafe fn(*mut FastDtoaTest_FastDtoaGayPrecision_Test),
    pub TearDown: unsafe fn(*mut FastDtoaTest_FastDtoaGayPrecision_Test),
    pub TestBody: unsafe fn(*mut FastDtoaTest_FastDtoaGayPrecision_Test),
    pub Setup: unsafe fn(*mut FastDtoaTest_FastDtoaGayPrecision_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FastDtoaTest_FastDtoaGayPrecision_Test_VTABLE: rt::Const<(
    rt::VTable<FastDtoaTest_FastDtoaGayPrecision_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FastDtoaTest_FastDtoaGayPrecision_Test_vtable {
        destroy: FastDtoaTest_FastDtoaGayPrecision_Test::dtor,
        delete: |p0| unsafe {
            FastDtoaTest_FastDtoaGayPrecision_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FastDtoaTest_FastDtoaGayPrecision_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FastDtoaTest_FastDtoaGayPrecision_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FastDtoaTest_FastDtoaGayPrecision_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer_container, [i8; kBufferSize as usize]);
        let buffer = base_Vector_02473::<i8>::new_T_usize(buffer_container as *mut i8, kBufferSize as usize);
        let mut status = false;
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        let mut succeeded: i32 = 0;
        let mut total: i32 = 0;
        // Count separately for entries with less than 15 requested digits.
        let mut succeeded_15: i32 = 0;
        let mut total_15: i32 = 0;
        let precomputed = PrecomputedPrecisionRepresentations();
        let mut i: i32 = 0;
        while i < precomputed.length() {
            'next: {
                let current_test = *precomputed.op_index(i as usize);
                let v = current_test.v;
                let number_digits = current_test.number_digits;
                total = total.wrapping_add(1);
                if number_digits <= 15 {
                    total_15 = total_15.wrapping_add(1);
                }
                status = FastDtoa(
                    v,
                    FAST_DTOA_PRECISION,
                    number_digits,
                    __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_465_20c53(buffer),
                    &raw mut length,
                    &raw mut point,
                );
                let _cmp = CmpGEImpl_i32_i32(number_digits, length);
                rt::check!(_cmp, V8_Fatal, c"number_digits >= length");
                if !status {
                    break 'next;
                }
                succeeded = succeeded.wrapping_add(1);
                if number_digits <= 15 {
                    succeeded_15 = succeeded_15.wrapping_add(1);
                }
                TrimRepresentation(buffer.begin());
                let _cmp = base_CmpEQImpl_T_T_424_52daf(current_test.decimal_point, point);
                rt::check!(_cmp, V8_Fatal, c"current_test.decimal_point == point");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(current_test.representation, buffer.begin()));
                rt::check!(_cmp, V8_Fatal, c"0 == strcmp(current_test.representation, buffer.begin())");
            }
            i = i.wrapping_add(1);
        }
        // The precomputed numbers contain many entries with many requested
        // digits. These have a high failure rate and we therefore expect a lower
        // success rate than for the shortest representation.
        let _cmp = CmpGTImpl_f64_f64(succeeded as f64 * 1.0 / total as f64, 0.85);
        rt::check!(_cmp, V8_Fatal, c"succeeded * 1.0 / total > 0.85");
        // However with less than 15 digits almost the algorithm should almost always
        // succeed.
        let _cmp = CmpGTImpl_f64_f64(succeeded_15 as f64 * 1.0 / total_15 as f64, 0.9999);
        rt::check!(_cmp, V8_Fatal, c"succeeded_15 * 1.0 / total_15 > 0.9999");
    }
}

pub static FastDtoaTest_FastDtoaGayPrecision_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FastDtoaTest_FastDtoaGayPrecision_Test_test_info_() {
    *FastDtoaTest_FastDtoaGayPrecision_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_7adc_87adc);
            string::ctor_0(t_1.p(), c"FastDtoaTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"FastDtoaGayPrecision".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/base/fast-dtoa-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        249,
                    );
                    t_2.live()
                },
                GetTypeId_Test(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/fast-dtoa-unittest.cc".as_ptr(),
                    249,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/fast-dtoa-unittest.cc".as_ptr(),
                    249,
                ),
                __Cr_unique_ptr_7adc_87adc::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<FastDtoaTest_FastDtoaGayPrecision_Test>>(
                        TestFactoryImpl::<FastDtoaTest_FastDtoaGayPrecision_Test>::internal_new_f0cf9(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl FastDtoaTest_FastDtoaGayPrecision_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
