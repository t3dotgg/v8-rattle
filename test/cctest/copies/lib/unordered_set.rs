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

use crate::lib::hash_table::{HashTableU32, __hash_iterator, __hash_node};
use crate::lib::unordered_set::{UnorderedSetIsize, UnorderedSetU32};
use crate::lib::utility::PairU32HashNodeHashConstIterator;

impl UnorderedSetU32 {
    #[inline]
    pub unsafe fn insert_copy_u32(this: *mut Self, __x: *const u32) -> PairU32HashNodeHashConstIterator {
        PairU32HashNodeHashConstIterator::from_pair::<__hash_iterator<*mut __hash_node<u32, u32>>>(
            HashTableU32::__emplace_unique_u32_u32(&raw mut (*this).__table, __x),
        )
    }
}

impl rt::Destroy for UnorderedSetIsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetIsize) { UnorderedSetIsize::destroy(this) }
}
