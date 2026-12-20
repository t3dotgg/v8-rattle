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

use crate::lib::__iterator::advance::advance___wrap_iter_i8_ptr_isize_isize_0;
use crate::lib::__iterator::wrap_iter::__wrap_iter_i8_ptr;
use crate::test_::common::copies::lib::__iterator::advance::advance_31ac;
use crate::test_::common::copies::lib::__iterator::wrap_iter::__wrap_iter_TestInfo_ptr_ptr;

#[inline]
pub unsafe fn prev___wrap_iter_i8_ptr_0_isize(mut __x: __wrap_iter_i8_ptr, __n: isize) -> __wrap_iter_i8_ptr {
    advance___wrap_iter_i8_ptr_isize_isize_0(&raw mut __x, __n.wrapping_neg());
    __x
}

#[inline]
pub unsafe fn prev___wrap_iter_TestInfo_ptr_ptr_0(
    mut __x: __wrap_iter_TestInfo_ptr_ptr,
    __n: isize,
) -> __wrap_iter_TestInfo_ptr_ptr {
    advance_31ac(&raw mut __x, __n.wrapping_neg());
    __x
}

// LWG 3197
// It is unclear what the implications of "BidirectionalIterator" in the standard are.
// However, calling std::prev(non-bidi-iterator) is obviously an error and we should catch it at compile time.
#[inline]
pub unsafe fn prev___wrap_iter_i8_ptr_0(__it: __wrap_iter_i8_ptr) -> __wrap_iter_i8_ptr {
    prev___wrap_iter_i8_ptr_0_isize(__it, 1)
}
