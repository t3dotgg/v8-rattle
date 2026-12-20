//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit/bit_log2.h

use crate::lib::__bit::countl::__Cr___countl_zero_usize_usize_26_0ce46;

#[inline]
pub unsafe fn __bit_log2_usize(__t: usize) -> usize {
    (64i32 - 1).wrapping_sub(__Cr___countl_zero_usize_usize_26_0ce46(__t)) as usize
}
