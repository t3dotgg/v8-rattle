//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit/countl.h

use crate::lib::bit::countl_zero;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __countl_zero(__t: u128) -> i32 { __t.leading_zeros() as i32 }

#[inline]
pub unsafe fn countl_one(__t: u8) -> i32 { countl_zero(!__t) }
