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

use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_const_iterator_b076};
use crate::lib::__utility::pair::pair_const_string_SymbolInfo;
use crate::lib::map::{__map_const_iterator, map_string_SymbolInfo};
use crate::opaque::__value_type_string_SymbolInfo;

#[inline]
pub unsafe fn end_map_string_SymbolInfo(
    __c: *const map_string_SymbolInfo,
) -> __map_const_iterator<__tree_const_iterator_b076> {
    // --------
    map_string_SymbolInfo::end_const::<
        __Cr___tree_node_c55ed<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo>,
    >(__c)
}
