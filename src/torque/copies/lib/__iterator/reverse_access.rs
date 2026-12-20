// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/reverse_access.h

use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__tree::__tree_iterator_a6cf;
use crate::lib::map::{__map_iterator, map_string_Symbol};

#[inline]
pub unsafe fn rbegin_map_string_Symbol(
    __c: *mut map_string_Symbol,
) -> reverse_iterator<__map_iterator<__tree_iterator_a6cf>> {
    // --------
    map_string_Symbol::rbegin(__c)
}

#[inline]
pub unsafe fn rend_map_string_Symbol(
    __c: *mut map_string_Symbol,
) -> reverse_iterator<__map_iterator<__tree_iterator_a6cf>> {
    // --------
    map_string_Symbol::rend(__c)
}
