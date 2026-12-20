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

use crate::lib::__chrono::duration::{duration_rtf80, duration_values_i64, milliseconds, nanoseconds};
use crate::lib::__compare::ordering::{partial_ordering, strong_ordering};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __duration_cast_microseconds_890e {
    pub _empty: u8,
}

impl __duration_cast_microseconds_890e {
    #[inline]
    pub unsafe fn call(self, __fd: microseconds) -> duration_rtf80_micro {
        duration_rtf80_micro::new_rtf80_0(&rt::f80_from_i64(__fd.count()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __duration_cast_nanoseconds_1cde {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __duration_cast_microseconds_d6a4 {
    pub _empty: u8,
}

impl __duration_cast_nanoseconds_1cde {
    #[inline]
    pub unsafe fn call(self, __fd: nanoseconds) -> milliseconds { milliseconds::new_i64_0(__fd.count() / 1000000) }
}

impl __duration_cast_microseconds_d6a4 {
    #[inline]
    pub unsafe fn call(self, __fd: microseconds) -> milliseconds { milliseconds::new_i64_0(__fd.count() / 1000) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __duration_cast_duration_rtf80_1ec1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __duration_cast_microseconds_f91a {
    pub _empty: u8,
}

impl __duration_cast_duration_rtf80_1ec1 {
    #[inline]
    pub unsafe fn call(self, __fd: duration_rtf80) -> duration_rtf80_micro {
        duration_rtf80_micro::new_rtf80_0(&rt::f80_mul(__fd.count(), rt::f80_from_i64(1000000i64)))
    }
}

impl __duration_cast_microseconds_f91a {
    #[inline]
    pub unsafe fn call(self, __fd: microseconds) -> nanoseconds {
        nanoseconds::new_i64_0(__fd.count().wrapping_mul(1000))
    }
}

#[inline]
pub unsafe fn duration_cast_7d5f(__fd: duration_rtf80) -> duration_rtf80_micro {
    rt::zeroed!(__duration_cast_duration_rtf80_1ec1).call(__fd)
}

#[inline]
pub unsafe fn duration_cast_duration_rtf80_micro_i64_micro_0(__fd: microseconds) -> duration_rtf80_micro {
    rt::zeroed!(__duration_cast_microseconds_890e).call(__fd)
}

#[inline]
pub unsafe fn duration_cast_nanoseconds_i64_micro_0(__fd: microseconds) -> nanoseconds {
    rt::zeroed!(__duration_cast_microseconds_f91a).call(__fd)
}

#[inline]
pub unsafe fn duration_cast_milliseconds_i64_nano_0(__fd: nanoseconds) -> milliseconds {
    rt::zeroed!(__duration_cast_nanoseconds_1cde).call(__fd)
}

#[inline]
pub unsafe fn duration_cast_milliseconds_i64_micro_0(__fd: microseconds) -> milliseconds {
    rt::zeroed!(__duration_cast_microseconds_d6a4).call(__fd)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct duration_i128_nano {
    pub __rep_: i128,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct duration_rtf80_micro {
    pub __rep_: rt::f80,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct microseconds {
    pub __rep_: i64,
}

impl duration_rtf80_micro {
    #[inline]
    pub unsafe fn new_rtf80_0(__r: *const rt::f80) -> Self { Self { __rep_: *__r } }
}

impl microseconds {
    #[inline]
    pub unsafe fn new_i32_0(__r: i32) -> Self { Self { __rep_: __r as i64 } }

    #[inline]
    pub unsafe fn new_i64_0(__r: i64) -> Self { Self { __rep_: __r } }
}

impl duration_rtf80_micro {
    // conversions
    #[inline]
    pub unsafe fn new_rtf80_ratio_1_0(__d: duration_rtf80) -> Self { Self { __rep_: duration_cast_7d5f(__d).count() } }

    #[inline]
    pub unsafe fn new_i64_micro_0(__d: microseconds) -> Self {
        Self { __rep_: duration_cast_duration_rtf80_micro_i64_micro_0(__d).count() }
    }
}

impl nanoseconds {
    #[inline]
    pub unsafe fn new_i64_micro_0(__d: microseconds) -> Self {
        Self { __rep_: duration_cast_nanoseconds_i64_micro_0(__d).count() }
    }
}

impl duration_rtf80_micro {
    #[inline]
    pub unsafe fn count(self) -> rt::f80 { self.__rep_ }
}

impl microseconds {
    #[inline]
    pub unsafe fn count(self) -> i64 { self.__rep_ }

    #[inline]
    pub unsafe fn zero() -> Self { Self::new_i64_0(duration_values_i64::zero()) }
}

#[inline]
pub unsafe fn op_cmp_i64_nano_i64_micro(__lhs: nanoseconds, __rhs: microseconds) -> strong_ordering {
    let l_1 = __lhs.count();
    let r_2 = nanoseconds::new_i64_micro_0(__rhs).count();
    if l_1 < r_2 {
        strong_ordering::less
    } else if l_1 > r_2 {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_i64_micro_rtf80_ratio_1(__lhs: microseconds, __rhs: duration_rtf80) -> partial_ordering {
    let l_1 = duration_rtf80_micro::new_i64_micro_0(__lhs).count();
    let r_2 = duration_rtf80_micro::new_rtf80_ratio_1_0(__rhs).count();
    if rt::f80_lt(l_1, r_2) {
        partial_ordering::less
    } else if rt::f80_lt(r_2, l_1) {
        partial_ordering::greater
    } else if rt::f80_eq(l_1, r_2) {
        partial_ordering::equivalent
    } else {
        partial_ordering::unordered
    }
}

#[inline]
pub unsafe fn op_cmp_i64_micro_i64_micro(__lhs: microseconds, __rhs: microseconds) -> strong_ordering {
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
pub unsafe fn op_sub_i64_nano_i64_nano(__lhs: nanoseconds, __rhs: nanoseconds) -> nanoseconds {
    nanoseconds::new_i64_0(__lhs.count().wrapping_sub(__rhs.count()))
}

#[inline]
pub unsafe fn op_sub_i64_micro_i64_micro(__lhs: microseconds, __rhs: microseconds) -> microseconds {
    microseconds::new_i64_0(__lhs.count().wrapping_sub(__rhs.count()))
}
