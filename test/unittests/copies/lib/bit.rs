//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit/bit_width.h, third_party/libc++/src/include/__bit/has_single_bit.h

use crate::lib::bit::__bit_log2;
use crate::src::copies::lib::bit::__bit_log2_u32;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn bit_width_u32(__t: u32) -> i32 {
    (if __t == 0 { 0u32 } else { __bit_log2_u32(__t).wrapping_add(1) }) as i32
}

#[inline]
pub unsafe fn bit_width_usize(__t: usize) -> i32 {
    (if __t == 0 { 0usize } else { __bit_log2(__t).wrapping_add(1) }) as i32
}

#[inline]
pub unsafe fn has_single_bit(__t: usize) -> bool { __t.count_ones() == 1 }
