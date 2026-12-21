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

use crate::lib::functional::equal_to;
use crate::lib::hash_table::{
    HashNodeIdentifier, HashTableStringBasicStringString, HashTableUsizeString, __hash_const_iterator,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{HashBasicString, string};
use crate::lib::unordered_map::{
    UnorderedMapBoolString, UnorderedMapCallable, UnorderedMapDeclarable, UnorderedMapEqualI8CharTraitsUsize,
    UnorderedMapHasherI8CharTraitsUsize, UnorderedMapIdentifier, UnorderedMapInstanceTypeTree, UnorderedMapLocalLabel,
    UnorderedMapLocalValue, UnorderedMapSourcePosition, UnorderedMapStringBasicStringString, UnorderedMapType,
    UnorderedMapUsizeCallable, UnorderedMapUsizeDeclarable, UnorderedMapUsizeField, UnorderedMapUsizeString,
    UnorderedMapUsizeValue, __hash_map_const_iterator,
};
use crate::lib::utility::pair;
use crate::src::torque::ast::Expression;
use rt::{Place as _, Ptr, Text as _};

impl UnorderedMapIdentifier {
    #[inline]
    pub unsafe fn find_expression(
        &self,
        __k: Ptr<Ptr<Expression>>,
    ) -> __hash_map_const_iterator<__hash_const_iterator<Ptr<HashNodeIdentifier>>> {
        __hash_map_const_iterator::from___hash_value_type(self.__table.find_expression(__k))
    }
}

impl rt::Destroy for UnorderedMapInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapInstanceTypeTree) { UnorderedMapInstanceTypeTree::destroy_4(&*this) }
}

impl rt::Destroy for UnorderedMapUsizeDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapUsizeDeclarable) { UnorderedMapUsizeDeclarable::destroy_4(&*this) }
}

impl rt::Destroy for UnorderedMapIdentifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapIdentifier) { UnorderedMapIdentifier::destroy_4(&*this) }
}

impl rt::Destroy for UnorderedMapSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapSourcePosition) { UnorderedMapSourcePosition::destroy_3(&*this) }
}

impl rt::Destroy for UnorderedMapUsizeField {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapUsizeField) { UnorderedMapUsizeField::destroy_4(&*this) }
}

impl rt::Destroy for UnorderedMapUsizeValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapUsizeValue) { UnorderedMapUsizeValue::destroy_4(&*this) }
}

impl rt::Destroy for UnorderedMapBoolString {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapBoolString) { UnorderedMapBoolString::destroy_3(&*this) }
}

impl rt::Destroy for UnorderedMapLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapLocalLabel) { UnorderedMapLocalLabel::destroy_3(&*this) }
}

impl rt::Destroy for UnorderedMapLocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapLocalValue) { UnorderedMapLocalValue::destroy_3(&*this) }
}

impl rt::Destroy for UnorderedMapDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapDeclarable) { UnorderedMapDeclarable::destroy_3(&*this) }
}

impl rt::Destroy for UnorderedMapUsizeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapUsizeString) { UnorderedMapUsizeString::destroy_3(&*this) }
}

impl rt::Destroy for UnorderedMapType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapType) { UnorderedMapType::destroy_3(&*this) }
}

impl rt::Destroy for UnorderedMapCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapCallable) { UnorderedMapCallable::destroy_3(&*this) }
}

impl rt::Destroy for UnorderedMapUsizeCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapUsizeCallable) { UnorderedMapUsizeCallable::destroy_4(&*this) }
}

impl UnorderedMapUsizeString {
    pub unsafe fn construct_with_n(&self, __n: usize, __hf: HashBasicString, __eql: equal_to<string>) {
        self.m().__table = HashTableUsizeString::with_hf(
            Ptr::to(&mut UnorderedMapHasherI8CharTraitsUsize::from_value(__hf)),
            Ptr::to(&mut UnorderedMapEqualI8CharTraitsUsize::from_value(__eql)),
        );

        self.__table.__rehash_unique_2(__n);
    }
}

impl UnorderedMapStringBasicStringString {
    pub unsafe fn construct(&self, __il: initializer_list<pair<string, string>>) {
        self.m().__table = HashTableStringBasicStringString::new();

        self.insert_string(__il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_string(&self, mut __first: Ptr<pair<string, string>>, __last: Ptr<pair<string, string>>) {
        while __first != __last {
            self.__table.__emplace_unique_4::<Ptr<pair<string, string>>, string>(__first);
            __first = __first.add(1);
        }
    }
}
