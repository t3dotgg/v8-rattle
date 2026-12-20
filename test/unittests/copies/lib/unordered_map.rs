// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_map

use crate::lib::functional::{__hash_impl_2, equal_to, hash};
use crate::lib::hash_table::{
    HashIteratorString, HashIteratorUsizeHashValueTypeHashNodePtr, HashNodeI32I32, HashTableBoolString,
    HashTableI32I32PairAllocator, HashTableStringBasicStringUsize, __hash_iterator,
};
use crate::lib::unordered_map::{
    UnorderedMapBoolString, UnorderedMapEqualI32ScriptType, UnorderedMapHasherI32I32, UnorderedMapHasherI32ScriptType,
    UnorderedMapI32I32PairAllocator, UnorderedMapI32ScriptType, UnorderedMapStringBasicStringUsize,
};
use crate::lib::utility::{
    PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator,
    PairStringHashValueTypeHashNodePtrHashIteratorHashMapIteratorBool, PairUsizeConstString,
    PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator_3, pair,
};
use crate::src::objects::script::ScriptType;

impl UnorderedMapHasherI32I32 {
    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        hash::<i32>::assign(this as *mut hash<i32>, hash::<i32> { _empty: 0, _of: std::marker::PhantomData });
        this
    }
}

impl UnorderedMapHasherI32ScriptType {
    #[inline]
    pub unsafe fn call_x_script_type(self, __x: ScriptType) -> usize {
        __hash_impl_2::<ScriptType> { _empty: 0, _of: std::marker::PhantomData }.call(__x)
    }
}

impl UnorderedMapEqualI32ScriptType {
    #[inline]
    pub unsafe fn call_y_script_type(self, __x: pair<ScriptType, i32>, __y: ScriptType) -> bool {
        equal_to::<ScriptType> { _empty: 0, _of: std::marker::PhantomData }.call_script_type(__x.first, __y)
    }
}

impl UnorderedMapI32I32PairAllocator {
    #[inline]
    pub unsafe fn assign(this: *mut Self, __u: *const Self) -> *mut Self {
        HashTableI32I32PairAllocator::assign(&raw mut (*this).__table, &raw const (*__u).__table);
        this
    }

    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        __x: *const pair<i32, i32>,
    ) -> PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator {
        PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator::from_pair_move::<__hash_iterator<*mut HashNodeI32I32>>(
            HashTableI32I32PairAllocator::__emplace_unique_pair(&raw mut (*this).__table, __x),
        )
    }

    #[inline]
    pub unsafe fn insert_move_i32(
        this: *mut Self,
        __x: *mut pair<i32, i32>,
    ) -> PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator {
        PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator::from_pair_move::<__hash_iterator<*mut HashNodeI32I32>>(
            HashTableI32I32PairAllocator::__emplace_unique_i32___hash_value_type_i32_pair_move(
                &raw mut (*this).__table,
                __x,
            ),
        )
    }

    #[inline]
    pub unsafe fn insert_x_i32_pair(
        this: *mut Self,
        __x: *const pair<i32, i32>,
    ) -> PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator {
        PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator::from_pair_move::<__hash_iterator<*mut HashNodeI32I32>>(
            HashTableI32I32PairAllocator::__emplace_unique_i32___hash_value_type_i32_pair(
                &raw mut (*this).__table,
                __x,
            ),
        )
    }

    #[inline]
    pub unsafe fn insert_x_i32_pair_move(
        this: *mut Self,
        __x: *mut pair<i32, i32>,
    ) -> PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator {
        PairI32HashValueTypeHashNodePtrHashIteratorHashMapIterator::from_pair_move::<__hash_iterator<*mut HashNodeI32I32>>(
            HashTableI32I32PairAllocator::__emplace_unique_i32___hash_value_type_i32_pair_move_2(
                &raw mut (*this).__table,
                __x,
            ),
        )
    }
}

impl UnorderedMapStringBasicStringUsize {
    #[inline]
    pub unsafe fn insert_move_usize(
        this: *mut Self,
        __x: *mut PairUsizeConstString,
    ) -> PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator_3 {
        PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator_3::from_pair_move::<
            HashIteratorUsizeHashValueTypeHashNodePtr,
        >(HashTableStringBasicStringUsize::__emplace_unique_usize___hash_value_type(
            &raw mut (*this).__table,
            __x,
        ))
    }
}

impl UnorderedMapBoolString {
    #[inline]
    pub unsafe fn insert_x_string(
        this: *mut Self,
        __x: *mut pair<*mut i8, bool>,
    ) -> PairStringHashValueTypeHashNodePtrHashIteratorHashMapIteratorBool {
        PairStringHashValueTypeHashNodePtrHashIteratorHashMapIteratorBool::from_pair_move::<HashIteratorString>(
            HashTableBoolString::__emplace_unique_string___hash_value_type(&raw mut (*this).__table, __x),
        )
    }
}

impl rt::Destroy for UnorderedMapI32I32PairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapI32I32PairAllocator) { UnorderedMapI32I32PairAllocator::destroy(this) }
}

impl rt::Destroy for UnorderedMapStringBasicStringUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapStringBasicStringUsize) {
        UnorderedMapStringBasicStringUsize::destroy_2(this)
    }
}

impl rt::Destroy for UnorderedMapI32ScriptType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapI32ScriptType) { UnorderedMapI32ScriptType::destroy(this) }
}
