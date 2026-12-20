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

use crate::lib::__iterator::prev::__Cr_prev_T_isize_32_fc787;
use crate::lib::__iterator::wrap_iter::__wrap_iter;

/// LWG 3197
/// It is unclear what the implications of "BidirectionalIterator" in the standard are.
/// However, calling std::prev(non-bidi-iterator) is obviously an error and we should catch it at compile time.
#[inline]
pub unsafe fn prev___wrap_iter_i8_ptr_0(__it: __wrap_iter<*mut i8>) -> __wrap_iter<*mut i8> {
    __Cr_prev_T_isize_32_fc787::<i8>(__it, 1)
}
