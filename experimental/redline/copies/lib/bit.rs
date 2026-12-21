//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit/popcount.h

use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __popcount(__t: u8) -> i32 { __t.count_ones() as i32 }
