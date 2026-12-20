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
    HashTableBlockBlock, HashTableMacro, __hash_const_iterator, __hash_node, __hash_table, ne_hash_const_iterator,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{HashBasicString, string};
use crate::lib::unordered_set::{
    UnorderedSetBlock, UnorderedSetBuiltinPointerType, UnorderedSetClassType, UnorderedSetMacro, UnorderedSetString,
    UnorderedSetUnionType,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::declarable::Macro;

impl UnorderedSetMacro {
    #[inline]
    pub unsafe fn erase_k_macro(this: *mut Self, __k: *const *const Macro) -> usize {
        HashTableMacro::__erase_unique_macro(&raw mut (*this).__table, __k)
    }
}

impl UnorderedSetBlock {
    #[inline]
    pub unsafe fn erase_k_block(this: *mut Self, __k: *const *mut Block) -> usize {
        HashTableBlockBlock::__erase_unique_block(&raw mut (*this).__table, __k)
    }

    #[inline]
    pub unsafe fn find_mut_block(
        this: *mut Self,
        __k: *const *mut Block,
    ) -> __hash_const_iterator<*mut __hash_node<*mut Block, *mut Block>> {
        __hash_const_iterator::<*mut __hash_node<*mut Block, *mut Block>>::from___hash_node(
            HashTableBlockBlock::find_mut_block(&raw mut (*this).__table, __k),
        )
    }
}

impl UnorderedSetString {
    #[inline]
    pub unsafe fn find_string(
        this: *const Self,
        __k: *const string,
    ) -> __hash_const_iterator<*mut __hash_node<string, string>> {
        <__hash_table<string, HashBasicString, equal_to<string>>>::find(&raw const (*this).__table, __k)
    }

    #[inline]
    pub unsafe fn contains_string(this: *const Self, __k: *const string) -> bool {
        ne_hash_const_iterator::<string, string>(Self::find_string(this, __k), Self::end(this))
    }

    pub unsafe fn construct(this: *mut Self, __il: initializer_list<string>) {
        (*this).__table = <__hash_table<string, HashBasicString, equal_to<string>>>::new_2();

        Self::insert_copy_with_last_string(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_string(this: *mut Self, mut __first: *const string, __last: *const string) {
        while __first != __last {
            <__hash_table<string, HashBasicString, equal_to<string>>>::__emplace_unique_5::<
                *const string,
                *const string,
                string,
            >(&raw mut (*this).__table, __first);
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
