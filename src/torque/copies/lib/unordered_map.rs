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
    HashNodeIdentifier, HashNodeStringBasicStringString, HashNodeUsizeCallable, HashNodeUsizeUsize,
    HashTableIdentifierExpression, HashTableSourcePosition, HashTableStringBasicStringString, HashTableUsizeCallable,
    HashTableUsizeString, HashTableUsizeUsizeHashValueType, __hash_const_iterator, __hash_iterator, __hash_table,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{HashBasicString, string};
use crate::lib::unordered_map::{
    UnorderedMapBoolString, UnorderedMapCallable, UnorderedMapDeclarable, UnorderedMapEqualI8CharTraitsDeclarable,
    UnorderedMapEqualI8CharTraitsUsize, UnorderedMapHasherI8CharTraitsDeclarable, UnorderedMapHasherI8CharTraitsUsize,
    UnorderedMapIdentifier, UnorderedMapInstanceTypeTree, UnorderedMapLocalLabel, UnorderedMapLocalValue,
    UnorderedMapSourcePosition, UnorderedMapStringBasicStringString, UnorderedMapType, UnorderedMapUsizeCallable,
    UnorderedMapUsizeDeclarable, UnorderedMapUsizeField, UnorderedMapUsizeString, UnorderedMapUsizeUsize,
    UnorderedMapUsizeValue, __hash_map_const_iterator, __hash_map_iterator,
};
use crate::lib::utility::{PairStringBasicStringDeclarable, pair};
use crate::opaque::HashValueTypeDeclarable;
use crate::src::torque::ast::Expression;
use crate::src::torque::declarable::Callable;

impl UnorderedMapSourcePosition {
    #[inline]
    pub unsafe fn destroy_source_position(this: *mut Self) {
        HashTableSourcePosition::destroy_source_position(&raw mut (*this).__table);
    }
}

impl UnorderedMapDeclarable {
    #[inline]
    pub unsafe fn destroy_declarable(this: *mut Self) {
        __hash_table::<
            HashValueTypeDeclarable,
            UnorderedMapHasherI8CharTraitsDeclarable,
            UnorderedMapEqualI8CharTraitsDeclarable,
            PairStringBasicStringDeclarable,
        >::destroy_declarable(&raw mut (*this).__table);
    }
}

impl UnorderedMapUsizeUsize {
    #[inline]
    pub unsafe fn find_mut_usize_usize(
        this: *mut Self,
        __k: *const usize,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeUsizeUsize>> {
        __hash_map_iterator::<__hash_iterator<*mut HashNodeUsizeUsize>>::from___hash_value_type(
            HashTableUsizeUsizeHashValueType::find_mut_usize_hash_value_type(&raw mut (*this).__table, __k),
        )
    }
}

impl UnorderedMapUsizeCallable {
    #[inline]
    pub unsafe fn find_mut_callable(
        this: *mut Self,
        __k: *const *mut Callable,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeUsizeCallable>> {
        __hash_map_iterator::<__hash_iterator<*mut HashNodeUsizeCallable>>::from___hash_value_type(
            HashTableUsizeCallable::find_mut_callable(&raw mut (*this).__table, __k),
        )
    }
}

impl UnorderedMapIdentifier {
    #[inline]
    pub unsafe fn find_expression(
        this: *const Self,
        __k: *const *const Expression,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeIdentifier>> {
        __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeIdentifier>>::from___hash_value_type(
            HashTableIdentifierExpression::find_expression(&raw const (*this).__table, __k),
        )
    }
}

impl UnorderedMapStringBasicStringString {
    #[inline]
    pub unsafe fn find_string(
        this: *const Self,
        __k: *const string,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeStringBasicStringString>> {
        __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeStringBasicStringString>>::from___hash_value_type(
            HashTableStringBasicStringString::find_string_hash_value_type(&raw const (*this).__table, __k),
        )
    }

    pub unsafe fn construct(this: *mut Self, __il: initializer_list<pair<string, string>>) {
        (*this).__table = HashTableStringBasicStringString::new();

        Self::insert_string(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_string(
        this: *mut Self,
        mut __first: *const pair<string, string>,
        __last: *const pair<string, string>,
    ) {
        while __first != __last {
            HashTableStringBasicStringString::__emplace_unique_string(&raw mut (*this).__table, __first);
            __first = __first.add(1);
        }
    }
}

impl rt::Destroy for UnorderedMapInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapInstanceTypeTree) { UnorderedMapInstanceTypeTree::destroy_3(this) }
}

impl rt::Destroy for UnorderedMapUsizeDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapUsizeDeclarable) { UnorderedMapUsizeDeclarable::destroy_3(this) }
}

impl rt::Destroy for UnorderedMapIdentifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapIdentifier) { UnorderedMapIdentifier::destroy_3(this) }
}

impl rt::Destroy for UnorderedMapSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapSourcePosition) {
        UnorderedMapSourcePosition::destroy_source_position(this)
    }
}

impl rt::Destroy for UnorderedMapUsizeField {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapUsizeField) { UnorderedMapUsizeField::destroy_3(this) }
}

impl rt::Destroy for UnorderedMapUsizeValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapUsizeValue) { UnorderedMapUsizeValue::destroy_3(this) }
}

impl rt::Destroy for UnorderedMapBoolString {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapBoolString) { UnorderedMapBoolString::destroy_7(this) }
}

impl rt::Destroy for UnorderedMapLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapLocalLabel) { UnorderedMapLocalLabel::destroy_7(this) }
}

impl rt::Destroy for UnorderedMapLocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapLocalValue) { UnorderedMapLocalValue::destroy_7(this) }
}

impl rt::Destroy for UnorderedMapDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapDeclarable) { UnorderedMapDeclarable::destroy_declarable(this) }
}

impl rt::Destroy for UnorderedMapUsizeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapUsizeString) { UnorderedMapUsizeString::destroy_7(this) }
}

impl rt::Destroy for UnorderedMapType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapType) { UnorderedMapType::destroy_7(this) }
}

impl rt::Destroy for UnorderedMapCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapCallable) { UnorderedMapCallable::destroy_7(this) }
}

impl rt::Destroy for UnorderedMapUsizeCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapUsizeCallable) { UnorderedMapUsizeCallable::destroy_3(this) }
}

impl UnorderedMapUsizeString {
    pub unsafe fn construct_with_n(this: *mut Self, __n: usize, __hf: HashBasicString, __eql: equal_to<string>) {
        (*this).__table = HashTableUsizeString::with_hf(
            &UnorderedMapHasherI8CharTraitsUsize::from_h(__hf),
            &UnorderedMapEqualI8CharTraitsUsize::from_p(__eql),
        );

        HashTableUsizeString::__rehash_unique_2(&raw mut (*this).__table, __n);
    }
}
