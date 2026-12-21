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
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{
    HashNodeIdentifier, HashNodeStringBasicStringString, HashNodeUsizeString, HashTableBlockBlock, HashTableBoolString,
    HashTableBuiltinPointerType, HashTableCallable, HashTableClassType, HashTableEmplaceUniqueClosureStringBasicString,
    HashTableEmplaceUniqueClosureStringHashValueTypeString, HashTableIdentifierExpression, HashTableInstanceTypeTree,
    HashTableLocalLabel, HashTableLocalValue, HashTableMacro, HashTableSourcePosition,
    HashTableStringBasicStringString, HashTableType, HashTableUnionType, HashTableUsizeCallable,
    HashTableUsizeDeclarable, HashTableUsizeField, HashTableUsizeString, HashTableUsizeUsizeHashValueType,
    HashTableUsizeValue, __bucket_list_deallocator, __constrain_hash, __hash_const_iterator, __hash_iterator,
    __hash_node, __hash_node_base, __hash_node_destructor, __hash_table, __is_hash_power2,
};
use crate::lib::math::ceil;
use crate::lib::memory::{UniquePtrArrayStringHashValueType_13, UniquePtrStringHashNode, allocator, unique_ptr_2};
use crate::lib::string::{HashBasicString, string};
use crate::lib::unordered_map::{
    UnorderedMapEqualI8CharTraitsDeclarable, UnorderedMapEqualI8CharTraitsUsize,
    UnorderedMapHasherI8CharTraitsDeclarable, UnorderedMapHasherI8CharTraitsUsize,
};
use crate::lib::utility::{PairStringBasicStringDeclarable, PairStringHashNodeHashIterator, pair};
use crate::opaque::HashValueTypeDeclarable;
use crate::src::torque::ast::Expression;
use rt::{Place as _, Ptr, Text as _};

impl HashTableEmplaceUniqueClosureStringHashValueTypeString {
    #[inline]
    pub unsafe fn call_string_hash_value_type(
        &self,
        __key: Ptr<string>,
        __args2: Ptr<pair<string, string>>,
    ) -> pair<__hash_iterator<Ptr<HashNodeStringBasicStringString>>, bool> {
        let hash: usize = self.this_.hash_function_mut().call_value(__key);
        let mut bc: usize = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<HashNodeStringBasicStringString>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value_2(nd.__upcast().__get_value(), __key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeStringBasicStringString, __hash_node_destructor<allocator<HashNodeStringBasicStringString>>>, h = self.this_.__construct_node_hash_2::<Ptr<pair<string, string>>, Ptr<pair<string, string>>>(hash, __args2));
                if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                    self.this_.__rehash_unique_2(
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil((*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut()),
                        )),
                    );
                    bc = self.this_.bucket_count();
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *self.this_.__bucket_list.index(chash);
                if pn.is_null() {
                    pn = self.this_.__first_node.__ptr();
                    h.arrow().m().__next = pn.__next;
                    pn.m().__next = __hash_node_base::<Ptr<HashNodeStringBasicStringString>>::__ptr(&*h.get());
                    // fix up __bucket_list_
                    *self.this_.__bucket_list.index(chash).m() = pn;
                    if !h.arrow().__next.is_null() {
                        *self.this_.__bucket_list.index(__constrain_hash(h.arrow().__next.__hash(), bc)).m() =
                            __hash_node_base::<Ptr<HashNodeStringBasicStringString>>::__ptr(&*h.get());
                    }
                } else {
                    h.arrow().m().__next = pn.__next;
                    pn.m().__next = h.get().cast();
                }
                nd = h.release().cast();
                // increment size
                let p = self.this_.size_mut();
                *p.m() = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureStringBasicString {
    #[inline]
    pub unsafe fn call_string_basic_string(
        &self,
        __key: Ptr<string>,
        __args2: Ptr<string>,
    ) -> PairStringHashNodeHashIterator {
        let hash: usize = self.this_.hash_function_mut().call(__key);
        let mut bc: usize = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<string, string>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_string(nd.__upcast().__get_value(), __key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrStringHashNode,
                    h = self.this_.__construct_node_hash_2::<Ptr<string>, Ptr<string>>(hash, __args2)
                );
                if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                    self.this_.__rehash_unique_2(
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil((*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut()),
                        )),
                    );
                    bc = self.this_.bucket_count();
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *self.this_.__bucket_list.index(chash);
                if pn.is_null() {
                    pn = self.this_.__first_node.__ptr();
                    h.arrow().m().__next = pn.__next;
                    pn.m().__next = h.get().__ptr();
                    // fix up __bucket_list_
                    *self.this_.__bucket_list.index(chash).m() = pn;
                    if !h.arrow().__next.is_null() {
                        *self.this_.__bucket_list.index(__constrain_hash(h.arrow().__next.__hash(), bc)).m() =
                            h.get().__ptr();
                    }
                } else {
                    h.arrow().m().__next = pn.__next;
                    pn.m().__next = h.get().cast();
                }
                nd = h.release().cast();
                // increment size
                let p = self.this_.size_mut();
                *p.m() = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairStringHashNodeHashIterator::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl rt::Destroy for HashTableClassType {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableClassType) { HashTableClassType::destroy_2(&*this) }
}

impl rt::Destroy for HashTableMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableMacro) { HashTableMacro::destroy_2(&*this) }
}

impl rt::Destroy for HashTableInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableInstanceTypeTree) { HashTableInstanceTypeTree::destroy_2(&*this) }
}

impl rt::Destroy for HashTableUsizeDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableUsizeDeclarable) { HashTableUsizeDeclarable::destroy_2(&*this) }
}

impl rt::Destroy for HashTableIdentifierExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableIdentifierExpression) { HashTableIdentifierExpression::destroy_2(&*this) }
}

impl rt::Destroy for HashTableSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableSourcePosition) { HashTableSourcePosition::destroy(&*this) }
}

impl rt::Destroy for HashTableUsizeField {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableUsizeField) { HashTableUsizeField::destroy_2(&*this) }
}

impl rt::Destroy for HashTableUsizeValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableUsizeValue) { HashTableUsizeValue::destroy_2(&*this) }
}

impl rt::Destroy for HashTableBoolString {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableBoolString) { HashTableBoolString::destroy(&*this) }
}

impl rt::Destroy for HashTableLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableLocalLabel) { HashTableLocalLabel::destroy(&*this) }
}

impl rt::Destroy for HashTableLocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableLocalValue) { HashTableLocalValue::destroy(&*this) }
}

impl rt::Destroy for HashTableStringBasicStringString {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableStringBasicStringString) { HashTableStringBasicStringString::destroy(&*this) }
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
        >::destroy(&*this)
    }
}

impl rt::Destroy for HashTableUsizeString {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableUsizeString) { HashTableUsizeString::destroy(&*this) }
}

impl rt::Destroy for HashTableType {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableType) { HashTableType::destroy(&*this) }
}

impl rt::Destroy for HashTableCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableCallable) { HashTableCallable::destroy(&*this) }
}

impl rt::Destroy for HashTableUsizeUsizeHashValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableUsizeUsizeHashValueType) {
        HashTableUsizeUsizeHashValueType::destroy_2(&*this)
    }
}

impl rt::Destroy for HashTableUsizeCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableUsizeCallable) { HashTableUsizeCallable::destroy_2(&*this) }
}

impl rt::Destroy for __hash_table<string, HashBasicString, equal_to<string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __hash_table<string, HashBasicString, equal_to<string>>) {
        <__hash_table<string, HashBasicString, equal_to<string>>>::destroy(&*this)
    }
}

impl rt::Destroy for HashTableBlockBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableBlockBlock) { HashTableBlockBlock::destroy_2(&*this) }
}

impl rt::Destroy for HashTableBuiltinPointerType {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableBuiltinPointerType) { HashTableBuiltinPointerType::destroy(&*this) }
}

impl rt::Destroy for HashTableUnionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut HashTableUnionType) { HashTableUnionType::destroy(&*this) }
}

impl HashTableUsizeString {
    #[inline]
    pub unsafe fn with_hf(
        __hf: Ptr<UnorderedMapHasherI8CharTraitsUsize>,
        __eql: Ptr<UnorderedMapEqualI8CharTraitsUsize>,
    ) -> Self {
        Self {
            __bucket_list: UniquePtrArrayStringHashValueType_13::with_ptrrtcvoid(
                Ptr::null(),
                Ptr::to(
                    &mut __bucket_list_deallocator::<allocator<Ptr<__hash_node_base<Ptr<HashNodeUsizeString>>>>>::new(),
                ),
            ),
            __first_node: __hash_node_base::new(),
            __size: 0,
            __max_load_factor: 1.0,
            _of: PhantomData,
        }
    }
}

impl HashTableIdentifierExpression {
    pub unsafe fn find_expression(&self, __k: Ptr<Ptr<Expression>>) -> __hash_const_iterator<Ptr<HashNodeIdentifier>> {
        let bc: usize = self.bucket_count();
        if bc != 0 && self.size() != 0 {
            let hash: usize = self.hash_function().call_value(*__k);
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (hash == nd.__hash() || __constrain_hash(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq().call_value(*nd.__upcast().__get_value(), *__k) {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end()
    }
}

impl __hash_table<string, HashBasicString, equal_to<string>> {
    pub unsafe fn find_string(&self, __k: Ptr<string>) -> __hash_const_iterator<Ptr<__hash_node<string, string>>> {
        let bc: usize = self.bucket_count();
        if bc != 0 && self.size() != 0 {
            let hash: usize = self.hash_function().call(__k);
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (hash == nd.__hash() || __constrain_hash(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq().call_string(nd.__upcast().__get_value(), __k) {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end()
    }
}
