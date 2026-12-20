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

use crate::lib::hash_table::{__hash_const_iterator, __hash_node};
use crate::lib::string::string;
use crate::lib::unordered_set::UnorderedSetString;

impl UnorderedSetString {
    #[inline]
    pub unsafe fn insert_string(
        this: *mut Self,
        p1: __hash_const_iterator<*mut __hash_node<string, string>>,
        __x: *mut string,
    ) -> __hash_const_iterator<*mut __hash_node<string, string>> {
        Self::insert_3(this, __x).first
    }
}
