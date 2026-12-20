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

use crate::lib::__hash_table::{
    __Cr___constrain_hash_usize_usize_de357, __Cr___is_hash_power2_usize_fbbcd, __hash_iterator, __hash_node_base,
    __hash_node_destructor, __hash_node_e5e0, __hash_table_e7d0, __hash_table_e7d0___emplace_unique_4d26_Lambda_792,
    __hash_table_e7d0___emplace_unique_4d26_Lambda_841,
};
use crate::lib::__math::rounding_functions::__math_ceil_f32_c1fa4;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::construct_at::__Cr___destroy_at_T_58_5bb27;
use crate::lib::__memory::unique_ptr::{unique_ptr_9f69, unique_ptr_b670};
use crate::lib::__utility::pair::{pair, pair_9709};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::opaque::__hash_value_type;
use crate::src::builtins::copies::lib::__memory::construct_at::__construct_at_d9a0;
use crate::src::builtins::copies::lib::__utility::try_key_extraction::__try_key_extraction_string_Lambda_1a69;
use crate::src::builtins::profile_data_reader::ProfileDataFromFileInternal;

impl __hash_node_e5e0 {
    #[inline]
    pub unsafe fn ctor_1cd1(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const string>,
        __args_5: __Cr_tuple_ae173,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::new_T(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator<Self>>::construct_1cc8(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_destructor<allocator<__hash_node_e5e0>> {
    #[inline]
    pub unsafe fn call___hash_node_e5e0_ptr(this: *mut Self, __p: *mut __hash_node_e5e0) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__hash_node_e5e0>>::destroy_2546(
                *(*this).__na_,
                __hash_node_e5e0::__get_value(__p),
            );
            __Cr___destroy_at_T_58_5bb27::<
                __hash_value_type<string, ProfileDataFromFileInternal>,
                pair<string, ProfileDataFromFileInternal>,
            >(__p);
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__hash_node_e5e0>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __hash_table_e7d0 {
    #[inline]
    pub unsafe fn __emplace_unique_4d26(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const string>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair_9709 {
        __try_key_extraction_string_Lambda_1a69(
            __hash_table_e7d0___emplace_unique_4d26_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_e7d0___emplace_unique_4d26_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_hash_4513(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_39ed7<*const string>,
        __args_4: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_9f69 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_9f69::new_T_T_176(
            allocator_traits::<allocator<__hash_node_e5e0>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __hash_node_destructor::<allocator<__hash_node_e5e0>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_d9a0(
            unique_ptr_9f69::op_deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_3,
            *__args_4,
        );
        (*unique_ptr_9f69::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_e7d0___emplace_unique_4d26_Lambda_792 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_9f590(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const string>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair_9709 {
        let hash = (*__hash_table_e7d0::hash_function((*this).this_)).call_string_ref(__key);
        let mut bc = __hash_table_e7d0::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_e5e0>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_b670::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_e5e0>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_e5e0>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_e5e0>::__hash(nd) == hash
                            && (*__hash_table_e7d0::key_eq((*this).this_)).call_string_ref(
                                __hash_node_e5e0::__get_value(__hash_node_base::<*mut __hash_node_e5e0>::__upcast(nd)),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_e7d0::__construct_node_hash_4513((*this).this_, hash, __args2, __args2_3, __args2_4);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_e7d0::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_e7d0::max_load_factor((*this).this_)
                {
                    __hash_table_e7d0::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_e7d0::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_e7d0::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_e7d0::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_b670::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_e5e0>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_9f69::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_e5e0>::__ptr(
                        unique_ptr_9f69::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_e5e0>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_b670::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_9f69::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_b670::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_e5e0>::__hash(
                                    (*unique_ptr_9f69::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_e5e0>::__ptr(unique_ptr_9f69::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_e5e0>);
                    }
                } else {
                    (*unique_ptr_9f69::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_9f69::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_e5e0>;
                }
                nd = unique_ptr_9f69::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_e5e0>;
                // increment size
                let p_1 = __hash_table_e7d0::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_9709::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_e5e0>::new_T(nd), inserted)
    }
}
