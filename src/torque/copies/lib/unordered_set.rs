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
use crate::lib::hash_table::{__hash_const_iterator, __hash_node, __hash_table, ne_hash_const_iterator};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{HashBasicString, string};
use crate::lib::unordered_set::{
    UnorderedSetBlock, UnorderedSetBuiltinPointerType, UnorderedSetClassType, UnorderedSetMacro, UnorderedSetString,
    UnorderedSetUnionType,
};
use crate::src::torque::cfg::Block;
use rt::{Place as _, Ptr, Text as _};

impl UnorderedSetBlock {
    #[inline]
    pub unsafe fn find_mut_block(
        &self,
        __k: Ptr<Ptr<Block>>,
    ) -> __hash_const_iterator<Ptr<__hash_node<Ptr<Block>, Ptr<Block>>>> {
        __hash_const_iterator::from___hash_node(self.__table.find_mut(__k))
    }
}

impl UnorderedSetString {
    #[inline]
    pub unsafe fn find_string(&self, __k: Ptr<string>) -> __hash_const_iterator<Ptr<__hash_node<string, string>>> {
        self.__table.find_string(__k)
    }

    #[inline]
    pub unsafe fn contains_string(&self, __k: Ptr<string>) -> bool {
        ne_hash_const_iterator::<string, string>(self.find_string(__k), self.end())
    }

    pub unsafe fn construct_from_string(&self, __il: initializer_list<string>) {
        self.m().__table = <__hash_table<string, HashBasicString, equal_to<string>>>::new_2();

        self.insert_copy_with_last_string(__il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_string(&self, mut __first: Ptr<string>, __last: Ptr<string>) {
        while __first != __last {
            self.__table.__emplace_unique_4::<Ptr<string>, string>(__first);
            __first = __first.add(1);
        }
    }
}

impl rt::Destroy for UnorderedSetClassType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetClassType) { UnorderedSetClassType::destroy_3(&*this) }
}

impl rt::Destroy for UnorderedSetMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetMacro) { UnorderedSetMacro::destroy_3(&*this) }
}

impl rt::Destroy for UnorderedSetBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetBlock) { UnorderedSetBlock::destroy_3(&*this) }
}

impl rt::Destroy for UnorderedSetBuiltinPointerType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetBuiltinPointerType) { UnorderedSetBuiltinPointerType::destroy_4(&*this) }
}

impl rt::Destroy for UnorderedSetUnionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetUnionType) { UnorderedSetUnionType::destroy_4(&*this) }
}
