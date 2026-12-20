// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/next.h

use crate::lib::__iterator::advance::advance_const_u32_ptr_isize_isize_0;

#[inline]
pub unsafe fn next_const_u32_ptr_0(mut __x: *const u32, __n: isize) -> *const u32 {
    advance_const_u32_ptr_isize_isize_0(&raw mut __x, __n);
    __x
}
