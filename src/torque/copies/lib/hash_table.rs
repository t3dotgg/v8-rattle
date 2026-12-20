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

use crate::lib::functional::equal_to;
use crate::lib::hash_table::{
    HashNodeCallable, HashNodeIdentifier, HashNodeInstanceTypeTree, HashNodeSourcePosition,
    HashNodeStringBasicStringString, HashNodeType, HashNodeUsizeCallable, HashNodeUsizeString, HashNodeUsizeUsize,
    HashTableBlockBlock, HashTableBoolString, HashTableBuiltinPointerType, HashTableCallable, HashTableClassType,
    HashTableEmplaceUniqueClosureBlockBlock, HashTableEmplaceUniqueClosureCallable,
    HashTableEmplaceUniqueClosureClassType, HashTableEmplaceUniqueClosureMacro,
    HashTableEmplaceUniqueClosureStringBasicString, HashTableEmplaceUniqueClosureStringHashValueTypeString,
    HashTableEmplaceUniqueClosureStringHashValueTypeString_2, HashTableEmplaceUniqueClosureUsizeHashValueTypeUsize,
    HashTableIdentifierExpression, HashTableInstanceTypeTree, HashTableLocalLabel, HashTableLocalValue, HashTableMacro,
    HashTableSourcePosition, HashTableStringBasicStringString, HashTableType, HashTableUnionType,
    HashTableUsizeCallable, HashTableUsizeDeclarable, HashTableUsizeField, HashTableUsizeString,
    HashTableUsizeUsizeHashValueType, HashTableUsizeValue, __bucket_list_deallocator, __constrain_hash,
    __hash_const_iterator, __hash_iterator, __hash_node, __hash_node_base, __hash_node_destructor, __hash_table,
    __is_hash_power2, eq,
};
use crate::lib::math::ceil;
use crate::lib::memory::{
    UniquePtrArrayBlockHashNode, UniquePtrArrayCallable, UniquePtrArrayClassTypeHashNode, UniquePtrArrayExpression,
    UniquePtrArrayField, UniquePtrArrayMacro, UniquePtrArrayStringHashNode, UniquePtrArrayStringHashValueType_11,
    UniquePtrArrayStringHashValueType_13, UniquePtrArrayStringHashValueType_8, UniquePtrArrayUsizeHashValueType_9,
    UniquePtrBlockHashNode, UniquePtrClassType, UniquePtrMacro, UniquePtrStringHashNode,
    UniquePtrStringHashValueTypeDeclarable, __destroy_at, allocator, allocator_traits, unique_ptr_2,
};
use crate::lib::string::{HashBasicString, __string_hash, string};
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::unordered_map::{
    UnorderedMapEqualI8CharTraitsDeclarable, UnorderedMapEqualI8CharTraitsUsize,
    UnorderedMapHasherI8CharTraitsDeclarable, UnorderedMapHasherI8CharTraitsUsize,
};
use crate::lib::utility::{
    PairBlockHashIterator, PairClassTypeHashIterator, PairMacroHashIterator, PairStringBasicStringDeclarable,
    PairStringHashNodeHashIterator, pair, piecewise_construct_t,
};
use crate::lib::vector::{TypeVector, vector};
use crate::opaque::HashValueTypeDeclarable;
use crate::src::torque::ast::Expression;
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::memory::__construct_at_string_hash_value_type;
use crate::src::torque::copies::lib::utility::__try_key_extraction_string;
use crate::src::torque::declarable::{Callable, Declarable, Macro};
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
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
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
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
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
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_string_pair_2(__na, Self::__get_value(this), __args);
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
            __hash_node_base::<*mut __hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>::with_next(
                std::ptr::null_mut::<
                    __hash_node_base<*mut __hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>,
                >(),
            );
        (*this).__hash = __hash;
        allocator_traits::<allocator<__hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>>::construct_allocator_tuple_string::<vector<*mut Declarable, allocator<*mut Declarable>>, tuple_1<*const string>, *const string>(__na, Self::__get_value(this), __args, __args_2, __args_3);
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
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_allocator_string_2(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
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
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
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
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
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
            __hash_node_base::<*mut __hash_node<string, string>>::with_next(std::ptr::null_mut::<
                __hash_node_base<*mut __hash_node<string, string>>,
            >());
        (*this).__hash = __hash;
        allocator_traits::<allocator<__hash_node<string, string>>>::construct_allocator_7::<string, *const string>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl __hash_node_destructor<allocator<__hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>> {
    #[inline]
    pub unsafe fn call_string_allocator(
        this: *mut Self,
        __p: *mut __hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>>::destroy_string_pair_ptr::<*mut Declarable>(*(*this).__na, __hash_node::<HashValueTypeDeclarable, PairStringBasicStringDeclarable>::__get_value(__p));
            __destroy_at::<__hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>>::deallocate_allocator((*this).__na, __p, 1);
        }
    }
}

impl HashTableStringBasicStringString {
    #[inline]
    pub unsafe fn __emplace_unique_string(
        this: *mut Self,
        __args: *const pair<string, string>,
    ) -> pair<__hash_iterator<*mut HashNodeStringBasicStringString>, bool> {
        __try_key_extraction_string(
            HashTableEmplaceUniqueClosureStringHashValueTypeString { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureStringHashValueTypeString_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    pub unsafe fn find_string_hash_value_type(
        this: *const Self,
        __k: *const string,
    ) -> __hash_const_iterator<*mut HashNodeStringBasicStringString> {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call_x(__k);
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd = *UniquePtrArrayStringHashValueType_8::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut HashNodeStringBasicStringString>::__hash(nd)
                        || __constrain_hash(__hash_node_base::<*mut HashNodeStringBasicStringString>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeStringBasicStringString>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y(
                            HashNodeStringBasicStringString::__get_value(__hash_node_base::<
                                *mut HashNodeStringBasicStringString,
                            >::__upcast(nd)),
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

impl HashTableEmplaceUniqueClosureClassType {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *const ClassType,
        __args2: *mut *const ClassType,
    ) -> PairClassTypeHashIterator {
        let hash: usize = (*HashTableClassType::hash_function_mut((*this).this_)).call(*__key);
        let mut bc: usize = HashTableClassType::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<*const ClassType, *const ClassType>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *UniquePtrArrayClassTypeHashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<*const ClassType, *const ClassType>>::__hash(nd)
                            == hash
                            || __constrain_hash(
                                __hash_node_base::<*mut __hash_node<*const ClassType, *const ClassType>>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<*const ClassType, *const ClassType>>::__hash(nd) == hash
                            && (*HashTableClassType::key_eq_mut((*this).this_)).call(
                                *__hash_node::<*const ClassType, *const ClassType>::__get_value(__hash_node_base::<
                                    *mut __hash_node<*const ClassType, *const ClassType>,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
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
                    UniquePtrClassType,
                    h = HashTableClassType::__construct_node_hash_3::<*const ClassType, *const ClassType>(
                        (*this).this_,
                        hash,
                        *__args2
                    )
                );
                if (*HashTableClassType::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableClassType::max_load_factor_mut((*this).this_)
                {
                    HashTableClassType::__rehash_unique_2(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil(
                                (*HashTableClassType::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableClassType::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableClassType::bucket_count((*this).this_);
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayClassTypeHashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<*const ClassType, *const ClassType>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrClassType::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*const ClassType, *const ClassType>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut __hash_node<*const ClassType, *const ClassType>>::__ptr(
                        UniquePtrClassType::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<*const ClassType, *const ClassType>>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayClassTypeHashNode::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrClassType::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*const ClassType, *const ClassType>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayClassTypeHashNode::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash(
                                __hash_node_base::<*mut __hash_node<*const ClassType, *const ClassType>>::__hash(
                                    (*(UniquePtrClassType::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<*const ClassType, *const ClassType>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<*const ClassType, *const ClassType>>::__ptr(
                            UniquePtrClassType::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<*const ClassType, *const ClassType>>,
                        );
                    }
                } else {
                    (*(UniquePtrClassType::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*const ClassType, *const ClassType>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrClassType::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*const ClassType, *const ClassType>>;
                }
                nd = UniquePtrClassType::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<*const ClassType, *const ClassType>>;
                // increment size
                let p = HashTableClassType::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairClassTypeHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<*const ClassType, *const ClassType>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureMacro {
    #[inline]
    pub unsafe fn call_macro(
        this: *const Self,
        __key: *const *const Macro,
        __args2: *const *const Macro,
    ) -> PairMacroHashIterator {
        let hash: usize = (*HashTableMacro::hash_function_mut((*this).this_)).call(*__key);
        let mut bc: usize = HashTableMacro::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<*const Macro, *const Macro>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *UniquePtrArrayMacro::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<*const Macro, *const Macro>>::__hash(nd) == hash
                            || __constrain_hash(
                                __hash_node_base::<*mut __hash_node<*const Macro, *const Macro>>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<*const Macro, *const Macro>>::__hash(nd) == hash
                            && (*HashTableMacro::key_eq_mut((*this).this_)).call(
                                *__hash_node::<*const Macro, *const Macro>::__get_value(__hash_node_base::<
                                    *mut __hash_node<*const Macro, *const Macro>,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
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
                    UniquePtrMacro,
                    h = HashTableMacro::__construct_node_hash_3::<*const Macro, *const *const Macro>(
                        (*this).this_,
                        hash,
                        *__args2
                    )
                );
                if (*HashTableMacro::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableMacro::max_load_factor_mut((*this).this_)
                {
                    HashTableMacro::__rehash_unique_2(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil(
                                (*HashTableMacro::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableMacro::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableMacro::bucket_count((*this).this_);
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayMacro::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<*const Macro, *const Macro>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrMacro::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*const Macro, *const Macro>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut __hash_node<*const Macro, *const Macro>>::__ptr(
                        UniquePtrMacro::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<*const Macro, *const Macro>>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayMacro::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrMacro::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*const Macro, *const Macro>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayMacro::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash(
                                __hash_node_base::<*mut __hash_node<*const Macro, *const Macro>>::__hash(
                                    (*(UniquePtrMacro::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<*const Macro, *const Macro>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<*const Macro, *const Macro>>::__ptr(
                            UniquePtrMacro::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<*const Macro, *const Macro>>,
                        );
                    }
                } else {
                    (*(UniquePtrMacro::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*const Macro, *const Macro>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrMacro::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*const Macro, *const Macro>>;
                }
                nd = UniquePtrMacro::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<*const Macro, *const Macro>>;
                // increment size
                let p = HashTableMacro::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairMacroHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<*const Macro, *const Macro>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureStringHashValueTypeString {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const pair<string, string>,
    ) -> pair<__hash_iterator<*mut HashNodeStringBasicStringString>, bool> {
        let hash: usize = (*HashTableStringBasicStringString::hash_function_mut((*this).this_)).call_x(__key);
        let mut bc: usize = HashTableStringBasicStringString::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeStringBasicStringString>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *UniquePtrArrayStringHashValueType_8::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeStringBasicStringString>::__hash(nd) == hash
                            || __constrain_hash(
                                __hash_node_base::<*mut HashNodeStringBasicStringString>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeStringBasicStringString>::__hash(nd) == hash
                            && (*HashTableStringBasicStringString::key_eq_mut((*this).this_)).call_y(
                                HashNodeStringBasicStringString::__get_value(__hash_node_base::<
                                    *mut HashNodeStringBasicStringString,
                                >::__upcast(
                                    nd
                                )),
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
                rt::scoped!(unique_ptr_2<HashNodeStringBasicStringString, __hash_node_destructor<allocator<HashNodeStringBasicStringString>>>, h = HashTableStringBasicStringString::__construct_node_hash_3::<*const pair<string, string>, *const pair<string, string>>((*this).this_, hash, __args2));
                if (*HashTableStringBasicStringString::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableStringBasicStringString::max_load_factor_mut((*this).this_)
                {
                    HashTableStringBasicStringString::__rehash_unique_2(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil(
                                (*HashTableStringBasicStringString::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableStringBasicStringString::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableStringBasicStringString::bucket_count((*this).this_);
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayStringHashValueType_8::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeStringBasicStringString>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(<unique_ptr_2<
                        HashNodeStringBasicStringString,
                        __hash_node_destructor<allocator<HashNodeStringBasicStringString>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeStringBasicStringString>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeStringBasicStringString>::__ptr(<unique_ptr_2<
                        HashNodeStringBasicStringString,
                        __hash_node_destructor<allocator<HashNodeStringBasicStringString>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeStringBasicStringString>);
                    // fix up __bucket_list_
                    *UniquePtrArrayStringHashValueType_8::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<
                        HashNodeStringBasicStringString,
                        __hash_node_destructor<allocator<HashNodeStringBasicStringString>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeStringBasicStringString>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayStringHashValueType_8::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash(
                                __hash_node_base::<*mut HashNodeStringBasicStringString>::__hash(
                                    (*(<unique_ptr_2<
                                        HashNodeStringBasicStringString,
                                        __hash_node_destructor<allocator<HashNodeStringBasicStringString>>,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeStringBasicStringString>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeStringBasicStringString>::__ptr(<unique_ptr_2<
                            HashNodeStringBasicStringString,
                            __hash_node_destructor<allocator<HashNodeStringBasicStringString>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeStringBasicStringString>);
                    }
                } else {
                    (*(<unique_ptr_2<
                        HashNodeStringBasicStringString,
                        __hash_node_destructor<allocator<HashNodeStringBasicStringString>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeStringBasicStringString>))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeStringBasicStringString,
                        __hash_node_destructor<allocator<HashNodeStringBasicStringString>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeStringBasicStringString>;
                }
                nd = <unique_ptr_2<
                    HashNodeStringBasicStringString,
                    __hash_node_destructor<allocator<HashNodeStringBasicStringString>>,
                >>::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeStringBasicStringString>;
                // increment size
                let p = HashTableStringBasicStringString::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeStringBasicStringString>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureUsizeHashValueTypeUsize {
    #[inline]
    pub unsafe fn call_usize_pair(
        this: *const Self,
        __key: *const usize,
        __args2: *mut pair<usize, usize>,
    ) -> pair<__hash_iterator<*mut HashNodeUsizeUsize>, bool> {
        let hash: usize = (*HashTableUsizeUsizeHashValueType::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc: usize = HashTableUsizeUsizeHashValueType::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeUsizeUsize>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *UniquePtrArrayUsizeHashValueType_9::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeUsizeUsize>::__hash(nd) == hash
                            || __constrain_hash(__hash_node_base::<*mut HashNodeUsizeUsize>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeUsizeUsize>::__hash(nd) == hash
                            && (*HashTableUsizeUsizeHashValueType::key_eq_mut((*this).this_)).call_y(
                                *HashNodeUsizeUsize::__get_value(
                                    __hash_node_base::<*mut HashNodeUsizeUsize>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeUsizeUsize, __hash_node_destructor<allocator<HashNodeUsizeUsize>>>, h = HashTableUsizeUsizeHashValueType::__construct_node_hash_3::<pair<usize, usize>, pair<usize, usize>>((*this).this_, hash, *__args2));
                if (*HashTableUsizeUsizeHashValueType::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableUsizeUsizeHashValueType::max_load_factor_mut((*this).this_)
                {
                    HashTableUsizeUsizeHashValueType::__rehash_unique_2(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil(
                                (*HashTableUsizeUsizeHashValueType::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableUsizeUsizeHashValueType::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableUsizeUsizeHashValueType::bucket_count((*this).this_);
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayUsizeHashValueType_9::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeUsizeUsize>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeUsizeUsize, __hash_node_destructor<allocator<HashNodeUsizeUsize>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeUsize>)).__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut HashNodeUsizeUsize>::__ptr(<unique_ptr_2<
                            HashNodeUsizeUsize,
                            __hash_node_destructor<allocator<HashNodeUsizeUsize>>,
                        >>::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeUsizeUsize>);
                    // fix up __bucket_list_
                    *UniquePtrArrayUsizeHashValueType_9::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<HashNodeUsizeUsize, __hash_node_destructor<allocator<HashNodeUsizeUsize>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeUsize>)).__next.is_null() {
                        *UniquePtrArrayUsizeHashValueType_9::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash(__hash_node_base::<*mut HashNodeUsizeUsize>::__hash((*(<unique_ptr_2<HashNodeUsizeUsize, __hash_node_destructor<allocator<HashNodeUsizeUsize>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeUsize>)).__next), bc)) = __hash_node_base::<*mut HashNodeUsizeUsize>::__ptr(<unique_ptr_2<HashNodeUsizeUsize, __hash_node_destructor<allocator<HashNodeUsizeUsize>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeUsize>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeUsizeUsize, __hash_node_destructor<allocator<HashNodeUsizeUsize>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeUsize>)).__next = (*pn).__next;
                    (*pn).__next =
                        <unique_ptr_2<HashNodeUsizeUsize, __hash_node_destructor<allocator<HashNodeUsizeUsize>>>>::get(
                            &raw const h,
                        ) as *mut __hash_node_base<*mut HashNodeUsizeUsize>;
                }
                nd = <unique_ptr_2<HashNodeUsizeUsize, __hash_node_destructor<allocator<HashNodeUsizeUsize>>>>::release(
                    &raw mut h,
                ) as *mut __hash_node_base<*mut HashNodeUsizeUsize>;
                // increment size
                let p = HashTableUsizeUsizeHashValueType::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeUsizeUsize>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureCallable {
    #[inline]
    pub unsafe fn call_callable(
        this: *const Self,
        __key: *const *mut Callable,
        __args2: *mut pair<*mut Callable, usize>,
    ) -> pair<__hash_iterator<*mut HashNodeUsizeCallable>, bool> {
        let hash: usize = (*HashTableUsizeCallable::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc: usize = HashTableUsizeCallable::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeUsizeCallable>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *UniquePtrArrayCallable::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeUsizeCallable>::__hash(nd) == hash
                            || __constrain_hash(__hash_node_base::<*mut HashNodeUsizeCallable>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeUsizeCallable>::__hash(nd) == hash
                            && (*HashTableUsizeCallable::key_eq_mut((*this).this_)).call_y(
                                *HashNodeUsizeCallable::__get_value(
                                    __hash_node_base::<*mut HashNodeUsizeCallable>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeUsizeCallable, __hash_node_destructor<allocator<HashNodeUsizeCallable>>>, h = HashTableUsizeCallable::__construct_node_hash_3::<pair<*mut Callable, usize>, pair<*mut Callable, usize>>((*this).this_, hash, *__args2));
                if (*HashTableUsizeCallable::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableUsizeCallable::max_load_factor_mut((*this).this_)
                {
                    HashTableUsizeCallable::__rehash_unique_2(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil(
                                (*HashTableUsizeCallable::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableUsizeCallable::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableUsizeCallable::bucket_count((*this).this_);
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayCallable::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeUsizeCallable>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<HashNodeUsizeCallable, __hash_node_destructor<allocator<HashNodeUsizeCallable>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeCallable>)).__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeUsizeCallable>::__ptr(<unique_ptr_2<
                        HashNodeUsizeCallable,
                        __hash_node_destructor<allocator<HashNodeUsizeCallable>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeUsizeCallable>);
                    // fix up __bucket_list_
                    *UniquePtrArrayCallable::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<HashNodeUsizeCallable, __hash_node_destructor<allocator<HashNodeUsizeCallable>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeCallable>)).__next.is_null() {
                        *UniquePtrArrayCallable::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash(__hash_node_base::<*mut HashNodeUsizeCallable>::__hash((*(<unique_ptr_2<HashNodeUsizeCallable, __hash_node_destructor<allocator<HashNodeUsizeCallable>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeCallable>)).__next), bc)) = __hash_node_base::<*mut HashNodeUsizeCallable>::__ptr(<unique_ptr_2<HashNodeUsizeCallable, __hash_node_destructor<allocator<HashNodeUsizeCallable>>>>::get(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeCallable>);
                    }
                } else {
                    (*(<unique_ptr_2<HashNodeUsizeCallable, __hash_node_destructor<allocator<HashNodeUsizeCallable>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeCallable>)).__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeUsizeCallable,
                        __hash_node_destructor<allocator<HashNodeUsizeCallable>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeUsizeCallable>;
                }
                nd = <unique_ptr_2<HashNodeUsizeCallable, __hash_node_destructor<allocator<HashNodeUsizeCallable>>>>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeUsizeCallable>;
                // increment size
                let p = HashTableUsizeCallable::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeUsizeCallable>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureStringBasicString {
    #[inline]
    pub unsafe fn call_string(
        this: *const Self,
        __key: *const string,
        __args2: *const string,
    ) -> PairStringHashNodeHashIterator {
        let hash: usize =
            (*(<__hash_table<string, HashBasicString, equal_to<string>>>::hash_function_mut((*this).this_)
                as *const __string_hash))
                .call(__key);
        let mut bc: usize = <__hash_table<string, HashBasicString, equal_to<string>>>::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<string, string>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *UniquePtrArrayStringHashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<string, string>>::__hash(nd) == hash
                            || __constrain_hash(__hash_node_base::<*mut __hash_node<string, string>>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<string, string>>::__hash(nd) == hash
                            && (*<__hash_table<string, HashBasicString, equal_to<string>>>::key_eq_mut((*this).this_))
                                .call(
                                    __hash_node::<string, string>::__get_value(__hash_node_base::<
                                        *mut __hash_node<string, string>,
                                    >::__upcast(
                                        nd
                                    )),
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
                    h = <__hash_table<string, HashBasicString, equal_to<string>>>::__construct_node_hash_3::<
                        *const string,
                        *const string,
                    >((*this).this_, hash, __args2)
                );
                if (*<__hash_table<string, HashBasicString, equal_to<string>>>::size_mut((*this).this_)).wrapping_add(1)
                    as f32
                    > bc as f32
                        * *<__hash_table<string, HashBasicString, equal_to<string>>>::max_load_factor_mut((*this).this_)
                {
                    <__hash_table<string, HashBasicString, equal_to<string>>>::__rehash_unique_2(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil(
                                (*<__hash_table<string, HashBasicString, equal_to<string>>>::size_mut((*this).this_))
                                    .wrapping_add(1) as f32
                                    / *<__hash_table<string, HashBasicString, equal_to<string>>>::max_load_factor_mut(
                                        (*this).this_,
                                    ),
                            ),
                        )),
                    );
                    bc = <__hash_table<string, HashBasicString, equal_to<string>>>::bucket_count((*this).this_);
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayStringHashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<string, string>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrStringHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<string, string>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut __hash_node<string, string>>::__ptr(
                        UniquePtrStringHashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<string, string>>,
                    );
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
                                __hash_node_base::<*mut __hash_node<string, string>>::__hash(
                                    (*(UniquePtrStringHashNode::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<string, string>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<string, string>>::__ptr(UniquePtrStringHashNode::get(
                            &raw const h,
                        )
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
                let p = <__hash_table<string, HashBasicString, equal_to<string>>>::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairStringHashNodeHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<string, string>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureBlockBlock {
    #[inline]
    pub unsafe fn call_block(
        this: *const Self,
        __key: *const *mut Block,
        __args2: *const *mut Block,
    ) -> PairBlockHashIterator {
        let hash: usize = (*HashTableBlockBlock::hash_function_mut((*this).this_)).call(*__key);
        let mut bc: usize = HashTableBlockBlock::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<*mut Block, *mut Block>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *UniquePtrArrayBlockHashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<*mut Block, *mut Block>>::__hash(nd) == hash
                            || __constrain_hash(
                                __hash_node_base::<*mut __hash_node<*mut Block, *mut Block>>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<*mut Block, *mut Block>>::__hash(nd) == hash
                            && (*HashTableBlockBlock::key_eq_mut((*this).this_)).call(
                                *__hash_node::<*mut Block, *mut Block>::__get_value(__hash_node_base::<
                                    *mut __hash_node<*mut Block, *mut Block>,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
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
                    UniquePtrBlockHashNode,
                    h = HashTableBlockBlock::__construct_node_hash_3::<*mut Block, *const *mut Block>(
                        (*this).this_,
                        hash,
                        *__args2
                    )
                );
                if (*HashTableBlockBlock::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableBlockBlock::max_load_factor_mut((*this).this_)
                {
                    HashTableBlockBlock::__rehash_unique_2(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil(
                                (*HashTableBlockBlock::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableBlockBlock::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableBlockBlock::bucket_count((*this).this_);
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayBlockHashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<*mut Block, *mut Block>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrBlockHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*mut Block, *mut Block>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut __hash_node<*mut Block, *mut Block>>::__ptr(
                        UniquePtrBlockHashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<*mut Block, *mut Block>>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayBlockHashNode::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrBlockHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*mut Block, *mut Block>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayBlockHashNode::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash(
                                __hash_node_base::<*mut __hash_node<*mut Block, *mut Block>>::__hash(
                                    (*(UniquePtrBlockHashNode::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<*mut Block, *mut Block>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<*mut Block, *mut Block>>::__ptr(
                            UniquePtrBlockHashNode::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<*mut Block, *mut Block>>,
                        );
                    }
                } else {
                    (*(UniquePtrBlockHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*mut Block, *mut Block>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrBlockHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<*mut Block, *mut Block>>;
                }
                nd = UniquePtrBlockHashNode::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<*mut Block, *mut Block>>;
                // increment size
                let p = HashTableBlockBlock::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairBlockHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<*mut Block, *mut Block>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableSourcePosition {
    #[inline]
    pub unsafe fn __deallocate_node_field(this: *mut Self, __nd: *mut HashNodeSourcePosition) {
        let alloc_: *mut allocator<HashNodeSourcePosition> = Self::__node_alloc_mut(this);
        allocator_traits::<allocator<HashNodeSourcePosition>>::destroy_pair_6::<*const Field, SourcePosition>(
            *alloc_,
            HashNodeSourcePosition::__get_value(__nd),
        );
        __destroy_at::<HashNodeSourcePosition, (), (), 0>(__nd);
        allocator_traits::<allocator<HashNodeSourcePosition>>::deallocate_allocator(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_field(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut HashNodeSourcePosition>,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_field(this, __hash_node_base::<*mut HashNodeSourcePosition>::__upcast(__np));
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
        allocator_traits::<allocator<__hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>>::destroy_string_pair_ptr::<*mut Declarable>(*alloc_, __hash_node::<HashValueTypeDeclarable, PairStringBasicStringDeclarable>::__get_value(__nd));
        __destroy_at::<__hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>, (), (), 0>(__nd);
        allocator_traits::<allocator<__hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>>::deallocate_allocator(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_string(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut __hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_string(this, __hash_node_base::<*mut __hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>::__upcast(__np));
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
        let mut h: UniquePtrStringHashValueTypeDeclarable = UniquePtrStringHashValueTypeDeclarable::with_p_move(allocator_traits::<allocator<__hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>>::allocate_allocator(na, 1), __hash_node_destructor::<allocator<__hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>>::new(na, false));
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
                std::ptr::null_mut::<rt::c_void>(),
                &mut __bucket_list_deallocator::<allocator<*mut __hash_node_base<*mut HashNodeUsizeString>>>::new(),
            ),
            __first_node: __hash_node_base::<*mut HashNodeUsizeString>::new(),
            __size: 0,
            __max_load_factor: 1.0,
            _of: std::marker::PhantomData,
        }
    }
}

impl HashTableMacro {
    pub unsafe fn find_mut_macro(
        this: *mut Self,
        __k: *const *const Macro,
    ) -> __hash_iterator<*mut __hash_node<*const Macro, *const Macro>> {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash: usize = (*Self::hash_function_mut(this)).call(*__k);
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd = *UniquePtrArrayMacro::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut __hash_node<*const Macro, *const Macro>>::__hash(nd) == hash
                        || __constrain_hash(
                            __hash_node_base::<*mut __hash_node<*const Macro, *const Macro>>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<*const Macro, *const Macro>>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<*const Macro, *const Macro>::__get_value(__hash_node_base::<
                                *mut __hash_node<*const Macro, *const Macro>,
                            >::__upcast(
                                nd
                            )),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __erase_unique_macro(this: *mut Self, __k: *const *const Macro) -> usize {
        let i: __hash_iterator<*mut __hash_node<*const Macro, *const Macro>> = Self::find_mut_macro(this, __k);
        if eq::<*const Macro, *const Macro>(i, Self::end_mut(this)) {
            return 0;
        }
        Self::erase_ptr___hash_node_ptr___hash_const_iterator(
            this,
            __hash_const_iterator::<*mut __hash_node<*const Macro, *const Macro>>::from___hash_node(i),
        );
        1
    }
}

impl HashTableUsizeUsizeHashValueType {
    pub unsafe fn find_mut_usize_hash_value_type(
        this: *mut Self,
        __k: *const usize,
    ) -> __hash_iterator<*mut HashNodeUsizeUsize> {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash: usize = (*Self::hash_function_mut(this)).call_x(*__k);
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd = *UniquePtrArrayUsizeHashValueType_9::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeUsizeUsize>::__hash(nd) == hash
                        || __constrain_hash(__hash_node_base::<*mut HashNodeUsizeUsize>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeUsizeUsize>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y(
                            *HashNodeUsizeUsize::__get_value(__hash_node_base::<*mut HashNodeUsizeUsize>::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }
}

impl HashTableUsizeCallable {
    pub unsafe fn find_mut_callable(
        this: *mut Self,
        __k: *const *mut Callable,
    ) -> __hash_iterator<*mut HashNodeUsizeCallable> {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash: usize = (*Self::hash_function_mut(this)).call_x(*__k);
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd = *UniquePtrArrayCallable::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeUsizeCallable>::__hash(nd) == hash
                        || __constrain_hash(__hash_node_base::<*mut HashNodeUsizeCallable>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeUsizeCallable>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_y(
                            *HashNodeUsizeCallable::__get_value(
                                __hash_node_base::<*mut HashNodeUsizeCallable>::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }
}

impl HashTableBlockBlock {
    pub unsafe fn find_mut_block(
        this: *mut Self,
        __k: *const *mut Block,
    ) -> __hash_iterator<*mut __hash_node<*mut Block, *mut Block>> {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash: usize = (*Self::hash_function_mut(this)).call(*__k);
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd = *UniquePtrArrayBlockHashNode::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut __hash_node<*mut Block, *mut Block>>::__hash(nd) == hash
                        || __constrain_hash(
                            __hash_node_base::<*mut __hash_node<*mut Block, *mut Block>>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut __hash_node<*mut Block, *mut Block>>::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<*mut Block, *mut Block>::__get_value(__hash_node_base::<
                                *mut __hash_node<*mut Block, *mut Block>,
                            >::__upcast(
                                nd
                            )),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __erase_unique_block(this: *mut Self, __k: *const *mut Block) -> usize {
        let i: __hash_iterator<*mut __hash_node<*mut Block, *mut Block>> = Self::find_mut_block(this, __k);
        if eq::<*mut Block, *mut Block>(i, Self::end_mut(this)) {
            return 0;
        }
        Self::erase_ptr___hash_node_ptr___hash_const_iterator(
            this,
            __hash_const_iterator::<*mut __hash_node<*mut Block, *mut Block>>::from___hash_node(i),
        );
        1
    }
}

impl HashTableIdentifierExpression {
    pub unsafe fn find_expression(
        this: *const Self,
        __k: *const *const Expression,
    ) -> __hash_const_iterator<*mut HashNodeIdentifier> {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call_x(*__k);
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd = *UniquePtrArrayExpression::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut HashNodeIdentifier>::__hash(nd)
                        || __constrain_hash(__hash_node_base::<*mut HashNodeIdentifier>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeIdentifier>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y(
                            *HashNodeIdentifier::__get_value(__hash_node_base::<*mut HashNodeIdentifier>::__upcast(nd)),
                            *__k,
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

impl __hash_table<string, HashBasicString, equal_to<string>> {
    pub unsafe fn find(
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
                    && (hash == __hash_node_base::<*mut __hash_node<string, string>>::__hash(nd)
                        || __constrain_hash(__hash_node_base::<*mut __hash_node<string, string>>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut __hash_node<string, string>>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            __hash_node::<string, string>::__get_value(__hash_node_base::<
                                *mut __hash_node<string, string>,
                            >::__upcast(nd)),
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
