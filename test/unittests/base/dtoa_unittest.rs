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
// From test/unittests/base/dtoa-unittest.cc

use crate::imports::strcmp;
use crate::lib::memory::{
    UniquePtrDtoaTestDtoaGayFixedTest, UniquePtrDtoaTestDtoaGayPrecisionTest, UniquePtrDtoaTestDtoaGayShortestTest,
    UniquePtrDtoaTestDtoaVariousDoublesTest, allocator, make_unique,
};
use crate::lib::span::span;
use crate::lib::string::basic_string;
use crate::src::base::logging::{check_eq, check_ge, cmp_eq_impl_i32, v8_fatal};
use crate::src::base::numbers::double::Double;
use crate::src::base::numbers::dtoa::{DtoaMode, double_to_ascii};
use crate::src::base::vector::Vector;
use crate::test_::unittests::gay_fixed::precomputed_fixed_representations;
use crate::test_::unittests::gay_precision::precomputed_precision_representations;
use crate::test_::unittests::gay_shortest::precomputed_shortest_representations;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

/// Removes trailing '0' digits (modifies {representation}). Can create an empty
/// string if all digits are 0.
pub unsafe fn trim_representation(representation: *mut i8) {
    let mut len: usize = rt::strlen(representation);
    while len > 0 && *representation.add(len - 1) as u8 == b'0' {
        len -= 1;
    }
    *representation.add(len) = 0;
}

pub const BUFFER_SIZE: i32 = 100;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DtoaTestDtoaVariousDoublesTest {
    pub base: Test,
}

impl DtoaTestDtoaVariousDoublesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(buffer_container, [i8; BUFFER_SIZE as usize]);
        let buffer = Vector::<i8>::with_data(buffer_container as *mut i8, BUFFER_SIZE as usize);
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        let mut sign: i32 = 0;
        double_to_ascii(
            0.0,
            DtoaMode::DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_eq!(0, strcmp(c"0".as_ptr(), buffer.begin()), c"0 == strcmp(\"0\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        double_to_ascii(
            0.0,
            DtoaMode::DTOA_FIXED,
            2,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_eq!(1, length, c"1 == length");
        check_eq!(0, strcmp(c"0".as_ptr(), buffer.begin()), c"0 == strcmp(\"0\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        double_to_ascii(
            0.0,
            DtoaMode::DTOA_PRECISION,
            3,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_eq!(1, length, c"1 == length");
        check_eq!(0, strcmp(c"0".as_ptr(), buffer.begin()), c"0 == strcmp(\"0\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        double_to_ascii(
            1.0,
            DtoaMode::DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        double_to_ascii(
            1.0,
            DtoaMode::DTOA_FIXED,
            3,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_ge!(3, length.wrapping_sub(point), c"3 >= length - point");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        double_to_ascii(
            1.0,
            DtoaMode::DTOA_PRECISION,
            3,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_ge!(3, length, c"3 >= length");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        double_to_ascii(
            1.5,
            DtoaMode::DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_eq!(0, strcmp(c"15".as_ptr(), buffer.begin()), c"0 == strcmp(\"15\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        double_to_ascii(
            1.5,
            DtoaMode::DTOA_FIXED,
            10,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_ge!(10, length.wrapping_sub(point), c"10 >= length - point");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"15".as_ptr(), buffer.begin()), c"0 == strcmp(\"15\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        double_to_ascii(
            1.5,
            DtoaMode::DTOA_PRECISION,
            10,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_ge!(10, length, c"10 >= length");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"15".as_ptr(), buffer.begin()), c"0 == strcmp(\"15\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        let min_double: f64 = 5e-324;
        double_to_ascii(
            min_double,
            DtoaMode::DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_eq!(0, strcmp(c"5".as_ptr(), buffer.begin()), c"0 == strcmp(\"5\", buffer.begin())");
        check_eq!(-323, point, c"-323 == point");
        double_to_ascii(
            min_double,
            DtoaMode::DTOA_FIXED,
            5,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_ge!(5, length.wrapping_sub(point), c"5 >= length - point");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(rt::EMPTY.as_ptr(), buffer.begin()), c"0 == strcmp(\"\", buffer.begin())");
        check_ge!(-5, point, c"-5 >= point");
        double_to_ascii(
            min_double,
            DtoaMode::DTOA_PRECISION,
            5,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_ge!(5, length, c"5 >= length");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"49407".as_ptr(), buffer.begin()), c"0 == strcmp(\"49407\", buffer.begin())");
        check_eq!(-323, point, c"-323 == point");
        let max_double: f64 = f64::MAX;
        double_to_ascii(
            max_double,
            DtoaMode::DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_eq!(
            0,
            strcmp(c"17976931348623157".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"17976931348623157\", buffer.begin())"
        );
        check_eq!(309, point, c"309 == point");
        double_to_ascii(
            max_double,
            DtoaMode::DTOA_PRECISION,
            7,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_ge!(7, length, c"7 >= length");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"1797693".as_ptr(), buffer.begin()), c"0 == strcmp(\"1797693\", buffer.begin())");
        check_eq!(309, point, c"309 == point");
        double_to_ascii(
            4294967272.0,
            DtoaMode::DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_eq!(0, strcmp(c"4294967272".as_ptr(), buffer.begin()), c"0 == strcmp(\"4294967272\", buffer.begin())");
        check_eq!(10, point, c"10 == point");
        double_to_ascii(
            4294967272.0,
            DtoaMode::DTOA_FIXED,
            5,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_ge!(5, length.wrapping_sub(point), c"5 >= length - point");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"4294967272".as_ptr(), buffer.begin()), c"0 == strcmp(\"4294967272\", buffer.begin())");
        check_eq!(10, point, c"10 == point");
        double_to_ascii(
            4294967272.0,
            DtoaMode::DTOA_PRECISION,
            14,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_ge!(14, length, c"14 >= length");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"4294967272".as_ptr(), buffer.begin()), c"0 == strcmp(\"4294967272\", buffer.begin())");
        check_eq!(10, point, c"10 == point");
        double_to_ascii(
            4.1855804968213567e298,
            DtoaMode::DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_eq!(
            0,
            strcmp(c"4185580496821357".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"4185580496821357\", buffer.begin())"
        );
        check_eq!(299, point, c"299 == point");
        double_to_ascii(
            4.1855804968213567e298,
            DtoaMode::DTOA_PRECISION,
            20,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_ge!(20, length, c"20 >= length");
        trim_representation(buffer.begin());
        check_eq!(
            0,
            strcmp(c"41855804968213567225".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"41855804968213567225\", buffer.begin())"
        );
        check_eq!(299, point, c"299 == point");
        double_to_ascii(
            5.5626846462680035e-309,
            DtoaMode::DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_eq!(
            0,
            strcmp(c"5562684646268003".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"5562684646268003\", buffer.begin())"
        );
        check_eq!(-308, point, c"-308 == point");
        double_to_ascii(
            5.5626846462680035e-309,
            DtoaMode::DTOA_PRECISION,
            1,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_ge!(1, length, c"1 >= length");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"6".as_ptr(), buffer.begin()), c"0 == strcmp(\"6\", buffer.begin())");
        check_eq!(-308, point, c"-308 == point");
        double_to_ascii(
            -2147483648.0,
            DtoaMode::DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_eq!(1, sign, c"1 == sign");
        check_eq!(0, strcmp(c"2147483648".as_ptr(), buffer.begin()), c"0 == strcmp(\"2147483648\", buffer.begin())");
        check_eq!(10, point, c"10 == point");
        double_to_ascii(
            -2147483648.0,
            DtoaMode::DTOA_FIXED,
            2,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_ge!(2, length.wrapping_sub(point), c"2 >= length - point");
        trim_representation(buffer.begin());
        check_eq!(1, sign, c"1 == sign");
        check_eq!(0, strcmp(c"2147483648".as_ptr(), buffer.begin()), c"0 == strcmp(\"2147483648\", buffer.begin())");
        check_eq!(10, point, c"10 == point");
        double_to_ascii(
            -2147483648.0,
            DtoaMode::DTOA_PRECISION,
            5,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_ge!(5, length, c"5 >= length");
        trim_representation(buffer.begin());
        check_eq!(1, sign, c"1 == sign");
        check_eq!(0, strcmp(c"21475".as_ptr(), buffer.begin()), c"0 == strcmp(\"21475\", buffer.begin())");
        check_eq!(10, point, c"10 == point");
        double_to_ascii(
            -3.5844466002796428e+298,
            DtoaMode::DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_eq!(1, sign, c"1 == sign");
        check_eq!(
            0,
            strcmp(c"35844466002796428".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"35844466002796428\", buffer.begin())"
        );
        check_eq!(299, point, c"299 == point");
        double_to_ascii(
            -3.5844466002796428e+298,
            DtoaMode::DTOA_PRECISION,
            10,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_eq!(1, sign, c"1 == sign");
        check_ge!(10, length, c"10 >= length");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"35844466".as_ptr(), buffer.begin()), c"0 == strcmp(\"35844466\", buffer.begin())");
        check_eq!(299, point, c"299 == point");
        let smallest_normal64: usize = 0x0010_0000_0000_0000;
        let mut v = Double::from_usize(smallest_normal64).value();
        double_to_ascii(
            v,
            DtoaMode::DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_eq!(
            0,
            strcmp(c"22250738585072014".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"22250738585072014\", buffer.begin())"
        );
        check_eq!(-307, point, c"-307 == point");
        double_to_ascii(
            v,
            DtoaMode::DTOA_PRECISION,
            20,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_ge!(20, length, c"20 >= length");
        trim_representation(buffer.begin());
        check_eq!(
            0,
            strcmp(c"22250738585072013831".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"22250738585072013831\", buffer.begin())"
        );
        check_eq!(-307, point, c"-307 == point");
        let largest_denormal64: usize = 0x000F_FFFF_FFFF_FFFF;
        v = Double::from_usize(largest_denormal64).value();
        double_to_ascii(
            v,
            DtoaMode::DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_eq!(
            0,
            strcmp(c"2225073858507201".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"2225073858507201\", buffer.begin())"
        );
        check_eq!(-307, point, c"-307 == point");
        double_to_ascii(
            v,
            DtoaMode::DTOA_PRECISION,
            20,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_ge!(20, length, c"20 >= length");
        trim_representation(buffer.begin());
        check_eq!(
            0,
            strcmp(c"2225073858507200889".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"2225073858507200889\", buffer.begin())"
        );
        check_eq!(-307, point, c"-307 == point");
        double_to_ascii(
            4128420500802942e-24,
            DtoaMode::DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_eq!(0, sign, c"0 == sign");
        check_eq!(
            0,
            strcmp(c"4128420500802942".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"4128420500802942\", buffer.begin())"
        );
        check_eq!(-8, point, c"-8 == point");
        v = -3.9292015898194142585311918e-10;
        double_to_ascii(
            v,
            DtoaMode::DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_eq!(
            0,
            strcmp(c"39292015898194143".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"39292015898194143\", buffer.begin())"
        );
        v = 4194304.0;
        double_to_ascii(
            v,
            DtoaMode::DTOA_FIXED,
            5,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_ge!(5, length.wrapping_sub(point), c"5 >= length - point");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"4194304".as_ptr(), buffer.begin()), c"0 == strcmp(\"4194304\", buffer.begin())");
        v = 3.3161339052167390562200598e-237;
        double_to_ascii(
            v,
            DtoaMode::DTOA_PRECISION,
            19,
            <span<i8>>::from_r(buffer),
            &raw mut sign,
            &raw mut length,
            &raw mut point,
        );
        check_ge!(19, length, c"19 >= length");
        trim_representation(buffer.begin());
        check_eq!(
            0,
            strcmp(c"3316133905216739056".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"3316133905216739056\", buffer.begin())"
        );
        check_eq!(-236, point, c"-236 == point");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDtoaTestDtoaVariousDoublesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DtoaTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DtoaVariousDoubles".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/dtoa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    55,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/dtoa-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/dtoa-unittest.cc".as_ptr(),
                55,
            ),
            UniquePtrDtoaTestDtoaVariousDoublesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DtoaTestDtoaVariousDoublesTest>>(
                    TestFactoryImplVtable::<DtoaTestDtoaVariousDoublesTest>::new_dtoa_test_dtoa_various_doubles_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DtoaTestDtoaVariousDoublesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DTOA_TEST_DTOA_VARIOUS_DOUBLES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DtoaTestDtoaVariousDoublesTestVtable {
    pub destroy: unsafe fn(*mut DtoaTestDtoaVariousDoublesTest),
    pub delete: unsafe fn(*mut DtoaTestDtoaVariousDoublesTest),
    pub set_up: unsafe fn(*mut DtoaTestDtoaVariousDoublesTest),
    pub tear_down: unsafe fn(*mut DtoaTestDtoaVariousDoublesTest),
    pub test_body: unsafe fn(*mut DtoaTestDtoaVariousDoublesTest),
    pub setup: unsafe fn(*mut DtoaTestDtoaVariousDoublesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DTOA_TEST_DTOA_VARIOUS_DOUBLES_TEST_VTABLE: rt::Const<(rt::VTable<DtoaTestDtoaVariousDoublesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DtoaTestDtoaVariousDoublesTestVtable {
            destroy: DtoaTestDtoaVariousDoublesTest::destroy,
            delete: |p0| unsafe {
                DtoaTestDtoaVariousDoublesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DtoaTestDtoaVariousDoublesTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DtoaTestDtoaGayShortestTest {
    pub base: Test,
}

impl DtoaTestDtoaGayShortestTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(buffer_container, [i8; BUFFER_SIZE as usize]);
        let buffer = Vector::<i8>::with_data(buffer_container as *mut i8, BUFFER_SIZE as usize);
        let mut sign: i32 = 0;
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        let precomputed = precomputed_shortest_representations();
        let mut i: i32 = 0;
        while i < precomputed.length() {
            let current_test = *precomputed.index(i as usize);
            let v = current_test.v;
            double_to_ascii(
                v,
                DtoaMode::DTOA_SHORTEST,
                0,
                <span<i8>>::from_r(buffer),
                &raw mut sign,
                &raw mut length,
                &raw mut point,
            );
            // All precomputed numbers are positive.
            let _cmp = cmp_eq_impl_i32(0, sign);
            rt::check!(_cmp, v8_fatal, c"0 == sign");
            check_eq!(current_test.decimal_point, point, c"current_test.decimal_point == point");
            check_eq!(
                0,
                strcmp(current_test.representation, buffer.begin()),
                c"0 == strcmp(current_test.representation, buffer.begin())"
            );
            i += 1;
        }
    }
}

pub static DTOA_TEST_DTOA_GAY_SHORTEST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_dtoa_test_dtoa_gay_shortest_test_test_info() {
    *DTOA_TEST_DTOA_GAY_SHORTEST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDtoaTestDtoaGayShortestTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DtoaTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DtoaGayShortest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/dtoa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    260,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/dtoa-unittest.cc".as_ptr(),
                260,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/dtoa-unittest.cc".as_ptr(),
                260,
            ),
            UniquePtrDtoaTestDtoaGayShortestTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DtoaTestDtoaGayShortestTest>>(
                    TestFactoryImplVtable::<DtoaTestDtoaGayShortestTest>::new_dtoa_test_dtoa_gay_shortest_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DtoaTestDtoaGayShortestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DTOA_TEST_DTOA_GAY_SHORTEST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DtoaTestDtoaGayShortestTestVtable {
    pub destroy: unsafe fn(*mut DtoaTestDtoaGayShortestTest),
    pub delete: unsafe fn(*mut DtoaTestDtoaGayShortestTest),
    pub set_up: unsafe fn(*mut DtoaTestDtoaGayShortestTest),
    pub tear_down: unsafe fn(*mut DtoaTestDtoaGayShortestTest),
    pub test_body: unsafe fn(*mut DtoaTestDtoaGayShortestTest),
    pub setup: unsafe fn(*mut DtoaTestDtoaGayShortestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DTOA_TEST_DTOA_GAY_SHORTEST_TEST_VTABLE: rt::Const<(rt::VTable<DtoaTestDtoaGayShortestTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DtoaTestDtoaGayShortestTestVtable {
            destroy: DtoaTestDtoaGayShortestTest::destroy,
            delete: |p0| unsafe {
                DtoaTestDtoaGayShortestTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DtoaTestDtoaGayShortestTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DtoaTestDtoaGayFixedTest {
    pub base: Test,
}

impl DtoaTestDtoaGayFixedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(buffer_container, [i8; BUFFER_SIZE as usize]);
        let buffer = Vector::<i8>::with_data(buffer_container as *mut i8, BUFFER_SIZE as usize);
        let mut sign: i32 = 0;
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        let precomputed = precomputed_fixed_representations();
        let mut i: i32 = 0;
        while i < precomputed.length() {
            let current_test = *precomputed.index(i as usize);
            let v = current_test.v;
            let number_digits = current_test.number_digits;
            double_to_ascii(
                v,
                DtoaMode::DTOA_FIXED,
                number_digits,
                <span<i8>>::from_r(buffer),
                &raw mut sign,
                &raw mut length,
                &raw mut point,
            );
            // All precomputed numbers are positive.
            let _cmp = cmp_eq_impl_i32(0, sign);
            rt::check!(_cmp, v8_fatal, c"0 == sign");
            check_eq!(current_test.decimal_point, point, c"current_test.decimal_point == point");
            check_ge!(number_digits, length.wrapping_sub(point), c"number_digits >= length - point");
            trim_representation(buffer.begin());
            check_eq!(
                0,
                strcmp(current_test.representation, buffer.begin()),
                c"0 == strcmp(current_test.representation, buffer.begin())"
            );
            i += 1;
        }
    }
}

pub static DTOA_TEST_DTOA_GAY_FIXED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_dtoa_test_dtoa_gay_fixed_test_test_info() {
    *DTOA_TEST_DTOA_GAY_FIXED_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrDtoaTestDtoaGayFixedTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"DtoaTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"DtoaGayFixed".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/base/dtoa-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        279,
                    );
                    t_2.live()
                },
                get_type_id_test(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/base/dtoa-unittest.cc".as_ptr(),
                    279,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/base/dtoa-unittest.cc".as_ptr(),
                    279,
                ),
                UniquePtrDtoaTestDtoaGayFixedTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<DtoaTestDtoaGayFixedTest>>(
                        TestFactoryImplVtable::<DtoaTestDtoaGayFixedTest>::new_dtoa_test_dtoa_gay_fixed_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl DtoaTestDtoaGayFixedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DTOA_TEST_DTOA_GAY_FIXED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DtoaTestDtoaGayFixedTestVtable {
    pub destroy: unsafe fn(*mut DtoaTestDtoaGayFixedTest),
    pub delete: unsafe fn(*mut DtoaTestDtoaGayFixedTest),
    pub set_up: unsafe fn(*mut DtoaTestDtoaGayFixedTest),
    pub tear_down: unsafe fn(*mut DtoaTestDtoaGayFixedTest),
    pub test_body: unsafe fn(*mut DtoaTestDtoaGayFixedTest),
    pub setup: unsafe fn(*mut DtoaTestDtoaGayFixedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DTOA_TEST_DTOA_GAY_FIXED_TEST_VTABLE: rt::Const<(rt::VTable<DtoaTestDtoaGayFixedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DtoaTestDtoaGayFixedTestVtable {
            destroy: DtoaTestDtoaGayFixedTest::destroy,
            delete: |p0| unsafe {
                DtoaTestDtoaGayFixedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DtoaTestDtoaGayFixedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DtoaTestDtoaGayPrecisionTest {
    pub base: Test,
}

impl DtoaTestDtoaGayPrecisionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(buffer_container, [i8; BUFFER_SIZE as usize]);
        let buffer = Vector::<i8>::with_data(buffer_container as *mut i8, BUFFER_SIZE as usize);
        let mut sign: i32 = 0;
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        let precomputed = precomputed_precision_representations();
        let mut i: i32 = 0;
        while i < precomputed.length() {
            let current_test = *precomputed.index(i as usize);
            let v = current_test.v;
            let number_digits = current_test.number_digits;
            double_to_ascii(
                v,
                DtoaMode::DTOA_PRECISION,
                number_digits,
                <span<i8>>::from_r(buffer),
                &raw mut sign,
                &raw mut length,
                &raw mut point,
            );
            // All precomputed numbers are positive.
            let _cmp = cmp_eq_impl_i32(0, sign);
            rt::check!(_cmp, v8_fatal, c"0 == sign");
            check_eq!(current_test.decimal_point, point, c"current_test.decimal_point == point");
            check_ge!(number_digits, length, c"number_digits >= length");
            trim_representation(buffer.begin());
            check_eq!(
                0,
                strcmp(current_test.representation, buffer.begin()),
                c"0 == strcmp(current_test.representation, buffer.begin())"
            );
            i += 1;
        }
    }
}

pub static DTOA_TEST_DTOA_GAY_PRECISION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_dtoa_test_dtoa_gay_precision_test_test_info() {
    *DTOA_TEST_DTOA_GAY_PRECISION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDtoaTestDtoaGayPrecisionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DtoaTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DtoaGayPrecision".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/dtoa-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    301,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/dtoa-unittest.cc".as_ptr(),
                301,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/dtoa-unittest.cc".as_ptr(),
                301,
            ),
            UniquePtrDtoaTestDtoaGayPrecisionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DtoaTestDtoaGayPrecisionTest>>(
                    TestFactoryImplVtable::<DtoaTestDtoaGayPrecisionTest>::new_dtoa_test_dtoa_gay_precision_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DtoaTestDtoaGayPrecisionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DTOA_TEST_DTOA_GAY_PRECISION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DtoaTestDtoaGayPrecisionTestVtable {
    pub destroy: unsafe fn(*mut DtoaTestDtoaGayPrecisionTest),
    pub delete: unsafe fn(*mut DtoaTestDtoaGayPrecisionTest),
    pub set_up: unsafe fn(*mut DtoaTestDtoaGayPrecisionTest),
    pub tear_down: unsafe fn(*mut DtoaTestDtoaGayPrecisionTest),
    pub test_body: unsafe fn(*mut DtoaTestDtoaGayPrecisionTest),
    pub setup: unsafe fn(*mut DtoaTestDtoaGayPrecisionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DTOA_TEST_DTOA_GAY_PRECISION_TEST_VTABLE: rt::Const<(rt::VTable<DtoaTestDtoaGayPrecisionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DtoaTestDtoaGayPrecisionTestVtable {
            destroy: DtoaTestDtoaGayPrecisionTest::destroy,
            delete: |p0| unsafe {
                DtoaTestDtoaGayPrecisionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DtoaTestDtoaGayPrecisionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
