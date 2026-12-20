//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/make_unsigned.h

#[inline]
pub unsafe fn __to_unsigned_like_i32(__x: i32) -> u32 { __x as u32 }

#[inline]
pub unsafe fn __to_unsigned_like_isize(__x: isize) -> usize { __x as usize }

#[inline]
pub unsafe fn __to_unsigned_like_i16(__x: i16) -> u16 { __x as u16 }

#[inline]
pub unsafe fn __to_unsigned_like_u16(__x: u16) -> u16 { __x }
