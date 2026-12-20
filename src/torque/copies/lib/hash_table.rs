// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__hash_table

use std::marker::PhantomData;
use std::ptr;
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{
    HashNodeCallable, HashNodeIdentifier, HashNodeInstanceTypeTree, HashNodeSourcePosition,
    HashNodeStringBasicStringString, HashNodeType, HashNodeUsizeString, HashTableBlockBlock, HashTableBoolString,
    HashTableBuiltinPointerType, HashTableCallable, HashTableClassType, HashTableEmplaceUniqueClosureClassType,
    HashTableEmplaceUniqueClosureClassType_2, HashTableEmplaceUniqueClosureStringBasicString,
    HashTableEmplaceUniqueClosureStringHashValueTypeString, HashTableEmplaceUniqueClosureStringHashValueTypeString_2,
    HashTableIdentifierExpression, HashTableInstanceTypeTree, HashTableLocalLabel, HashTableLocalValue, HashTableMacro,
    HashTableSourcePosition, HashTableStringBasicStringString, HashTableType, HashTableUnionType,
    HashTableUsizeCallable, HashTableUsizeDeclarable, HashTableUsizeField, HashTableUsizeString,
    HashTableUsizeUsizeHashValueType, HashTableUsizeValue, __bucket_list_deallocator, __constrain_hash,
    __hash_const_iterator, __hash_iterator, __hash_node, __hash_node_base, __hash_node_destructor, __hash_table,
    __is_hash_power2,
};
use crate::lib::math::ceil;
use crate::lib::memory::{
    UniquePtrArrayExpression, UniquePtrArrayField, UniquePtrArrayStringHashNode, UniquePtrArrayStringHashValueType_11,
    UniquePtrArrayStringHashValueType_13, UniquePtrStringHashNode, UniquePtrStringHashValueTypeDeclarable,
    __destroy_at, allocator, allocator_traits,
};
use crate::lib::string::{HashBasicString, __string_hash, string};
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::unordered_map::{
    UnorderedMapEqualI8CharTraitsDeclarable, UnorderedMapEqualI8CharTraitsUsize,
    UnorderedMapHasherI8CharTraitsDeclarable, UnorderedMapHasherI8CharTraitsUsize,
};
use crate::lib::utility::{
    PairClassTypeHashIterator, PairStringBasicStringDeclarable, PairStringHashNodeHashIterator,
    __try_key_extraction_emplace_unique_closure_emplace_unique_closure_move, pair, piecewise_construct_t,
};
use crate::lib::vector::{TypeVector, vector};
use crate::opaque::HashValueTypeDeclarable;
use crate::src::torque::ast::Expression;
use crate::src::torque::copies::lib::memory::__construct_at_string_hash_value_type;
use crate::src::torque::copies::lib::utility::__try_key_extraction_string;
use crate::src::torque::declarable::Declarable;
use crate::src::torque::source_positions::SourcePosition;
use crate::src::torque::types::{ClassType, Field};

impl HashNodeInstanceTypeTree {
    #[inline]
    pub unsafe fn construct_instance_type_tree(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const *const ClassType>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_class_type(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl HashNodeIdentifier {
    #[inline]
    pub unsafe fn construct_identifier(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const *const Expression>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_expression(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl HashNodeStringBasicStringString {
    #[inline]
    pub unsafe fn construct_i8_char_traits(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: *const pair<string, string>,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::construct_string_pair_2(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable> {
    #[inline]
    pub unsafe fn construct_declarable(
        this: *mut Self,
        __hash: usize,
        __na: allocator<__hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const string>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut __hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>) =
            __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<allocator<__hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>>::construct_allocator_tuple_string::<tuple_1<*const string>, vector<*mut Declarable, allocator<*mut Declarable>>, *const string>(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }
}

impl HashNodeUsizeString {
    #[inline]
    pub unsafe fn construct_usize_2(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const string>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::construct_allocator_string_2(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }
}

impl HashNodeType {
    #[inline]
    pub unsafe fn construct_type(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const TypeVector>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_type_vector(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl HashNodeCallable {
    #[inline]
    pub unsafe fn construct_callable(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const TypeVector>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_type_vector(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl __hash_node<string, string> {
    #[inline]
    pub unsafe fn construct_i8(
        this: *mut Self,
        __hash: usize,
        __na: allocator<__hash_node<string, string>>,
        __args: *const string,
    ) {
        *(this as *mut __hash_node_base<*mut __hash_node<string, string>>) =
            __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::construct_with_arg_allocator_2::<string, _>(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_destructor<allocator<__hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>> {
    #[inline]
    pub unsafe fn call_string_allocator(
        this: *mut Self,
        __p: *mut __hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::destroy_string_pair_ptr::<*mut Declarable>(*(*this).__na, __hash_node::__get_value(__p));
            __destroy_at::<_, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::deallocate_allocator((*this).__na, __p, 1);
        }
    }
}

impl HashTableClassType {
    #[inline]
    pub unsafe fn __emplace_unique_class_type(
        this: *mut Self,
        __args: *mut *const ClassType,
    ) -> PairClassTypeHashIterator {
        __try_key_extraction_emplace_unique_closure_emplace_unique_closure_move(
            HashTableEmplaceUniqueClosureClassType { this_: this, _of: PhantomData },
            HashTableEmplaceUniqueClosureClassType_2 { this_: this, _of: PhantomData },
            __args,
        )
    }
}

impl HashTableStringBasicStringString {
    #[inline]
    pub unsafe fn __emplace_unique_string_hash_value_type(
        this: *mut Self,
        __args: *const pair<string, string>,
    ) -> pair<__hash_iterator<*mut HashNodeStringBasicStringString>, bool> {
        __try_key_extraction_string(
            HashTableEmplaceUniqueClosureStringHashValueTypeString { this_: this, _of: PhantomData },
            HashTableEmplaceUniqueClosureStringHashValueTypeString_2 { this_: this, _of: PhantomData },
            __args,
        )
    }
}

impl HashTableEmplaceUniqueClosureStringBasicString {
    #[inline]
    pub unsafe fn call_string_2(
        this: *const Self,
        __key: *const string,
        __args2: *const string,
    ) -> PairStringHashNodeHashIterator {
        let hash: usize = (*(__hash_table::hash_function_mut((*this).this_) as *const __string_hash)).call(__key);
        let mut bc: usize = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<string, string>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *UniquePtrArrayStringHashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*__hash_table::key_eq_mut((*this).this_)).call_string(
                                __hash_node::<string, string>::__get_value(__hash_node_base::__upcast(nd)),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrStringHashNode,
                    h = __hash_table::__construct_node_hash_4::<*const string, _>((*this).this_, hash, __args2)
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique_2(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayStringHashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrStringHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<string, string>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(UniquePtrStringHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<string, string>>);
                    // fix up __bucket_list_
                    *UniquePtrArrayStringHashNode::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrStringHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<string, string>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayStringHashNode::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash(
                                __hash_node_base::__hash(
                                    (*(UniquePtrStringHashNode::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<string, string>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(UniquePtrStringHashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<string, string>>);
                    }
                } else {
                    (*(UniquePtrStringHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<string, string>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrStringHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<string, string>>;
                }
                nd = UniquePtrStringHashNode::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<string, string>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairStringHashNodeHashIterator::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableSourcePosition {
    #[inline]
    pub unsafe fn __deallocate_node_field(this: *mut Self, __nd: *mut HashNodeSourcePosition) {
        let alloc_: *mut allocator<HashNodeSourcePosition> = Self::__node_alloc_mut(this);
        allocator_traits::destroy_pair_6::<*const Field, SourcePosition>(
            *alloc_,
            HashNodeSourcePosition::__get_value(__nd),
        );
        __destroy_at::<_, (), (), 0>(__nd);
        allocator_traits::deallocate_allocator(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_field(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut HashNodeSourcePosition>,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_field(this, __hash_node_base::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn destroy_source_position(this: *mut Self) {
        Self::__deallocate_node_list_field(this, (*this).__first_node.__next);
        UniquePtrArrayField::destroy(&raw mut (*this).__bucket_list);
    }
}

impl
    __hash_table<
        HashValueTypeDeclarable,
        UnorderedMapHasherI8CharTraitsDeclarable,
        UnorderedMapEqualI8CharTraitsDeclarable,
        PairStringBasicStringDeclarable,
    >
{
    #[inline]
    pub unsafe fn __deallocate_node_string(
        this: *mut Self,
        __nd: *mut __hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>,
    ) {
        let alloc_: *mut allocator<__hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>> =
            Self::__node_alloc_mut(this);
        allocator_traits::destroy_string_pair_ptr::<*mut Declarable>(*alloc_, __hash_node::__get_value(__nd));
        __destroy_at::<_, (), (), 0>(__nd);
        allocator_traits::deallocate_allocator(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_string(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut __hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_string(this, __hash_node_base::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn destroy_declarable(this: *mut Self) {
        Self::__deallocate_node_list_string(this, (*this).__first_node.__next);
        UniquePtrArrayStringHashValueType_11::destroy(&raw mut (*this).__bucket_list);
    }

    pub unsafe fn __construct_node_hash_tuple_declarable(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> UniquePtrStringHashValueTypeDeclarable {
        let na: *mut allocator<__hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>> =
            Self::__node_alloc_mut(this);
        let mut h: UniquePtrStringHashValueTypeDeclarable = UniquePtrStringHashValueTypeDeclarable::with_ptr_move(
            allocator_traits::allocate_allocator(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_string_hash_value_type(
            UniquePtrStringHashValueTypeDeclarable::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*UniquePtrStringHashValueTypeDeclarable::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl rt::Destroy for HashTableClassType {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableClassType) { HashTableClassType::destroy(this) }
}

impl rt::Destroy for HashTableMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableMacro) { HashTableMacro::destroy(this) }
}

impl rt::Destroy for HashTableInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableInstanceTypeTree) { HashTableInstanceTypeTree::destroy(this) }
}

impl rt::Destroy for HashTableUsizeDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableUsizeDeclarable) { HashTableUsizeDeclarable::destroy(this) }
}

impl rt::Destroy for HashTableIdentifierExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableIdentifierExpression) { HashTableIdentifierExpression::destroy(this) }
}

impl rt::Destroy for HashTableSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableSourcePosition) { HashTableSourcePosition::destroy_source_position(this) }
}

impl rt::Destroy for HashTableUsizeField {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableUsizeField) { HashTableUsizeField::destroy(this) }
}

impl rt::Destroy for HashTableUsizeValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableUsizeValue) { HashTableUsizeValue::destroy(this) }
}

impl rt::Destroy for HashTableBoolString {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableBoolString) { HashTableBoolString::destroy_2(this) }
}

impl rt::Destroy for HashTableLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableLocalLabel) { HashTableLocalLabel::destroy_2(this) }
}

impl rt::Destroy for HashTableLocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableLocalValue) { HashTableLocalValue::destroy_2(this) }
}

impl rt::Destroy for HashTableStringBasicStringString {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableStringBasicStringString) {
        HashTableStringBasicStringString::destroy_string(this)
    }
}

impl rt::Destroy
    for __hash_table<
        HashValueTypeDeclarable,
        UnorderedMapHasherI8CharTraitsDeclarable,
        UnorderedMapEqualI8CharTraitsDeclarable,
        PairStringBasicStringDeclarable,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __hash_table<
            HashValueTypeDeclarable,
            UnorderedMapHasherI8CharTraitsDeclarable,
            UnorderedMapEqualI8CharTraitsDeclarable,
            PairStringBasicStringDeclarable,
        >,
    ) {
        __hash_table::<
            HashValueTypeDeclarable,
            UnorderedMapHasherI8CharTraitsDeclarable,
            UnorderedMapEqualI8CharTraitsDeclarable,
            PairStringBasicStringDeclarable,
        >::destroy_declarable(this)
    }
}

impl rt::Destroy for HashTableUsizeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableUsizeString) { HashTableUsizeString::destroy_2(this) }
}

impl rt::Destroy for HashTableType {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableType) { HashTableType::destroy_2(this) }
}

impl rt::Destroy for HashTableCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableCallable) { HashTableCallable::destroy_2(this) }
}

impl rt::Destroy for HashTableUsizeUsizeHashValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableUsizeUsizeHashValueType) { HashTableUsizeUsizeHashValueType::destroy(this) }
}

impl rt::Destroy for HashTableUsizeCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableUsizeCallable) { HashTableUsizeCallable::destroy(this) }
}

impl rt::Destroy for __hash_table<string, HashBasicString, equal_to<string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table<string, HashBasicString, equal_to<string>>) {
        <__hash_table<string, HashBasicString, equal_to<string>>>::destroy_2(this)
    }
}

impl rt::Destroy for HashTableBlockBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableBlockBlock) { HashTableBlockBlock::destroy(this) }
}

impl rt::Destroy for HashTableBuiltinPointerType {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableBuiltinPointerType) { HashTableBuiltinPointerType::destroy_2(this) }
}

impl rt::Destroy for HashTableUnionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableUnionType) { HashTableUnionType::destroy_2(this) }
}

impl HashTableUsizeString {
    #[inline]
    pub unsafe fn with_hf(
        __hf: *const UnorderedMapHasherI8CharTraitsUsize,
        __eql: *const UnorderedMapEqualI8CharTraitsUsize,
    ) -> Self {
        Self {
            __bucket_list: UniquePtrArrayStringHashValueType_13::with_mutrtcvoid(
                ptr::null_mut(),
                &mut __bucket_list_deallocator::<allocator<*mut __hash_node_base<*mut HashNodeUsizeString>>>::new(),
            ),
            __first_node: __hash_node_base::new(),
            __size: 0,
            __max_load_factor: 1.0,
            _of: PhantomData,
        }
    }
}

impl HashTableIdentifierExpression {
    pub unsafe fn find_expression(
        this: *const Self,
        __k: *const *const Expression,
    ) -> __hash_const_iterator<*mut HashNodeIdentifier> {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call_value(*__k);
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd = *UniquePtrArrayExpression::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::__hash(nd)
                        || __constrain_hash(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && (*Self::key_eq(this))
                            .call_value(*HashNodeIdentifier::__get_value(__hash_node_base::__upcast(nd)), *__k)
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table<string, HashBasicString, equal_to<string>> {
    pub unsafe fn find_string(
        this: *const Self,
        __k: *const string,
    ) -> __hash_const_iterator<*mut __hash_node<string, string>> {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash: usize = (*(Self::hash_function(this) as *const __string_hash)).call(__k);
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd = *UniquePtrArrayStringHashNode::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::__hash(nd)
                        || __constrain_hash(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_string(
                            __hash_node::<string, string>::__get_value(__hash_node_base::__upcast(nd)),
                            __k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}
