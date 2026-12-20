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

use crate::experimental::redline::copies::lib::__iterator::advance::advance_9690;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_u32_ptr;

#[inline]
pub unsafe fn prev___wrap_iter_u32_ptr_0(mut __x: __wrap_iter_u32_ptr, __n: isize) -> __wrap_iter_u32_ptr {
    advance_9690(&raw mut __x, __n.wrapping_neg());
    __x
}
