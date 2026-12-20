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

use crate::copies::lib::__iterator::advance::advance_b54c;
use crate::lib::__tree::__tree_const_iterator_Region_ptr_f53d;

#[inline]
pub unsafe fn next_0d41(
    mut __x: __tree_const_iterator_Region_ptr_f53d,
    __n: isize,
) -> __tree_const_iterator_Region_ptr_f53d {
    advance_b54c(&raw mut __x, __n);
    __x
}
