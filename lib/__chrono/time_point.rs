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
use crate::test_::common::copies::lib::__chrono::duration::{
    duration_i128_nano, microseconds, op_sub_i64_micro_i64_micro, op_sub_i64_nano_i64_nano,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct time_point_steady_clock_nanoseconds {
    pub __d_: nanoseconds,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct time_point_system_clock_microseconds {
    pub __d_: microseconds,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct time_point__FilesystemClock_b2ca {
    pub __d_: duration_i128_nano,
}

impl time_point_steady_clock_nanoseconds {
    #[inline]
    pub unsafe fn time_since_epoch(self) -> nanoseconds { self.__d_ }
}

impl time_point_system_clock_microseconds {
    #[inline]
    pub unsafe fn time_since_epoch(self) -> microseconds { self.__d_ }
}

#[inline]
pub unsafe fn op_sub_steady_clock_5957(
    __lhs: time_point_steady_clock_nanoseconds,
    __rhs: time_point_steady_clock_nanoseconds,
) -> nanoseconds {
    op_sub_i64_nano_i64_nano(__lhs.time_since_epoch(), __rhs.time_since_epoch())
}

#[inline]
pub unsafe fn op_sub_system_clock_9809(
    __lhs: time_point_system_clock_microseconds,
    __rhs: time_point_system_clock_microseconds,
) -> microseconds {
    op_sub_i64_micro_i64_micro(__lhs.time_since_epoch(), __rhs.time_since_epoch())
}
