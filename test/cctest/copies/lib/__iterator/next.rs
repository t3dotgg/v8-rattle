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

use crate::src::copies::lib::__iterator::wrap_iter::__Cr___wrap_iter_Node_ptr_ptr_5c006;
use crate::test_::cctest::copies::lib::__iterator::advance::advance_09d6;

#[inline]
pub unsafe fn next___wrap_iter_Node_ptr_ptr_0(
    mut __x: __Cr___wrap_iter_Node_ptr_ptr_5c006,
    __n: isize,
) -> __Cr___wrap_iter_Node_ptr_ptr_5c006 {
    advance_09d6(&raw mut __x, __n);
    __x
}
