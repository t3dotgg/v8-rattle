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

use crate::experimental::redline::copies::lib::__memory::construct_at::{__construct_at_1293, __construct_at_de88};
use crate::experimental::redline::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_string_Lambda_6ce0, __try_key_extraction_string_view_1c83,
    __try_key_extraction_u32_Lambda_2a64, __try_key_extraction_u32_Lambda_6c5d,
};
use crate::experimental::redline::core_::builder::BindingInfo;
use crate::experimental::redline::fast::ast::Identifier;
use crate::experimental::redline::mutators::explore::Action;
use crate::lib::__hash_table::{
    __Cr___constrain_hash_usize_usize_de357, __Cr___is_hash_power2_usize_fbbcd, __Cr_op_ne_T_T_abc4b, __hash_iterator,
    __hash_iterator_a5f8, __hash_node, __hash_node_2135, __hash_node_425e, __hash_node_6bfd, __hash_node_base,
    __hash_node_base_95dd, __hash_node_destructor, __hash_table_458e,
    __hash_table_458e___emplace_unique_58a3_Lambda_792, __hash_table_458e___emplace_unique_58a3_Lambda_841,
    __hash_table_4fd5, __hash_table_4fd5___emplace_unique_689c_Lambda_792,
    __hash_table_4fd5___emplace_unique_689c_Lambda_841, __hash_table_6d31,
    __hash_table_6d31___emplace_unique_b220_Lambda_792, __hash_table_6d31___emplace_unique_b220_Lambda_841,
    __hash_table_87be, __hash_table_87be___emplace_unique_4ef4_Lambda_792,
    __hash_table_87be___emplace_unique_4ef4_Lambda_841, __hash_table_fb29,
};
use crate::lib::__math::rounding_functions::__math_ceil_f32_c1fa4;
use crate::lib::__memory::allocator::{allocator, allocator_5b20};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::construct_at::__Cr___destroy_at_T_58_5bb27;
use crate::lib::__memory::unique_ptr::{
    unique_ptr_5867, unique_ptr_9338, unique_ptr_968b, unique_ptr_9abb, unique_ptr_a91a, unique_ptr_bb82,
    unique_ptr_cecc, unique_ptr_d00c,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{pair, pair_670a, pair_6d7b, pair_const_string_view_BindingInfo, pair_e91c};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173, __Cr_tuple_string_view_ref_c4d50};
use crate::opaque::{__hash_value_type, __hash_value_type_string_view_BindingInfo};

impl __hash_node_2135 {
    #[inline]
    pub unsafe fn ctor_22b3(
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
        allocator_traits::<allocator<Self>>::construct_ef43(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node<__hash_value_type_string_view_BindingInfo, pair_const_string_view_BindingInfo> {
    #[inline]
    pub unsafe fn ctor_d122(
        this: *mut Self,
        __hash: usize,
        __na: allocator_5b20,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_view_ref_c4d50,
        __args_5: __Cr_tuple_39ed7<*mut BindingInfo>,
    ) {
        *(this as *mut __hash_node_base_95dd) =
            __hash_node_base_95dd::new_T(std::ptr::null_mut::<__hash_node_base_95dd>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator_5b20>::construct_9733(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_destructor<allocator<__hash_node_2135>> {
    #[inline]
    pub unsafe fn call___hash_node_2135_ptr(this: *mut Self, __p: *mut __hash_node_2135) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__hash_node_2135>>::destroy_pair_const_string_Action_0(
                *(*this).__na_,
                __hash_node_2135::__get_value(__p),
            );
            __Cr___destroy_at_T_58_5bb27::<__hash_value_type<string, Action>, pair<string, Action>>(__p);
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__hash_node_2135>>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor<allocator_5b20> {
    #[inline]
    pub unsafe fn call___hash_node_bf56_ptr(
        this: *mut Self,
        __p: *mut __hash_node<__hash_value_type_string_view_BindingInfo, pair_const_string_view_BindingInfo>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator_5b20>::destroy_82ee(*(*this).__na_, __hash_node::<__hash_value_type_string_view_BindingInfo, pair_const_string_view_BindingInfo>::__get_value(__p));
            __Cr___destroy_at_T_58_5bb27::<__hash_value_type_string_view_BindingInfo, pair_const_string_view_BindingInfo>(
                __p,
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator_5b20>::__Cr_deallocate_T_T_usize_3a201((*this).__na_, __p, 1);
        }
    }
}

impl __hash_table_458e {
    #[inline]
    pub unsafe fn __emplace_unique_58a3(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const string>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair_e91c {
        __try_key_extraction_string_Lambda_6ce0(
            __hash_table_458e___emplace_unique_58a3_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_458e___emplace_unique_58a3_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __deallocate_node___hash_node_2135_ptr(this: *mut Self, __nd: *mut __hash_node_2135) {
        let alloc_ = Self::__node_alloc(this);
        allocator_traits::<allocator<__hash_node_2135>>::destroy_pair_const_string_Action_0(
            *alloc_,
            __hash_node_2135::__get_value(__nd),
        );
        __Cr___destroy_at_T_58_5bb27::<__hash_value_type<string, Action>, pair<string, Action>>(__nd);
        allocator_traits::<allocator<__hash_node_2135>>::__Cr_deallocate_T_T_usize_3a201(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list___hash_node_base_7f0f_ptr(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut __hash_node_2135>,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node___hash_node_2135_ptr(
                this,
                __hash_node_base::<*mut __hash_node_2135>::__upcast(__np),
            );
            __np = next;
        }
    }

    pub unsafe fn __Cr_dtor_1a31c(this: *mut Self) {
        Self::__deallocate_node_list___hash_node_base_7f0f_ptr(this, (*this).__first_node_.__next_);
        unique_ptr_d00c::__Cr_dtor_22ddf(&raw mut (*this).__bucket_list_);
    }

    pub unsafe fn __construct_node_hash_cd46(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_39ed7<*const string>,
        __args_4: *mut __Cr_tuple_ae173,
    ) -> unique_ptr_5867 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_5867::new_T_T_176(
            allocator_traits::<allocator<__hash_node_2135>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __hash_node_destructor::<allocator<__hash_node_2135>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_de88(
            unique_ptr_5867::op_deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_3,
            *__args_4,
        );
        (*unique_ptr_5867::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_87be {
    #[inline]
    pub unsafe fn __emplace_unique_4ef4(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_view_ref_c4d50,
        __args_3: *mut __Cr_tuple_39ed7<*mut BindingInfo>,
    ) -> pair<__hash_iterator_a5f8, bool> {
        __try_key_extraction_string_view_1c83(
            __hash_table_87be___emplace_unique_4ef4_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_87be___emplace_unique_4ef4_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __deallocate_node___hash_node_bf56_ptr(
        this: *mut Self,
        __nd: *mut __hash_node<__hash_value_type_string_view_BindingInfo, pair_const_string_view_BindingInfo>,
    ) {
        let alloc_ = Self::__node_alloc(this);
        allocator_traits::<allocator_5b20>::destroy_82ee(
            *alloc_,
            __hash_node::<__hash_value_type_string_view_BindingInfo, pair_const_string_view_BindingInfo>::__get_value(
                __nd,
            ),
        );
        __Cr___destroy_at_T_58_5bb27::<__hash_value_type_string_view_BindingInfo, pair_const_string_view_BindingInfo>(
            __nd,
        );
        allocator_traits::<allocator_5b20>::__Cr_deallocate_T_T_usize_3a201(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list___hash_node_base_95dd_ptr(
        this: *mut Self,
        mut __np: *mut __hash_node_base_95dd,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node___hash_node_bf56_ptr(this, __hash_node_base_95dd::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn __Cr_dtor_427a8(this: *mut Self) {
        Self::__deallocate_node_list___hash_node_base_95dd_ptr(this, (*this).__first_node_.__next_);
        unique_ptr_bb82::__Cr_dtor_22ddf(&raw mut (*this).__bucket_list_);
    }

    pub unsafe fn find_string_view(
        this: *mut Self,
        __k: *const basic_string_view<i8, char_traits_i8>,
    ) -> __hash_iterator_a5f8 {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_string_view_ref(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_bb82::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_95dd::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_95dd::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_95dd::__hash(nd) == hash && (*Self::key_eq(this)).call_pair_const_string_view_BindingInfo_ref(__hash_node::<__hash_value_type_string_view_BindingInfo, pair_const_string_view_BindingInfo>::__get_value(__hash_node_base_95dd::__upcast(nd)), *__k) {
                        return __hash_iterator_a5f8::new_T(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __construct_node_hash_660b(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_string_view_ref_c4d50,
        __args_4: *mut __Cr_tuple_39ed7<*mut BindingInfo>,
    ) -> unique_ptr_9338 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_9338::new_T_T_176(
            allocator_traits::<allocator_5b20>::__Cr_allocate_T_usize_1ae15(na, 1),
            __hash_node_destructor::<allocator_5b20>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_1293(
            unique_ptr_9338::op_deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_3,
            *__args_4,
        );
        (*unique_ptr_9338::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_4fd5 {
    #[inline]
    pub unsafe fn __emplace_unique_689c(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const u32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair_670a {
        __try_key_extraction_u32_Lambda_6c5d(
            __hash_table_4fd5___emplace_unique_689c_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_4fd5___emplace_unique_689c_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_6d31 {
    #[inline]
    pub unsafe fn __emplace_unique_b220(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const u32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair_6d7b {
        __try_key_extraction_u32_Lambda_2a64(
            __hash_table_6d31___emplace_unique_b220_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_6d31___emplace_unique_b220_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_458e___emplace_unique_58a3_Lambda_792 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_70371(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const string>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair_e91c {
        let hash = (*__hash_table_458e::hash_function((*this).this_)).call_string_ref(__key);
        let mut bc = __hash_table_458e::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_2135>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_d00c::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_2135>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_2135>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_2135>::__hash(nd) == hash
                            && (*__hash_table_458e::key_eq((*this).this_)).call_string_ref(
                                __hash_node_2135::__get_value(__hash_node_base::<*mut __hash_node_2135>::__upcast(nd)),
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
                    __hash_table_458e::__construct_node_hash_cd46((*this).this_, hash, __args2, __args2_3, __args2_4);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_458e::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_458e::max_load_factor((*this).this_)
                {
                    __hash_table_458e::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_458e::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_458e::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_458e::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_d00c::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_2135>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_5867::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_2135>::__ptr(
                        unique_ptr_5867::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_2135>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_d00c::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_5867::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_d00c::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_2135>::__hash(
                                    (*unique_ptr_5867::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_2135>::__ptr(unique_ptr_5867::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_2135>);
                    }
                } else {
                    (*unique_ptr_5867::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_5867::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_2135>;
                }
                nd = unique_ptr_5867::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_2135>;
                // increment size
                let p_1 = __hash_table_458e::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_e91c::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_2135>::new_T(nd), inserted)
    }
}

impl __hash_table_87be___emplace_unique_4ef4_Lambda_792 {
    #[inline]
    pub unsafe fn call_string_view_ref(
        this: *const Self,
        __key: *const basic_string_view<i8, char_traits_i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_view_ref_c4d50,
        __args2_4: *mut __Cr_tuple_39ed7<*mut BindingInfo>,
    ) -> pair<__hash_iterator_a5f8, bool> {
        let hash = (*__hash_table_87be::hash_function((*this).this_)).call_string_view_ref(*__key);
        let mut bc = __hash_table_87be::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_95dd>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_bb82::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_95dd::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_95dd::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_95dd::__hash(nd) == hash
                            && (*__hash_table_87be::key_eq((*this).this_)).call_pair_const_string_view_BindingInfo_ref(
                                __hash_node::<
                                    __hash_value_type_string_view_BindingInfo,
                                    pair_const_string_view_BindingInfo,
                                >::__get_value(__hash_node_base_95dd::__upcast(nd)),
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
                let mut h =
                    __hash_table_87be::__construct_node_hash_660b((*this).this_, hash, __args2, __args2_3, __args2_4);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_87be::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_87be::max_load_factor((*this).this_)
                {
                    __hash_table_87be::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_87be::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_87be::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_87be::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_bb82::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base_95dd::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_9338::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base_95dd::__ptr(
                        unique_ptr_9338::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_95dd
                    );
                    // fix up __bucket_list_
                    *unique_ptr_bb82::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_9338::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_bb82::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_95dd::__hash(
                                    (*unique_ptr_9338::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_95dd::__ptr(
                            unique_ptr_9338::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_95dd
                        );
                    }
                } else {
                    (*unique_ptr_9338::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_9338::__Cr_get_const_01239(&raw const h) as *mut __hash_node_base_95dd;
                }
                nd = unique_ptr_9338::release(&raw mut h) as *mut __hash_node_base_95dd;
                // increment size
                let p_2 = __hash_table_87be::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair::<__hash_iterator_a5f8, bool>::__Cr_new_T_T_155_a811d(__hash_iterator_a5f8::new_T(nd), inserted)
    }
}

impl __hash_table_4fd5___emplace_unique_689c_Lambda_792 {
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_piecewise_construct_t_ref_tuple_u32_ref_462c2(
        this: *const Self,
        __key: *const u32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const u32>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair_670a {
        let hash = (*__hash_table_4fd5::hash_function((*this).this_)).__Cr_call_u32_ref_const_0e87f(*__key);
        let mut bc = __hash_table_4fd5::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_425e>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_9abb::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_425e>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_425e>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_425e>::__hash(nd) == hash
                            && (*__hash_table_4fd5::key_eq((*this).this_)).__Cr_call_T_T_const_3a7cf(
                                *__hash_node_425e::__get_value(__hash_node_base::<*mut __hash_node_425e>::__upcast(nd)),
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
                let mut h =
                    __hash_table_4fd5::__Cr___construct_node_hash_usize_piecewise_construct_t_ref_T_tuple_ref_185_0136d(
                        (*this).this_,
                        hash,
                        *__args2,
                        *__args2_3,
                        *__args2_4,
                    );
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_4fd5::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_4fd5::max_load_factor((*this).this_)
                {
                    __hash_table_4fd5::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_4fd5::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_4fd5::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_4fd5::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_9abb::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_425e>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_a91a::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_425e>::__ptr(
                        unique_ptr_a91a::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_425e>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_9abb::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_a91a::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_9abb::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_425e>::__hash(
                                    (*unique_ptr_a91a::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_425e>::__ptr(unique_ptr_a91a::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_425e>);
                    }
                } else {
                    (*unique_ptr_a91a::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_a91a::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_425e>;
                }
                nd = unique_ptr_a91a::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_425e>;
                // increment size
                let p_2 = __hash_table_4fd5::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_670a::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_425e>::new_T(nd), inserted)
    }
}

impl __hash_table_6d31___emplace_unique_b220_Lambda_792 {
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_piecewise_construct_t_ref_tuple_u32_ref_269f7(
        this: *const Self,
        __key: *const u32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const u32>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair_6d7b {
        let hash = (*__hash_table_6d31::hash_function((*this).this_)).__Cr_call_u32_ref_const_0e87f(*__key);
        let mut bc = __hash_table_6d31::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_6bfd>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_cecc::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_6bfd>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_6bfd>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_6bfd>::__hash(nd) == hash
                            && (*__hash_table_6d31::key_eq((*this).this_)).__Cr_call_T_T_const_3a7cf(
                                *__hash_node_6bfd::__get_value(__hash_node_base::<*mut __hash_node_6bfd>::__upcast(nd)),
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
                let mut h =
                    __hash_table_6d31::__Cr___construct_node_hash_usize_piecewise_construct_t_ref_T_tuple_ref_185_dceb7(
                        (*this).this_,
                        hash,
                        *__args2,
                        *__args2_3,
                        *__args2_4,
                    );
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_6d31::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_6d31::max_load_factor((*this).this_)
                {
                    __hash_table_6d31::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_6d31::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_6d31::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_6d31::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_cecc::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_6bfd>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_968b::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_6bfd>::__ptr(
                        unique_ptr_968b::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_6bfd>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_cecc::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_968b::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_cecc::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_6bfd>::__hash(
                                    (*unique_ptr_968b::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_6bfd>::__ptr(unique_ptr_968b::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_6bfd>);
                    }
                } else {
                    (*unique_ptr_968b::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_968b::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_6bfd>;
                }
                nd = unique_ptr_968b::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_6bfd>;
                // increment size
                let p_2 = __hash_table_6d31::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_6d7b::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_6bfd>::new_T(nd), inserted)
    }
}

impl __hash_table_fb29 {
    #[inline]
    pub unsafe fn __count_unique_const_Identifier_ptr(this: *const Self, __k: *const *const Identifier) -> usize {
        __Cr_op_ne_T_T_abc4b::<*const Identifier, *const Identifier>(
            Self::__Cr_find_T_const_1813_c3747(this, __k),
            Self::end_const(this),
        ) as usize
    }
}
