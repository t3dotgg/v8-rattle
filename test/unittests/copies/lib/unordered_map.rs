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

use std::marker::PhantomData;
use crate::lib::functional::hash;
use crate::lib::hash_table::{
    HashNodeBoolString, HashNodeI32I32HashValueType, HashNodeUsizeString, HashTableBoolString,
    HashTableI32I32Allocator, HashTableUsizeString, __hash_iterator,
};
use crate::lib::string::string;
use crate::lib::unordered_map::{
    UnorderedMapBoolString, UnorderedMapHasherI32I32, UnorderedMapI32I32, UnorderedMapI32ScriptType,
    UnorderedMapStringBasicStringUsize, UnorderedMapUsizeString, __hash_map_iterator,
};
use crate::lib::utility::pair;

impl UnorderedMapHasherI32I32 {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        hash::<i32>::assign(this as *mut hash<i32>, hash::<i32> { _empty: 0, _of: PhantomData });
        this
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
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeI32I32HashValueType>>, bool>::from_pair(
            HashTableI32I32Allocator::__emplace_unique_i32_hash_value_type_i32(&raw mut (*this).__table, __x),
        )
    }

    #[inline]
    pub unsafe fn insert_value_i32(
        this: *mut Self,
        __x: *const pair<i32, i32>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeI32I32HashValueType>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeI32I32HashValueType>>, bool>::from_pair(
            HashTableI32I32Allocator::__emplace_unique_i32_hash_value_type_i32_2(&raw mut (*this).__table, __x),
        )
    }
}

impl UnorderedMapBoolString {
    #[inline]
    pub unsafe fn insert_value_bool(
        this: *mut Self,
        __x: *mut pair<*mut i8, bool>,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeBoolString>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeBoolString>>, bool>::from_pair(
            HashTableBoolString::__emplace_unique_string_hash_value_type(&raw mut (*this).__table, __x),
        )
    }
}

impl UnorderedMapUsizeString {
    #[inline]
    pub unsafe fn emplace_usize(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut usize,
    ) -> pair<__hash_map_iterator<__hash_iterator<*mut HashNodeUsizeString>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<*mut HashNodeUsizeString>>, bool>::from_pair(
            HashTableUsizeString::__emplace_unique_2::<string, usize>(&raw mut (*this).__table, __args, __args_2),
        )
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
