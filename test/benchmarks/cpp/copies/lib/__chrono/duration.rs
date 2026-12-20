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

use crate::lib::__chrono::duration::{chrono___duration_cast_637e9, duration_f64, nanoseconds};

impl chrono___duration_cast_637e9<nanoseconds, duration_f64> {
    #[inline]
    pub unsafe fn call_nanoseconds_ref(self, __fd: nanoseconds) -> duration_f64 {
        duration_f64::new(__fd.count() as f64 / 1e09)
    }
}

#[inline]
pub unsafe fn duration_cast_duration_f64_i64_nano_0(__fd: nanoseconds) -> duration_f64 {
    rt::zeroed!(chrono___duration_cast_637e9<nanoseconds, duration_f64>).call_nanoseconds_ref(__fd)
}

impl duration_f64 {
    /// conversions
    #[inline]
    pub unsafe fn new_i64_nano_0(__d: nanoseconds) -> Self {
        Self { __rep_: duration_cast_duration_f64_i64_nano_0(__d).count(), _of: std::marker::PhantomData }
    }
}
