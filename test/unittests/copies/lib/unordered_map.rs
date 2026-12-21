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
    HashNodeBoolString, HashNodeI32I32HashValueType, HashNodeI32String, HashNodeUsizeString, __hash_iterator,
};
use crate::lib::string::string;
use crate::lib::tuple::{forward_as_tuple_2, forward_as_tuple_with_arg};
use crate::lib::unordered_map::{
    KeyCache, UnorderedMapBoolString, UnorderedMapHasherI32I32, UnorderedMapI32I32, UnorderedMapI32ScriptType,
    UnorderedMapI32String, UnorderedMapStringBasicStringUsize, UnorderedMapUsizeString, __hash_map_iterator,
};
use crate::lib::utility::{PIECEWISE_CONSTRUCT_STATIC, pair};
use crate::test_::unittests::objects::swiss_name_dictionary_infra::CachedKey;
use rt::{Place as _, Ptr, Text as _};

impl UnorderedMapHasherI32I32 {
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.p().cast::<hash<i32>>().assign(hash::<i32> { _empty: 0, _of: PhantomData });
        self.p()
    }
}

impl UnorderedMapI32I32 {
    #[inline]
    pub unsafe fn assign(&self, __u: Ptr<Self>) -> Ptr<Self> {
        self.__table.assign(__u.__table.p());
        self.p()
    }

    #[inline]
    pub unsafe fn insert(
        &self,
        __x: Ptr<pair<i32, i32>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>>, bool>::from_pair(
            self.__table.__emplace_unique_pair::<Ptr<pair<i32, i32>>>(__x),
        )
    }

    #[inline]
    pub unsafe fn insert_value_i32(
        &self,
        __x: Ptr<pair<i32, i32>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>>, bool>::from_pair(
            self.__table.__emplace_unique_i32_hash_value_type(__x),
        )
    }
}

impl UnorderedMapI32String {
    #[inline]
    pub unsafe fn insert_move_string(
        &self,
        __x: Ptr<pair<string, i32>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeI32String>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeI32String>>>, bool>::from_pair(
            self.__table.__emplace_unique_string_hash_value_type(__x),
        )
    }
}

impl UnorderedMapBoolString {
    #[inline]
    pub unsafe fn insert_value_bool(
        &self,
        __x: Ptr<pair<Ptr<i8>, bool>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeBoolString>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeBoolString>>>, bool>::from_pair(
            self.__table.__emplace_unique_string_hash_value_type(__x),
        )
    }
}

impl UnorderedMapUsizeString {
    #[inline]
    pub unsafe fn emplace_string_basic_string(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<usize>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeUsizeString>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeUsizeString>>>, bool>::from_pair(
            self.__table.__emplace_unique_2::<string, usize, Ptr<string>, Ptr<usize>>(__args, __args_2),
        )
    }
}

impl rt::Destroy for UnorderedMapI32I32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapI32I32) { UnorderedMapI32I32::destroy_2(&*this) }
}

impl rt::Destroy for UnorderedMapStringBasicStringUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapStringBasicStringUsize) {
        UnorderedMapStringBasicStringUsize::destroy(&*this)
    }
}

impl rt::Destroy for UnorderedMapI32ScriptType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapI32ScriptType) { UnorderedMapI32ScriptType::destroy_2(&*this) }
}

impl KeyCache {
    pub unsafe fn index_copy_string_basic_string(&self, __k: Ptr<string>) -> Ptr<CachedKey> {
        self.__table
            .__emplace_unique_string_tuple(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }
}
