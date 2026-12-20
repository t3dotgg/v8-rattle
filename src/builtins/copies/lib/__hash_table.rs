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

use crate::imports::{__libcpp_verbose_abort_87ddb, __next_prime};
use crate::lib::__hash_table::{
    __Cr___constrain_hash_usize_usize_de357, __Cr___is_hash_power2_usize_fbbcd, __Cr___next_hash_pow2_usize_6a6e2,
    __hash_iterator_3a45, __hash_node_9506, __hash_node_base_9383, __hash_node_destructor_73da, __hash_table_c4d3,
};
use crate::lib::__math::rounding_functions::__math_ceil_f32_c1fa4;
use crate::lib::__memory::allocator::allocator_13de;
use crate::lib::__memory::allocator_traits::allocator_traits_70da;
use crate::lib::__memory::unique_ptr::{unique_ptr_4f2c, unique_ptr_ab0b};
use crate::lib::__utility::pair::pair_e9ac;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, tuple};
use crate::src::builtins::copies::lib::__memory::allocator::{allocator_1f3e, allocator_9bfc};
use crate::src::builtins::copies::lib::__memory::allocator_traits::{allocator_traits_c1e5, allocator_traits_c74d};
use crate::src::builtins::copies::lib::__memory::construct_at::{
    __construct_at_4756, __construct_at_d9a0, __destroy_at_774b,
};
use crate::src::builtins::copies::lib::__memory::pointer_traits::{pointer_traits_1cac, pointer_traits_d629};
use crate::src::builtins::copies::lib::__memory::unique_ptr::{unique_ptr_9f69, unique_ptr_b670};
use crate::src::builtins::copies::lib::__utility::pair::{pair_9709, pair_const_string_757d};
use crate::src::builtins::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_string_Lambda_1a69, __try_key_extraction_usize_Lambda_6c2d,
};
use crate::src::builtins::copies::lib::unordered_map::{
    __unordered_map_equal_string_29d0, __unordered_map_hasher_string_9ce4,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_df3f {
    pub __next_: *mut __hash_node_base_df3f,
}

impl __hash_node_base_df3f {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_d629::pointer_to(this) }

    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_e5e0 {
        pointer_traits_d629::pointer_to(this) as *mut __hash_node_e5e0
    }

    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_e5e0)).__hash_ }

    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }

    #[inline]
    pub unsafe fn new___hash_node_base_df3f_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_e5e0 {
    pub base: __hash_node_base_df3f,
    pub __hash_: usize,
    pub __value_: pair_const_string_757d,
}

impl __hash_node_e5e0 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_757d { &raw mut (*this).__value_ }

    #[inline]
    pub unsafe fn ctor_1cd1(
        this: *mut Self,
        __hash: usize,
        __na: allocator_9bfc,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_df3f) =
            __hash_node_base_df3f::new___hash_node_base_df3f_ptr(std::ptr::null_mut::<__hash_node_base_df3f>());
        (*this).__hash_ = __hash;
        allocator_traits_c1e5::construct_1cc8(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_9506 {
    #[inline]
    pub unsafe fn ctor_2d9b(this: *mut Self, __hash: usize, __na: allocator_13de, __args: usize, __args_4: usize) {
        *(this as *mut __hash_node_base_9383) = __hash_node_base_9383::__Cr_new___hash_node_base_9383_ptr_b0b66(
            std::ptr::null_mut::<__hash_node_base_9383>(),
        );
        (*this).__hash_ = __hash;
        allocator_traits_70da::construct_f3b7(__na, Self::__Cr___get_value_e0dc9(this), __args, __args_4);
    }
}

impl __hash_node_e5e0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_97db {
    pub __node_: *mut __hash_node_base_df3f,
}

impl __hash_iterator_97db {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_string_757d {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_e5e0::__get_value(__hash_node_base_df3f::__upcast(self.__node_))
    }

    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_string_757d {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_1cac::pointer_to(__hash_node_e5e0::__get_value(__hash_node_base_df3f::__upcast(self.__node_)))
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:258: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

#[inline]
pub unsafe fn op_eq(__x: __hash_iterator_97db, __y: __hash_iterator_97db) -> bool { __x.__node_ == __y.__node_ }

impl __hash_iterator_97db {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_df3f) -> Self { Self { __node_: __node } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_eeb8 {
    pub __node_: *mut __hash_node_base_df3f,
}

impl __hash_const_iterator_eeb8 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_const_string_757d {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:315: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container const_iterator\n".as_ptr()));
        __hash_node_e5e0::__get_value(__hash_node_base_df3f::__upcast(self.__node_))
    }
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_eeb8_ref(
    __x: __hash_const_iterator_eeb8,
    __y: __hash_const_iterator_eeb8,
) -> bool {
    __x.__node_ == __y.__node_
}

impl __hash_const_iterator_eeb8 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_df3f) -> Self { Self { __node_: __node } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_073a {
    pub __size_: usize,
}

impl __bucket_list_deallocator_073a {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }

    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }

    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }

    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_1f3e { this as *mut allocator_1f3e }

    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_df3f) {
        allocator_traits_c74d::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_1090 {
    pub __na_: *mut allocator_9bfc,
    pub __value_constructed: bool,
}

impl __hash_node_destructor_1090 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_9bfc, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_e5e0) {
        if (*this).__value_constructed {
            allocator_traits_c1e5::destroy_2546(*(*this).__na_, __hash_node_e5e0::__get_value(__p));
            __destroy_at_774b(__p);
        }
        if !__p.is_null() {
            allocator_traits_c1e5::deallocate((*this).__na_, __p, 1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_e7d0 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_b670,
    pub __first_node_: __hash_node_base_df3f,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl __hash_table_e7d0 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }

    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }

    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_string_9ce4 {
        this as *mut __unordered_map_hasher_string_9ce4
    }

    #[inline]
    pub unsafe fn hash_function_const(this: *const Self) -> *const __unordered_map_hasher_string_9ce4 {
        this as *const __unordered_map_hasher_string_9ce4
    }

    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }

    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_string_29d0 {
        this as *mut __unordered_map_equal_string_29d0
    }

    #[inline]
    pub unsafe fn key_eq_const(this: *const Self) -> *const __unordered_map_equal_string_29d0 {
        this as *const __unordered_map_equal_string_29d0
    }

    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_9bfc { this as *mut allocator_9bfc }

    #[inline]
    pub unsafe fn __emplace_unique_4d26(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> pair_9709 {
        __try_key_extraction_string_Lambda_1a69(
            __hash_table_e7d0___emplace_unique_4d26_Lambda_792 { this_: this },
            __hash_table_e7d0___emplace_unique_4d26_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __emplace_unique_usize_ref_usize_ref(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut usize,
    ) -> pair_e9ac {
        __try_key_extraction_usize_Lambda_6c2d(
            __hash_table_c4d3___emplace_unique_usize_ref_usize_ref_Lambda_792 { this_: this },
            __hash_table_c4d3___emplace_unique_usize_ref_usize_ref_Lambda_841 { this_: this },
            __args,
            __args_2,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_c4d3___emplace_unique_usize_ref_usize_ref_Lambda_792 {
    pub this_: *mut __hash_table_c4d3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_e7d0___emplace_unique_4d26_Lambda_792 {
    pub this_: *mut __hash_table_e7d0,
}

impl __hash_table_e7d0___emplace_unique_4d26_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple,
    ) -> pair_9709 {
        let hash: usize = (*__hash_table_e7d0::hash_function((*this).this_)).call(__key);
        let mut bc = __hash_table_e7d0::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_df3f>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_b670::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_df3f::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_df3f::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_df3f::__hash(nd) == hash
                            && (*__hash_table_e7d0::key_eq((*this).this_))
                                .call(__hash_node_e5e0::__get_value(__hash_node_base_df3f::__upcast(nd)), __key)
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
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_e7d0::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_e7d0::max_load_factor((*this).this_)
                {
                    __hash_table_e7d0::__rehash_unique(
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
                let mut pn = *unique_ptr_b670::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_df3f::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_9f69::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_df3f::__ptr(unique_ptr_9f69::get(&raw const h) as *mut __hash_node_base_df3f);
                    // fix up __bucket_list_
                    *unique_ptr_b670::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_9f69::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_b670::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_df3f::__hash((*unique_ptr_9f69::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_df3f::__ptr(
                            unique_ptr_9f69::get(&raw const h) as *mut __hash_node_base_df3f
                        );
                    }
                } else {
                    (*unique_ptr_9f69::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_9f69::get(&raw const h) as *mut __hash_node_base_df3f;
                }
                nd = unique_ptr_9f69::release(&raw mut h) as *mut __hash_node_base_df3f;
                // increment size
                let p_1 = __hash_table_e7d0::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_9709::new_990b(__hash_iterator_97db::new(nd), inserted)
    }
}

impl __hash_table_c4d3___emplace_unique_usize_ref_usize_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const usize,
        __args2: *mut usize,
        __args2_3: *mut usize,
    ) -> pair_e9ac {
        let hash: usize =
            (*__hash_table_c4d3::__Cr_hash_function_bb4b6((*this).this_)).__Cr_call_usize_ref_const_cc655(*__key);
        let mut bc = __hash_table_c4d3::__Cr_bucket_count_const_7c676((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_9383>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_4f2c::__Cr_op_index_usize_const_9336c(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_9383::__Cr___hash_const_1f6ee(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_9383::__Cr___hash_const_1f6ee(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base_9383::__Cr___hash_const_1f6ee(nd) == hash
                            && (*__hash_table_c4d3::__Cr_key_eq_57b95((*this).this_))
                                .__Cr_call_pair_const_usize_usize_ref_usize_ref_const_91d0d(
                                    *__hash_node_9506::__Cr___get_value_e0dc9(
                                        __hash_node_base_9383::__Cr___upcast_56562(nd),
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
                let mut h = __hash_table_c4d3::__construct_node_hash_usize_ref_usize_ref(
                    (*this).this_,
                    hash,
                    __args2,
                    __args2_3,
                );
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_c4d3::__Cr_size_b3a1d((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_c4d3::__Cr_max_load_factor_9f9f1((*this).this_)
                {
                    __hash_table_c4d3::__Cr___rehash_unique_usize_61c84(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_c4d3::__Cr_size_b3a1d((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_c4d3::__Cr_max_load_factor_9f9f1((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_c4d3::__Cr_bucket_count_const_7c676((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_4f2c::__Cr_op_index_usize_const_9336c(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base_9383::__Cr___ptr_f4abb(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_ab0b::__Cr_op_arrow_const_bf1b2(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base_9383::__Cr___ptr_f4abb(unique_ptr_ab0b::__Cr_get_const_cb69d(
                        &raw const h,
                    )
                        as *mut __hash_node_base_9383);
                    // fix up __bucket_list_
                    *unique_ptr_4f2c::__Cr_op_index_usize_const_9336c(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_ab0b::__Cr_op_arrow_const_bf1b2(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_4f2c::__Cr_op_index_usize_const_9336c(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_9383::__Cr___hash_const_1f6ee(
                                    (*unique_ptr_ab0b::__Cr_op_arrow_const_bf1b2(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base_9383::__Cr___ptr_f4abb(
                            unique_ptr_ab0b::__Cr_get_const_cb69d(&raw const h) as *mut __hash_node_base_9383,
                        );
                    }
                } else {
                    (*unique_ptr_ab0b::__Cr_op_arrow_const_bf1b2(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_ab0b::__Cr_get_const_cb69d(&raw const h) as *mut __hash_node_base_9383;
                }
                nd = unique_ptr_ab0b::__Cr_release_5a675(&raw mut h) as *mut __hash_node_base_9383;
                // increment size
                let p_2 = __hash_table_c4d3::__Cr_size_b3a1d((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_e9ac::new_bb0c(__hash_iterator_3a45::__Cr_new___hash_node_base_9383_ptr_254d1(nd), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_c4d3___emplace_unique_usize_ref_usize_ref_Lambda_841 {
    pub this_: *mut __hash_table_c4d3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_e7d0___emplace_unique_4d26_Lambda_841 {
    pub this_: *mut __hash_table_e7d0,
}

impl __hash_table_e7d0 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }

    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_073a::size_const(unique_ptr_b670::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_b670::new_4bb8(),
            __first_node_: __hash_node_base_df3f::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_string_9ce4::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_string_29d0::new();
        this
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_iterator_97db {
        __hash_iterator_97db::new((*this).__first_node_.__next_)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_97db {
        __hash_iterator_97db::new(std::ptr::null_mut::<__hash_node_base_df3f>())
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_const_iterator_eeb8 {
        __hash_const_iterator_eeb8::new(std::ptr::null_mut::<__hash_node_base_df3f>())
    }

    pub unsafe fn __rehash_1(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash_1(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::size(this) as f32 / *Self::max_load_factor(this),
                )))
            });
            if __n < bc {
                Self::__do_rehash_1(this, __n);
            }
        }
    }

    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_1f3e =
            __bucket_list_deallocator_073a::__alloc(unique_ptr_b670::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_b670::reset_6a5e(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_c74d::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_df3f>()
            },
        );
        *__bucket_list_deallocator_073a::size(unique_ptr_b670::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_b670::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_df3f>();
        }
        let mut pp = __hash_node_base_df3f::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_df3f::__hash(cp), __bucket_count);
        *unique_ptr_b670::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_df3f::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_b670::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_b670::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_b670::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_b670::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }

    pub unsafe fn find_string(this: *const Self, __k: *const string) -> __hash_const_iterator_eeb8 {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash: usize = (*Self::hash_function_const(this)).call(__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_b670::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (hash == __hash_node_base_df3f::__hash(nd)
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_df3f::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_df3f::__hash(nd) == hash
                        && (*Self::key_eq_const(this))
                            .call(__hash_node_e5e0::__get_value(__hash_node_base_df3f::__upcast(nd)), __k)
                    {
                        return __hash_const_iterator_eeb8::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end_const(this)
    }

    pub unsafe fn __construct_node_hash_4513(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args_4: *mut tuple,
    ) -> unique_ptr_9f69 {
        let na: *mut allocator_9bfc = Self::__node_alloc(this);
        let mut h = unique_ptr_9f69::new_ffae(
            allocator_traits_c1e5::allocate(na, 1),
            __hash_node_destructor_1090::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_d9a0(unique_ptr_9f69::op_deref_c6bd(&raw const h), __hash, *na, *__args, *__args_3, *__args_4);
        (*unique_ptr_9f69::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_c4d3 {
    pub unsafe fn __construct_node_hash_usize_ref_usize_ref(
        this: *mut Self,
        __hash: usize,
        __args: *mut usize,
        __args_3: *mut usize,
    ) -> unique_ptr_ab0b {
        let na: *mut allocator_13de = Self::__Cr___node_alloc_5b41c(this);
        let mut h = unique_ptr_ab0b::new_78ce(
            allocator_traits_70da::__Cr_allocate_allocator_13de_ref_usize_9cfec(na, 1),
            __hash_node_destructor_73da::__Cr_new_allocator_13de_ref_bool_a4681(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_4756(unique_ptr_ab0b::op_deref_2c22(&raw const h), __hash, *na, *__args, *__args_3);
        (*unique_ptr_ab0b::__Cr_get_deleter_7e84a(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}
