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

use crate::lib::chrono::{DurationCastNano, duration, nanoseconds};
use crate::lib::ratio::ratio;

impl DurationCastNano {
    #[inline]
    pub unsafe fn call(self, __fd: nanoseconds) -> duration<f64, ratio<1>> {
        duration::<f64, ratio<1>>::new(__fd.count() as f64 / 1e09)
    }
}

#[inline]
pub unsafe fn duration_cast(__fd: nanoseconds) -> duration<f64, ratio<1>> { rt::zeroed!(DurationCastNano).call(__fd) }
