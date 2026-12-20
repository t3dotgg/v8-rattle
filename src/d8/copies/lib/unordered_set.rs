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

use crate::lib::hash_table::HashTableWorker;
use crate::lib::unordered_set::UnorderedSetWorker;

impl UnorderedSetWorker {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __u: *mut Self) {
        HashTableWorker::swap(&raw mut (*this).__table, &raw mut (*__u).__table);
    }
}

impl rt::Destroy for UnorderedSetWorker {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetWorker) { UnorderedSetWorker::destroy_3(this) }
}
