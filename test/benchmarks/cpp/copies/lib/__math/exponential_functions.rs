//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__math/exponential_functions.h

use crate::lib::__math::exponential_functions::pow_i32;

#[inline]
pub unsafe fn pow_isize_i32_0(__x: isize, __y: i32) -> f64 { pow_i32(__x as f64, __y as f64) }
