//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit/bit_floor.h

use crate::src::copies::lib::__bit::bit_log2::__bit_log2_u32;

#[inline]
pub unsafe fn bit_floor_u32(__t: u32) -> u32 { if __t == 0 { 0 } else { 1u32.wrapping_shl(__bit_log2_u32(__t)) } }
