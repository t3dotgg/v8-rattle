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

use std::ptr;
use crate::imports::strcmp;
use crate::lib::memory::{
    UniquePtrBignumDtoaTestBignumDtoaGayFixedTest, UniquePtrBignumDtoaTestBignumDtoaGayPrecisionTest,
    UniquePtrBignumDtoaTestBignumDtoaGayShortestTest, UniquePtrBignumDtoaTestBignumDtoaVariousDoublesTest, allocator,
    make_unique,
};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::src::base::logging::{check_eq, check_ge};
use crate::src::base::numbers::bignum_dtoa::{BignumDtoaMode, bignum_dtoa};
use crate::src::base::numbers::double::Double;
use crate::src::base::vector::Vector;
use crate::test_::unittests::gay_fixed::precomputed_fixed_representations;
use crate::test_::unittests::gay_precision::precomputed_precision_representations;
use crate::test_::unittests::gay_shortest::precomputed_shortest_representations;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

/// Removes trailing '0' digits (modifies {representation}). Can create an empty
/// string if all digits are 0.
pub unsafe fn trim_representation(representation: Ptr<i8>) {
    let mut len: usize = rt::strlen(representation);
    while len > 0 && *representation.add(len - 1) as u8 == b'0' {
        len -= 1;
    }
    *representation.add(len).m() = 0;
}

pub const BUFFER_SIZE: i32 = 100;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumDtoaTestBignumDtoaVariousDoublesTest {
    pub base: Test,
}

rt::derives!(BignumDtoaTestBignumDtoaVariousDoublesTest, base: Test);

impl BignumDtoaTestBignumDtoaVariousDoublesTest {
    pub unsafe fn test_body(&self) {
        rt::local!(buffer_container, [i8; BUFFER_SIZE as usize]);
        let buffer = Vector::<i8>::with_data(buffer_container.cast(), BUFFER_SIZE as usize);
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        bignum_dtoa(1.0, BignumDtoaMode::BIGNUM_DTOA_SHORTEST, 0, span::from_value(buffer), length.p(), point.p());
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin().raw()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        bignum_dtoa(1.0, BignumDtoaMode::BIGNUM_DTOA_FIXED, 3, span::from_value(buffer), length.p(), point.p());
        check_ge!(3, length.wrapping_sub(point), c"3 >= length - point");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin().raw()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        bignum_dtoa(1.0, BignumDtoaMode::BIGNUM_DTOA_PRECISION, 3, span::from_value(buffer), length.p(), point.p());
        check_ge!(3, length, c"3 >= length");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin().raw()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        bignum_dtoa(1.5, BignumDtoaMode::BIGNUM_DTOA_SHORTEST, 0, span::from_value(buffer), length.p(), point.p());
        check_eq!(0, strcmp(c"15".as_ptr(), buffer.begin().raw()), c"0 == strcmp(\"15\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        bignum_dtoa(1.5, BignumDtoaMode::BIGNUM_DTOA_FIXED, 10, span::from_value(buffer), length.p(), point.p());
        check_ge!(10, length.wrapping_sub(point), c"10 >= length - point");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"15".as_ptr(), buffer.begin().raw()), c"0 == strcmp(\"15\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        bignum_dtoa(1.5, BignumDtoaMode::BIGNUM_DTOA_PRECISION, 10, span::from_value(buffer), length.p(), point.p());
        check_ge!(10, length, c"10 >= length");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"15".as_ptr(), buffer.begin().raw()), c"0 == strcmp(\"15\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        let min_double: f64 = 5e-324;
        bignum_dtoa(
            min_double,
            BignumDtoaMode::BIGNUM_DTOA_SHORTEST,
            0,
            span::from_value(buffer),
            length.p(),
            point.p(),
        );
        check_eq!(0, strcmp(c"5".as_ptr(), buffer.begin().raw()), c"0 == strcmp(\"5\", buffer.begin())");
        check_eq!(-323, point, c"-323 == point");
        bignum_dtoa(min_double, BignumDtoaMode::BIGNUM_DTOA_FIXED, 5, span::from_value(buffer), length.p(), point.p());
        check_ge!(5, length.wrapping_sub(point), c"5 >= length - point");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(rt::EMPTY.as_ptr(), buffer.begin().raw()), c"0 == strcmp(\"\", buffer.begin())");
        bignum_dtoa(
            min_double,
            BignumDtoaMode::BIGNUM_DTOA_PRECISION,
            5,
            span::from_value(buffer),
            length.p(),
            point.p(),
        );
        check_ge!(5, length, c"5 >= length");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"49407".as_ptr(), buffer.begin().raw()), c"0 == strcmp(\"49407\", buffer.begin())");
        check_eq!(-323, point, c"-323 == point");
        let max_double: f64 = f64::MAX;
        bignum_dtoa(
            max_double,
            BignumDtoaMode::BIGNUM_DTOA_SHORTEST,
            0,
            span::from_value(buffer),
            length.p(),
            point.p(),
        );
        check_eq!(
            0,
            strcmp(c"17976931348623157".as_ptr(), buffer.begin().raw()),
            c"0 == strcmp(\"17976931348623157\", buffer.begin())"
        );
        check_eq!(309, point, c"309 == point");
        bignum_dtoa(
            max_double,
            BignumDtoaMode::BIGNUM_DTOA_PRECISION,
            7,
            span::from_value(buffer),
            length.p(),
            point.p(),
        );
        check_ge!(7, length, c"7 >= length");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"1797693".as_ptr(), buffer.begin().raw()), c"0 == strcmp(\"1797693\", buffer.begin())");
        check_eq!(309, point, c"309 == point");
        bignum_dtoa(
            4294967272.0,
            BignumDtoaMode::BIGNUM_DTOA_SHORTEST,
            0,
            span::from_value(buffer),
            length.p(),
            point.p(),
        );
        check_eq!(
            0,
            strcmp(c"4294967272".as_ptr(), buffer.begin().raw()),
            c"0 == strcmp(\"4294967272\", buffer.begin())"
        );
        check_eq!(10, point, c"10 == point");
        bignum_dtoa(
            4294967272.0,
            BignumDtoaMode::BIGNUM_DTOA_FIXED,
            5,
            span::from_value(buffer),
            length.p(),
            point.p(),
        );
        check_eq!(
            0,
            strcmp(c"429496727200000".as_ptr(), buffer.begin().raw()),
            c"0 == strcmp(\"429496727200000\", buffer.begin())"
        );
        check_eq!(10, point, c"10 == point");
        bignum_dtoa(
            4294967272.0,
            BignumDtoaMode::BIGNUM_DTOA_PRECISION,
            14,
            span::from_value(buffer),
            length.p(),
            point.p(),
        );
        check_ge!(14, length, c"14 >= length");
        trim_representation(buffer.begin());
        check_eq!(
            0,
            strcmp(c"4294967272".as_ptr(), buffer.begin().raw()),
            c"0 == strcmp(\"4294967272\", buffer.begin())"
        );
        check_eq!(10, point, c"10 == point");
        bignum_dtoa(
            4.1855804968213567e298,
            BignumDtoaMode::BIGNUM_DTOA_SHORTEST,
            0,
            span::from_value(buffer),
            length.p(),
            point.p(),
        );
        check_eq!(
            0,
            strcmp(c"4185580496821357".as_ptr(), buffer.begin().raw()),
            c"0 == strcmp(\"4185580496821357\", buffer.begin())"
        );
        check_eq!(299, point, c"299 == point");
        bignum_dtoa(
            4.1855804968213567e298,
            BignumDtoaMode::BIGNUM_DTOA_PRECISION,
            20,
            span::from_value(buffer),
            length.p(),
            point.p(),
        );
        check_ge!(20, length, c"20 >= length");
        trim_representation(buffer.begin());
        check_eq!(
            0,
            strcmp(c"41855804968213567225".as_ptr(), buffer.begin().raw()),
            c"0 == strcmp(\"41855804968213567225\", buffer.begin())"
        );
        check_eq!(299, point, c"299 == point");
        bignum_dtoa(
            5.5626846462680035e-309,
            BignumDtoaMode::BIGNUM_DTOA_SHORTEST,
            0,
            span::from_value(buffer),
            length.p(),
            point.p(),
        );
        check_eq!(
            0,
            strcmp(c"5562684646268003".as_ptr(), buffer.begin().raw()),
            c"0 == strcmp(\"5562684646268003\", buffer.begin())"
        );
        check_eq!(-308, point, c"-308 == point");
        bignum_dtoa(
            5.5626846462680035e-309,
            BignumDtoaMode::BIGNUM_DTOA_PRECISION,
            1,
            span::from_value(buffer),
            length.p(),
            point.p(),
        );
        check_ge!(1, length, c"1 >= length");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"6".as_ptr(), buffer.begin().raw()), c"0 == strcmp(\"6\", buffer.begin())");
        check_eq!(-308, point, c"-308 == point");
        bignum_dtoa(
            2147483648.0,
            BignumDtoaMode::BIGNUM_DTOA_SHORTEST,
            0,
            span::from_value(buffer),
            length.p(),
            point.p(),
        );
        check_eq!(
            0,
            strcmp(c"2147483648".as_ptr(), buffer.begin().raw()),
            c"0 == strcmp(\"2147483648\", buffer.begin())"
        );
        check_eq!(10, point, c"10 == point");
        bignum_dtoa(
            2147483648.0,
            BignumDtoaMode::BIGNUM_DTOA_FIXED,
            2,
            span::from_value(buffer),
            length.p(),
            point.p(),
        );
        check_ge!(2, length.wrapping_sub(point), c"2 >= length - point");
        trim_representation(buffer.begin());
        check_eq!(
            0,
            strcmp(c"2147483648".as_ptr(), buffer.begin().raw()),
            c"0 == strcmp(\"2147483648\", buffer.begin())"
        );
        check_eq!(10, point, c"10 == point");
        bignum_dtoa(
            2147483648.0,
            BignumDtoaMode::BIGNUM_DTOA_PRECISION,
            5,
            span::from_value(buffer),
            length.p(),
            point.p(),
        );
        check_ge!(5, length, c"5 >= length");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"21475".as_ptr(), buffer.begin().raw()), c"0 == strcmp(\"21475\", buffer.begin())");
        check_eq!(10, point, c"10 == point");
        bignum_dtoa(
            3.5844466002796428e+298,
            BignumDtoaMode::BIGNUM_DTOA_SHORTEST,
            0,
            span::from_value(buffer),
            length.p(),
            point.p(),
        );
        check_eq!(
            0,
            strcmp(c"35844466002796428".as_ptr(), buffer.begin().raw()),
            c"0 == strcmp(\"35844466002796428\", buffer.begin())"
        );
        check_eq!(299, point, c"299 == point");
        bignum_dtoa(
            3.5844466002796428e+298,
            BignumDtoaMode::BIGNUM_DTOA_PRECISION,
            10,
            span::from_value(buffer),
            length.p(),
            point.p(),
        );
        check_ge!(10, length, c"10 >= length");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"35844466".as_ptr(), buffer.begin().raw()), c"0 == strcmp(\"35844466\", buffer.begin())");
        check_eq!(299, point, c"299 == point");
        let smallest_normal64: usize = 0x0010_0000_0000_0000;
        let mut v = Double::from_usize(smallest_normal64).value();
        bignum_dtoa(v, BignumDtoaMode::BIGNUM_DTOA_SHORTEST, 0, span::from_value(buffer), length.p(), point.p());
        check_eq!(
            0,
            strcmp(c"22250738585072014".as_ptr(), buffer.begin().raw()),
            c"0 == strcmp(\"22250738585072014\", buffer.begin())"
        );
        check_eq!(-307, point, c"-307 == point");
        bignum_dtoa(v, BignumDtoaMode::BIGNUM_DTOA_PRECISION, 20, span::from_value(buffer), length.p(), point.p());
        check_ge!(20, length, c"20 >= length");
        trim_representation(buffer.begin());
        check_eq!(
            0,
            strcmp(c"22250738585072013831".as_ptr(), buffer.begin().raw()),
            c"0 == strcmp(\"22250738585072013831\", buffer.begin())"
        );
        check_eq!(-307, point, c"-307 == point");
        let largest_denormal64: usize = 0x000F_FFFF_FFFF_FFFF;
        v = Double::from_usize(largest_denormal64).value();
        bignum_dtoa(v, BignumDtoaMode::BIGNUM_DTOA_SHORTEST, 0, span::from_value(buffer), length.p(), point.p());
        check_eq!(
            0,
            strcmp(c"2225073858507201".as_ptr(), buffer.begin().raw()),
            c"0 == strcmp(\"2225073858507201\", buffer.begin())"
        );
        check_eq!(-307, point, c"-307 == point");
        bignum_dtoa(v, BignumDtoaMode::BIGNUM_DTOA_PRECISION, 20, span::from_value(buffer), length.p(), point.p());
        check_ge!(20, length, c"20 >= length");
        trim_representation(buffer.begin());
        check_eq!(
            0,
            strcmp(c"2225073858507200889".as_ptr(), buffer.begin().raw()),
            c"0 == strcmp(\"2225073858507200889\", buffer.begin())"
        );
        check_eq!(-307, point, c"-307 == point");
        bignum_dtoa(
            4128420500802942e-24,
            BignumDtoaMode::BIGNUM_DTOA_SHORTEST,
            0,
            span::from_value(buffer),
            length.p(),
            point.p(),
        );
        check_eq!(
            0,
            strcmp(c"4128420500802942".as_ptr(), buffer.begin().raw()),
            c"0 == strcmp(\"4128420500802942\", buffer.begin())"
        );
        check_eq!(-8, point, c"-8 == point");
        v = 3.9292015898194142585311918e-10;
        bignum_dtoa(v, BignumDtoaMode::BIGNUM_DTOA_SHORTEST, 0, span::from_value(buffer), length.p(), point.p());
        check_eq!(
            0,
            strcmp(c"39292015898194143".as_ptr(), buffer.begin().raw()),
            c"0 == strcmp(\"39292015898194143\", buffer.begin())"
        );
        v = 4194304.0;
        bignum_dtoa(v, BignumDtoaMode::BIGNUM_DTOA_FIXED, 5, span::from_value(buffer), length.p(), point.p());
        check_ge!(5, length.wrapping_sub(point), c"5 >= length - point");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"4194304".as_ptr(), buffer.begin().raw()), c"0 == strcmp(\"4194304\", buffer.begin())");
        v = 3.3161339052167390562200598e-237;
        bignum_dtoa(v, BignumDtoaMode::BIGNUM_DTOA_PRECISION, 19, span::from_value(buffer), length.p(), point.p());
        check_ge!(19, length, c"19 >= length");
        trim_representation(buffer.begin());
        check_eq!(
            0,
            strcmp(c"3316133905216739056".as_ptr(), buffer.begin().raw()),
            c"0 == strcmp(\"3316133905216739056\", buffer.begin())"
        );
        check_eq!(-236, point, c"-236 == point");
        v = 7.9885183916008099497815232e+191;
        bignum_dtoa(v, BignumDtoaMode::BIGNUM_DTOA_PRECISION, 4, span::from_value(buffer), length.p(), point.p());
        check_ge!(4, length, c"4 >= length");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"7989".as_ptr(), buffer.begin().raw()), c"0 == strcmp(\"7989\", buffer.begin())");
        check_eq!(192, point, c"192 == point");
        v = 1.0000000000000012800000000e+17;
        bignum_dtoa(v, BignumDtoaMode::BIGNUM_DTOA_FIXED, 1, span::from_value(buffer), length.p(), point.p());
        check_ge!(1, length.wrapping_sub(point), c"1 >= length - point");
        trim_representation(buffer.begin());
        check_eq!(
            0,
            strcmp(c"100000000000000128".as_ptr(), buffer.begin().raw()),
            c"0 == strcmp(\"100000000000000128\", buffer.begin())"
        );
        check_eq!(18, point, c"18 == point");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BignumDtoaTest".p(), rt::zeroed!(allocator<i8>))).0), c"BignumDtoaVariousDoubles".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/bignum-dtoa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 55)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bignum-dtoa-unittest.cc".p(), 55), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/bignum-dtoa-unittest.cc".p(), 55), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBignumDtoaTestBignumDtoaVariousDoublesTest>(TestFactoryImpl::<BignumDtoaTestBignumDtoaVariousDoublesTest>::new_bignum_dtoa_test_bignum_dtoa_various_doubles_test())).0).release().cast())
    };
}

impl BignumDtoaTestBignumDtoaVariousDoublesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BIGNUM_DTOA_TEST_BIGNUM_DTOA_VARIOUS_DOUBLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumDtoaTestBignumDtoaVariousDoublesTestVtable {
    pub destroy: unsafe fn(*mut BignumDtoaTestBignumDtoaVariousDoublesTest),
    pub delete: unsafe fn(*mut BignumDtoaTestBignumDtoaVariousDoublesTest),
    pub set_up: unsafe fn(*mut BignumDtoaTestBignumDtoaVariousDoublesTest),
    pub tear_down: unsafe fn(*mut BignumDtoaTestBignumDtoaVariousDoublesTest),
    pub test_body: unsafe fn(*mut BignumDtoaTestBignumDtoaVariousDoublesTest),
    pub setup: unsafe fn(*mut BignumDtoaTestBignumDtoaVariousDoublesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIGNUM_DTOA_TEST_BIGNUM_DTOA_VARIOUS_DOUBLES_TEST_VTABLE: rt::Const<(
    rt::VTable<BignumDtoaTestBignumDtoaVariousDoublesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BignumDtoaTestBignumDtoaVariousDoublesTestVtable {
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
pub struct BignumDtoaTestBignumDtoaGayShortestTest {
    pub base: Test,
}

rt::derives!(BignumDtoaTestBignumDtoaGayShortestTest, base: Test);

impl BignumDtoaTestBignumDtoaGayShortestTest {
    pub unsafe fn test_body(&self) {
        rt::local!(buffer_container, [i8; BUFFER_SIZE as usize]);
        let buffer = Vector::<i8>::with_data(buffer_container.cast(), BUFFER_SIZE as usize);
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        let precomputed = precomputed_shortest_representations();
        let mut i: i32 = 0;
        while i < precomputed.length() {
            let current_test = *precomputed.index(i as usize);
            let v = current_test.v;
            bignum_dtoa(v, BignumDtoaMode::BIGNUM_DTOA_SHORTEST, 0, span::from_value(buffer), length.p(), point.p());
            check_eq!(current_test.decimal_point, point, c"current_test.decimal_point == point");
            check_eq!(
                0,
                strcmp(current_test.representation.raw(), buffer.begin().raw()),
                c"0 == strcmp(current_test.representation, buffer.begin())"
            );
            i += 1;
        }
    }
}

pub static BIGNUM_DTOA_TEST_BIGNUM_DTOA_GAY_SHORTEST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bignum_dtoa_test_bignum_dtoa_gay_shortest_test_test_info() {
    *BIGNUM_DTOA_TEST_BIGNUM_DTOA_GAY_SHORTEST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BignumDtoaTest".p(), rt::zeroed!(allocator<i8>))).0), c"BignumDtoaGayShortest".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/bignum-dtoa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 247)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bignum-dtoa-unittest.cc".p(), 247), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/bignum-dtoa-unittest.cc".p(), 247), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBignumDtoaTestBignumDtoaGayShortestTest>(TestFactoryImpl::<BignumDtoaTestBignumDtoaGayShortestTest>::new_bignum_dtoa_test_bignum_dtoa_gay_shortest_test())).0).release().cast())
    };
}

impl BignumDtoaTestBignumDtoaGayShortestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BIGNUM_DTOA_TEST_BIGNUM_DTOA_GAY_SHORTEST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumDtoaTestBignumDtoaGayShortestTestVtable {
    pub destroy: unsafe fn(*mut BignumDtoaTestBignumDtoaGayShortestTest),
    pub delete: unsafe fn(*mut BignumDtoaTestBignumDtoaGayShortestTest),
    pub set_up: unsafe fn(*mut BignumDtoaTestBignumDtoaGayShortestTest),
    pub tear_down: unsafe fn(*mut BignumDtoaTestBignumDtoaGayShortestTest),
    pub test_body: unsafe fn(*mut BignumDtoaTestBignumDtoaGayShortestTest),
    pub setup: unsafe fn(*mut BignumDtoaTestBignumDtoaGayShortestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIGNUM_DTOA_TEST_BIGNUM_DTOA_GAY_SHORTEST_TEST_VTABLE: rt::Const<(
    rt::VTable<BignumDtoaTestBignumDtoaGayShortestTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BignumDtoaTestBignumDtoaGayShortestTestVtable {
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
pub struct BignumDtoaTestBignumDtoaGayFixedTest {
    pub base: Test,
}

rt::derives!(BignumDtoaTestBignumDtoaGayFixedTest, base: Test);

impl BignumDtoaTestBignumDtoaGayFixedTest {
    pub unsafe fn test_body(&self) {
        rt::local!(buffer_container, [i8; BUFFER_SIZE as usize]);
        let buffer = Vector::<i8>::with_data(buffer_container.cast(), BUFFER_SIZE as usize);
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        let precomputed = precomputed_fixed_representations();
        let mut i: i32 = 0;
        while i < precomputed.length() {
            let current_test = *precomputed.index(i as usize);
            let v = current_test.v;
            let number_digits = current_test.number_digits;
            bignum_dtoa(
                v,
                BignumDtoaMode::BIGNUM_DTOA_FIXED,
                number_digits,
                span::from_value(buffer),
                length.p(),
                point.p(),
            );
            check_eq!(current_test.decimal_point, point, c"current_test.decimal_point == point");
            check_ge!(number_digits, length.wrapping_sub(point), c"number_digits >= length - point");
            trim_representation(buffer.begin());
            check_eq!(
                0,
                strcmp(current_test.representation.raw(), buffer.begin().raw()),
                c"0 == strcmp(current_test.representation, buffer.begin())"
            );
            i += 1;
        }
    }
}

pub static BIGNUM_DTOA_TEST_BIGNUM_DTOA_GAY_FIXED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bignum_dtoa_test_bignum_dtoa_gay_fixed_test_test_info() {
    *BIGNUM_DTOA_TEST_BIGNUM_DTOA_GAY_FIXED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BignumDtoaTest".p(), rt::zeroed!(allocator<i8>))).0), c"BignumDtoaGayFixed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/bignum-dtoa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 264)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bignum-dtoa-unittest.cc".p(), 264), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/bignum-dtoa-unittest.cc".p(), 264), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBignumDtoaTestBignumDtoaGayFixedTest>(TestFactoryImpl::<BignumDtoaTestBignumDtoaGayFixedTest>::new_bignum_dtoa_test_bignum_dtoa_gay_fixed_test())).0).release().cast())
    };
}

impl BignumDtoaTestBignumDtoaGayFixedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BIGNUM_DTOA_TEST_BIGNUM_DTOA_GAY_FIXED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumDtoaTestBignumDtoaGayFixedTestVtable {
    pub destroy: unsafe fn(*mut BignumDtoaTestBignumDtoaGayFixedTest),
    pub delete: unsafe fn(*mut BignumDtoaTestBignumDtoaGayFixedTest),
    pub set_up: unsafe fn(*mut BignumDtoaTestBignumDtoaGayFixedTest),
    pub tear_down: unsafe fn(*mut BignumDtoaTestBignumDtoaGayFixedTest),
    pub test_body: unsafe fn(*mut BignumDtoaTestBignumDtoaGayFixedTest),
    pub setup: unsafe fn(*mut BignumDtoaTestBignumDtoaGayFixedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIGNUM_DTOA_TEST_BIGNUM_DTOA_GAY_FIXED_TEST_VTABLE: rt::Const<(
    rt::VTable<BignumDtoaTestBignumDtoaGayFixedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BignumDtoaTestBignumDtoaGayFixedTestVtable {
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
pub struct BignumDtoaTestBignumDtoaGayPrecisionTest {
    pub base: Test,
}

rt::derives!(BignumDtoaTestBignumDtoaGayPrecisionTest, base: Test);

impl BignumDtoaTestBignumDtoaGayPrecisionTest {
    pub unsafe fn test_body(&self) {
        rt::local!(buffer_container, [i8; BUFFER_SIZE as usize]);
        let buffer = Vector::<i8>::with_data(buffer_container.cast(), BUFFER_SIZE as usize);
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        let precomputed = precomputed_precision_representations();
        let mut i: i32 = 0;
        while i < precomputed.length() {
            let current_test = *precomputed.index(i as usize);
            let v = current_test.v;
            let number_digits = current_test.number_digits;
            bignum_dtoa(
                v,
                BignumDtoaMode::BIGNUM_DTOA_PRECISION,
                number_digits,
                span::from_value(buffer),
                length.p(),
                point.p(),
            );
            check_eq!(current_test.decimal_point, point, c"current_test.decimal_point == point");
            check_ge!(number_digits, length, c"number_digits >= length");
            trim_representation(buffer.begin());
            check_eq!(
                0,
                strcmp(current_test.representation.raw(), buffer.begin().raw()),
                c"0 == strcmp(current_test.representation, buffer.begin())"
            );
            i += 1;
        }
    }
}

pub static BIGNUM_DTOA_TEST_BIGNUM_DTOA_GAY_PRECISION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bignum_dtoa_test_bignum_dtoa_gay_precision_test_test_info() {
    *BIGNUM_DTOA_TEST_BIGNUM_DTOA_GAY_PRECISION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BignumDtoaTest".p(), rt::zeroed!(allocator<i8>))).0), c"BignumDtoaGayPrecision".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/bignum-dtoa-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 284)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/bignum-dtoa-unittest.cc".p(), 284), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/bignum-dtoa-unittest.cc".p(), 284), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBignumDtoaTestBignumDtoaGayPrecisionTest>(TestFactoryImpl::<BignumDtoaTestBignumDtoaGayPrecisionTest>::new_bignum_dtoa_test_bignum_dtoa_gay_precision_test())).0).release().cast())
    };
}

impl BignumDtoaTestBignumDtoaGayPrecisionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BIGNUM_DTOA_TEST_BIGNUM_DTOA_GAY_PRECISION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BignumDtoaTestBignumDtoaGayPrecisionTestVtable {
    pub destroy: unsafe fn(*mut BignumDtoaTestBignumDtoaGayPrecisionTest),
    pub delete: unsafe fn(*mut BignumDtoaTestBignumDtoaGayPrecisionTest),
    pub set_up: unsafe fn(*mut BignumDtoaTestBignumDtoaGayPrecisionTest),
    pub tear_down: unsafe fn(*mut BignumDtoaTestBignumDtoaGayPrecisionTest),
    pub test_body: unsafe fn(*mut BignumDtoaTestBignumDtoaGayPrecisionTest),
    pub setup: unsafe fn(*mut BignumDtoaTestBignumDtoaGayPrecisionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIGNUM_DTOA_TEST_BIGNUM_DTOA_GAY_PRECISION_TEST_VTABLE: rt::Const<(
    rt::VTable<BignumDtoaTestBignumDtoaGayPrecisionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BignumDtoaTestBignumDtoaGayPrecisionTestVtable {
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
