// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_set

use crate::lib::functional::equal_to;
use crate::lib::hash_table::{__hash_const_iterator, __hash_node, __hash_table};
use crate::lib::string::{HashBasicString, string};
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::PairStringHashNodeHashConstIterator;

impl UnorderedSetString {
    #[inline]
    pub unsafe fn insert_string(this: *mut Self, __x: *mut string) -> PairStringHashNodeHashConstIterator {
        PairStringHashNodeHashConstIterator::from_pair(<__hash_table<string, HashBasicString, equal_to<string>>>::__emplace_unique_string_basic_string_basic_string(&raw mut (*this).__table, __x))
    }

    #[inline]
    pub unsafe fn insert_string_2(
        this: *mut Self,
        p1: __hash_const_iterator<*mut __hash_node<string, string>>,
        __x: *mut string,
    ) -> __hash_const_iterator<*mut __hash_node<string, string>> {
        Self::insert_string(this, __x).first
    }

    #[inline]
    pub unsafe fn find_string(
        this: *const Self,
        __k: *const string,
    ) -> __hash_const_iterator<*mut __hash_node<string, string>> {
        <__hash_table<string, HashBasicString, equal_to<string>>>::find_string_2(&raw const (*this).__table, __k)
    }
}
