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
use crate::lib::hash_table::{
    HashTableBlockBlock, HashTableClassType, __hash_const_iterator, __hash_iterator, __hash_node, __hash_table,
    ne_hash_const_iterator,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{HashBasicString, string};
use crate::lib::unordered_set::{
    UnorderedSetBlock, UnorderedSetBuiltinPointerType, UnorderedSetClassType, UnorderedSetMacro, UnorderedSetString,
    UnorderedSetUnionType,
};
use crate::lib::utility::PairClassTypeHashConstIterator;
use crate::src::torque::cfg::Block;
use crate::src::torque::types::ClassType;

impl UnorderedSetClassType {
    #[inline]
    pub unsafe fn insert_class_type(this: *mut Self, __x: *mut *const ClassType) -> PairClassTypeHashConstIterator {
        PairClassTypeHashConstIterator::from_pair::<__hash_iterator<*mut __hash_node<*const ClassType, *const ClassType>>>(
            HashTableClassType::__emplace_unique_class_type(&raw mut (*this).__table, __x),
        )
    }
}

impl UnorderedSetBlock {
    #[inline]
    pub unsafe fn find_mut_block(
        this: *mut Self,
        __k: *const *mut Block,
    ) -> __hash_const_iterator<*mut __hash_node<*mut Block, *mut Block>> {
        __hash_const_iterator::from___hash_node(HashTableBlockBlock::find_mut_3(&raw mut (*this).__table, __k))
    }
}

impl UnorderedSetString {
    #[inline]
    pub unsafe fn find(
        this: *const Self,
        __k: *const string,
    ) -> __hash_const_iterator<*mut __hash_node<string, string>> {
        <__hash_table<string, HashBasicString, equal_to<string>>>::find_string(&raw const (*this).__table, __k)
    }

    #[inline]
    pub unsafe fn contains_string(this: *const Self, __k: *const string) -> bool {
        ne_hash_const_iterator::<string, string>(Self::find(this, __k), Self::end(this))
    }

    pub unsafe fn construct(this: *mut Self, __il: initializer_list<string>) {
        (*this).__table = __hash_table::new_2();

        Self::insert_copy_with_last(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_copy_with_last(this: *mut Self, mut __first: *const string, __last: *const string) {
        while __first != __last {
            __hash_table::__emplace_unique::<*const string, _, string>(&raw mut (*this).__table, __first);
            __first = __first.add(1);
        }
    }
}

impl rt::Destroy for UnorderedSetClassType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetClassType) { UnorderedSetClassType::destroy_3(this) }
}

impl rt::Destroy for UnorderedSetMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetMacro) { UnorderedSetMacro::destroy_3(this) }
}

impl rt::Destroy for UnorderedSetBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetBlock) { UnorderedSetBlock::destroy_3(this) }
}

impl rt::Destroy for UnorderedSetBuiltinPointerType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetBuiltinPointerType) { UnorderedSetBuiltinPointerType::destroy_4(this) }
}

impl rt::Destroy for UnorderedSetUnionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetUnionType) { UnorderedSetUnionType::destroy_4(this) }
}
