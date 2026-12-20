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
    HashConstIteratorString_2, HashNodeIdentifier, HashNodeUsizeCallable, HashNodeUsizeUsize, HashTableBoolString,
    HashTableDeclarable, HashTableIdentifierExpression, HashTableSourcePosition, HashTableStringBasicStringString,
    HashTableUsizeCallable, HashTableUsizeString, HashTableUsizeUsizeHashValueType, __hash_const_iterator,
    __hash_iterator,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{HashString, basic_string};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_2};
use crate::lib::unordered_map::{
    UnorderedMapBoolString, UnorderedMapCallable, UnorderedMapDeclarable, UnorderedMapEqualI8CharTraitsUsize,
    UnorderedMapHasherI8CharTraitsUsize, UnorderedMapIdentifier, UnorderedMapInstanceTypeTree, UnorderedMapLocalLabel,
    UnorderedMapLocalValue, UnorderedMapSourcePosition, UnorderedMapStringBasicStringString, UnorderedMapType,
    UnorderedMapUsizeCallable, UnorderedMapUsizeDeclarable, UnorderedMapUsizeField, UnorderedMapUsizeString,
    UnorderedMapUsizeUsize, UnorderedMapUsizeValue, __hash_map_const_iterator, __hash_map_iterator,
};
use crate::lib::utility::{
    PIECEWISE_CONSTRUCT_STATIC, PairCallablePtrHashValueTypeHashNodePtrHashIteratorHashMapIterator,
    PairStringBasicStringConstStringBasicStringConst, PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator_6,
    pair,
};
use crate::src::torque::ast::{Expression, Identifier};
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
        HashTableDeclarable::destroy_declarable(&raw mut (*this).__table);
    }
}

impl UnorderedMapUsizeUsize {
    #[inline]
    pub unsafe fn insert_x_usize(
        this: *mut Self,
        __x: *mut pair<usize, usize>,
    ) -> PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator_6 {
        PairUsizeHashValueTypeHashNodePtrHashIteratorHashMapIterator_6::from_pair_move::<
            __hash_iterator<*mut HashNodeUsizeUsize>,
        >(HashTableUsizeUsizeHashValueType::__emplace_unique_usize___hash_value_type(
            &raw mut (*this).__table,
            __x,
        ))
    }

    #[inline]
    pub unsafe fn insert_hash_value_type_usize(
        this: *mut Self,
        p1: __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeUsizeUsize>>,
        __x: *mut pair<usize, usize>,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeUsizeUsize>> {
        Self::insert_x_usize(this, __x).first
    }

    #[inline]
    pub unsafe fn find_usize_usize(
        this: *mut Self,
        __k: *const usize,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeUsizeUsize>> {
        __hash_map_iterator::<__hash_iterator<*mut HashNodeUsizeUsize>>::from___hash_value_type(
            HashTableUsizeUsizeHashValueType::find_usize___hash_value_type(&raw mut (*this).__table, __k),
        )
    }
}

impl UnorderedMapUsizeCallable {
    #[inline]
    pub unsafe fn insert_x_callable(
        this: *mut Self,
        __x: *mut pair<*mut Callable, usize>,
    ) -> PairCallablePtrHashValueTypeHashNodePtrHashIteratorHashMapIterator {
        PairCallablePtrHashValueTypeHashNodePtrHashIteratorHashMapIterator::from_pair_move::<
            __hash_iterator<*mut HashNodeUsizeCallable>,
        >(HashTableUsizeCallable::__emplace_unique_callable(&raw mut (*this).__table, __x))
    }

    #[inline]
    pub unsafe fn insert_hash_value_type_callable(
        this: *mut Self,
        p1: __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeUsizeCallable>>,
        __x: *mut pair<*mut Callable, usize>,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeUsizeCallable>> {
        Self::insert_x_callable(this, __x).first
    }

    #[inline]
    pub unsafe fn find_callable(
        this: *mut Self,
        __k: *const *mut Callable,
    ) -> __hash_map_iterator<__hash_iterator<*mut HashNodeUsizeCallable>> {
        __hash_map_iterator::<__hash_iterator<*mut HashNodeUsizeCallable>>::from___hash_value_type(
            HashTableUsizeCallable::find_callable(&raw mut (*this).__table, __k),
        )
    }
}

impl UnorderedMapIdentifier {
    #[inline]
    pub unsafe fn find_const_expression(
        this: *const Self,
        __k: *const *const Expression,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeIdentifier>> {
        __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeIdentifier>>::from___hash_value_type(
            HashTableIdentifierExpression::find_const_expression(&raw const (*this).__table, __k),
        )
    }

    pub unsafe fn index_move_expression(this: *mut Self, __k: *mut *const Expression) -> *mut *const Identifier {
        &raw mut (*HashTableIdentifierExpression::__emplace_unique_expression(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple::<*mut *const Expression>(__k),
            &mut forward_as_tuple_2(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapStringBasicStringString {
    #[inline]
    pub unsafe fn find_const_string(
        this: *const Self,
        __k: *const basic_string<i8>,
    ) -> __hash_map_const_iterator<HashConstIteratorString_2> {
        __hash_map_const_iterator::<HashConstIteratorString_2>::from___hash_value_type(
            HashTableStringBasicStringString::find_const_string___hash_value_type(&raw const (*this).__table, __k),
        )
    }

    pub unsafe fn construct(this: *mut Self, __il: initializer_list<PairStringBasicStringConstStringBasicStringConst>) {
        (*this).__table = HashTableStringBasicStringString::new();

        Self::insert_string(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_string(
        this: *mut Self,
        mut __first: *const PairStringBasicStringConstStringBasicStringConst,
        __last: *const PairStringBasicStringConstStringBasicStringConst,
    ) {
        while __first != __last {
            HashTableStringBasicStringString::__emplace_unique_pair(&raw mut (*this).__table, __first);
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
    unsafe fn destroy(this: *mut UnorderedMapBoolString) { UnorderedMapBoolString::destroy_5(this) }
}

impl rt::Destroy for UnorderedMapLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapLocalLabel) { UnorderedMapLocalLabel::destroy_5(this) }
}

impl rt::Destroy for UnorderedMapLocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapLocalValue) { UnorderedMapLocalValue::destroy_5(this) }
}

impl rt::Destroy for UnorderedMapDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapDeclarable) { UnorderedMapDeclarable::destroy_declarable(this) }
}

impl rt::Destroy for UnorderedMapUsizeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapUsizeString) { UnorderedMapUsizeString::destroy_5(this) }
}

impl rt::Destroy for UnorderedMapType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapType) { UnorderedMapType::destroy_9(this) }
}

impl rt::Destroy for UnorderedMapCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapCallable) { UnorderedMapCallable::destroy_9(this) }
}

impl rt::Destroy for UnorderedMapUsizeCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedMapUsizeCallable) { UnorderedMapUsizeCallable::destroy_3(this) }
}

impl UnorderedMapUsizeString {
    pub unsafe fn construct_with_n(this: *mut Self, __n: usize, __hf: HashString, __eql: equal_to<basic_string<i8>>) {
        (*this).__table = HashTableUsizeString::with_hf(
            &UnorderedMapHasherI8CharTraitsUsize::from_h(__hf),
            &UnorderedMapEqualI8CharTraitsUsize::from_p(__eql),
        );

        HashTableUsizeString::__rehash_unique_2(&raw mut (*this).__table, __n);
    }
}

impl UnorderedMapBoolString {
    pub unsafe fn index_move_string(this: *mut Self, __k: *mut basic_string<i8>) -> *mut bool {
        &raw mut (*HashTableBoolString::__emplace_unique_string_move_tuple(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple::<*mut basic_string<i8>>(__k),
            &mut forward_as_tuple_2(),
        )
        .first
        .arrow())
        .second
    }
}
