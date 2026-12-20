// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__chrono/time_point.h

use crate::lib::__chrono::duration::{nanoseconds, op_cmp, seconds};
use crate::lib::__chrono::steady_clock::steady_clock;
use crate::lib::__chrono::time_point::time_point;
use crate::lib::__compare::ordering::strong_ordering;
use crate::test_::unittests::copies::lib::__chrono::duration::op_add_i64_nano_i64_ratio_1;

impl time_point<steady_clock, nanoseconds> {
    #[inline]
    pub unsafe fn new(__d: nanoseconds) -> Self { Self { __d_: __d, _of: std::marker::PhantomData } }
}

#[inline]
pub unsafe fn op_cmp_steady_clock_be2c(
    __lhs: time_point<steady_clock, nanoseconds>,
    __rhs: time_point<steady_clock, nanoseconds>,
) -> strong_ordering {
    op_cmp::<1000000000>(__lhs.time_since_epoch(), __rhs.time_since_epoch())
}

// time_point operator+(time_point x, duration y);

#[inline]
pub unsafe fn op_add_steady_clock_8409(
    __lhs: time_point<steady_clock, nanoseconds>,
    __rhs: seconds,
) -> time_point<steady_clock, nanoseconds> {
    time_point::<steady_clock, nanoseconds>::new(op_add_i64_nano_i64_ratio_1(__lhs.time_since_epoch(), __rhs))
}
