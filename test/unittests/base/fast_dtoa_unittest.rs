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
use crate::lib::memory::{
    UniquePtrFastDtoaTestFastDtoaGayPrecisionTest, UniquePtrFastDtoaTestFastDtoaGayShortestTest,
    UniquePtrFastDtoaTestFastDtoaPrecisionVariousDoublesTest, UniquePtrFastDtoaTestFastDtoaShortestVariousDoublesTest,
    allocator, make_unique,
};
use crate::lib::span::span;
use crate::lib::string::basic_string;
use crate::src::base::logging::{check, check_4, check_eq, check_ge, v8_fatal};
use crate::src::base::numbers::double::Double;
use crate::src::base::numbers::fast_dtoa::{FAST_DTOA_MAXIMAL_LENGTH, FastDtoaMode, fast_dtoa};
use crate::src::base::vector::Vector;
use crate::src::copies::base::logging::cmp_ge_impl_i32;
use crate::test_::unittests::copies::src::base::logging::cmp_gt_impl_f64;
use crate::test_::unittests::gay_precision::precomputed_precision_representations;
use crate::test_::unittests::gay_shortest::precomputed_shortest_representations;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub const BUFFER_SIZE: i32 = 100;

/// Removes trailing '0' digits (modifies {representation}). Can create an empty
/// string if all digits are 0.
pub unsafe fn trim_representation(representation: *mut i8) {
    let mut len: usize = rt::strlen(representation);
    while len > 0 && *representation.add(len - 1) as u8 == b'0' {
        len -= 1;
    }
    *representation.add(len) = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastDtoaTestFastDtoaShortestVariousDoublesTest {
    pub base: Test,
}

impl FastDtoaTestFastDtoaShortestVariousDoublesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(buffer_container, [i8; BUFFER_SIZE as usize]);
        let buffer = Vector::<i8>::with_data(buffer_container as *mut i8, BUFFER_SIZE as usize);
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        let min_double: f64 = 5e-324;
        let mut status = fast_dtoa(
            min_double,
            FastDtoaMode::FAST_DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        check_4!(status, c"status");
        check_eq!(0, strcmp(c"5".as_ptr(), buffer.begin()), c"0 == strcmp(\"5\", buffer.begin())");
        check_eq!(-323, point, c"-323 == point");
        let max_double: f64 = f64::MAX;
        status = fast_dtoa(
            max_double,
            FastDtoaMode::FAST_DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        check_4!(status, c"status");
        check_eq!(
            0,
            strcmp(c"17976931348623157".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"17976931348623157\", buffer.begin())"
        );
        check_eq!(309, point, c"309 == point");
        status = fast_dtoa(
            4294967272.0,
            FastDtoaMode::FAST_DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        check_4!(status, c"status");
        check_eq!(0, strcmp(c"4294967272".as_ptr(), buffer.begin()), c"0 == strcmp(\"4294967272\", buffer.begin())");
        check_eq!(10, point, c"10 == point");
        status = fast_dtoa(
            4.1855804968213567e298,
            FastDtoaMode::FAST_DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        check_4!(status, c"status");
        check_eq!(
            0,
            strcmp(c"4185580496821357".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"4185580496821357\", buffer.begin())"
        );
        check_eq!(299, point, c"299 == point");
        status = fast_dtoa(
            5.5626846462680035e-309,
            FastDtoaMode::FAST_DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        check_4!(status, c"status");
        check_eq!(
            0,
            strcmp(c"5562684646268003".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"5562684646268003\", buffer.begin())"
        );
        check_eq!(-308, point, c"-308 == point");
        status = fast_dtoa(
            2147483648.0,
            FastDtoaMode::FAST_DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        check_4!(status, c"status");
        check_eq!(0, strcmp(c"2147483648".as_ptr(), buffer.begin()), c"0 == strcmp(\"2147483648\", buffer.begin())");
        check_eq!(10, point, c"10 == point");
        status = fast_dtoa(
            3.5844466002796428e+298,
            FastDtoaMode::FAST_DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        if status != 0 {
            // Not all fast_dtoa variants manage to compute this number.
            check_eq!(
                0,
                strcmp(c"35844466002796428".as_ptr(), buffer.begin()),
                c"0 == strcmp(\"35844466002796428\", buffer.begin())"
            );
            check_eq!(299, point, c"299 == point");
        }
        let smallest_normal64: usize = 0x0010_0000_0000_0000;
        let mut v = Double::from_usize(smallest_normal64).value();
        status = fast_dtoa(
            v,
            FastDtoaMode::FAST_DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        if status != 0 {
            check_eq!(
                0,
                strcmp(c"22250738585072014".as_ptr(), buffer.begin()),
                c"0 == strcmp(\"22250738585072014\", buffer.begin())"
            );
            check_eq!(-307, point, c"-307 == point");
        }
        let largest_denormal64: usize = 0x000F_FFFF_FFFF_FFFF;
        v = Double::from_usize(largest_denormal64).value();
        status = fast_dtoa(
            v,
            FastDtoaMode::FAST_DTOA_SHORTEST,
            0,
            <span<i8>>::from_r(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        if status != 0 {
            check_eq!(
                0,
                strcmp(c"2225073858507201".as_ptr(), buffer.begin()),
                c"0 == strcmp(\"2225073858507201\", buffer.begin())"
            );
            check_eq!(-307, point, c"-307 == point");
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFastDtoaTestFastDtoaShortestVariousDoublesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FastDtoaTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FastDtoaShortestVariousDoubles".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/fast-dtoa-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/fast-dtoa-unittest.cc".as_ptr(),
                54,
            ),
            UniquePtrFastDtoaTestFastDtoaShortestVariousDoublesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FastDtoaTestFastDtoaShortestVariousDoublesTest>>(TestFactoryImplVtable::<FastDtoaTestFastDtoaShortestVariousDoublesTest>::new_fast_dtoa_test_fast_dtoa_shortest_various_doubles_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FastDtoaTestFastDtoaShortestVariousDoublesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const FAST_DTOA_TEST_FAST_DTOA_SHORTEST_VARIOUS_DOUBLES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastDtoaTestFastDtoaShortestVariousDoublesTestVtable {
    pub destroy: unsafe fn(*mut FastDtoaTestFastDtoaShortestVariousDoublesTest),
    pub delete: unsafe fn(*mut FastDtoaTestFastDtoaShortestVariousDoublesTest),
    pub set_up: unsafe fn(*mut FastDtoaTestFastDtoaShortestVariousDoublesTest),
    pub tear_down: unsafe fn(*mut FastDtoaTestFastDtoaShortestVariousDoublesTest),
    pub test_body: unsafe fn(*mut FastDtoaTestFastDtoaShortestVariousDoublesTest),
    pub setup: unsafe fn(*mut FastDtoaTestFastDtoaShortestVariousDoublesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FAST_DTOA_TEST_FAST_DTOA_SHORTEST_VARIOUS_DOUBLES_TEST_VTABLE: rt::Const<(
    rt::VTable<FastDtoaTestFastDtoaShortestVariousDoublesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FastDtoaTestFastDtoaShortestVariousDoublesTestVtable {
        destroy: FastDtoaTestFastDtoaShortestVariousDoublesTest::destroy,
        delete: |p0| unsafe {
            FastDtoaTestFastDtoaShortestVariousDoublesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FastDtoaTestFastDtoaShortestVariousDoublesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastDtoaTestFastDtoaPrecisionVariousDoublesTest {
    pub base: Test,
}

impl FastDtoaTestFastDtoaPrecisionVariousDoublesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(buffer_container, [i8; BUFFER_SIZE as usize]);
        let buffer = Vector::<i8>::with_data(buffer_container as *mut i8, BUFFER_SIZE as usize);
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        let mut status = fast_dtoa(
            1.0,
            FastDtoaMode::FAST_DTOA_PRECISION,
            3,
            <span<i8>>::from_r(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        check_4!(status, c"status");
        check_ge!(3, length, c"3 >= length");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        status = fast_dtoa(
            1.5,
            FastDtoaMode::FAST_DTOA_PRECISION,
            10,
            <span<i8>>::from_r(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        if status != 0 {
            check_ge!(10, length, c"10 >= length");
            trim_representation(buffer.begin());
            check_eq!(0, strcmp(c"15".as_ptr(), buffer.begin()), c"0 == strcmp(\"15\", buffer.begin())");
            check_eq!(1, point, c"1 == point");
        }
        let min_double: f64 = 5e-324;
        status = fast_dtoa(
            min_double,
            FastDtoaMode::FAST_DTOA_PRECISION,
            5,
            <span<i8>>::from_r(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        check_4!(status, c"status");
        check_eq!(0, strcmp(c"49407".as_ptr(), buffer.begin()), c"0 == strcmp(\"49407\", buffer.begin())");
        check_eq!(-323, point, c"-323 == point");
        let max_double: f64 = f64::MAX;
        status = fast_dtoa(
            max_double,
            FastDtoaMode::FAST_DTOA_PRECISION,
            7,
            <span<i8>>::from_r(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        check_4!(status, c"status");
        check_eq!(0, strcmp(c"1797693".as_ptr(), buffer.begin()), c"0 == strcmp(\"1797693\", buffer.begin())");
        check_eq!(309, point, c"309 == point");
        status = fast_dtoa(
            4294967272.0,
            FastDtoaMode::FAST_DTOA_PRECISION,
            14,
            <span<i8>>::from_r(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        if status != 0 {
            check_ge!(14, length, c"14 >= length");
            trim_representation(buffer.begin());
            check_eq!(
                0,
                strcmp(c"4294967272".as_ptr(), buffer.begin()),
                c"0 == strcmp(\"4294967272\", buffer.begin())"
            );
            check_eq!(10, point, c"10 == point");
        }
        status = fast_dtoa(
            4.1855804968213567e298,
            FastDtoaMode::FAST_DTOA_PRECISION,
            17,
            <span<i8>>::from_r(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        check_4!(status, c"status");
        check_eq!(
            0,
            strcmp(c"41855804968213567".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"41855804968213567\", buffer.begin())"
        );
        check_eq!(299, point, c"299 == point");
        status = fast_dtoa(
            5.5626846462680035e-309,
            FastDtoaMode::FAST_DTOA_PRECISION,
            1,
            <span<i8>>::from_r(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        check_4!(status, c"status");
        check_eq!(0, strcmp(c"6".as_ptr(), buffer.begin()), c"0 == strcmp(\"6\", buffer.begin())");
        check_eq!(-308, point, c"-308 == point");
        status = fast_dtoa(
            2147483648.0,
            FastDtoaMode::FAST_DTOA_PRECISION,
            5,
            <span<i8>>::from_r(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        check_4!(status, c"status");
        check_eq!(0, strcmp(c"21475".as_ptr(), buffer.begin()), c"0 == strcmp(\"21475\", buffer.begin())");
        check_eq!(10, point, c"10 == point");
        status = fast_dtoa(
            3.5844466002796428e+298,
            FastDtoaMode::FAST_DTOA_PRECISION,
            10,
            <span<i8>>::from_r(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        check_4!(status, c"status");
        check_ge!(10, length, c"10 >= length");
        trim_representation(buffer.begin());
        check_eq!(0, strcmp(c"35844466".as_ptr(), buffer.begin()), c"0 == strcmp(\"35844466\", buffer.begin())");
        check_eq!(299, point, c"299 == point");
        let smallest_normal64: usize = 0x0010_0000_0000_0000;
        let mut v = Double::from_usize(smallest_normal64).value();
        status = fast_dtoa(
            v,
            FastDtoaMode::FAST_DTOA_PRECISION,
            17,
            <span<i8>>::from_r(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        check_4!(status, c"status");
        check_eq!(
            0,
            strcmp(c"22250738585072014".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"22250738585072014\", buffer.begin())"
        );
        check_eq!(-307, point, c"-307 == point");
        let largest_denormal64: usize = 0x000F_FFFF_FFFF_FFFF;
        v = Double::from_usize(largest_denormal64).value();
        status = fast_dtoa(
            v,
            FastDtoaMode::FAST_DTOA_PRECISION,
            17,
            <span<i8>>::from_r(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        check_4!(status, c"status");
        check_ge!(20, length, c"20 >= length");
        trim_representation(buffer.begin());
        check_eq!(
            0,
            strcmp(c"22250738585072009".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"22250738585072009\", buffer.begin())"
        );
        check_eq!(-307, point, c"-307 == point");
        v = 3.3161339052167390562200598e-237;
        status = fast_dtoa(
            v,
            FastDtoaMode::FAST_DTOA_PRECISION,
            18,
            <span<i8>>::from_r(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        check_4!(status, c"status");
        check_eq!(
            0,
            strcmp(c"331613390521673906".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"331613390521673906\", buffer.begin())"
        );
        check_eq!(-236, point, c"-236 == point");
        v = 7.9885183916008099497815232e+191;
        status = fast_dtoa(
            v,
            FastDtoaMode::FAST_DTOA_PRECISION,
            4,
            <span<i8>>::from_r(buffer),
            &raw mut length,
            &raw mut point,
        ) as i32;
        check_4!(status, c"status");
        check_eq!(0, strcmp(c"7989".as_ptr(), buffer.begin()), c"0 == strcmp(\"7989\", buffer.begin())");
        check_eq!(192, point, c"192 == point");
    }
}

pub static FAST_DTOA_TEST_FAST_DTOA_PRECISION_VARIOUS_DOUBLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_fast_dtoa_test_fast_dtoa_precision_various_doubles_test_test_info() {
    *FAST_DTOA_TEST_FAST_DTOA_PRECISION_VARIOUS_DOUBLES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFastDtoaTestFastDtoaPrecisionVariousDoublesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FastDtoaTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FastDtoaPrecisionVariousDoubles".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/fast-dtoa-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/fast-dtoa-unittest.cc".as_ptr(),
                121,
            ),
            UniquePtrFastDtoaTestFastDtoaPrecisionVariousDoublesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FastDtoaTestFastDtoaPrecisionVariousDoublesTest>>(TestFactoryImplVtable::<FastDtoaTestFastDtoaPrecisionVariousDoublesTest>::new_fast_dtoa_test_fast_dtoa_precision_various_doubles_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FastDtoaTestFastDtoaPrecisionVariousDoublesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const FAST_DTOA_TEST_FAST_DTOA_PRECISION_VARIOUS_DOUBLES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastDtoaTestFastDtoaPrecisionVariousDoublesTestVtable {
    pub destroy: unsafe fn(*mut FastDtoaTestFastDtoaPrecisionVariousDoublesTest),
    pub delete: unsafe fn(*mut FastDtoaTestFastDtoaPrecisionVariousDoublesTest),
    pub set_up: unsafe fn(*mut FastDtoaTestFastDtoaPrecisionVariousDoublesTest),
    pub tear_down: unsafe fn(*mut FastDtoaTestFastDtoaPrecisionVariousDoublesTest),
    pub test_body: unsafe fn(*mut FastDtoaTestFastDtoaPrecisionVariousDoublesTest),
    pub setup: unsafe fn(*mut FastDtoaTestFastDtoaPrecisionVariousDoublesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FAST_DTOA_TEST_FAST_DTOA_PRECISION_VARIOUS_DOUBLES_TEST_VTABLE: rt::Const<(
    rt::VTable<FastDtoaTestFastDtoaPrecisionVariousDoublesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FastDtoaTestFastDtoaPrecisionVariousDoublesTestVtable {
        destroy: FastDtoaTestFastDtoaPrecisionVariousDoublesTest::destroy,
        delete: |p0| unsafe {
            FastDtoaTestFastDtoaPrecisionVariousDoublesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FastDtoaTestFastDtoaPrecisionVariousDoublesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastDtoaTestFastDtoaGayShortestTest {
    pub base: Test,
}

impl FastDtoaTestFastDtoaGayShortestTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(buffer_container, [i8; BUFFER_SIZE as usize]);
        let buffer = Vector::<i8>::with_data(buffer_container as *mut i8, BUFFER_SIZE as usize);
        let mut status = false;
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        let mut succeeded: i32 = 0;
        let mut total: i32 = 0;
        let mut needed_max_length = false;
        let precomputed = precomputed_shortest_representations();
        let mut i: i32 = 0;
        while i < precomputed.length() {
            'next: {
                let current_test = *precomputed.index(i as usize);
                total = total.wrapping_add(1);
                let v = current_test.v;
                status = fast_dtoa(
                    v,
                    FastDtoaMode::FAST_DTOA_SHORTEST,
                    0,
                    <span<i8>>::from_r(buffer),
                    &raw mut length,
                    &raw mut point,
                );
                let _cmp = cmp_ge_impl_i32(FAST_DTOA_MAXIMAL_LENGTH, length);
                rt::check!(_cmp, v8_fatal, c"kFastDtoaMaximalLength >= length");
                if !status {
                    break 'next;
                }
                if length == FAST_DTOA_MAXIMAL_LENGTH {
                    needed_max_length = true;
                }
                succeeded = succeeded.wrapping_add(1);
                check_eq!(current_test.decimal_point, point, c"current_test.decimal_point == point");
                check_eq!(
                    0,
                    strcmp(current_test.representation, buffer.begin()),
                    c"0 == strcmp(current_test.representation, buffer.begin())"
                );
            }
            i += 1;
        }
        let _cmp = cmp_gt_impl_f64(succeeded as f64 * 1.0 / total as f64, 0.99);
        rt::check!(_cmp, v8_fatal, c"succeeded * 1.0 / total > 0.99");
        check!(needed_max_length, c"needed_max_length");
    }
}

pub static FAST_DTOA_TEST_FAST_DTOA_GAY_SHORTEST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_fast_dtoa_test_fast_dtoa_gay_shortest_test_test_info() {
    *FAST_DTOA_TEST_FAST_DTOA_GAY_SHORTEST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFastDtoaTestFastDtoaGayShortestTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FastDtoaTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FastDtoaGayShortest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/fast-dtoa-unittest.cc".as_ptr(),
                221,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/fast-dtoa-unittest.cc".as_ptr(),
                221,
            ),
            UniquePtrFastDtoaTestFastDtoaGayShortestTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FastDtoaTestFastDtoaGayShortestTest>>(TestFactoryImplVtable::<FastDtoaTestFastDtoaGayShortestTest>::new_fast_dtoa_test_fast_dtoa_gay_shortest_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FastDtoaTestFastDtoaGayShortestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FAST_DTOA_TEST_FAST_DTOA_GAY_SHORTEST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastDtoaTestFastDtoaGayShortestTestVtable {
    pub destroy: unsafe fn(*mut FastDtoaTestFastDtoaGayShortestTest),
    pub delete: unsafe fn(*mut FastDtoaTestFastDtoaGayShortestTest),
    pub set_up: unsafe fn(*mut FastDtoaTestFastDtoaGayShortestTest),
    pub tear_down: unsafe fn(*mut FastDtoaTestFastDtoaGayShortestTest),
    pub test_body: unsafe fn(*mut FastDtoaTestFastDtoaGayShortestTest),
    pub setup: unsafe fn(*mut FastDtoaTestFastDtoaGayShortestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FAST_DTOA_TEST_FAST_DTOA_GAY_SHORTEST_TEST_VTABLE: rt::Const<(
    rt::VTable<FastDtoaTestFastDtoaGayShortestTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FastDtoaTestFastDtoaGayShortestTestVtable {
        destroy: FastDtoaTestFastDtoaGayShortestTest::destroy,
        delete: |p0| unsafe {
            FastDtoaTestFastDtoaGayShortestTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FastDtoaTestFastDtoaGayShortestTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastDtoaTestFastDtoaGayPrecisionTest {
    pub base: Test,
}

impl FastDtoaTestFastDtoaGayPrecisionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(buffer_container, [i8; BUFFER_SIZE as usize]);
        let buffer = Vector::<i8>::with_data(buffer_container as *mut i8, BUFFER_SIZE as usize);
        let mut status = false;
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        let mut succeeded: i32 = 0;
        let mut total: i32 = 0;
        // Count separately for entries with less than 15 requested digits.
        let mut succeeded_15: i32 = 0;
        let mut total_15: i32 = 0;
        let precomputed = precomputed_precision_representations();
        let mut i: i32 = 0;
        while i < precomputed.length() {
            'next: {
                let current_test = *precomputed.index(i as usize);
                let v = current_test.v;
                let number_digits = current_test.number_digits;
                total = total.wrapping_add(1);
                if number_digits <= 15 {
                    total_15 = total_15.wrapping_add(1);
                }
                status = fast_dtoa(
                    v,
                    FastDtoaMode::FAST_DTOA_PRECISION,
                    number_digits,
                    <span<i8>>::from_r(buffer),
                    &raw mut length,
                    &raw mut point,
                );
                check_ge!(number_digits, length, c"number_digits >= length");
                if !status {
                    break 'next;
                }
                succeeded = succeeded.wrapping_add(1);
                if number_digits <= 15 {
                    succeeded_15 = succeeded_15.wrapping_add(1);
                }
                trim_representation(buffer.begin());
                check_eq!(current_test.decimal_point, point, c"current_test.decimal_point == point");
                check_eq!(
                    0,
                    strcmp(current_test.representation, buffer.begin()),
                    c"0 == strcmp(current_test.representation, buffer.begin())"
                );
            }
            i += 1;
        }
        // The precomputed numbers contain many entries with many requested
        // digits. These have a high failure rate and we therefore expect a lower
        // success rate than for the shortest representation.
        let _cmp = cmp_gt_impl_f64(succeeded as f64 * 1.0 / total as f64, 0.85);
        rt::check!(_cmp, v8_fatal, c"succeeded * 1.0 / total > 0.85");
        // However with less than 15 digits almost the algorithm should almost always
        // succeed.
        let _cmp = cmp_gt_impl_f64(succeeded_15 as f64 * 1.0 / total_15 as f64, 0.9999);
        rt::check!(_cmp, v8_fatal, c"succeeded_15 * 1.0 / total_15 > 0.9999");
    }
}

pub static FAST_DTOA_TEST_FAST_DTOA_GAY_PRECISION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_fast_dtoa_test_fast_dtoa_gay_precision_test_test_info() {
    *FAST_DTOA_TEST_FAST_DTOA_GAY_PRECISION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFastDtoaTestFastDtoaGayPrecisionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FastDtoaTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FastDtoaGayPrecision".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/fast-dtoa-unittest.cc".as_ptr(),
                249,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/fast-dtoa-unittest.cc".as_ptr(),
                249,
            ),
            UniquePtrFastDtoaTestFastDtoaGayPrecisionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FastDtoaTestFastDtoaGayPrecisionTest>>(TestFactoryImplVtable::<FastDtoaTestFastDtoaGayPrecisionTest>::new_fast_dtoa_test_fast_dtoa_gay_precision_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FastDtoaTestFastDtoaGayPrecisionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FAST_DTOA_TEST_FAST_DTOA_GAY_PRECISION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastDtoaTestFastDtoaGayPrecisionTestVtable {
    pub destroy: unsafe fn(*mut FastDtoaTestFastDtoaGayPrecisionTest),
    pub delete: unsafe fn(*mut FastDtoaTestFastDtoaGayPrecisionTest),
    pub set_up: unsafe fn(*mut FastDtoaTestFastDtoaGayPrecisionTest),
    pub tear_down: unsafe fn(*mut FastDtoaTestFastDtoaGayPrecisionTest),
    pub test_body: unsafe fn(*mut FastDtoaTestFastDtoaGayPrecisionTest),
    pub setup: unsafe fn(*mut FastDtoaTestFastDtoaGayPrecisionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FAST_DTOA_TEST_FAST_DTOA_GAY_PRECISION_TEST_VTABLE: rt::Const<(
    rt::VTable<FastDtoaTestFastDtoaGayPrecisionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FastDtoaTestFastDtoaGayPrecisionTestVtable {
        destroy: FastDtoaTestFastDtoaGayPrecisionTest::destroy,
        delete: |p0| unsafe {
            FastDtoaTestFastDtoaGayPrecisionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FastDtoaTestFastDtoaGayPrecisionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
