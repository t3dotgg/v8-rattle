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
    HashNodeBoolString, HashNodeI32I32HashValueType, HashNodeStringBasicStringUsize, HashTableBoolString,
    HashTableI32I32Allocator, HashTableStringBasicStringUsize, __hash_iterator, __hash_node, __hash_table,
};
use crate::lib::string::string;
use crate::lib::unordered_map::{
    UnorderedMapBoolString, UnorderedMapCrashKeyStoreEntry, UnorderedMapEqualI32ScriptType,
    UnorderedMapEqualI8CharTraitsCrashKeyStoreEntry, UnorderedMapHasherI32I32, UnorderedMapHasherI32ScriptType,
    UnorderedMapHasherI8CharTraitsCrashKeyStoreEntry, UnorderedMapI32I32, UnorderedMapI32ScriptType,
    UnorderedMapStringBasicStringUsize, __hash_map_iterator,
};
use crate::lib::utility::{PairStringBasicStringCrashKeyStoreEntry, PairStringHashValueTypeHashMapIteratorBool, pair};
use crate::opaque::HashValueTypeCrashKeyStoreEntry;
use crate::src::objects::script::ScriptType;

impl UnorderedMapHasherI32I32 {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        hash::<i32>::assign(this as *mut hash<i32>, hash::<i32> { _empty: 0, _of: std::marker::PhantomData });
        this
    }
}

impl UnorderedMapHasherI32ScriptType {
    #[inline]
    pub unsafe fn call(self, __x: pair<ScriptType, i32>) -> usize {
        __hash_impl_2::<ScriptType> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first)
    }

    #[inline]
    pub unsafe fn call_x(self, __x: ScriptType) -> usize {
        __hash_impl_2::<ScriptType> { _empty: 0, _of: std::marker::PhantomData }.call(__x)
    }
}

impl UnorderedMapEqualI32ScriptType {
    #[inline]
    pub unsafe fn call(self, __x: pair<ScriptType, i32>, __y: pair<ScriptType, i32>) -> bool {
        equal_to::<ScriptType> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first, __y.first)
    }

    #[inline]
    pub unsafe fn call_y(self, __x: pair<ScriptType, i32>, __y: ScriptType) -> bool {
        equal_to::<ScriptType> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first, __y)
    }
}

impl UnorderedMapI32I32 {
    #[inline]
    pub unsafe fn assign(this: *mut Self, __u: *const Self) -> *mut Self {
        HashTableI32I32Allocator::assign(&raw mut (*this).__table, &raw const (*__u).__table);
        this
    }

    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        __x: *const pair<i32, i32>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeI32I32HashValueType>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeI32I32HashValueType>>, bool>::from_pair::<
            __hash_iterator<*mut HashNodeI32I32HashValueType>,
        >(HashTableI32I32Allocator::__emplace_unique_i32_hash_value_type(&raw mut (*this).__table, __x))
    }

    #[inline]
    pub unsafe fn insert_move_i32(
        this: *mut Self,
        __x: *mut pair<i32, i32>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeI32I32HashValueType>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeI32I32HashValueType>>, bool>::from_pair::<
            __hash_iterator<*mut HashNodeI32I32HashValueType>,
        >(HashTableI32I32Allocator::__emplace_unique_i32_hash_value_type_move(&raw mut (*this).__table, __x))
    }

    #[inline]
    pub unsafe fn insert_x_i32(
        this: *mut Self,
        __x: *const pair<i32, i32>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeI32I32HashValueType>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeI32I32HashValueType>>, bool>::from_pair::<
            __hash_iterator<*mut HashNodeI32I32HashValueType>,
        >(HashTableI32I32Allocator::__emplace_unique_i32_hash_value_type_2(&raw mut (*this).__table, __x))
    }

    #[inline]
    pub unsafe fn insert_x_i32_move(
        this: *mut Self,
        __x: *mut pair<i32, i32>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeI32I32HashValueType>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeI32I32HashValueType>>, bool>::from_pair::<
            __hash_iterator<*mut HashNodeI32I32HashValueType>,
        >(HashTableI32I32Allocator::__emplace_unique_i32_hash_value_type_move_2(&raw mut (*this).__table, __x))
    }
}

impl UnorderedMapStringBasicStringUsize {
    #[inline]
    pub unsafe fn insert_move_usize(
        this: *mut Self,
        __x: *mut pair<usize, string>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeStringBasicStringUsize>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeStringBasicStringUsize>>, bool>::from_pair::<
            __hash_iterator<*mut HashNodeStringBasicStringUsize>,
        >(HashTableStringBasicStringUsize::__emplace_unique_usize_hash_value_type(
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
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeBoolString>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeBoolString>>, bool>::from_pair::<
            __hash_iterator<*mut HashNodeBoolString>,
        >(HashTableBoolString::__emplace_unique_string(&raw mut (*this).__table, __x))
    }
}

impl UnorderedMapCrashKeyStoreEntry {
    #[inline]
    pub unsafe fn emplace_mutrtcvoid(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut *mut rt::c_void,
    ) -> PairStringHashValueTypeHashMapIteratorBool {
        PairStringHashValueTypeHashMapIteratorBool::from_pair::<
            __hash_iterator<*mut __hash_node<HashValueTypeCrashKeyStoreEntry, PairStringBasicStringCrashKeyStoreEntry>>,
        >(__hash_table::<
            HashValueTypeCrashKeyStoreEntry,
            UnorderedMapHasherI8CharTraitsCrashKeyStoreEntry,
            UnorderedMapEqualI8CharTraitsCrashKeyStoreEntry,
            PairStringBasicStringCrashKeyStoreEntry,
        >::__emplace_unique_mutrtcvoid(&raw mut (*this).__table, __args, __args_2))
    }
}

impl rt::Destroy for UnorderedMapI32I32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapI32I32) { UnorderedMapI32I32::destroy(this) }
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
