// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/cwchar

use crate::imports::wmemchr;

#[inline]
pub unsafe fn __constexpr_wmemchr_i32_i32(__str: *mut i32, __value: i32, __count: usize) -> *mut i32 {
    let value_buffer: i32 = (&raw const __value).read_unaligned();
    wmemchr(__str, value_buffer, __count)
}
