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

use crate::lib::functional::__hash_impl;
use crate::lib::hash_table::{
    HashTableEmplaceUniqueClosureIsize, HashTableEmplaceUniqueClosureNodeType, HashTableIsizeIsize, HashTableU32,
    __constrain_hash_2, __hash_iterator, __hash_node, __hash_node_base, __hash_node_destructor, __is_hash_power2_2,
};
use crate::lib::math::ceil_2;
use crate::lib::memory::{
    UniquePtrArrayIsizeHashNode, UniquePtrArrayU32HashNode, UniquePtrIsizeHashNode, UniquePtrU32HashNode,
    __construct_at_i32_hash_node, allocator, allocator_traits,
};
use crate::lib::utility::{PairIsizeHashNodeHashIterator, PairU32HashNodeHashIterator};
use crate::test_::cctest::copies::lib::utility::__try_key_extraction_emplace_unique_closure;

impl HashTableU32 {
    #[inline]
    pub unsafe fn __emplace_unique_u32_u32(this: *mut Self, __args: *const u32) -> PairU32HashNodeHashIterator {
        __try_key_extraction_emplace_unique_closure(
            HashTableEmplaceUniqueClosureNodeType { this_: this, _of: std::marker::PhantomData },
            move |__args2: u32| -> PairU32HashNodeHashIterator {
                rt::scoped!(UniquePtrU32HashNode, h = Self::__construct_node::<u32, *const u32>(this, __args2));
                let r = Self::__node_insert_unique(this, UniquePtrU32HashNode::get(&raw const h));
                if r.second {
                    UniquePtrU32HashNode::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }
}

impl HashTableEmplaceUniqueClosureIsize {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const isize, __args2: *mut isize) -> PairIsizeHashNodeHashIterator {
        let hash = (*(HashTableIsizeIsize::hash_function_mut((*this).this_) as *const __hash_impl<isize>)).call(*__key);
        let mut bc = HashTableIsizeIsize::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<isize, isize>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayIsizeHashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<isize, isize>>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut __hash_node<isize, isize>>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<isize, isize>>::__hash(nd) == hash
                            && (*HashTableIsizeIsize::key_eq_mut((*this).this_)).call(
                                *__hash_node::<isize, isize>::__get_value(__hash_node_base::<
                                    *mut __hash_node<isize, isize>,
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
                    UniquePtrIsizeHashNode,
                    h = HashTableIsizeIsize::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableIsizeIsize::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableIsizeIsize::max_load_factor_mut((*this).this_)
                {
                    HashTableIsizeIsize::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableIsizeIsize::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableIsizeIsize::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableIsizeIsize::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayIsizeHashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<isize, isize>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrIsizeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<isize, isize>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut __hash_node<isize, isize>>::__ptr(
                        UniquePtrIsizeHashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<isize, isize>>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayIsizeHashNode::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrIsizeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<isize, isize>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayIsizeHashNode::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<isize, isize>>::__hash(
                                    (*(UniquePtrIsizeHashNode::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<isize, isize>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<isize, isize>>::__ptr(UniquePtrIsizeHashNode::get(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node<isize, isize>>);
                    }
                } else {
                    (*(UniquePtrIsizeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<isize, isize>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrIsizeHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<isize, isize>>;
                }
                nd = UniquePtrIsizeHashNode::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<isize, isize>>;
                // increment size
                let p = HashTableIsizeIsize::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairIsizeHashNodeHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<isize, isize>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureNodeType {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const u32, __args2: *const u32) -> PairU32HashNodeHashIterator {
        let hash = (*(HashTableU32::hash_function_mut((*this).this_) as *const __hash_impl<u32>)).call(*__key);
        let mut bc = HashTableU32::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node<u32, u32>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayU32HashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<u32, u32>>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut __hash_node<u32, u32>>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<u32, u32>>::__hash(nd) == hash
                            && (*HashTableU32::key_eq_mut((*this).this_)).call(
                                *__hash_node::<u32, u32>::__get_value(
                                    __hash_node_base::<*mut __hash_node<u32, u32>>::__upcast(nd),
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
                rt::scoped!(
                    UniquePtrU32HashNode,
                    h = HashTableU32::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableU32::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableU32::max_load_factor_mut((*this).this_)
                {
                    HashTableU32::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableU32::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableU32::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableU32::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayU32HashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<u32, u32>>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrU32HashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<u32, u32>>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut __hash_node<u32, u32>>::__ptr(UniquePtrU32HashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<u32, u32>>);
                    // fix up __bucket_list_
                    *UniquePtrArrayU32HashNode::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrU32HashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<u32, u32>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayU32HashNode::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<u32, u32>>::__hash(
                                    (*(UniquePtrU32HashNode::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<u32, u32>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<u32, u32>>::__ptr(UniquePtrU32HashNode::get(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node<u32, u32>>);
                    }
                } else {
                    (*(UniquePtrU32HashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<u32, u32>>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        UniquePtrU32HashNode::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<u32, u32>>;
                }
                nd = UniquePtrU32HashNode::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node<u32, u32>>;
                // increment size
                let p = HashTableU32::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairU32HashNodeHashIterator::with_u1(__hash_iterator::<*mut __hash_node<u32, u32>>::with_node(nd), inserted)
    }
}

impl HashTableIsizeIsize {
    /// Prepare the container for an insertion of the value __value with the hash
    /// __hash. This does a lookup into the container to see if __value is already
    /// present, and performs a rehash if necessary. Returns a pointer to the
    /// existing element if it exists, otherwise nullptr.
    ///
    /// Note that this function does forward exceptions if key_eq() throws, and never
    /// mutates __value or actually inserts into the map.
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut isize,
    ) -> *mut __hash_node_base<*mut __hash_node<isize, isize>> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayIsizeHashNode::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut __hash_node<isize, isize>>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut __hash_node<isize, isize>>::__hash(ndptr), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut __hash_node<isize, isize>>::__hash(ndptr) == __hash
                        && (*Self::key_eq_mut(this)).call(
                            *__hash_node::<isize, isize>::__get_value(
                                __hash_node_base::<*mut __hash_node<isize, isize>>::__upcast(ndptr),
                            ),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut __hash_node<isize, isize>>>()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut __hash_node<isize, isize>,
    ) -> PairIsizeHashNodeHashIterator {
        (*__nd).__hash =
            (*(Self::hash_function_mut(this) as *const __hash_impl<isize>))
                .call(*__hash_node::<isize, isize>::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut __hash_node<isize, isize>>::__hash(
                __nd as *const __hash_node_base<*mut __hash_node<isize, isize>>,
            ),
            __hash_node::<isize, isize>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut __hash_node<isize, isize>>::__ptr(
                __nd as *mut __hash_node_base<*mut __hash_node<isize, isize>>,
            );
            inserted = true;
        }
        PairIsizeHashNodeHashIterator::with_u1(
            __hash_iterator::<*mut __hash_node<isize, isize>>::with_node(existing_node),
            inserted,
        )
    }

    pub unsafe fn __construct_node(this: *mut Self, __args: isize) -> UniquePtrIsizeHashNode {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrIsizeHashNode::with_p_move(
            allocator_traits::<allocator<__hash_node<isize, isize>>>::allocate::<__hash_node<isize, isize>>(na, 1),
            __hash_node_destructor::<allocator<__hash_node<isize, isize>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<
            isize,
            isize,
            allocator<__hash_node<isize, isize>>,
            allocator<__hash_node<isize, isize>>,
        >(UniquePtrIsizeHashNode::deref(&raw const h), /* hash = */ 0, *na, __args);
        (*UniquePtrIsizeHashNode::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrIsizeHashNode::arrow(&raw const h)).__hash = (*(Self::hash_function_mut(this)
            as *const __hash_impl<isize>))
            .call(*__hash_node::<isize, isize>::__get_value(UniquePtrIsizeHashNode::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}
