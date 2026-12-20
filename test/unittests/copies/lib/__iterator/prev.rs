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

use crate::test_::unittests::copies::lib::__iterator::advance::advance_i32_ptr_isize_isize_0;

#[inline]
pub unsafe fn prev_i32_ptr_0_isize(mut __x: *mut i32, __n: isize) -> *mut i32 {
    advance_i32_ptr_isize_isize_0(&raw mut __x, __n.wrapping_neg());
    __x
}

// LWG 3197
// It is unclear what the implications of "BidirectionalIterator" in the standard are.
// However, calling std::prev(non-bidi-iterator) is obviously an error and we should catch it at compile time.
#[inline]
pub unsafe fn prev_i32_ptr_0(__it: *mut i32) -> *mut i32 { prev_i32_ptr_0_isize(__it, 1) }
