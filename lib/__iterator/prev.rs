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

use crate::copies::lib::__iterator::advance::advance_b54c;
use crate::lib::__tree::__tree_const_iterator_Region_ptr_f53d;

#[inline]
pub unsafe fn prev_15de(
    mut __x: __tree_const_iterator_Region_ptr_f53d,
    __n: isize,
) -> __tree_const_iterator_Region_ptr_f53d {
    advance_b54c(&raw mut __x, __n.wrapping_neg());
    __x
}

// LWG 3197
// It is unclear what the implications of "BidirectionalIterator" in the standard are.
// However, calling std::prev(non-bidi-iterator) is obviously an error and we should catch it at compile time.
#[inline]
pub unsafe fn prev_2de4(__it: __tree_const_iterator_Region_ptr_f53d) -> __tree_const_iterator_Region_ptr_f53d {
    prev_15de(__it, 1)
}
