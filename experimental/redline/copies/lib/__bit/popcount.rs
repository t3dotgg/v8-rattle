//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit/popcount.h

#[inline]
pub unsafe fn __popcount_u8(__t: u8) -> i32 { __t.count_ones() as i32 }

#[inline]
pub unsafe fn popcount_u8(__t: u8) -> i32 { __popcount_u8(__t) }
