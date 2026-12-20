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
use crate::lib::hash_table::{HashTableU32, HashTableUsizeUsize, __hash_table};
use crate::lib::string::{HashBasicString, string};
use crate::lib::unordered_set::{
    UnorderedSetCanonicalTypeIndex, UnorderedSetHeapEntry, UnorderedSetInlineCacheState, UnorderedSetOpIndexAllocator,
    UnorderedSetStr, UnorderedSetString, UnorderedSetU32, UnorderedSetUsize,
};
use crate::src::maglev::maglev_node_type::NodeType;

impl UnorderedSetString {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize) {
        <__hash_table<string, HashBasicString, equal_to<string>>>::__reserve_unique(&raw mut (*this).__table, __n);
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

impl UnorderedSetUsize {
    #[inline]
    pub unsafe fn insert_copy_with_last_usize(this: *mut Self, mut __first: *const usize, __last: *const usize) {
        while __first != __last {
            HashTableUsizeUsize::__emplace_unique::<usize>(&raw mut (*this).__table, __first);
            __first = __first.add(1);
        }
    }
}

impl UnorderedSetU32 {
    #[inline]
    pub unsafe fn insert_copy_with_last_node_type(
        this: *mut Self,
        mut __first: *const NodeType,
        __last: *const NodeType,
    ) {
        while __first != __last {
            HashTableU32::__emplace_unique_node_type(&raw mut (*this).__table, __first);
            __first = __first.add(1);
        }
    }
}
