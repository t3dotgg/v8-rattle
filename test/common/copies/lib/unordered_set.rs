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
use rt::{Place as _, Ptr, Text as _};

impl UnorderedSetString {
    #[inline]
    pub unsafe fn insert_string(
        &self,
        p1: __hash_const_iterator<Ptr<__hash_node<string, string>>>,
        __x: Ptr<string>,
    ) -> __hash_const_iterator<Ptr<__hash_node<string, string>>> {
        self.insert_3(__x).first
    }
}
