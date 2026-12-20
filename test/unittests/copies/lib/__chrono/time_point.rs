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

use crate::lib::__chrono::duration::nanoseconds;
use crate::lib::__chrono::time_point::time_point_steady_clock_nanoseconds;
use crate::lib::__compare::ordering::strong_ordering;
use crate::test_::unittests::copies::lib::__chrono::duration::{
    op_add_i64_nano_i64_ratio_1, op_cmp_i64_nano_i64_nano, seconds,
};

impl time_point_steady_clock_nanoseconds {
    #[inline]
    pub unsafe fn new(__d: nanoseconds) -> Self { Self { __d_: __d } }
}

#[inline]
pub unsafe fn op_cmp_steady_clock_be2c(
    __lhs: time_point_steady_clock_nanoseconds,
    __rhs: time_point_steady_clock_nanoseconds,
) -> strong_ordering {
    op_cmp_i64_nano_i64_nano(__lhs.time_since_epoch(), __rhs.time_since_epoch())
}

#[inline]
pub unsafe fn op_add_steady_clock_8409(
    __lhs: time_point_steady_clock_nanoseconds,
    __rhs: seconds,
) -> time_point_steady_clock_nanoseconds {
    time_point_steady_clock_nanoseconds::new(op_add_i64_nano_i64_ratio_1(__lhs.time_since_epoch(), __rhs))
}
