//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit/countl.h

#[inline]
pub unsafe fn __Cr___countl_zero_u32_u32_26_25bef(__t: u32) -> i32 { __t.leading_zeros() as i32 }

#[inline]
pub unsafe fn __Cr___countl_zero_u32_u32_26_4a4fe(__t: u32) -> i32 { __t.leading_zeros() as i32 }

#[inline]
pub unsafe fn __Cr___countl_zero_usize_usize_26_0ce46(__t: usize) -> i32 { __t.leading_zeros() as i32 }

#[inline]
pub unsafe fn __Cr___countl_zero_usize_usize_26_b0cf0(__t: usize) -> i32 { __t.leading_zeros() as i32 }

#[inline]
pub unsafe fn countl_zero_u32(__t: u32) -> i32 { __Cr___countl_zero_u32_u32_26_4a4fe(__t) }

#[inline]
pub unsafe fn countl_zero_usize(__t: usize) -> i32 { __Cr___countl_zero_usize_usize_26_b0cf0(__t) }
