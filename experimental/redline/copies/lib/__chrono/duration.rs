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
pub struct __duration_cast_milliseconds_58f5 {
    pub _empty: u8,
}

impl __duration_cast_milliseconds_58f5 {
    #[inline]
    pub unsafe fn call(self, __fd: milliseconds) -> duration_rtf80_milli {
        duration_rtf80_milli::new_rtf80_0(&rt::f80_from_i64(__fd.count()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __duration_cast_duration_rtf80_9368 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __duration_cast_milliseconds_162f {
    pub _empty: u8,
}

impl __duration_cast_duration_rtf80_9368 {
    #[inline]
    pub unsafe fn call(self, __fd: duration_rtf80) -> duration_rtf80_milli {
        duration_rtf80_milli::new_rtf80_0(&rt::f80_mul(__fd.count(), rt::f80_from_i64(1000i64)))
    }
}

impl __duration_cast_milliseconds_162f {
    #[inline]
    pub unsafe fn call(self, __fd: milliseconds) -> nanoseconds {
        nanoseconds::new_i64_0(__fd.count().wrapping_mul(1000000))
    }
}

#[inline]
pub unsafe fn duration_cast_30c8(__fd: duration_rtf80) -> duration_rtf80_milli {
    rt::zeroed!(__duration_cast_duration_rtf80_9368).call(__fd)
}

#[inline]
pub unsafe fn duration_cast_duration_rtf80_milli_i64_milli_0(__fd: milliseconds) -> duration_rtf80_milli {
    rt::zeroed!(__duration_cast_milliseconds_58f5).call(__fd)
}

#[inline]
pub unsafe fn duration_cast_nanoseconds_i64_milli_0(__fd: milliseconds) -> nanoseconds {
    rt::zeroed!(__duration_cast_milliseconds_162f).call(__fd)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct duration_rtf80_milli {
    pub __rep_: rt::f80,
}

impl duration_rtf80_milli {
    #[inline]
    pub unsafe fn new_rtf80_0(__r: *const rt::f80) -> Self { Self { __rep_: *__r } }
}

impl milliseconds {
    #[inline]
    pub unsafe fn new_i32_0(__r: i32) -> Self { Self { __rep_: __r as i64 } }
}

impl duration_rtf80_milli {
    // conversions
    #[inline]
    pub unsafe fn new_rtf80_ratio_1_0(__d: duration_rtf80) -> Self { Self { __rep_: duration_cast_30c8(__d).count() } }

    #[inline]
    pub unsafe fn new_i64_milli_0(__d: milliseconds) -> Self {
        Self { __rep_: duration_cast_duration_rtf80_milli_i64_milli_0(__d).count() }
    }
}

impl nanoseconds {
    #[inline]
    pub unsafe fn new_i64_milli_0(__d: milliseconds) -> Self {
        Self { __rep_: duration_cast_nanoseconds_i64_milli_0(__d).count() }
    }
}

impl duration_rtf80_milli {
    #[inline]
    pub unsafe fn count(self) -> rt::f80 { self.__rep_ }
}

impl milliseconds {
    #[inline]
    pub unsafe fn zero() -> Self { Self::new_i64_0(duration_values_i64::zero()) }
}

#[inline]
pub unsafe fn op_cmp_i64_nano_i64_milli(__lhs: nanoseconds, __rhs: milliseconds) -> strong_ordering {
    let l_1 = __lhs.count();
    let r_2 = nanoseconds::new_i64_milli_0(__rhs).count();
    if l_1 < r_2 {
        strong_ordering::less
    } else if l_1 > r_2 {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_i64_milli_rtf80_ratio_1(__lhs: milliseconds, __rhs: duration_rtf80) -> partial_ordering {
    let l_1 = duration_rtf80_milli::new_i64_milli_0(__lhs).count();
    let r_2 = duration_rtf80_milli::new_rtf80_ratio_1_0(__rhs).count();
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
pub unsafe fn op_cmp_i64_milli_i64_milli(__lhs: milliseconds, __rhs: milliseconds) -> strong_ordering {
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
