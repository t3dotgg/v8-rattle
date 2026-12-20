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

use crate::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_string_ptr;
use crate::src::torque::copies::lib::__iterator::advance::advance_6426;

#[inline]
pub unsafe fn next_0099(
    mut __x: reverse_iterator___wrap_iter_string_ptr,
    __n: isize,
) -> reverse_iterator___wrap_iter_string_ptr {
    advance_6426(&raw mut __x, __n);
    __x
}
