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

use crate::lib::chrono::{DurationCastRatio, DurationF64, DurationI64Nano};

impl DurationCastRatio<DurationI64Nano, DurationF64> {
    #[inline]
    pub unsafe fn call_nanoseconds(self, __fd: DurationI64Nano) -> DurationF64 {
        DurationF64::new(__fd.count() as f64 / 1e09)
    }
}

#[inline]
pub unsafe fn duration_cast(__fd: DurationI64Nano) -> DurationF64 {
    rt::zeroed!(DurationCastRatio<DurationI64Nano, DurationF64>).call_nanoseconds(__fd)
}
