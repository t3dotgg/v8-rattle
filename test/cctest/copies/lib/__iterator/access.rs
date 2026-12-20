// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/access.h

use crate::lib::__tree::{__tree_const_iterator_b076, __tree_node_98ed};
use crate::lib::map::{__map_const_iterator, map_string_SymbolInfo};

#[inline]
pub unsafe fn end_map_string_SymbolInfo(
    __c: *const map_string_SymbolInfo,
) -> __map_const_iterator<__tree_const_iterator_b076> {
    // --------
    map_string_SymbolInfo::end_const::<__tree_node_98ed>(__c)
}
