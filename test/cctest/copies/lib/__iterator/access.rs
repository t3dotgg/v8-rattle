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

use crate::lib::initializer_list::initializer_list_string;
use crate::lib::string::string;
use crate::test_::cctest::copies::lib::__iterator::wrap_iter::__wrap_iter_SymbolVectorElem_ptr;
use crate::test_::cctest::copies::lib::__vector::vector::vector_SymbolVectorElem;
use crate::test_::cctest::copies::lib::map::{__map_const_iterator_84d7, map_string_SymbolInfo};

#[inline]
pub unsafe fn begin_initializer_list_string(__c: initializer_list_string) -> *const string { __c.begin() }

#[inline]
pub unsafe fn end_vector_SymbolVectorElem(__c: *mut vector_SymbolVectorElem) -> __wrap_iter_SymbolVectorElem_ptr {
    vector_SymbolVectorElem::end(__c)
}

#[inline]
pub unsafe fn end_initializer_list_string(__c: initializer_list_string) -> *const string { __c.end() }

#[inline]
pub unsafe fn end_map_string_SymbolInfo(__c: *const map_string_SymbolInfo) -> __map_const_iterator_84d7 {
    map_string_SymbolInfo::end(__c)
}
