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

use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__hash_table::{
    __Cr___bucket_list_deallocator_1fa3d, __Cr___constrain_hash_usize_usize_de357, __Cr___is_hash_power2_usize_fbbcd,
    __hash_const_iterator___hash_node_string_void_ptr_ptr, __hash_iterator,
    __hash_iterator___hash_node_string_void_ptr_ptr, __hash_node, __hash_node_06fd, __hash_node_b3e6, __hash_node_base,
    __hash_node_base___hash_node_string_void_ptr_ptr, __hash_node_destructor, __hash_node_e3c2, __hash_table_495f,
    __hash_table_495f___emplace_unique_03e4_Lambda_792, __hash_table_495f___emplace_unique_03e4_Lambda_841,
    __hash_table_495f___emplace_unique_d094_Lambda_792, __hash_table_495f___emplace_unique_d094_Lambda_841,
    __hash_table_9931, __hash_table_9931___emplace_unique_string_ref_TestSuite_ptr_ref_Lambda_792,
    __hash_table_9931___emplace_unique_string_ref_TestSuite_ptr_ref_Lambda_841, __hash_table_bcf4,
    __hash_table_bcf4___emplace_unique_69ec_Lambda_792, __hash_table_bcf4___emplace_unique_69ec_Lambda_841,
    __hash_table_string_e946, __hash_table_string_e946___emplace_unique_string_Lambda_792,
    __hash_table_string_e946___emplace_unique_string_Lambda_841,
};
use crate::lib::__math::rounding_functions::__math_ceil_f32_c1fa4;
use crate::lib::__memory::allocator::{allocator, allocator___hash_node_string_void_ptr};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::construct_at::__Cr___destroy_at_T_58_5bb27;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_4823_c4823, unique_ptr_3daf, unique_ptr_657a, unique_ptr_9164, unique_ptr_b8b8, unique_ptr_c59f,
    unique_ptr_cfe2, unique_ptr_f517,
};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::{pair, pair_31c7, pair_43f2, pair_8b05};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::{__string_hash_i8_allocator_i8, hash_string, string};
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::common::copies::lib::__memory::construct_at::{
    __construct_at_7f3a, __construct_at_8d50, __construct_at_b51a,
};
use crate::test_::common::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_WasmOpcode_9c9b, __try_key_extraction_string_Lambda_78e4,
    __try_key_extraction_string_Lambda_Lambda_string, __try_key_extraction_usize_Lambda_7697,
    __try_key_extraction_usize_Lambda_cec8,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSuite;

impl __hash_node_b3e6 {
    #[inline]
    pub unsafe fn ctor_1d65(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: *const string,
        __args_4: *const *mut TestSuite,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::new_T(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator<Self>>::__Cr_construct_T_T_string_ref_T_361_4d685::<*mut TestSuite>(
            __na,
            Self::__get_value(this),
            __args,
            __args_4,
        );
    }
}

impl __hash_node_06fd {
    #[inline]
    pub unsafe fn ctor_8259(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const u32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::new_T(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator<Self>>::construct_8ab4(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node<string, string> {
    #[inline]
    pub unsafe fn ctor_d884(
        this: *mut Self,
        __hash: usize,
        __na: allocator___hash_node_string_void_ptr,
        __args: *mut string,
    ) {
        *(this as *mut __hash_node_base___hash_node_string_void_ptr_ptr) =
            __hash_node_base___hash_node_string_void_ptr_ptr::new_T(std::ptr::null_mut::<
                __hash_node_base___hash_node_string_void_ptr_ptr,
            >());
        (*this).__hash_ = __hash;
        allocator_traits::<allocator___hash_node_string_void_ptr>::__Cr_construct_T_string_ptr_string_ref_361_1effb(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl __hash_table_9931 {
    #[inline]
    pub unsafe fn __emplace_unique_string_ref_TestSuite_ptr_ref(
        this: *mut Self,
        __args: *const string,
        __args_2: *const *mut TestSuite,
    ) -> pair_8b05 {
        __try_key_extraction_string_Lambda_78e4(
            __hash_table_9931___emplace_unique_string_ref_TestSuite_ptr_ref_Lambda_792 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __hash_table_9931___emplace_unique_string_ref_TestSuite_ptr_ref_Lambda_841 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_hash_string_ref_TestSuite_ptr_ref(
        this: *mut Self,
        __hash: usize,
        __args: *const string,
        __args_3: *const *mut TestSuite,
    ) -> __Cr_unique_ptr_4823_c4823 {
        let na = Self::__node_alloc(this);
        let mut h = __Cr_unique_ptr_4823_c4823::new_T_T_176(
            allocator_traits::<allocator<__hash_node_b3e6>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __hash_node_destructor::<allocator<__hash_node_b3e6>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_8d50(
            __Cr_unique_ptr_4823_c4823::op_deref(&raw const h),
            /* hash = */ __hash,
            *na,
            __args,
            __args_3,
        );
        (*__Cr_unique_ptr_4823_c4823::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_495f {
    #[inline]
    pub unsafe fn __emplace_unique_03e4(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const usize>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair_31c7 {
        __try_key_extraction_usize_Lambda_cec8(
            __hash_table_495f___emplace_unique_03e4_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_495f___emplace_unique_03e4_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_d094(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*mut usize>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair_31c7 {
        __try_key_extraction_usize_Lambda_7697(
            __hash_table_495f___emplace_unique_d094_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_495f___emplace_unique_d094_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_bcf4 {
    #[inline]
    pub unsafe fn __emplace_unique_69ec(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_39ed7<*const u32>,
        __args_3: *mut __Cr_tuple_ae173,
    ) -> pair_43f2 {
        __try_key_extraction_WasmOpcode_9c9b(
            __hash_table_bcf4___emplace_unique_69ec_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_bcf4___emplace_unique_69ec_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_hash_801b(
        this: *mut Self,
        __hash: usize,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_39ed7<*const u32>,
        __args_4: __Cr_tuple_ae173,
    ) -> unique_ptr_9164 {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_9164::new_T_T_176(
            allocator_traits::<allocator<__hash_node_06fd>>::__Cr_allocate_T_usize_1ae15(na, 1),
            __hash_node_destructor::<allocator<__hash_node_06fd>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_7f3a(
            unique_ptr_9164::op_deref(&raw const h),
            /* hash = */ __hash,
            *na,
            __args,
            __args_3,
            __args_4,
        );
        (*unique_ptr_9164::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __emplace_unique_string(
        this: *mut Self,
        __args: *mut string,
    ) -> pair<__hash_iterator___hash_node_string_void_ptr_ptr, bool> {
        __try_key_extraction_string_Lambda_Lambda_string(
            __hash_table_string_e946___emplace_unique_string_Lambda_792 { this_: this, _of: std::marker::PhantomData },
            __hash_table_string_e946___emplace_unique_string_Lambda_841 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __Cr___deallocate_node___hash_node_string_void_ptr_ptr_37e29(
        this: *mut Self,
        __nd: *mut __hash_node<string, string>,
    ) {
        let alloc_ = Self::__node_alloc(this);
        allocator_traits::<allocator___hash_node_string_void_ptr>::destroy_string_ptr(
            *alloc_,
            __hash_node::<string, string>::__get_value(__nd),
        );
        __Cr___destroy_at_T_58_5bb27::<string, string>(__nd);
        allocator_traits::<allocator___hash_node_string_void_ptr>::__Cr_deallocate_T_T_usize_3a201(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __Cr___deallocate_node_list___hash_node_base___hash_node_string_void_ptr_pt_a610c(
        this: *mut Self,
        mut __np: *mut __hash_node_base___hash_node_string_void_ptr_ptr,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__Cr___deallocate_node___hash_node_string_void_ptr_ptr_37e29(
                this,
                __hash_node_base___hash_node_string_void_ptr_ptr::__upcast(__np),
            );
            __np = next;
        }
    }

    pub unsafe fn __Cr_dtor_03512(this: *mut Self) {
        Self::__Cr___deallocate_node_list___hash_node_base___hash_node_string_void_ptr_pt_a610c(
            this,
            (*this).__first_node_.__next_,
        );
        unique_ptr_f517::__Cr_dtor_22ddf(&raw mut (*this).__bucket_list_);
    }

    pub unsafe fn __move_assign___hash_table_string_e946_ref(
        this: *mut Self,
        __u: *mut Self,
        p2: integral_constant<bool>,
    ) {
        Self::__Cr_clear_43f99(this);
        unique_ptr_f517::__Cr_reset_T_558_de5f9(
            &raw mut (*this).__bucket_list_,
            unique_ptr_f517::release(&raw mut (*__u).__bucket_list_),
        );
        *__Cr___bucket_list_deallocator_1fa3d::<allocator<*mut __hash_node_base___hash_node_string_void_ptr_ptr>>::size(unique_ptr_f517::get_deleter(&raw mut (*this).__bucket_list_)) = *__Cr___bucket_list_deallocator_1fa3d::<allocator<*mut __hash_node_base___hash_node_string_void_ptr_ptr>>::size(unique_ptr_f517::get_deleter(&raw mut (*__u).__bucket_list_));
        *__Cr___bucket_list_deallocator_1fa3d::<allocator<*mut __hash_node_base___hash_node_string_void_ptr_ptr>>::size(unique_ptr_f517::get_deleter(&raw mut (*__u).__bucket_list_)) = 0;
        Self::__move_assign_alloc(this, __u);
        *Self::size(this) = *Self::size(__u);
        hash_string::op_assign(Self::hash_function(this), *Self::hash_function(__u));
        *Self::max_load_factor(this) = *Self::max_load_factor(__u);
        __Cr_equal_to_7c429::<string>::__Cr_op_assign_T_7a8e3(Self::key_eq(this), *Self::key_eq(__u));
        (*this).__first_node_.__next_ = (*__u).__first_node_.__next_;
        if *Self::size(this) > 0 {
            *unique_ptr_f517::__Cr_op_index_usize_const_8e651(
                &raw const (*this).__bucket_list_,
                __Cr___constrain_hash_usize_usize_de357(
                    __hash_node_base___hash_node_string_void_ptr_ptr::__hash((*this).__first_node_.__next_),
                    Self::bucket_count(this),
                ),
            ) = __hash_node_base___hash_node_string_void_ptr_ptr::__ptr(&raw mut (*this).__first_node_);
            (*__u).__first_node_.__next_ = std::ptr::null_mut::<__hash_node_base___hash_node_string_void_ptr_ptr>();
            *Self::size(__u) = 0;
        }
    }

    #[inline]
    pub unsafe fn op_assign___hash_table_string_e946_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::__move_assign___hash_table_string_e946_ref(this, __u, rt::zeroed!(integral_constant<bool>));
        this
    }

    pub unsafe fn __Cr_clear_43f99(this: *mut Self) {
        if *Self::size(this) > 0 {
            Self::__Cr___deallocate_node_list___hash_node_base___hash_node_string_void_ptr_pt_a610c(
                this,
                (*this).__first_node_.__next_,
            );
            (*this).__first_node_.__next_ = std::ptr::null_mut::<__hash_node_base___hash_node_string_void_ptr_ptr>();
            let bc = Self::bucket_count(this);
            for __i in 0..bc {
                *unique_ptr_f517::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, __i) =
                    std::ptr::null_mut::<__hash_node_base___hash_node_string_void_ptr_ptr>();
            }
            *Self::size(this) = 0;
        }
    }

    pub unsafe fn __Cr_find_string_string_ref_const_1813_216f4(
        this: *const Self,
        __k: *const string,
    ) -> __hash_const_iterator___hash_node_string_void_ptr_ptr {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash = (*(Self::hash_function_const(this) as *const __string_hash_i8_allocator_i8)).call(__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_f517::__Cr_op_index_usize_const_8e651(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (hash == __hash_node_base___hash_node_string_void_ptr_ptr::__hash(nd)
                        || __Cr___constrain_hash_usize_usize_de357(
                            __hash_node_base___hash_node_string_void_ptr_ptr::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base___hash_node_string_void_ptr_ptr::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_string_ref(
                            __hash_node::<string, string>::__get_value(
                                __hash_node_base___hash_node_string_void_ptr_ptr::__upcast(nd),
                            ),
                            __k,
                        )
                    {
                        return __hash_const_iterator___hash_node_string_void_ptr_ptr::__Cr_new_T_4a321(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end_const(this)
    }

    pub unsafe fn __construct_node_hash_string(this: *mut Self, __hash: usize, __args: *mut string) -> unique_ptr_3daf {
        let na = Self::__node_alloc(this);
        let mut h = unique_ptr_3daf::new_T_T_176(
            allocator_traits::<allocator___hash_node_string_void_ptr>::__Cr_allocate_T_usize_1ae15(na, 1),
            __hash_node_destructor::<allocator___hash_node_string_void_ptr>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_b51a(unique_ptr_3daf::op_deref(&raw const h), /* hash = */ __hash, *na, __args);
        (*unique_ptr_3daf::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table_9931___emplace_unique_string_ref_TestSuite_ptr_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call_string_ref_string_ref_TestSuite_ptr_ref_const(
        this: *const Self,
        __key: *const string,
        __args2: *const string,
        __args2_3: *const *mut TestSuite,
    ) -> pair_8b05 {
        let hash = (*__hash_table_9931::hash_function((*this).this_)).call_string_ref(__key);
        let mut bc = __hash_table_9931::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_b3e6>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_cfe2::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_b3e6>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_b3e6>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_b3e6>::__hash(nd) == hash
                            && (*__hash_table_9931::key_eq((*this).this_)).call_string_ref(
                                __hash_node_b3e6::__get_value(__hash_node_base::<*mut __hash_node_b3e6>::__upcast(nd)),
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
                let mut h = __hash_table_9931::__construct_node_hash_string_ref_TestSuite_ptr_ref(
                    (*this).this_,
                    hash,
                    __args2,
                    __args2_3,
                );
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_9931::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_9931::max_load_factor((*this).this_)
                {
                    __hash_table_9931::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_9931::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_9931::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_9931::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_cfe2::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_b3e6>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*__Cr_unique_ptr_4823_c4823::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_b3e6>::__ptr(
                        __Cr_unique_ptr_4823_c4823::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_b3e6>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_cfe2::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*__Cr_unique_ptr_4823_c4823::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_cfe2::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_b3e6>::__hash(
                                    (*__Cr_unique_ptr_4823_c4823::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_b3e6>::__ptr(
                            __Cr_unique_ptr_4823_c4823::__Cr_get_const_01239(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node_b3e6>,
                        );
                    }
                } else {
                    (*__Cr_unique_ptr_4823_c4823::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __Cr_unique_ptr_4823_c4823::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_b3e6>;
                }
                nd = __Cr_unique_ptr_4823_c4823::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_b3e6>;
                // increment size
                let p_1 = __hash_table_9931::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_8b05::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_b3e6>::new_T(nd), inserted)
    }
}

impl __hash_table_495f___emplace_unique_03e4_Lambda_792 {
    #[inline]
    pub unsafe fn __Cr_call_usize_ref_piecewise_construct_t_ref_tuple_usize_cc90c(
        this: *const Self,
        __key: *const usize,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const usize>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair_31c7 {
        let hash = (*__hash_table_495f::hash_function((*this).this_)).__Cr_call_usize_ref_const_0a9e7(*__key);
        let mut bc = __hash_table_495f::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_e3c2>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_b8b8::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_e3c2>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_e3c2>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_e3c2>::__hash(nd) == hash
                            && (*__hash_table_495f::key_eq((*this).this_)).__Cr_call_T_usize_ref_const_a3099(
                                *__hash_node_e3c2::__get_value(__hash_node_base::<*mut __hash_node_e3c2>::__upcast(nd)),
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
                    __hash_table_495f::__Cr___construct_node_hash_usize_piecewise_construct_t_ref_T_tuple_ref_185_dceb7(
                        (*this).this_,
                        hash,
                        *__args2,
                        *__args2_3,
                        *__args2_4,
                    );
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_495f::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_495f::max_load_factor((*this).this_)
                {
                    __hash_table_495f::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_495f::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_495f::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_495f::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_b8b8::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_e3c2>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_c59f::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_e3c2>::__ptr(
                        unique_ptr_c59f::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_e3c2>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_b8b8::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_c59f::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_b8b8::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_e3c2>::__hash(
                                    (*unique_ptr_c59f::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_e3c2>::__ptr(unique_ptr_c59f::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_e3c2>);
                    }
                } else {
                    (*unique_ptr_c59f::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_c59f::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_e3c2>;
                }
                nd = unique_ptr_c59f::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_e3c2>;
                // increment size
                let p_2 = __hash_table_495f::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_31c7::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_e3c2>::new_T(nd), inserted)
    }
}

impl __hash_table_495f___emplace_unique_d094_Lambda_792 {
    #[inline]
    pub unsafe fn __Cr_call_usize_ref_piecewise_construct_t_ref_tuple_usize_a5597(
        this: *const Self,
        __key: *const usize,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*mut usize>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair_31c7 {
        let hash = (*__hash_table_495f::hash_function((*this).this_)).__Cr_call_usize_ref_const_0a9e7(*__key);
        let mut bc = __hash_table_495f::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_e3c2>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_b8b8::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_e3c2>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_e3c2>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_e3c2>::__hash(nd) == hash
                            && (*__hash_table_495f::key_eq((*this).this_)).__Cr_call_T_usize_ref_const_a3099(
                                *__hash_node_e3c2::__get_value(__hash_node_base::<*mut __hash_node_e3c2>::__upcast(nd)),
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
                    __hash_table_495f::__Cr___construct_node_hash_usize_piecewise_construct_t_ref_T_tuple_ref_185_6409f(
                        (*this).this_,
                        hash,
                        *__args2,
                        *__args2_3,
                        *__args2_4,
                    );
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_495f::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_495f::max_load_factor((*this).this_)
                {
                    __hash_table_495f::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_495f::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_495f::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_495f::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_b8b8::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_e3c2>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_c59f::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_e3c2>::__ptr(
                        unique_ptr_c59f::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_e3c2>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_b8b8::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_c59f::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_b8b8::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_e3c2>::__hash(
                                    (*unique_ptr_c59f::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_e3c2>::__ptr(unique_ptr_c59f::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_e3c2>);
                    }
                } else {
                    (*unique_ptr_c59f::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_c59f::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_e3c2>;
                }
                nd = unique_ptr_c59f::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_e3c2>;
                // increment size
                let p_2 = __hash_table_495f::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_31c7::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_e3c2>::new_T(nd), inserted)
    }
}

impl __hash_table_bcf4___emplace_unique_69ec_Lambda_792 {
    #[inline]
    pub unsafe fn call_WasmOpcode_ref(
        this: *const Self,
        __key: *const WasmOpcode,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_39ed7<*const u32>,
        __args2_4: *mut __Cr_tuple_ae173,
    ) -> pair_43f2 {
        let hash = (*__hash_table_bcf4::hash_function((*this).this_)).call_WasmOpcode_ref(*__key);
        let mut bc = __hash_table_bcf4::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut __hash_node_06fd>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_657a::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node_06fd>::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_06fd>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node_06fd>::__hash(nd) == hash
                            && (*__hash_table_bcf4::key_eq((*this).this_)).__Cr_call_T_T_const_3a7cf(
                                *__hash_node_06fd::__get_value(__hash_node_base::<*mut __hash_node_06fd>::__upcast(nd)),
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
                let mut h = __hash_table_bcf4::__construct_node_hash_801b(
                    (*this).this_,
                    hash,
                    *__args2,
                    *__args2_3,
                    *__args2_4,
                );
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_bcf4::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_bcf4::max_load_factor((*this).this_)
                {
                    __hash_table_bcf4::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_bcf4::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_bcf4::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_bcf4::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_657a::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node_06fd>::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_9164::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base::<*mut __hash_node_06fd>::__ptr(
                        unique_ptr_9164::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node_06fd>,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_657a::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_9164::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_657a::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base::<*mut __hash_node_06fd>::__hash(
                                    (*unique_ptr_9164::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node_06fd>::__ptr(unique_ptr_9164::__Cr_get_const_01239(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut __hash_node_06fd>);
                    }
                } else {
                    (*unique_ptr_9164::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_9164::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node_06fd>;
                }
                nd = unique_ptr_9164::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node_06fd>;
                // increment size
                let p_2 = __hash_table_bcf4::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_43f2::__Cr_new_T_T_155_a811d(__hash_iterator::<*mut __hash_node_06fd>::new_T(nd), inserted)
    }
}

impl __hash_table_string_e946___emplace_unique_string_Lambda_792 {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_const_572c0(
        this: *const Self,
        __key: *const string,
        __args2: *mut string,
    ) -> pair<__hash_iterator___hash_node_string_void_ptr_ptr, bool> {
        let hash = (*(__hash_table_string_e946::hash_function((*this).this_) as *const __string_hash_i8_allocator_i8))
            .call(__key);
        let mut bc = __hash_table_string_e946::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base___hash_node_string_void_ptr_ptr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_f517::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base___hash_node_string_void_ptr_ptr::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base___hash_node_string_void_ptr_ptr::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base___hash_node_string_void_ptr_ptr::__hash(nd) == hash
                            && (*__hash_table_string_e946::key_eq((*this).this_)).call_string_ref(
                                __hash_node::<string, string>::__get_value(
                                    __hash_node_base___hash_node_string_void_ptr_ptr::__upcast(nd),
                                ),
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
                let mut h = __hash_table_string_e946::__construct_node_hash_string((*this).this_, hash, __args2);
                let _h = rt::guard(&raw mut h);
                if (*__hash_table_string_e946::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_string_e946::max_load_factor((*this).this_)
                {
                    __hash_table_string_e946::__Cr___rehash_unique_usize_d1383(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_string_e946::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_string_e946::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_string_e946::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_f517::__Cr_op_index_usize_const_8e651(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base___hash_node_string_void_ptr_ptr::__ptr(
                        &raw mut (*(*this).this_).__first_node_,
                    );
                    (*unique_ptr_3daf::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base___hash_node_string_void_ptr_ptr::__ptr(
                        unique_ptr_3daf::__Cr_get_const_01239(&raw const h)
                            as *mut __hash_node_base___hash_node_string_void_ptr_ptr,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_f517::__Cr_op_index_usize_const_8e651(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_3daf::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_f517::__Cr_op_index_usize_const_8e651(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base___hash_node_string_void_ptr_ptr::__hash(
                                    (*unique_ptr_3daf::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base___hash_node_string_void_ptr_ptr::__ptr(
                            unique_ptr_3daf::__Cr_get_const_01239(&raw const h)
                                as *mut __hash_node_base___hash_node_string_void_ptr_ptr,
                        );
                    }
                } else {
                    (*unique_ptr_3daf::__Cr_op_arrow_const_1ffd7(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_3daf::__Cr_get_const_01239(&raw const h)
                        as *mut __hash_node_base___hash_node_string_void_ptr_ptr;
                }
                nd = unique_ptr_3daf::release(&raw mut h) as *mut __hash_node_base___hash_node_string_void_ptr_ptr;
                // increment size
                let p_1 = __hash_table_string_e946::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair::<__hash_iterator___hash_node_string_void_ptr_ptr, bool>::__Cr_new_T_T_155_a811d(
            __hash_iterator___hash_node_string_void_ptr_ptr::new_T(nd),
            inserted,
        )
    }
}
