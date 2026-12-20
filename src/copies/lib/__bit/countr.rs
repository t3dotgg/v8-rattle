//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit/countr.h

#[inline]
pub unsafe fn __countr_zero_u8(__t: u8) -> i32 { __t.trailing_zeros() as i32 }

#[inline]
pub unsafe fn __countr_zero_u32(__t: u32) -> i32 { __t.trailing_zeros() as i32 }

#[inline]
pub unsafe fn __countr_zero_usize(__t: usize) -> i32 { __t.trailing_zeros() as i32 }

#[inline]
pub unsafe fn __countr_zero_u16(__t: u16) -> i32 { __t.trailing_zeros() as i32 }

#[inline]
pub unsafe fn countr_zero_u32(__t: u32) -> i32 { __countr_zero_u32(__t) }
