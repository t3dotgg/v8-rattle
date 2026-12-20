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
use crate::lib::algorithm::fill_n_hash_node;
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{
    HashNodeBoolString, HashNodeI32I32HashValueType, HashNodeI32String, HashTableBoolString,
    HashTableCanonicalTypeIndex, HashTableEmplaceUniqueClosureCanonicalTypeIndex,
    HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair, HashTableEmplaceUniqueClosureStringHashValueTypeI8,
    HashTableI32I32Allocator, HashTableI32String, __bucket_list_deallocator, __constrain_hash_2, __hash_const_iterator,
    __hash_iterator, __hash_node, __hash_node_base, __hash_node_destructor, __hash_table, __is_hash_power2_2, eq,
};
use crate::lib::math::ceil_2;
use crate::lib::memory::{
    UniquePtrArrayCanonicalTypeIndex, UniquePtrArrayI32HashValueTypeAllocator, UniquePtrArrayStringHashNode,
    UniquePtrCanonicalTypeIndex, __construct_at, allocator, allocator_traits, unique_ptr_2,
};
use crate::lib::string::{HashBasicString, __string_hash, string};
use crate::lib::unordered_map::{UnorderedMapEqualI32I32, UnorderedMapHasherI32I32};
use crate::lib::utility::{PairCanonicalTypeIndexHashIterator, __try_key_extraction_emplace_unique_closure_2, pair};
use crate::src::wasm::value_type::CanonicalTypeIndex;
use crate::test_::unittests::copies::lib::memory::{
    __construct_at_i32_hash_value_type_i32, __construct_at_i32_hash_value_type_usize,
    __construct_at_string_hash_value_type_usize,
};
use crate::test_::unittests::copies::lib::utility::{
    __try_key_extraction_canonical_type_index, __try_key_extraction_i32, __try_key_extraction_i32_2,
};

impl HashNodeI32I32HashValueType {
    #[inline]
    pub unsafe fn construct_i32_hash_value_type(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: pair<i32, i32>,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::construct_with_arg_pair(__na, Self::__get_value(this), __args);
    }
}

impl HashNodeBoolString {
    #[inline]
    pub unsafe fn construct_i8_char_traits(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: *mut pair<*mut i8, bool>,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_string_hash_value_type(__na, Self::__get_value(this), __args);
    }
}

impl HashNodeI32String {
    #[inline]
    pub unsafe fn construct_i8_char_traits(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: *mut pair<string, i32>,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::construct_string_move_allocator_ref(__na, Self::__get_value(this), __args);
    }
}

impl HashTableI32I32Allocator {
    #[inline]
    pub unsafe fn __emplace_unique_i32_hash_value_type_i32(
        this: *mut Self,
        __args: *const pair<i32, i32>,
    ) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
        __try_key_extraction_i32(
            HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair { this_: this, _of: PhantomData },
            move |__args2: pair<i32, i32>| -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>, h = Self::__construct_node::<*const pair<i32, i32>, pair<i32, i32>>(this, __args2));
                let r = Self::__node_insert_unique_hash_node(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_i32_hash_value_type_i32_2(
        this: *mut Self,
        __args: *const pair<i32, i32>,
    ) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
        __try_key_extraction_i32_2(
            HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair { this_: this, _of: PhantomData },
            move |__args2: pair<i32, i32>| -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>, h = Self::__construct_node_i32_hash_value_type(this, __args2));
                let r = Self::__node_insert_unique_hash_node(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __assign_value(this: *mut Self, __lhs: *mut pair<i32, i32>, __rhs: *mut pair<i32, i32>) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        (*__lhs).first = (*__rhs).first;
        (*__lhs).second = (*__rhs).second;
    }

    pub unsafe fn assign(this: *mut Self, __other: *const Self) -> *mut Self {
        if this as *const Self == __other {
            return this;
        }
        UnorderedMapHasherI32I32::assign(Self::hash_function_mut(this), Self::hash_function(__other));
        UnorderedMapEqualI32I32::assign(Self::key_eq_mut(this), Self::key_eq(__other));
        *Self::max_load_factor_mut(this) = Self::max_load_factor(__other);
        if Self::size(__other) == 0 {
            Self::clear(this);
            return this;
        }
        let bucket_count = Self::bucket_count(__other);
        if bucket_count != Self::bucket_count(this) {
            let bucket_list_del =
                UniquePtrArrayI32HashValueTypeAllocator::get_deleter_mut(&raw mut (*this).__bucket_list);
            UniquePtrArrayI32HashValueTypeAllocator::reset_with_ptr(
                &raw mut (*this).__bucket_list,
                allocator_traits::allocate::<*mut __hash_node_base<*mut HashNodeI32I32HashValueType>>(
                    __bucket_list_deallocator::__alloc_mut(bucket_list_del),
                    bucket_count,
                ),
            );
            *__bucket_list_deallocator::size_mut(bucket_list_del) = bucket_count;
        }
        fill_n_hash_node(
            UniquePtrArrayI32HashValueTypeAllocator::get_2(&raw const (*this).__bucket_list),
            bucket_count,
            &ptr::null_mut::<rt::c_void>(),
        );
        if (*this).__first_node.__next.is_null() {
            Self::__copy_construct(this, (*__other).__first_node.__next);
            (*this).__size = Self::size(__other);
            return this;
        }
        let mut other_iter = (*__other).__first_node.__next;
        let mut own_iter = __hash_node_base::__ptr(&raw mut (*this).__first_node);
        let next = __hash_node_base::__upcast((*own_iter).__next);
        Self::__assign_value(
            this,
            HashNodeI32I32HashValueType::__get_value(next),
            HashNodeI32I32HashValueType::__get_value(__hash_node_base::__upcast(other_iter)),
        );
        (*next).__hash = __hash_node_base::__hash(other_iter);
        let mut current_chash = __constrain_hash_2(__hash_node_base::__hash((*own_iter).__next), bucket_count);
        *UniquePtrArrayI32HashValueTypeAllocator::index(&raw const (*this).__bucket_list, current_chash) = own_iter;
        other_iter = (*other_iter).__next;
        own_iter = (*own_iter).__next;
        // Go through the nodes of the incoming hash table and copy then into the destination hash table, reusing as many
        // existing nodes as posssible in the destination.
        while !other_iter.is_null() && !(*own_iter).__next.is_null() {
            let next_2 = __hash_node_base::__upcast((*own_iter).__next);
            Self::__assign_value(
                this,
                HashNodeI32I32HashValueType::__get_value(next_2),
                HashNodeI32I32HashValueType::__get_value(__hash_node_base::__upcast(other_iter)),
            );
            (*next_2).__hash = __hash_node_base::__hash(other_iter);
            let new_chash = __constrain_hash_2((*next_2).__hash, bucket_count);
            if new_chash != current_chash {
                *UniquePtrArrayI32HashValueTypeAllocator::index(&raw const (*this).__bucket_list, new_chash) = own_iter;
                current_chash = new_chash;
            }
            other_iter = (*other_iter).__next;
            own_iter = (*own_iter).__next;
        }
        // At this point we either have consumed the whole incoming hash table, or we don't have any more nodes to reuse in
        // the destination. Either continue with constructing new nodes, or deallocate the left over nodes.
        if !(*own_iter).__next.is_null() {
            Self::__deallocate_node_list(this, (*own_iter).__next);
            (*own_iter).__next = ptr::null_mut();
        } else {
            Self::__copy_construct_with_own_iter(this, other_iter, own_iter, current_chash);
        }
        (*this).__size = Self::size(__other);
        this
    }

    pub unsafe fn __construct_node_i32_hash_value_type(
        this: *mut Self,
        __args: pair<i32, i32>,
    ) -> unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeI32I32HashValueType,
            __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<HashNodeI32I32HashValueType>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_value_type_i32(unique_ptr_2::deref(&raw const h), /* hash = */ 0, *na, __args);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this))
            .call_pair(*HashNodeI32I32HashValueType::__get_value(unique_ptr_2::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_i32(
        this: *mut Self,
        __hash: usize,
        __args: pair<i32, i32>,
    ) -> unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeI32I32HashValueType,
            __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<HashNodeI32I32HashValueType>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_i32_hash_value_type_usize(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            __args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableBoolString {
    #[inline]
    pub unsafe fn __emplace_unique_string_hash_value_type(
        this: *mut Self,
        __args: *mut pair<*mut i8, bool>,
    ) -> pair<__hash_iterator<*mut HashNodeBoolString>, bool> {
        __try_key_extraction_emplace_unique_closure_2::<string, _, _, _, _, _, _>(
            HashTableEmplaceUniqueClosureStringHashValueTypeI8 { this_: this, _of: PhantomData },
            move |__args2: *mut pair<*mut i8, bool>| -> pair<__hash_iterator<*mut HashNodeBoolString>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeBoolString, __hash_node_destructor<allocator<HashNodeBoolString>>>, h = Self::__construct_node_4::<pair<*mut i8, bool>, *mut pair<*mut i8, bool>>(this, __args2));
                let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }
}

impl HashTableCanonicalTypeIndex {
    #[inline]
    pub unsafe fn __emplace_unique_canonical_type_index(
        this: *mut Self,
        __args: *const CanonicalTypeIndex,
    ) -> PairCanonicalTypeIndexHashIterator {
        __try_key_extraction_canonical_type_index(
            HashTableEmplaceUniqueClosureCanonicalTypeIndex { this_: this, _of: PhantomData },
            move |__args2: CanonicalTypeIndex| -> PairCanonicalTypeIndexHashIterator {
                rt::scoped!(
                    UniquePtrCanonicalTypeIndex,
                    h = Self::__construct_node_canonical_type_index(this, __args2)
                );
                let r = Self::__node_insert_unique_canonical_type_index(
                    this,
                    UniquePtrCanonicalTypeIndex::get(&raw const h),
                );
                if r.second {
                    UniquePtrCanonicalTypeIndex::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    pub unsafe fn __node_insert_unique_canonical_type_index(
        this: *mut Self,
        __nd: *mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>,
    ) -> PairCanonicalTypeIndexHashIterator {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call_3::<CanonicalTypeIndex>(*__hash_node::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::__hash(
                __nd as *const __hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>,
            ),
            __hash_node::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::__ptr(
                __nd as *mut __hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>,
            );
            inserted = true;
        }
        PairCanonicalTypeIndexHashIterator::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node_canonical_type_index(
        this: *mut Self,
        __args: CanonicalTypeIndex,
    ) -> UniquePtrCanonicalTypeIndex {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrCanonicalTypeIndex::with_ptr_move(
            allocator_traits::allocate::<__hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at::<_, _, _, allocator<__hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>>(
            UniquePtrCanonicalTypeIndex::deref(&raw const h),
            /* hash = */ 0,
            *na,
            __args,
        );
        (*UniquePtrCanonicalTypeIndex::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrCanonicalTypeIndex::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this))
            .call_3::<CanonicalTypeIndex>(*__hash_node::__get_value(UniquePtrCanonicalTypeIndex::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair {
    #[inline]
    pub unsafe fn call_i32(
        this: *const Self,
        __key: *const i32,
        __args2: *const pair<i32, i32>,
    ) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
        let hash = (*HashTableI32I32Allocator::hash_function_mut((*this).this_)).call_value(*__key);
        let mut bc = HashTableI32I32Allocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut HashNodeI32I32HashValueType>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayI32HashValueTypeAllocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*HashTableI32I32Allocator::key_eq_mut((*this).this_)).call_value(
                                *HashNodeI32I32HashValueType::__get_value(__hash_node_base::__upcast(nd)),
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
                rt::scoped!(unique_ptr_2<HashNodeI32I32HashValueType, __hash_node_destructor<allocator<HashNodeI32I32HashValueType>>>, h = HashTableI32I32Allocator::__construct_node_hash_i32((*this).this_, hash, *__args2));
                if (*HashTableI32I32Allocator::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32I32Allocator::max_load_factor_mut((*this).this_)
                {
                    HashTableI32I32Allocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32I32Allocator::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32I32Allocator::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32I32Allocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrArrayI32HashValueTypeAllocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayI32HashValueTypeAllocator::index(&raw const (*(*this).this_).__bucket_list, chash) =
                        pn;
                    if !(*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayI32HashValueTypeAllocator::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) =
                            __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>);
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeI32I32HashValueType>;
                // increment size
                let p = HashTableI32I32Allocator::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureCanonicalTypeIndex {
    #[inline]
    pub unsafe fn call_canonical_type_index(
        this: *const Self,
        __key: *const CanonicalTypeIndex,
        __args2: *const CanonicalTypeIndex,
    ) -> PairCanonicalTypeIndexHashIterator {
        let hash =
            (*HashTableCanonicalTypeIndex::hash_function_mut((*this).this_)).call_3::<CanonicalTypeIndex>(*__key);
        let mut bc = HashTableCanonicalTypeIndex::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayCanonicalTypeIndex::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*HashTableCanonicalTypeIndex::key_eq_mut((*this).this_))
                                .call(*__hash_node::__get_value(__hash_node_base::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrCanonicalTypeIndex,
                    h = HashTableCanonicalTypeIndex::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableCanonicalTypeIndex::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableCanonicalTypeIndex::max_load_factor_mut((*this).this_)
                {
                    HashTableCanonicalTypeIndex::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableCanonicalTypeIndex::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableCanonicalTypeIndex::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableCanonicalTypeIndex::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayCanonicalTypeIndex::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrCanonicalTypeIndex::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(UniquePtrCanonicalTypeIndex::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>);
                    // fix up __bucket_list_
                    *UniquePtrArrayCanonicalTypeIndex::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrCanonicalTypeIndex::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayCanonicalTypeIndex::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(UniquePtrCanonicalTypeIndex::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(UniquePtrCanonicalTypeIndex::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>);
                    }
                } else {
                    (*(UniquePtrCanonicalTypeIndex::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrCanonicalTypeIndex::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>;
                }
                nd = UniquePtrCanonicalTypeIndex::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>;
                // increment size
                let p = HashTableCanonicalTypeIndex::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairCanonicalTypeIndexHashIterator::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl __hash_table<string, HashBasicString, equal_to<string>> {
    pub unsafe fn find_mut_string_basic_string(
        this: *mut Self,
        __k: *const string,
    ) -> __hash_iterator<*mut __hash_node<string, string>> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = (*(Self::hash_function_mut(this) as *const __string_hash)).call(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayStringHashNode::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && (*Self::key_eq_mut(this))
                            .call_string(__hash_node::__get_value(__hash_node_base::__upcast(nd)), __k)
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn __erase_unique_string(this: *mut Self, __k: *const string) -> usize {
        let i = Self::find_mut_string_basic_string(this, __k);
        if eq(i, Self::end_mut(this)) {
            return 0;
        }
        Self::erase(this, __hash_const_iterator::from___hash_node(i));
        1
    }
}

impl HashTableI32String {
    pub unsafe fn __construct_node_hash_string(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair<string, i32>,
    ) -> unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>>::with_ptr_move(
                allocator_traits::allocate::<HashNodeI32String>(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        __construct_at_string_hash_value_type_usize(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            __args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}
