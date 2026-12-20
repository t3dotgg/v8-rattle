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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __duration_cast_nanoseconds_a620 {
    pub _empty: u8,
}

impl __duration_cast_nanoseconds_a620 {
    #[inline]
    pub unsafe fn call(self, __fd: nanoseconds) -> duration_f64 { duration_f64::new_f64_0(__fd.count() as f64 / 1e09) }
}

#[inline]
pub unsafe fn duration_cast_duration_f64_i64_nano_0(__fd: nanoseconds) -> duration_f64 {
    rt::zeroed!(__duration_cast_nanoseconds_a620).call(__fd)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct duration_f64 {
    pub __rep_: f64,
}

impl duration_f64 {
    #[inline]
    pub unsafe fn new_f64_0(__r: f64) -> Self { Self { __rep_: __r } }

    // conversions
    #[inline]
    pub unsafe fn new_i64_nano_0(__d: nanoseconds) -> Self {
        Self { __rep_: duration_cast_duration_f64_i64_nano_0(__d).count() }
    }

    #[inline]
    pub unsafe fn count(self) -> f64 { self.__rep_ }
}
