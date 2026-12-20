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

use crate::lib::hash_table::{HashConstIteratorU32HashNodePtr, HashIteratorU32HashNodePtr, HashTableU32};
use crate::lib::unordered_set::{UnorderedSetIsize, UnorderedSetU32};
use crate::lib::utility::pair;

impl UnorderedSetU32 {
    #[inline]
    pub unsafe fn insert_x_u32(this: *mut Self, __x: *const u32) -> pair<HashConstIteratorU32HashNodePtr, bool> {
        pair::<HashConstIteratorU32HashNodePtr, bool>::from_pair_move::<HashIteratorU32HashNodePtr>(
            HashTableU32::__emplace_unique_u32_u32(&raw mut (*this).__table, __x),
        )
    }
}

impl rt::Destroy for UnorderedSetIsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetIsize) { UnorderedSetIsize::destroy(this) }
}
