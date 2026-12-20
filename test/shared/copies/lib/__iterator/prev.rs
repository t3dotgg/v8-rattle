// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/prev.h

use crate::lib::__iterator::advance::advance_i8_ptr_isize_isize_0;

#[inline]
pub unsafe fn prev_i8_ptr_0(mut __x: *mut i8, __n: isize) -> *mut i8 {
    advance_i8_ptr_isize_isize_0(&raw mut __x, __n.wrapping_neg());
    __x
}
