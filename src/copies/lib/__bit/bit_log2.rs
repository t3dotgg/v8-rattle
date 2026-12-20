//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit/bit_log2.h

use crate::lib::__bit::countl::{__Cr___countl_zero_u32_u32_26_4a4fe, __Cr___countl_zero_usize_usize_26_b0cf0};
use crate::src::copies::lib::__bit::countl::__countl_zero_u8;

#[inline]
pub unsafe fn __bit_log2_u8(__t: u8) -> u8 { (8i32 - 1).wrapping_sub(__countl_zero_u8(__t)) as u8 }

#[inline]
pub unsafe fn __bit_log2_u32(__t: u32) -> u32 {
    (32i32 - 1).wrapping_sub(__Cr___countl_zero_u32_u32_26_4a4fe(__t)) as u32
}

#[inline]
pub unsafe fn __bit_log2_usize(__t: usize) -> usize {
    (64i32 - 1).wrapping_sub(__Cr___countl_zero_usize_usize_26_b0cf0(__t)) as usize
}
