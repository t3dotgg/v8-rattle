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

use std::ptr;
use crate::imports::strcmp;
use crate::lib::memory::{
    UniquePtrFixedDtoaTestFastFixedDtoaGayFixedTest, UniquePtrFixedDtoaTestFastFixedVariousDoublesTest, allocator,
    make_unique,
};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq, check_ge};
use crate::src::base::numbers::fixed_dtoa::fast_fixed_dtoa;
use crate::src::base::vector::Vector;
use crate::test_::unittests::gay_fixed::precomputed_fixed_representations;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub const BUFFER_SIZE: i32 = 500;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedDtoaTestFastFixedVariousDoublesTest {
    pub base: Test,
}

impl FixedDtoaTestFastFixedVariousDoublesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(buffer_container, [i8; BUFFER_SIZE as usize]);
        let buffer = Vector::with_data(buffer_container as *mut i8, BUFFER_SIZE as usize);
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        check!(
            fast_fixed_dtoa(1.0, 1, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(1.0, 1, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(1.0, 15, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(1.0, 15, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(1.0, 0, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(1.0, 0, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(4294967295.0, 5, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0xFFFFFFFF, 5, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"4294967295".as_ptr(), buffer.begin()), c"0 == strcmp(\"4294967295\", buffer.begin())");
        check_eq!(10, point, c"10 == point");
        check!(
            fast_fixed_dtoa(4294967296.0, 5, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(4294967296.0, 5, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"4294967296".as_ptr(), buffer.begin()), c"0 == strcmp(\"4294967296\", buffer.begin())");
        check_eq!(10, point, c"10 == point");
        check!(
            fast_fixed_dtoa(1e21, 5, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(1e21, 5, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        // CHECK_EQ(22, point);
        check_eq!(22, point, c"22 == point");
        check!(
            fast_fixed_dtoa(
                999999999999999868928.00,
                2,
                <span<i8>>::from_value(buffer),
                &raw mut length,
                &raw mut point
            ),
            c"FastFixedDtoa(999999999999999868928.00, 2, buffer, &length, &point)"
        );
        check_eq!(
            0,
            strcmp(c"999999999999999868928".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"999999999999999868928\", buffer.begin())"
        );
        check_eq!(21, point, c"21 == point");
        check!(
            fast_fixed_dtoa(
                6.9999999999999989514240000e+21,
                5,
                <span<i8>>::from_value(buffer),
                &raw mut length,
                &raw mut point
            ),
            c"FastFixedDtoa(6.9999999999999989514240000e+21, 5, buffer, &length, &point)"
        );
        check_eq!(
            0,
            strcmp(c"6999999999999998951424".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"6999999999999998951424\", buffer.begin())"
        );
        check_eq!(22, point, c"22 == point");
        check!(
            fast_fixed_dtoa(1.5, 5, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(1.5, 5, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"15".as_ptr(), buffer.begin()), c"0 == strcmp(\"15\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(1.55, 5, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(1.55, 5, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"155".as_ptr(), buffer.begin()), c"0 == strcmp(\"155\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(1.55, 1, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(1.55, 1, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"16".as_ptr(), buffer.begin()), c"0 == strcmp(\"16\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(1.00000001, 15, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(1.00000001, 15, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"100000001".as_ptr(), buffer.begin()), c"0 == strcmp(\"100000001\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(0.1, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.1, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(0, point, c"0 == point");
        check!(
            fast_fixed_dtoa(0.01, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.01, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-1, point, c"-1 == point");
        check!(
            fast_fixed_dtoa(0.001, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.001, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-2, point, c"-2 == point");
        check!(
            fast_fixed_dtoa(0.0001, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.0001, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-3, point, c"-3 == point");
        check!(
            fast_fixed_dtoa(0.00001, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.00001, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-4, point, c"-4 == point");
        check!(
            fast_fixed_dtoa(0.000001, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.000001, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-5, point, c"-5 == point");
        check!(
            fast_fixed_dtoa(0.0000001, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.0000001, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-6, point, c"-6 == point");
        check!(
            fast_fixed_dtoa(0.00000001, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.00000001, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-7, point, c"-7 == point");
        check!(
            fast_fixed_dtoa(0.000000001, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.000000001, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-8, point, c"-8 == point");
        check!(
            fast_fixed_dtoa(0.0000000001, 15, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.0000000001, 15, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-9, point, c"-9 == point");
        check!(
            fast_fixed_dtoa(0.00000000001, 15, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.00000000001, 15, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-10, point, c"-10 == point");
        check!(
            fast_fixed_dtoa(0.000000000001, 15, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.000000000001, 15, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-11, point, c"-11 == point");
        check!(
            fast_fixed_dtoa(0.0000000000001, 15, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.0000000000001, 15, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-12, point, c"-12 == point");
        check!(
            fast_fixed_dtoa(0.00000000000001, 15, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.00000000000001, 15, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-13, point, c"-13 == point");
        check!(
            fast_fixed_dtoa(0.000000000000001, 20, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.000000000000001, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-14, point, c"-14 == point");
        check!(
            fast_fixed_dtoa(0.0000000000000001, 20, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.0000000000000001, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-15, point, c"-15 == point");
        check!(
            fast_fixed_dtoa(0.00000000000000001, 20, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.00000000000000001, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-16, point, c"-16 == point");
        check!(
            fast_fixed_dtoa(0.000000000000000001, 20, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.000000000000000001, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-17, point, c"-17 == point");
        check!(
            fast_fixed_dtoa(0.0000000000000000001, 20, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.0000000000000000001, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-18, point, c"-18 == point");
        check!(
            fast_fixed_dtoa(
                0.00000000000000000001,
                20,
                <span<i8>>::from_value(buffer),
                &raw mut length,
                &raw mut point
            ),
            c"FastFixedDtoa(0.00000000000000000001, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-19, point, c"-19 == point");
        check!(
            fast_fixed_dtoa(0.10000000004, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.10000000004, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(0, point, c"0 == point");
        check!(
            fast_fixed_dtoa(0.01000000004, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.01000000004, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-1, point, c"-1 == point");
        check!(
            fast_fixed_dtoa(0.00100000004, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.00100000004, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-2, point, c"-2 == point");
        check!(
            fast_fixed_dtoa(0.00010000004, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.00010000004, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-3, point, c"-3 == point");
        check!(
            fast_fixed_dtoa(0.00001000004, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.00001000004, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-4, point, c"-4 == point");
        check!(
            fast_fixed_dtoa(0.00000100004, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.00000100004, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-5, point, c"-5 == point");
        check!(
            fast_fixed_dtoa(0.00000010004, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.00000010004, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-6, point, c"-6 == point");
        check!(
            fast_fixed_dtoa(0.00000001004, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.00000001004, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-7, point, c"-7 == point");
        check!(
            fast_fixed_dtoa(0.00000000104, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.00000000104, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-8, point, c"-8 == point");
        check!(
            fast_fixed_dtoa(0.0000000001000004, 15, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.0000000001000004, 15, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-9, point, c"-9 == point");
        check!(
            fast_fixed_dtoa(0.0000000000100004, 15, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.0000000000100004, 15, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-10, point, c"-10 == point");
        check!(
            fast_fixed_dtoa(0.0000000000010004, 15, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.0000000000010004, 15, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-11, point, c"-11 == point");
        check!(
            fast_fixed_dtoa(0.0000000000001004, 15, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.0000000000001004, 15, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-12, point, c"-12 == point");
        check!(
            fast_fixed_dtoa(0.0000000000000104, 15, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.0000000000000104, 15, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-13, point, c"-13 == point");
        check!(
            fast_fixed_dtoa(
                0.000000000000001000004,
                20,
                <span<i8>>::from_value(buffer),
                &raw mut length,
                &raw mut point
            ),
            c"FastFixedDtoa(0.000000000000001000004, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-14, point, c"-14 == point");
        check!(
            fast_fixed_dtoa(
                0.000000000000000100004,
                20,
                <span<i8>>::from_value(buffer),
                &raw mut length,
                &raw mut point
            ),
            c"FastFixedDtoa(0.000000000000000100004, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-15, point, c"-15 == point");
        check!(
            fast_fixed_dtoa(
                0.000000000000000010004,
                20,
                <span<i8>>::from_value(buffer),
                &raw mut length,
                &raw mut point
            ),
            c"FastFixedDtoa(0.000000000000000010004, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-16, point, c"-16 == point");
        check!(
            fast_fixed_dtoa(
                0.000000000000000001004,
                20,
                <span<i8>>::from_value(buffer),
                &raw mut length,
                &raw mut point
            ),
            c"FastFixedDtoa(0.000000000000000001004, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-17, point, c"-17 == point");
        check!(
            fast_fixed_dtoa(
                0.000000000000000000104,
                20,
                <span<i8>>::from_value(buffer),
                &raw mut length,
                &raw mut point
            ),
            c"FastFixedDtoa(0.000000000000000000104, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-18, point, c"-18 == point");
        check!(
            fast_fixed_dtoa(
                0.000000000000000000014,
                20,
                <span<i8>>::from_value(buffer),
                &raw mut length,
                &raw mut point
            ),
            c"FastFixedDtoa(0.000000000000000000014, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-19, point, c"-19 == point");
        check!(
            fast_fixed_dtoa(0.10000000006, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.10000000006, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1000000001".as_ptr(), buffer.begin()), c"0 == strcmp(\"1000000001\", buffer.begin())");
        check_eq!(0, point, c"0 == point");
        check!(
            fast_fixed_dtoa(0.01000000006, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.01000000006, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"100000001".as_ptr(), buffer.begin()), c"0 == strcmp(\"100000001\", buffer.begin())");
        check_eq!(-1, point, c"-1 == point");
        check!(
            fast_fixed_dtoa(0.00100000006, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.00100000006, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"10000001".as_ptr(), buffer.begin()), c"0 == strcmp(\"10000001\", buffer.begin())");
        check_eq!(-2, point, c"-2 == point");
        check!(
            fast_fixed_dtoa(0.00010000006, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.00010000006, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1000001".as_ptr(), buffer.begin()), c"0 == strcmp(\"1000001\", buffer.begin())");
        check_eq!(-3, point, c"-3 == point");
        check!(
            fast_fixed_dtoa(0.00001000006, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.00001000006, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"100001".as_ptr(), buffer.begin()), c"0 == strcmp(\"100001\", buffer.begin())");
        check_eq!(-4, point, c"-4 == point");
        check!(
            fast_fixed_dtoa(0.00000100006, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.00000100006, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"10001".as_ptr(), buffer.begin()), c"0 == strcmp(\"10001\", buffer.begin())");
        check_eq!(-5, point, c"-5 == point");
        check!(
            fast_fixed_dtoa(0.00000010006, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.00000010006, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1001".as_ptr(), buffer.begin()), c"0 == strcmp(\"1001\", buffer.begin())");
        check_eq!(-6, point, c"-6 == point");
        check!(
            fast_fixed_dtoa(0.00000001006, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.00000001006, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"101".as_ptr(), buffer.begin()), c"0 == strcmp(\"101\", buffer.begin())");
        check_eq!(-7, point, c"-7 == point");
        check!(
            fast_fixed_dtoa(0.00000000106, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.00000000106, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"11".as_ptr(), buffer.begin()), c"0 == strcmp(\"11\", buffer.begin())");
        check_eq!(-8, point, c"-8 == point");
        check!(
            fast_fixed_dtoa(0.0000000001000006, 15, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.0000000001000006, 15, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"100001".as_ptr(), buffer.begin()), c"0 == strcmp(\"100001\", buffer.begin())");
        check_eq!(-9, point, c"-9 == point");
        check!(
            fast_fixed_dtoa(0.0000000000100006, 15, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.0000000000100006, 15, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"10001".as_ptr(), buffer.begin()), c"0 == strcmp(\"10001\", buffer.begin())");
        check_eq!(-10, point, c"-10 == point");
        check!(
            fast_fixed_dtoa(0.0000000000010006, 15, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.0000000000010006, 15, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1001".as_ptr(), buffer.begin()), c"0 == strcmp(\"1001\", buffer.begin())");
        check_eq!(-11, point, c"-11 == point");
        check!(
            fast_fixed_dtoa(0.0000000000001006, 15, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.0000000000001006, 15, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"101".as_ptr(), buffer.begin()), c"0 == strcmp(\"101\", buffer.begin())");
        check_eq!(-12, point, c"-12 == point");
        check!(
            fast_fixed_dtoa(0.0000000000000106, 15, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.0000000000000106, 15, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"11".as_ptr(), buffer.begin()), c"0 == strcmp(\"11\", buffer.begin())");
        check_eq!(-13, point, c"-13 == point");
        check!(
            fast_fixed_dtoa(
                0.000000000000001000006,
                20,
                <span<i8>>::from_value(buffer),
                &raw mut length,
                &raw mut point
            ),
            c"FastFixedDtoa(0.000000000000001000006, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"100001".as_ptr(), buffer.begin()), c"0 == strcmp(\"100001\", buffer.begin())");
        check_eq!(-14, point, c"-14 == point");
        check!(
            fast_fixed_dtoa(
                0.000000000000000100006,
                20,
                <span<i8>>::from_value(buffer),
                &raw mut length,
                &raw mut point
            ),
            c"FastFixedDtoa(0.000000000000000100006, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"10001".as_ptr(), buffer.begin()), c"0 == strcmp(\"10001\", buffer.begin())");
        check_eq!(-15, point, c"-15 == point");
        check!(
            fast_fixed_dtoa(
                0.000000000000000010006,
                20,
                <span<i8>>::from_value(buffer),
                &raw mut length,
                &raw mut point
            ),
            c"FastFixedDtoa(0.000000000000000010006, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1001".as_ptr(), buffer.begin()), c"0 == strcmp(\"1001\", buffer.begin())");
        check_eq!(-16, point, c"-16 == point");
        check!(
            fast_fixed_dtoa(
                0.000000000000000001006,
                20,
                <span<i8>>::from_value(buffer),
                &raw mut length,
                &raw mut point
            ),
            c"FastFixedDtoa(0.000000000000000001006, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"101".as_ptr(), buffer.begin()), c"0 == strcmp(\"101\", buffer.begin())");
        check_eq!(-17, point, c"-17 == point");
        check!(
            fast_fixed_dtoa(
                0.000000000000000000106,
                20,
                <span<i8>>::from_value(buffer),
                &raw mut length,
                &raw mut point
            ),
            c"FastFixedDtoa(0.000000000000000000106, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"11".as_ptr(), buffer.begin()), c"0 == strcmp(\"11\", buffer.begin())");
        check_eq!(-18, point, c"-18 == point");
        check!(
            fast_fixed_dtoa(
                0.000000000000000000016,
                20,
                <span<i8>>::from_value(buffer),
                &raw mut length,
                &raw mut point
            ),
            c"FastFixedDtoa(0.000000000000000000016, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"2".as_ptr(), buffer.begin()), c"0 == strcmp(\"2\", buffer.begin())");
        check_eq!(-19, point, c"-19 == point");
        check!(
            fast_fixed_dtoa(0.6, 0, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.6, 0, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(0.96, 1, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.96, 1, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(0.996, 2, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.996, 2, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(0.9996, 3, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.9996, 3, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(0.99996, 4, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.99996, 4, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(0.999996, 5, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.999996, 5, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(0.9999996, 6, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.9999996, 6, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(0.99999996, 7, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.99999996, 7, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(0.999999996, 8, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.999999996, 8, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(0.9999999996, 9, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.9999999996, 9, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(0.99999999996, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.99999999996, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(0.999999999996, 11, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.999999999996, 11, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(0.9999999999996, 12, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.9999999999996, 12, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(0.99999999999996, 13, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.99999999999996, 13, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(0.999999999999996, 14, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.999999999999996, 14, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(0.9999999999999996, 15, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.9999999999999996, 15, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(0.00999999999999996, 16, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.00999999999999996, 16, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-1, point, c"-1 == point");
        check!(
            fast_fixed_dtoa(0.000999999999999996, 17, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.000999999999999996, 17, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-2, point, c"-2 == point");
        check!(
            fast_fixed_dtoa(0.0000999999999999996, 18, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.0000999999999999996, 18, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-3, point, c"-3 == point");
        check!(
            fast_fixed_dtoa(
                0.00000999999999999996,
                19,
                <span<i8>>::from_value(buffer),
                &raw mut length,
                &raw mut point
            ),
            c"FastFixedDtoa(0.00000999999999999996, 19, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-4, point, c"-4 == point");
        check!(
            fast_fixed_dtoa(
                0.000000999999999999996,
                20,
                <span<i8>>::from_value(buffer),
                &raw mut length,
                &raw mut point
            ),
            c"FastFixedDtoa(0.000000999999999999996, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-5, point, c"-5 == point");
        check!(
            fast_fixed_dtoa(323423.234234, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(323423.234234, 10, buffer, &length, &point)"
        );
        check_eq!(
            0,
            strcmp(c"323423234234".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"323423234234\", buffer.begin())"
        );
        check_eq!(6, point, c"6 == point");
        check!(
            fast_fixed_dtoa(12345678.901234, 4, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(12345678.901234, 4, buffer, &length, &point)"
        );
        check_eq!(
            0,
            strcmp(c"123456789012".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"123456789012\", buffer.begin())"
        );
        check_eq!(8, point, c"8 == point");
        check!(
            fast_fixed_dtoa(98765.432109, 5, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(98765.432109, 5, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"9876543211".as_ptr(), buffer.begin()), c"0 == strcmp(\"9876543211\", buffer.begin())");
        check_eq!(5, point, c"5 == point");
        check!(
            fast_fixed_dtoa(42.0, 20, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(42, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"42".as_ptr(), buffer.begin()), c"0 == strcmp(\"42\", buffer.begin())");
        check_eq!(2, point, c"2 == point");
        check!(
            fast_fixed_dtoa(0.5, 0, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(0.5, 0, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(1, point, c"1 == point");
        check!(
            fast_fixed_dtoa(1e-23, 10, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(1e-23, 10, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(rt::EMPTY.as_ptr(), buffer.begin()), c"0 == strcmp(\"\", buffer.begin())");
        check_eq!(-10, point, c"-10 == point");
        check!(
            fast_fixed_dtoa(1e-123, 2, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(1e-123, 2, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(rt::EMPTY.as_ptr(), buffer.begin()), c"0 == strcmp(\"\", buffer.begin())");
        check_eq!(-2, point, c"-2 == point");
        check!(
            fast_fixed_dtoa(1e-123, 0, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(1e-123, 0, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(rt::EMPTY.as_ptr(), buffer.begin()), c"0 == strcmp(\"\", buffer.begin())");
        check_eq!(0, point, c"0 == point");
        check!(
            fast_fixed_dtoa(1e-23, 20, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(1e-23, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(rt::EMPTY.as_ptr(), buffer.begin()), c"0 == strcmp(\"\", buffer.begin())");
        check_eq!(-20, point, c"-20 == point");
        check!(
            fast_fixed_dtoa(1e-21, 20, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(1e-21, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(rt::EMPTY.as_ptr(), buffer.begin()), c"0 == strcmp(\"\", buffer.begin())");
        check_eq!(-20, point, c"-20 == point");
        check!(
            fast_fixed_dtoa(1e-22, 20, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(1e-22, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(rt::EMPTY.as_ptr(), buffer.begin()), c"0 == strcmp(\"\", buffer.begin())");
        check_eq!(-20, point, c"-20 == point");
        check!(
            fast_fixed_dtoa(6e-21, 20, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(6e-21, 20, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(c"1".as_ptr(), buffer.begin()), c"0 == strcmp(\"1\", buffer.begin())");
        check_eq!(-19, point, c"-19 == point");
        check!(
            fast_fixed_dtoa(
                9.1193616301674545152000000e+19,
                0,
                <span<i8>>::from_value(buffer),
                &raw mut length,
                &raw mut point
            ),
            c"FastFixedDtoa(9.1193616301674545152000000e+19, 0, buffer, &length, &point)"
        );
        check_eq!(
            0,
            strcmp(c"91193616301674545152".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"91193616301674545152\", buffer.begin())"
        );
        check_eq!(20, point, c"20 == point");
        check!(
            fast_fixed_dtoa(
                4.8184662102767651659096515e-04,
                19,
                <span<i8>>::from_value(buffer),
                &raw mut length,
                &raw mut point
            ),
            c"FastFixedDtoa(4.8184662102767651659096515e-04, 19, buffer, &length, &point)"
        );
        check_eq!(
            0,
            strcmp(c"4818466210276765".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"4818466210276765\", buffer.begin())"
        );
        check_eq!(-3, point, c"-3 == point");
        check!(
            fast_fixed_dtoa(
                1.9023164229540652612705182e-23,
                8,
                <span<i8>>::from_value(buffer),
                &raw mut length,
                &raw mut point
            ),
            c"FastFixedDtoa(1.9023164229540652612705182e-23, 8, buffer, &length, &point)"
        );
        check_eq!(0, strcmp(rt::EMPTY.as_ptr(), buffer.begin()), c"0 == strcmp(\"\", buffer.begin())");
        check_eq!(-8, point, c"-8 == point");
        check!(
            fast_fixed_dtoa(1000000000000000128.0, 0, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point),
            c"FastFixedDtoa(1000000000000000128.0, 0, buffer, &length, &point)"
        );
        check_eq!(
            0,
            strcmp(c"1000000000000000128".as_ptr(), buffer.begin()),
            c"0 == strcmp(\"1000000000000000128\", buffer.begin())"
        );
        check_eq!(19, point, c"19 == point");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"FixedDtoaTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FastFixedVariousDoubles".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/base/fixed-dtoa-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 42)).0, get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/fixed-dtoa-unittest.cc".as_ptr(), 42), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/fixed-dtoa-unittest.cc".as_ptr(), 42), UniquePtrFixedDtoaTestFastFixedVariousDoublesTest::release(&mut rt::scoped(make_unique::<_, UniquePtrFixedDtoaTestFastFixedVariousDoublesTest>(TestFactoryImpl::<FixedDtoaTestFastFixedVariousDoublesTest>::new_fixed_dtoa_test_fast_fixed_various_doubles_test())).0) as *mut TestFactoryBase)
    };
}

impl FixedDtoaTestFastFixedVariousDoublesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(FIXED_DTOA_TEST_FAST_FIXED_VARIOUS_DOUBLES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedDtoaTestFastFixedVariousDoublesTestVtable {
    pub destroy: unsafe fn(*mut FixedDtoaTestFastFixedVariousDoublesTest),
    pub delete: unsafe fn(*mut FixedDtoaTestFastFixedVariousDoublesTest),
    pub set_up: unsafe fn(*mut FixedDtoaTestFastFixedVariousDoublesTest),
    pub tear_down: unsafe fn(*mut FixedDtoaTestFastFixedVariousDoublesTest),
    pub test_body: unsafe fn(*mut FixedDtoaTestFastFixedVariousDoublesTest),
    pub setup: unsafe fn(*mut FixedDtoaTestFastFixedVariousDoublesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIXED_DTOA_TEST_FAST_FIXED_VARIOUS_DOUBLES_TEST_VTABLE: rt::Const<(
    rt::VTable<FixedDtoaTestFastFixedVariousDoublesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixedDtoaTestFastFixedVariousDoublesTestVtable {
        destroy: FixedDtoaTestFastFixedVariousDoublesTest::destroy,
        delete: |p0| unsafe {
            FixedDtoaTestFastFixedVariousDoublesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FixedDtoaTestFastFixedVariousDoublesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedDtoaTestFastFixedDtoaGayFixedTest {
    pub base: Test,
}

impl FixedDtoaTestFastFixedDtoaGayFixedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(buffer_container, [i8; BUFFER_SIZE as usize]);
        let buffer = Vector::with_data(buffer_container as *mut i8, BUFFER_SIZE as usize);
        let mut status = false;
        let mut length: i32 = 0;
        let mut point: i32 = 0;
        let precomputed = precomputed_fixed_representations();
        let mut i: i32 = 0;
        while i < precomputed.length() {
            let current_test = *precomputed.index(i as usize);
            let v = current_test.v;
            let number_digits = current_test.number_digits;
            status = fast_fixed_dtoa(v, number_digits, <span<i8>>::from_value(buffer), &raw mut length, &raw mut point);
            check!(status, c"status");
            check_eq!(current_test.decimal_point, point, c"current_test.decimal_point == point");
            check_ge!(number_digits, length.wrapping_sub(point), c"number_digits >= length - point");
            check_eq!(
                0,
                strcmp(current_test.representation, buffer.begin()),
                c"0 == strcmp(current_test.representation, buffer.begin())"
            );
            i += 1;
        }
    }
}

pub static FIXED_DTOA_TEST_FAST_FIXED_DTOA_GAY_FIXED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_fixed_dtoa_test_fast_fixed_dtoa_gay_fixed_test_test_info() {
    *FIXED_DTOA_TEST_FAST_FIXED_DTOA_GAY_FIXED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"FixedDtoaTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FastFixedDtoaGayFixed".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/base/fixed-dtoa-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 490)).0, get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/fixed-dtoa-unittest.cc".as_ptr(), 490), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/fixed-dtoa-unittest.cc".as_ptr(), 490), UniquePtrFixedDtoaTestFastFixedDtoaGayFixedTest::release(&mut rt::scoped(make_unique::<_, UniquePtrFixedDtoaTestFastFixedDtoaGayFixedTest>(TestFactoryImpl::<FixedDtoaTestFastFixedDtoaGayFixedTest>::new_fixed_dtoa_test_fast_fixed_dtoa_gay_fixed_test())).0) as *mut TestFactoryBase)
    };
}

impl FixedDtoaTestFastFixedDtoaGayFixedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(FIXED_DTOA_TEST_FAST_FIXED_DTOA_GAY_FIXED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedDtoaTestFastFixedDtoaGayFixedTestVtable {
    pub destroy: unsafe fn(*mut FixedDtoaTestFastFixedDtoaGayFixedTest),
    pub delete: unsafe fn(*mut FixedDtoaTestFastFixedDtoaGayFixedTest),
    pub set_up: unsafe fn(*mut FixedDtoaTestFastFixedDtoaGayFixedTest),
    pub tear_down: unsafe fn(*mut FixedDtoaTestFastFixedDtoaGayFixedTest),
    pub test_body: unsafe fn(*mut FixedDtoaTestFastFixedDtoaGayFixedTest),
    pub setup: unsafe fn(*mut FixedDtoaTestFastFixedDtoaGayFixedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIXED_DTOA_TEST_FAST_FIXED_DTOA_GAY_FIXED_TEST_VTABLE: rt::Const<(
    rt::VTable<FixedDtoaTestFastFixedDtoaGayFixedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FixedDtoaTestFastFixedDtoaGayFixedTestVtable {
        destroy: FixedDtoaTestFastFixedDtoaGayFixedTest::destroy,
        delete: |p0| unsafe {
            FixedDtoaTestFastFixedDtoaGayFixedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FixedDtoaTestFastFixedDtoaGayFixedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
