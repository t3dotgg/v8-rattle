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

use crate::lib::__chrono::duration::{nanoseconds, seconds};

// Duration +

#[inline]
pub unsafe fn op_add_i64_nano_i64_ratio_1(__lhs: nanoseconds, __rhs: seconds) -> nanoseconds {
    nanoseconds::new(
        __lhs.count().wrapping_add(nanoseconds::chrono_new_T_227_ee2b1::<1, 1000000000, 1000000000>(__rhs).count()),
    )
}
