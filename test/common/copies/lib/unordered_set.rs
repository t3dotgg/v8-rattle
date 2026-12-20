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

use crate::lib::hash_table::{HashNodeI8CharTraits, __hash_const_iterator};
use crate::lib::string::basic_string;
use crate::lib::unordered_set::UnorderedSetString;

impl UnorderedSetString {
    #[inline]
    pub unsafe fn insert_string(
        this: *mut Self,
        p1: __hash_const_iterator<*mut HashNodeI8CharTraits>,
        __x: *mut basic_string<i8>,
    ) -> __hash_const_iterator<*mut HashNodeI8CharTraits> {
        Self::insert(this, __x).first
    }
}
