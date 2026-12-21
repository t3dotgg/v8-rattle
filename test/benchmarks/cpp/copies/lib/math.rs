//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__math/exponential_functions.h

use crate::src::copies::lib::math;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn pow(__x: isize, __y: i32) -> f64 { math::pow(__x as f64, __y as f64) }
