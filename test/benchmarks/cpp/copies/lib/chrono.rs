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

use std::marker::PhantomData;
use crate::lib::chrono::{DurationCastNano, duration, duration_cast, nanoseconds};
use crate::lib::ratio::ratio;
use rt::{Place as _, Ptr, Text as _};

impl DurationCastNano {
    #[inline]
    pub unsafe fn call(self, __fd: nanoseconds) -> duration<f64, ratio<1>> { duration::new(__fd.count() as f64 / 1e09) }
}

impl duration<f64, ratio<1>> {
    /// conversions
    #[inline]
    pub unsafe fn from_0_nano(__d: nanoseconds) -> Self {
        Self { __rep: duration_cast::<_, f64, 1, 1000000000, 0>(__d).count(), _of: PhantomData }
    }
}
