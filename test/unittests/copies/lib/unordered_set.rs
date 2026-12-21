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
use crate::lib::unordered_set::{
    UnorderedSetCanonicalTypeIndex, UnorderedSetHeapEntry, UnorderedSetInlineCacheState, UnorderedSetNodeType,
    UnorderedSetOpIndexAllocator, UnorderedSetStr, UnorderedSetString, UnorderedSetUsize,
};
use crate::src::common::globals::InlineCacheState;
use crate::src::maglev::maglev_node_type::NodeType;
use rt::{Place as _, Ptr, Text as _};

impl UnorderedSetInlineCacheState {
    #[inline]
    pub unsafe fn find_mut_inline_cache_state(
        &self,
        __k: Ptr<InlineCacheState>,
    ) -> __hash_const_iterator<Ptr<__hash_node<InlineCacheState, InlineCacheState>>> {
        __hash_const_iterator::from___hash_node(self.__table.find_mut_inline_cache_state(__k))
    }

    #[inline]
    pub unsafe fn find_inline_cache_state(
        &self,
        __k: Ptr<InlineCacheState>,
    ) -> __hash_const_iterator<Ptr<__hash_node<InlineCacheState, InlineCacheState>>> {
        self.__table.find(__k)
    }
}

impl UnorderedSetString {
    #[inline]
    pub unsafe fn reserve(&self, __n: usize) { self.__table.__reserve_unique(__n); }
}

impl rt::Destroy for UnorderedSetStr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetStr) { UnorderedSetStr::destroy(&*this) }
}

impl rt::Destroy for UnorderedSetHeapEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetHeapEntry) { UnorderedSetHeapEntry::destroy(&*this) }
}

impl rt::Destroy for UnorderedSetInlineCacheState {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetInlineCacheState) { UnorderedSetInlineCacheState::destroy(&*this) }
}

impl rt::Destroy for UnorderedSetOpIndexAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetOpIndexAllocator) { UnorderedSetOpIndexAllocator::destroy(&*this) }
}

impl rt::Destroy for UnorderedSetNodeType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetNodeType) { UnorderedSetNodeType::destroy(&*this) }
}

impl rt::Destroy for UnorderedSetCanonicalTypeIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetCanonicalTypeIndex) { UnorderedSetCanonicalTypeIndex::destroy(&*this) }
}

impl UnorderedSetUsize {
    #[inline]
    pub unsafe fn insert_copy_with_last_usize(&self, mut __first: Ptr<usize>, __last: Ptr<usize>) {
        while __first != __last {
            self.__table.__emplace_unique::<Ptr<usize>, usize>(__first);
            __first = __first.add(1);
        }
    }
}

impl UnorderedSetNodeType {
    #[inline]
    pub unsafe fn insert_copy_with_last_node_type(&self, mut __first: Ptr<NodeType>, __last: Ptr<NodeType>) {
        while __first != __last {
            self.__table.__emplace_unique_2(__first);
            __first = __first.add(1);
        }
    }
}
