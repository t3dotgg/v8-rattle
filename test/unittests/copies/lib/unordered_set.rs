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
use crate::lib::hash_table::{HashTableCanonicalTypeIndex, __hash_table};
use crate::lib::string::{HashBasicString, string};
use crate::lib::unordered_set::{
    UnorderedSetCanonicalTypeIndex, UnorderedSetHeapEntry, UnorderedSetInlineCacheState, UnorderedSetOpIndexAllocator,
    UnorderedSetStr, UnorderedSetString,
};
use crate::lib::utility::PairCanonicalTypeIndexHashConstIterator;
use crate::src::wasm::value_type::CanonicalTypeIndex;

impl UnorderedSetCanonicalTypeIndex {
    #[inline]
    pub unsafe fn insert_copy_canonical_type_index(
        this: *mut Self,
        __x: *const CanonicalTypeIndex,
    ) -> PairCanonicalTypeIndexHashConstIterator {
        PairCanonicalTypeIndexHashConstIterator::from_pair(
            HashTableCanonicalTypeIndex::__emplace_unique_canonical_type_index(&raw mut (*this).__table, __x),
        )
    }
}

impl UnorderedSetString {
    #[inline]
    pub unsafe fn erase_value_string(this: *mut Self, __k: *const string) -> usize {
        <__hash_table<string, HashBasicString, equal_to<string>>>::__erase_unique_string(&raw mut (*this).__table, __k)
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize) {
        __hash_table::__reserve_unique(&raw mut (*this).__table, __n);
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

impl rt::Destroy for UnorderedSetOpIndexAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetOpIndexAllocator) { UnorderedSetOpIndexAllocator::destroy(this) }
}

impl rt::Destroy for UnorderedSetCanonicalTypeIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetCanonicalTypeIndex) { UnorderedSetCanonicalTypeIndex::destroy(this) }
}
