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

use crate::src::torque::copies::lib::__iterator::advance::advance_696b;
use crate::src::torque::copies::lib::__iterator::wrap_iter::__wrap_iter_ExternMacro_ptr_ptr;

#[inline]
pub unsafe fn prev_32b1(mut __x: __wrap_iter_ExternMacro_ptr_ptr, __n: isize) -> __wrap_iter_ExternMacro_ptr_ptr {
    advance_696b(&raw mut __x, __n.wrapping_neg());
    __x
}
