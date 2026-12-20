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
    HashNodeIdentifier, HashTableBoolString, HashTableCallable, HashTableIdentifierExpression,
    HashTableInstanceTypeTree, HashTableLocalLabel, HashTableLocalValue, HashTableSourcePosition,
    HashTableStringBasicStringString, HashTableType, HashTableUsizeString, __hash_const_iterator, __hash_table,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::string::{HashBasicString, string};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_2, forward_as_tuple_with_arg, tuple_1, tuple_1_2};
use crate::lib::unordered_map::{
    UnorderedMapBoolString, UnorderedMapCallable, UnorderedMapDeclarable, UnorderedMapEqualI8CharTraitsDeclarable,
    UnorderedMapEqualI8CharTraitsUsize, UnorderedMapHasherI8CharTraitsDeclarable, UnorderedMapHasherI8CharTraitsUsize,
    UnorderedMapIdentifier, UnorderedMapInstanceTypeTree, UnorderedMapLocalLabel, UnorderedMapLocalValue,
    UnorderedMapSourcePosition, UnorderedMapStringBasicStringString, UnorderedMapType, UnorderedMapUsizeCallable,
    UnorderedMapUsizeDeclarable, UnorderedMapUsizeField, UnorderedMapUsizeString, UnorderedMapUsizeValue,
    __hash_map_const_iterator,
};
use crate::lib::utility::{PIECEWISE_CONSTRUCT_STATIC, PairStringBasicStringDeclarable, pair};
use crate::lib::vector::{TypeVector, vector};
use crate::opaque::HashValueTypeDeclarable;
use crate::src::torque::ast::{Expression, Identifier};
use crate::src::torque::declarable::{Callable, Declarable};
use crate::src::torque::implementation_visitor::{Binding, LocalLabel, LocalValue};
use crate::src::torque::instance_type_generator::InstanceTypeTree;
use crate::src::torque::types::{ClassType, Type};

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

    pub unsafe fn index_copy_declarable(
        this: *mut Self,
        __k: *const string,
    ) -> *mut vector<*mut Declarable, allocator<*mut Declarable>> {
        &raw mut (*__hash_table::__emplace_unique_tuple_tuple::<tuple_1<*const string>>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const string>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapIdentifier {
    #[inline]
    pub unsafe fn find_expression(
        this: *const Self,
        __k: *const *const Expression,
    ) -> __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeIdentifier>> {
        __hash_map_const_iterator::from___hash_value_type(HashTableIdentifierExpression::find_expression(
            &raw const (*this).__table,
            __k,
        ))
    }

    pub unsafe fn index_copy_identifier(this: *mut Self, __k: *const *const Expression) -> *mut *const Identifier {
        &raw mut (*HashTableIdentifierExpression::__emplace_unique_ptr(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const *const Expression>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }

    pub unsafe fn index_expression(this: *mut Self, __k: *mut *const Expression) -> *mut *const Identifier {
        &raw mut (*HashTableIdentifierExpression::__emplace_unique_tuple_tuple::<tuple_1_2<*mut *const Expression>>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_2::<*const Expression, _, tuple_1_2<*mut *const Expression>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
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
            &UnorderedMapHasherI8CharTraitsUsize::from_value(__hf),
            &UnorderedMapEqualI8CharTraitsUsize::from_value(__eql),
        );

        HashTableUsizeString::__rehash_unique_2(&raw mut (*this).__table, __n);
    }

    pub unsafe fn index_copy_usize(this: *mut Self, __k: *const string) -> *mut usize {
        &raw mut (*HashTableUsizeString::__emplace_unique_tuple_tuple::<tuple_1<*const string>>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const string>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapStringBasicStringString {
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
            HashTableStringBasicStringString::__emplace_unique_string_hash_value_type(
                &raw mut (*this).__table,
                __first,
            );
            __first = __first.add(1);
        }
    }
}

impl UnorderedMapInstanceTypeTree {
    pub unsafe fn index_copy_instance_type_tree(
        this: *mut Self,
        __k: *const *const ClassType,
    ) -> *mut *mut InstanceTypeTree {
        &raw mut (*HashTableInstanceTypeTree::__emplace_unique_ptr(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const *const ClassType>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapLocalLabel {
    pub unsafe fn index_copy_local_label(
        this: *mut Self,
        __k: *const string,
    ) -> *mut optional<*mut Binding<LocalLabel>> {
        &raw mut (*HashTableLocalLabel::__emplace_unique_tuple_tuple::<tuple_1<*const string>>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const string>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapLocalValue {
    pub unsafe fn index_copy_local_value(
        this: *mut Self,
        __k: *const string,
    ) -> *mut optional<*mut Binding<LocalValue>> {
        &raw mut (*HashTableLocalValue::__emplace_unique_tuple_tuple::<tuple_1<*const string>>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const string>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapType {
    pub unsafe fn index_copy_type(this: *mut Self, __k: *const TypeVector) -> *mut *const Type {
        &raw mut (*HashTableType::__emplace_unique_tuple_tuple::<tuple_1<*const TypeVector>>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const TypeVector>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapCallable {
    pub unsafe fn index_copy_callable(this: *mut Self, __k: *const TypeVector) -> *mut *mut Callable {
        &raw mut (*HashTableCallable::__emplace_unique_tuple_tuple::<tuple_1<*const TypeVector>>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const TypeVector>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}

impl UnorderedMapBoolString {
    pub unsafe fn index_string(this: *mut Self, __k: *mut string) -> *mut bool {
        &raw mut (*HashTableBoolString::__emplace_unique_tuple_tuple::<tuple_1_2<*mut string>>(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_2::<string, _, tuple_1_2<*mut string>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}
