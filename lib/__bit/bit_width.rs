//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit/bit_width.h

use crate::src::copies::lib::__bit::bit_log2::__bit_log2_u8;

#[inline]
pub unsafe fn bit_width_u8(__t: u8) -> i32 { if __t == 0 { 0 } else { (__bit_log2_u8(__t) as i32).wrapping_add(1) } }
