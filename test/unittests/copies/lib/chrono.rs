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

use std::marker::PhantomData;
use crate::lib::chrono;
use crate::lib::chrono::{__duration_cast, nanoseconds, seconds, steady_clock, time_point};
use crate::lib::compare::strong_ordering;
use crate::lib::ratio::giga;

// Duration +

#[inline]
pub unsafe fn add(__lhs: nanoseconds, __rhs: seconds) -> nanoseconds {
    nanoseconds::new(__lhs.count().wrapping_add(
        nanoseconds::from_0::<_, _, __duration_cast<seconds, nanoseconds, giga>, 1000000000>(__rhs).count(),
    ))
}

impl time_point<steady_clock, nanoseconds> {
    #[inline]
    pub unsafe fn new(__d: nanoseconds) -> Self { Self { __d, _of: PhantomData } }
}

#[inline]
pub unsafe fn cmp(
    __lhs: time_point<steady_clock, nanoseconds>,
    __rhs: time_point<steady_clock, nanoseconds>,
) -> strong_ordering {
    chrono::cmp(__lhs.time_since_epoch(), __rhs.time_since_epoch())
}

// time_point operator+(time_point x, duration y);

#[inline]
pub unsafe fn add_steady_clock(
    __lhs: time_point<steady_clock, nanoseconds>,
    __rhs: seconds,
) -> time_point<steady_clock, nanoseconds> {
    time_point::<steady_clock, nanoseconds>::new(add(__lhs.time_since_epoch(), __rhs))
}
