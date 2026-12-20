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
    HashIteratorIsizeHashNodePtr, HashIteratorU32HashNodePtr, HashNodeBaseIsizeHashNodePtr, HashNodeBaseU32HashNodePtr,
    HashTableEmplaceUniqueClosureIsize, HashTableEmplaceUniqueClosureNodeType, HashTableEmplaceUniqueClosureNodeType_2,
    HashTableIsizeIsize, HashTableU32, __constrain_hash_2, __hash_node, __is_hash_power2_2,
};
use crate::lib::math::ceil_2;
use crate::lib::memory::{
    UniquePtrIsizeHashNode, UniquePtrIsizeHashNodePtrHashNodeBasePtrArray, UniquePtrU32HashNode,
    UniquePtrU32HashNodePtrHashNodeBasePtrArray,
};
use crate::lib::utility::pair;
use crate::test_::cctest::copies::lib::utility::__try_key_extraction;

impl HashTableU32 {
    #[inline]
    pub unsafe fn __emplace_unique_u32_u32(
        this: *mut Self,
        __args: *const u32,
    ) -> pair<HashIteratorU32HashNodePtr, bool> {
        __try_key_extraction(
            HashTableEmplaceUniqueClosureNodeType { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureNodeType_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }
}

impl HashTableEmplaceUniqueClosureIsize {
    #[inline]
    pub unsafe fn call_isize(
        this: *const Self,
        __key: *const isize,
        __args2: *mut isize,
    ) -> pair<HashIteratorIsizeHashNodePtr, bool> {
        let hash = (*(HashTableIsizeIsize::hash_function((*this).this_) as *const __hash_impl<isize>)).call(*__key);
        let mut bc = HashTableIsizeIsize::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseIsizeHashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrIsizeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseIsizeHashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseIsizeHashNodePtr::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseIsizeHashNodePtr::__hash(nd) == hash
                            && (*HashTableIsizeIsize::key_eq((*this).this_)).call_isize(
                                *__hash_node::<isize, isize>::__get_value(HashNodeBaseIsizeHashNodePtr::__upcast(nd)),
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
                if (*HashTableIsizeIsize::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableIsizeIsize::max_load_factor((*this).this_)
                {
                    HashTableIsizeIsize::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableIsizeIsize::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableIsizeIsize::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableIsizeIsize::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrIsizeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseIsizeHashNodePtr::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrIsizeHashNode::arrow(&raw const h) as *mut HashNodeBaseIsizeHashNodePtr)).__next =
                        (*pn).__next;
                    (*pn).__next = HashNodeBaseIsizeHashNodePtr::__ptr(
                        UniquePtrIsizeHashNode::get(&raw const h) as *mut HashNodeBaseIsizeHashNodePtr
                    );
                    // fix up __bucket_list_
                    *UniquePtrIsizeHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrIsizeHashNode::arrow(&raw const h) as *mut HashNodeBaseIsizeHashNodePtr))
                        .__next
                        .is_null()
                    {
                        *UniquePtrIsizeHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseIsizeHashNodePtr::__hash(
                                    (*(UniquePtrIsizeHashNode::arrow(&raw const h)
                                        as *mut HashNodeBaseIsizeHashNodePtr))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseIsizeHashNodePtr::__ptr(
                            UniquePtrIsizeHashNode::get(&raw const h) as *mut HashNodeBaseIsizeHashNodePtr
                        );
                    }
                } else {
                    (*(UniquePtrIsizeHashNode::arrow(&raw const h) as *mut HashNodeBaseIsizeHashNodePtr)).__next =
                        (*pn).__next;
                    (*pn).__next = UniquePtrIsizeHashNode::get(&raw const h) as *mut HashNodeBaseIsizeHashNodePtr;
                }
                nd = UniquePtrIsizeHashNode::release(&raw mut h) as *mut HashNodeBaseIsizeHashNodePtr;
                // increment size
                let p = HashTableIsizeIsize::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorIsizeHashNodePtr::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureNodeType {
    #[inline]
    pub unsafe fn call_u32(
        this: *const Self,
        __key: *const u32,
        __args2: *const u32,
    ) -> pair<HashIteratorU32HashNodePtr, bool> {
        let hash = (*(HashTableU32::hash_function((*this).this_) as *const __hash_impl<u32>)).call(*__key);
        let mut bc = HashTableU32::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseU32HashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrU32HashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseU32HashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseU32HashNodePtr::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseU32HashNodePtr::__hash(nd) == hash
                            && (*HashTableU32::key_eq((*this).this_)).call_5(
                                *__hash_node::<u32, u32>::__get_value(HashNodeBaseU32HashNodePtr::__upcast(nd)),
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
                if (*HashTableU32::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableU32::max_load_factor((*this).this_)
                {
                    HashTableU32::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableU32::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableU32::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableU32::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrU32HashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseU32HashNodePtr::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrU32HashNode::arrow(&raw const h) as *mut HashNodeBaseU32HashNodePtr)).__next =
                        (*pn).__next;
                    (*pn).__next = HashNodeBaseU32HashNodePtr::__ptr(
                        UniquePtrU32HashNode::get(&raw const h) as *mut HashNodeBaseU32HashNodePtr
                    );
                    // fix up __bucket_list_
                    *UniquePtrU32HashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrU32HashNode::arrow(&raw const h) as *mut HashNodeBaseU32HashNodePtr))
                        .__next
                        .is_null()
                    {
                        *UniquePtrU32HashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseU32HashNodePtr::__hash(
                                    (*(UniquePtrU32HashNode::arrow(&raw const h) as *mut HashNodeBaseU32HashNodePtr))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseU32HashNodePtr::__ptr(
                            UniquePtrU32HashNode::get(&raw const h) as *mut HashNodeBaseU32HashNodePtr
                        );
                    }
                } else {
                    (*(UniquePtrU32HashNode::arrow(&raw const h) as *mut HashNodeBaseU32HashNodePtr)).__next =
                        (*pn).__next;
                    (*pn).__next = UniquePtrU32HashNode::get(&raw const h) as *mut HashNodeBaseU32HashNodePtr;
                }
                nd = UniquePtrU32HashNode::release(&raw mut h) as *mut HashNodeBaseU32HashNodePtr;
                // increment size
                let p = HashTableU32::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorU32HashNodePtr::with_node(nd), inserted)
    }
}
