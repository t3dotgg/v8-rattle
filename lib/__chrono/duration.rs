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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct duration_values_i64 {
    pub _empty: u8,
}

impl duration_values_i64 {
    #[inline]
    pub unsafe fn zero() -> i64 { 0 }

    #[inline]
    pub unsafe fn max() -> i64 { i64::MAX }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct duration_rtf80 {
    pub __rep_: rt::f80,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct nanoseconds {
    pub __rep_: i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct milliseconds {
    pub __rep_: i64,
}

impl nanoseconds {
    #[inline]
    pub unsafe fn new_i64_0(__r: i64) -> Self { Self { __rep_: __r } }
}

impl milliseconds {
    #[inline]
    pub unsafe fn new_i64_0(__r: i64) -> Self { Self { __rep_: __r } }
}

impl duration_rtf80 {
    #[inline]
    pub unsafe fn count(self) -> rt::f80 { self.__rep_ }
}

impl nanoseconds {
    #[inline]
    pub unsafe fn count(self) -> i64 { self.__rep_ }
}

impl milliseconds {
    #[inline]
    pub unsafe fn count(self) -> i64 { self.__rep_ }
}

impl nanoseconds {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__rep_ = (*this).__rep_.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn max() -> Self { Self::new_i64_0(duration_values_i64::max()) }
}
