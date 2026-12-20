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

use crate::lib::hash_table::HashTableI8CharTraits;
use crate::lib::unordered_set::{
    UnorderedSetCanonicalTypeIndex, UnorderedSetHeapEntry, UnorderedSetInlineCacheState,
    UnorderedSetOpIndexOpIndexAllocator, UnorderedSetStr, UnorderedSetString,
};

impl UnorderedSetString {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize) {
        HashTableI8CharTraits::__reserve_unique(&raw mut (*this).__table, __n);
    }
}

impl rt::Destroy for UnorderedSetStr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetStr) { UnorderedSetStr::destroy(this) }
}

impl rt::Destroy for UnorderedSetHeapEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetHeapEntry) { UnorderedSetHeapEntry::destroy(this) }
}

impl rt::Destroy for UnorderedSetInlineCacheState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetInlineCacheState) { UnorderedSetInlineCacheState::destroy(this) }
}

impl rt::Destroy for UnorderedSetOpIndexOpIndexAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetOpIndexOpIndexAllocator) {
        UnorderedSetOpIndexOpIndexAllocator::destroy(this)
    }
}

impl rt::Destroy for UnorderedSetCanonicalTypeIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetCanonicalTypeIndex) { UnorderedSetCanonicalTypeIndex::destroy(this) }
}
