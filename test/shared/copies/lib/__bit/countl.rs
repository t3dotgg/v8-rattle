//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit/countl.h

use crate::src::copies::lib::__bit::countl::__countl_zero_u8;

#[inline]
pub unsafe fn __countl_zero_u128(__t: u128) -> i32 { __t.leading_zeros() as i32 }

#[inline]
pub unsafe fn countl_zero_u8(__t: u8) -> i32 { __countl_zero_u8(__t) }

#[inline]
pub unsafe fn countl_one_u8(__t: u8) -> i32 { countl_zero_u8(!__t) }
