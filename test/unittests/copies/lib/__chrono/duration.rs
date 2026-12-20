// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__chrono/duration.h

use crate::lib::__chrono::duration::nanoseconds;
use crate::lib::__compare::ordering::strong_ordering;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __duration_cast_seconds_nanoseconds_giga_0_1 {
    pub _empty: u8,
}

impl __duration_cast_seconds_nanoseconds_giga_0_1 {
    #[inline]
    pub unsafe fn call(self, __fd: seconds) -> nanoseconds {
        nanoseconds::new_i64_0(__fd.count().wrapping_mul(1000000000))
    }
}

#[inline]
pub unsafe fn duration_cast_nanoseconds_i64_ratio_1_0(__fd: seconds) -> nanoseconds {
    rt::zeroed!(__duration_cast_seconds_nanoseconds_giga_0_1).call(__fd)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct seconds {
    pub __rep_: i64,
}

impl seconds {
    #[inline]
    pub unsafe fn new_i32_0(__r: i32) -> Self { Self { __rep_: __r as i64 } }
}

impl nanoseconds {
    // conversions
    #[inline]
    pub unsafe fn new_i64_ratio_1_0(__d: seconds) -> Self {
        Self { __rep_: duration_cast_nanoseconds_i64_ratio_1_0(__d).count() }
    }
}

impl seconds {
    #[inline]
    pub unsafe fn count(self) -> i64 { self.__rep_ }
}

#[inline]
pub unsafe fn op_cmp_i64_nano_i64_nano(__lhs: nanoseconds, __rhs: nanoseconds) -> strong_ordering {
    let l_1 = __lhs.count();
    let r_2 = __rhs.count();
    if l_1 < r_2 {
        strong_ordering::less
    } else if l_1 > r_2 {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_add_i64_nano_i64_ratio_1(__lhs: nanoseconds, __rhs: seconds) -> nanoseconds {
    nanoseconds::new_i64_0(__lhs.count().wrapping_add(nanoseconds::new_i64_ratio_1_0(__rhs).count()))
}
