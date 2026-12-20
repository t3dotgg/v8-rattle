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

use crate::lib::hash_table::{
    HashConstIteratorBlock, HashConstIteratorClassType, HashConstIteratorMacro, HashIteratorBlock,
    HashIteratorClassType, HashIteratorMacro, HashNodeI8CharTraits, HashTableBlockBlock, HashTableClassType,
    HashTableI8CharTraits, HashTableMacro, __hash_const_iterator, __hash_iterator, ne_hash_const_iterator,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::unordered_set::{
    UnorderedSetBlock, UnorderedSetBuiltinPointerType, UnorderedSetClassType, UnorderedSetMacro, UnorderedSetString,
    UnorderedSetUnionType,
};
use crate::lib::utility::{PairStringHashNodePtrHashConstIterator, pair};
use crate::src::torque::cfg::Block;
use crate::src::torque::declarable::Macro;
use crate::src::torque::types::ClassType;

impl UnorderedSetClassType {
    #[inline]
    pub unsafe fn insert_class_type(
        this: *mut Self,
        __x: *mut *const ClassType,
    ) -> pair<HashConstIteratorClassType, bool> {
        pair::<HashConstIteratorClassType, bool>::from_pair_move::<HashIteratorClassType>(
            HashTableClassType::__emplace_unique_class_type(&raw mut (*this).__table, __x),
        )
    }
}

impl UnorderedSetMacro {
    #[inline]
    pub unsafe fn insert_x_macro(this: *mut Self, __x: *const *const Macro) -> pair<HashConstIteratorMacro, bool> {
        pair::<HashConstIteratorMacro, bool>::from_pair_move::<HashIteratorMacro>(
            HashTableMacro::__emplace_unique_macro(&raw mut (*this).__table, __x),
        )
    }

    #[inline]
    pub unsafe fn erase_k_macro(this: *mut Self, __k: *const *const Macro) -> usize {
        HashTableMacro::__erase_unique_macro(&raw mut (*this).__table, __k)
    }
}

impl UnorderedSetString {
    #[inline]
    pub unsafe fn insert_x_string(
        this: *mut Self,
        __x: *const basic_string<i8>,
    ) -> PairStringHashNodePtrHashConstIterator {
        PairStringHashNodePtrHashConstIterator::from_pair_move::<__hash_iterator<*mut HashNodeI8CharTraits>>(
            HashTableI8CharTraits::__emplace_unique_string_basic_string(&raw mut (*this).__table, __x),
        )
    }

    #[inline]
    pub unsafe fn find_const_string(
        this: *const Self,
        __k: *const basic_string<i8>,
    ) -> __hash_const_iterator<*mut HashNodeI8CharTraits> {
        HashTableI8CharTraits::find_const_string_basic_string(&raw const (*this).__table, __k)
    }

    #[inline]
    pub unsafe fn contains_string(this: *const Self, __k: *const basic_string<i8>) -> bool {
        ne_hash_const_iterator::<basic_string<i8>, basic_string<i8>>(
            Self::find_const_string(this, __k),
            Self::end_const(this),
        )
    }

    pub unsafe fn construct_from_string(this: *mut Self, __il: initializer_list<basic_string<i8>>) {
        (*this).__table = HashTableI8CharTraits::new_2();

        Self::insert_first_string(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_first_string(
        this: *mut Self,
        mut __first: *const basic_string<i8>,
        __last: *const basic_string<i8>,
    ) {
        while __first != __last {
            HashTableI8CharTraits::__emplace_unique_string_basic_string(&raw mut (*this).__table, __first);
            __first = __first.add(1);
        }
    }
}

impl UnorderedSetBlock {
    #[inline]
    pub unsafe fn insert_x_block(this: *mut Self, __x: *const *mut Block) -> pair<HashConstIteratorBlock, bool> {
        pair::<HashConstIteratorBlock, bool>::from_pair_move::<HashIteratorBlock>(
            HashTableBlockBlock::__emplace_unique_block(&raw mut (*this).__table, __x),
        )
    }

    #[inline]
    pub unsafe fn erase_k_block(this: *mut Self, __k: *const *mut Block) -> usize {
        HashTableBlockBlock::__erase_unique_block(&raw mut (*this).__table, __k)
    }

    #[inline]
    pub unsafe fn find_block(this: *mut Self, __k: *const *mut Block) -> HashConstIteratorBlock {
        HashConstIteratorBlock::from___hash_node(HashTableBlockBlock::find_block(&raw mut (*this).__table, __k))
    }
}

impl rt::Destroy for UnorderedSetClassType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetClassType) { UnorderedSetClassType::destroy_2(this) }
}

impl rt::Destroy for UnorderedSetMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetMacro) { UnorderedSetMacro::destroy_2(this) }
}

impl rt::Destroy for UnorderedSetBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetBlock) { UnorderedSetBlock::destroy_2(this) }
}

impl rt::Destroy for UnorderedSetBuiltinPointerType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetBuiltinPointerType) { UnorderedSetBuiltinPointerType::destroy_4(this) }
}

impl rt::Destroy for UnorderedSetUnionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetUnionType) { UnorderedSetUnionType::destroy_4(this) }
}
