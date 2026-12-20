// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__chrono/duration.h, third_party/libc++/src/include/__chrono/time_point.h

use crate::lib::chrono;
use crate::lib::chrono::{DurationI64Nano, DurationI64Ratio, steady_clock, time_point};
use crate::lib::compare::strong_ordering;

// Duration +

#[inline]
pub unsafe fn add(__lhs: DurationI64Nano, __rhs: DurationI64Ratio) -> DurationI64Nano {
    DurationI64Nano::new(
        __lhs.count().wrapping_add(DurationI64Nano::from_0::<i64, 1, 1000000000, 1000000000>(__rhs).count()),
    )
}

impl time_point<steady_clock, DurationI64Nano> {
    #[inline]
    pub unsafe fn new(__d: DurationI64Nano) -> Self { Self { __d, _of: std::marker::PhantomData } }
}

#[inline]
pub unsafe fn cmp(
    __lhs: time_point<steady_clock, DurationI64Nano>,
    __rhs: time_point<steady_clock, DurationI64Nano>,
) -> strong_ordering {
    chrono::cmp::<1000000000>(__lhs.time_since_epoch(), __rhs.time_since_epoch())
}

// time_point operator+(time_point x, duration y);

#[inline]
pub unsafe fn add_steady_clock(
    __lhs: time_point<steady_clock, DurationI64Nano>,
    __rhs: DurationI64Ratio,
) -> time_point<steady_clock, DurationI64Nano> {
    time_point::<steady_clock, DurationI64Nano>::new(add(__lhs.time_since_epoch(), __rhs))
}
