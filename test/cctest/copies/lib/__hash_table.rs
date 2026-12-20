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

use crate::lib::__functional::hash::__Cr___hash_impl_caa6d;
use crate::lib::__hash_table::{
    __Cr___constrain_hash_usize_usize_de357, __Cr___is_hash_power2_usize_fbbcd, __Cr_op_ne_T_T_abc4b,
    __hash_iterator___hash_node_isize_void_ptr_ptr, __hash_iterator___hash_node_u32_void_ptr_ptr, __hash_node,
    __hash_node_base___hash_node_isize_void_ptr_ptr, __hash_node_base___hash_node_u32_void_ptr_ptr,
    __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_792,
    __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_841, __hash_table_isize_hash_isize_63fe,
    __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_792,
    __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_841, __hash_table_u32_hash_u32_9f31,
};
use crate::lib::__math::rounding_functions::__math_ceil_f32_c1fa4;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_3c63_83c63, unique_ptr_07b3, unique_ptr_2781, unique_ptr_eea1};
use crate::lib::__utility::pair::pair;
use crate::test_::cctest::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_isize_Lambda_Lambda_isize, __try_key_extraction_u32_Lambda_Lambda_u32_ref,
};

impl __hash_table_isize_hash_isize_63fe {
    #[inline]
    pub unsafe fn __emplace_unique_isize(
        this: *mut Self,
        __args: *mut isize,
    ) -> pair<__hash_iterator___hash_node_isize_void_ptr_ptr, bool> {
        __try_key_extraction_isize_Lambda_Lambda_isize(
            __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_792 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_841 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }
}

impl __hash_table_u32_hash_u32_9f31 {
    #[inline]
    pub unsafe fn __emplace_unique_u32_ref_u32_ref_790(
        this: *mut Self,
        __args: *const u32,
    ) -> pair<__hash_iterator___hash_node_u32_void_ptr_ptr, bool> {
        __try_key_extraction_u32_Lambda_Lambda_u32_ref(
            __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_792 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_841 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __count_unique_u32(this: *const Self, __k: *const u32) -> usize {
        __Cr_op_ne_T_T_abc4b::<u32, u32>(Self::find_u32_const(this, __k), Self::end_const(this)) as usize
    }
}

impl __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_792 {
    #[inline]
    pub unsafe fn call_isize_ref(
        this: *const Self,
        __key: *const isize,
        __args2: *mut isize,
    ) -> pair<__hash_iterator___hash_node_isize_void_ptr_ptr, bool> {
        let hash = (*(__hash_table_isize_hash_isize_63fe::hash_function((*this).this_)
            as *const __Cr___hash_impl_caa6d<isize>))
            .call_isize(*__key);
        let mut bc = __hash_table_isize_hash_isize_63fe::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base___hash_node_isize_void_ptr_ptr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_eea1::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base___hash_node_isize_void_ptr_ptr::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base___hash_node_isize_void_ptr_ptr::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base___hash_node_isize_void_ptr_ptr::__hash(nd) == hash
                            && (*__hash_table_isize_hash_isize_63fe::key_eq((*this).this_)).call_isize_ref(
                                *__hash_node::<isize, isize>::__get_value(
                                    __hash_node_base___hash_node_isize_void_ptr_ptr::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h = __hash_table_isize_hash_isize_63fe::__Cr___construct_node_hash_usize_T_1855_6b505(
                    (*this).this_,
                    hash,
                    *__args2,
                );
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_isize_hash_isize_63fe::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_isize_hash_isize_63fe::max_load_factor((*this).this_)
                {
                    __hash_table_isize_hash_isize_63fe::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_isize_hash_isize_63fe::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_isize_hash_isize_63fe::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_isize_hash_isize_63fe::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_eea1::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn =
                        __hash_node_base___hash_node_isize_void_ptr_ptr::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_07b3::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base___hash_node_isize_void_ptr_ptr::__ptr(
                        unique_ptr_07b3::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base___hash_node_isize_void_ptr_ptr,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_eea1::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_07b3::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_eea1::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base___hash_node_isize_void_ptr_ptr::__hash(
                                    (*unique_ptr_07b3::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base___hash_node_isize_void_ptr_ptr::__ptr(
                            unique_ptr_07b3::__Cr_get_const_01239(&raw const h)
                                as *mut __hash_node_base___hash_node_isize_void_ptr_ptr,
                        );
                    }
                } else {
                    (*unique_ptr_07b3::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_07b3::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base___hash_node_isize_void_ptr_ptr;
                }
                nd = unique_ptr_07b3::release(&raw mut h) as *mut __hash_node_base___hash_node_isize_void_ptr_ptr;
                // increment size
                let p_2 = __hash_table_isize_hash_isize_63fe::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair::<__hash_iterator___hash_node_isize_void_ptr_ptr, bool>::__Cr_new_T_T_155_a811d(
            __hash_iterator___hash_node_isize_void_ptr_ptr::new_T(nd),
            inserted,
        )
    }
}

impl __hash_table_NodeType_c645___emplace_unique_NodeType_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call_u32_ref_u32_ref_const(
        this: *const Self,
        __key: *const u32,
        __args2: *const u32,
    ) -> pair<__hash_iterator___hash_node_u32_void_ptr_ptr, bool> {
        let hash = (*(__hash_table_u32_hash_u32_9f31::hash_function((*this).this_)
            as *const __Cr___hash_impl_caa6d<u32>))
            .call_u32(*__key);
        let mut bc = __hash_table_u32_hash_u32_9f31::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base___hash_node_u32_void_ptr_ptr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *__Cr_unique_ptr_3c63_83c63::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base___hash_node_u32_void_ptr_ptr::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base___hash_node_u32_void_ptr_ptr::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base___hash_node_u32_void_ptr_ptr::__hash(nd) == hash
                            && (*__hash_table_u32_hash_u32_9f31::key_eq((*this).this_)).__Cr_call_T_T_const_93df7(
                                *__hash_node::<u32, u32>::__get_value(
                                    __hash_node_base___hash_node_u32_void_ptr_ptr::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h = __hash_table_u32_hash_u32_9f31::__Cr___construct_node_hash_usize_T_1855_6b505(
                    (*this).this_,
                    hash,
                    *__args2,
                );
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_u32_hash_u32_9f31::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_u32_hash_u32_9f31::max_load_factor((*this).this_)
                {
                    __hash_table_u32_hash_u32_9f31::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_u32_hash_u32_9f31::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_u32_hash_u32_9f31::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_u32_hash_u32_9f31::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *__Cr_unique_ptr_3c63_83c63::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base___hash_node_u32_void_ptr_ptr::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_2781::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base___hash_node_u32_void_ptr_ptr::__ptr(
                        unique_ptr_2781::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base___hash_node_u32_void_ptr_ptr,
                    );
                    // fix up __bucket_list_
                    *__Cr_unique_ptr_3c63_83c63::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_2781::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *__Cr_unique_ptr_3c63_83c63::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base___hash_node_u32_void_ptr_ptr::__hash(
                                    (*unique_ptr_2781::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base___hash_node_u32_void_ptr_ptr::__ptr(
                            unique_ptr_2781::__Cr_get_const_01239(&raw const h)
                                as *mut __hash_node_base___hash_node_u32_void_ptr_ptr,
                        );
                    }
                } else {
                    (*unique_ptr_2781::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_2781::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base___hash_node_u32_void_ptr_ptr;
                }
                nd = unique_ptr_2781::release(&raw mut h) as *mut __hash_node_base___hash_node_u32_void_ptr_ptr;
                // increment size
                let p_2 = __hash_table_u32_hash_u32_9f31::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair::<__hash_iterator___hash_node_u32_void_ptr_ptr, bool>::__Cr_new_T_T_155_a811d(
            __hash_iterator___hash_node_u32_void_ptr_ptr::new_T(nd),
            inserted,
        )
    }
}
