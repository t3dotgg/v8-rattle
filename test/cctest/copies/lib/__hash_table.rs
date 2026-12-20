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

use crate::imports::__next_prime;
use crate::lib::__hash_table::{
    __Cr___constrain_hash_usize_usize_de357, __Cr___is_hash_power2_usize_fbbcd, __Cr___next_hash_pow2_usize_6a6e2,
};
use crate::lib::__math::rounding_functions::__math_ceil_f32_c1fa4;
use crate::src::copies::lib::__functional::hash::__hash_impl_u32;
use crate::src::copies::lib::__functional::operations::equal_to_isize;
use crate::src::copies::lib::__hash_table::{
    __hash_iterator___hash_node_u32_void_ptr_ptr, __hash_node_base___hash_node_u32_void_ptr_ptr,
    __hash_node_destructor_8782, __hash_node_u32_void_ptr, __hash_table_u32_hash_u32_9f31,
    op_ne___hash_const_iterator___hash_node_u32_void_ptr_ptr_ref,
};
use crate::src::copies::lib::__memory::allocator::allocator___hash_node_u32_void_ptr;
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_0b94;
use crate::src::copies::lib::__memory::unique_ptr::{unique_ptr_2781, unique_ptr_3c63};
use crate::src::copies::lib::__utility::pair::pair_c2a6;
use crate::test_::cctest::copies::lib::__functional::hash::{__hash_impl_isize, hash_isize};
use crate::test_::cctest::copies::lib::__memory::allocator::{allocator_843a, allocator___hash_node_isize_void_ptr};
use crate::test_::cctest::copies::lib::__memory::allocator_traits::{allocator_traits_2de4, allocator_traits_f14f};
use crate::test_::cctest::copies::lib::__memory::construct_at::{__construct_at_4954, __construct_at_b6ee};
use crate::test_::cctest::copies::lib::__memory::pointer_traits::pointer_traits_bf1f;
use crate::test_::cctest::copies::lib::__memory::unique_ptr::{unique_ptr_07b3, unique_ptr_6245, unique_ptr_eea1};
use crate::test_::cctest::copies::lib::__utility::pair::pair_13e6;
use crate::test_::cctest::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_isize_Lambda_Lambda_isize, __try_key_extraction_u32_Lambda_Lambda_u32_ref,
};
use crate::test_::cctest::copies::lib::unordered_map::{
    __unordered_map_equal_string_7a50, __unordered_map_hasher_string_d1f4,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base___hash_node_isize_void_ptr_ptr {
    pub __next_: *mut __hash_node_base___hash_node_isize_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_fbd4 {
    pub __next_: *mut __hash_node_base_fbd4,
}

impl __hash_node_base___hash_node_isize_void_ptr_ptr {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_bf1f::pointer_to(this) }

    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_isize_void_ptr {
        pointer_traits_bf1f::pointer_to(this) as *mut __hash_node_isize_void_ptr
    }

    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_isize_void_ptr)).__hash_ }

    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_fbd4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base___hash_node_isize_void_ptr_ptr {
    #[inline]
    pub unsafe fn new___hash_node_base___hash_node_isize_void_ptr_ptr_ptr(__next: *mut Self) -> Self {
        Self { __next_: __next }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_isize_void_ptr {
    pub base: __hash_node_base___hash_node_isize_void_ptr_ptr,
    pub __hash_: usize,
    pub __value_: isize,
}

impl __hash_node_isize_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut isize { &raw mut (*this).__value_ }

    #[inline]
    pub unsafe fn ctor_676c(this: *mut Self, __hash: usize, __na: allocator___hash_node_isize_void_ptr, __args: isize) {
        *(this as *mut __hash_node_base___hash_node_isize_void_ptr_ptr) =
            __hash_node_base___hash_node_isize_void_ptr_ptr::new___hash_node_base___hash_node_isize_void_ptr_ptr_ptr(
                std::ptr::null_mut::<__hash_node_base___hash_node_isize_void_ptr_ptr>(),
            );
        (*this).__hash_ = __hash;
        allocator_traits_2de4::construct_isize_isize_0(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_u32_void_ptr {
    #[inline]
    pub unsafe fn ctor_16e0(this: *mut Self, __hash: usize, __na: allocator___hash_node_u32_void_ptr, __args: u32) {
        *(this as *mut __hash_node_base___hash_node_u32_void_ptr_ptr) =
            __hash_node_base___hash_node_u32_void_ptr_ptr::new___hash_node_base___hash_node_u32_void_ptr_ptr_ptr(
                std::ptr::null_mut::<__hash_node_base___hash_node_u32_void_ptr_ptr>(),
            );
        (*this).__hash_ = __hash;
        allocator_traits_0b94::construct_u32_u32_ref_0(__na, Self::__get_value(this), __args);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator___hash_node_isize_void_ptr_ptr {
    pub __node_: *mut __hash_node_base___hash_node_isize_void_ptr_ptr,
}

impl __hash_iterator___hash_node_isize_void_ptr_ptr {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base___hash_node_isize_void_ptr_ptr) -> Self { Self { __node_: __node } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator___hash_node_isize_void_ptr_ptr {
    pub __node_: *mut __hash_node_base___hash_node_isize_void_ptr_ptr,
}

impl __hash_const_iterator___hash_node_isize_void_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator___hash_node_isize_void_ptr_ptr) -> Self { Self { __node_: __x.__node_ } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_85a1 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_1b41 {
    pub __size_: usize,
}

impl __bucket_list_deallocator_85a1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_1b41 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_85a1 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }

    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }

    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_843a { this as *mut allocator_843a }

    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base___hash_node_isize_void_ptr_ptr) {
        allocator_traits_f14f::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_2ef3 {
    pub __na_: *mut allocator___hash_node_isize_void_ptr,
    pub __value_constructed: bool,
}

impl __hash_node_destructor_2ef3 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator___hash_node_isize_void_ptr, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_isize_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_2de4::deallocate((*this).__na_, __p, 1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_isize_hash_isize_63fe {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_eea1,
    pub __first_node_: __hash_node_base___hash_node_isize_void_ptr_ptr,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_71fe {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_6245,
    pub __first_node_: __hash_node_base_fbd4,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl __hash_table_isize_hash_isize_63fe {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }

    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }

    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut hash_isize { this as *mut hash_isize }

    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }

    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut equal_to_isize { this as *mut equal_to_isize }

    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___hash_node_isize_void_ptr {
        this as *mut allocator___hash_node_isize_void_ptr
    }

    #[inline]
    pub unsafe fn __emplace_unique_isize(this: *mut Self, __args: *mut isize) -> pair_13e6 {
        __try_key_extraction_isize_Lambda_Lambda_isize(
            __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_792 { this_: this },
            __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_u32_hash_u32_9f31 {
    #[inline]
    pub unsafe fn __emplace_unique_u32_ref(this: *mut Self, __args: *const u32) -> pair_c2a6 {
        __try_key_extraction_u32_Lambda_Lambda_u32_ref(
            __hash_table_u32_hash_u32_9f31___emplace_unique_u32_ref_Lambda_792 { this_: this },
            __hash_table_u32_hash_u32_9f31___emplace_unique_u32_ref_Lambda_841 { this_: this },
            __args,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_u32_hash_u32_9f31___emplace_unique_u32_ref_Lambda_792 {
    pub this_: *mut __hash_table_u32_hash_u32_9f31,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_792 {
    pub this_: *mut __hash_table_isize_hash_isize_63fe,
}

impl __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_792 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const isize, __args2: *mut isize) -> pair_13e6 {
        let hash: usize = (*(__hash_table_isize_hash_isize_63fe::hash_function((*this).this_)
            as *const __hash_impl_isize))
            .call(*__key);
        let mut bc = __hash_table_isize_hash_isize_63fe::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base___hash_node_isize_void_ptr_ptr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_eea1::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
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
                            && (*__hash_table_isize_hash_isize_63fe::key_eq((*this).this_)).call(
                                *__hash_node_isize_void_ptr::__get_value(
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
                let mut h =
                    __hash_table_isize_hash_isize_63fe::__construct_node_hash_isize((*this).this_, hash, *__args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_isize_hash_isize_63fe::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_isize_hash_isize_63fe::max_load_factor((*this).this_)
                {
                    __hash_table_isize_hash_isize_63fe::__rehash_unique(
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
                let mut pn = *unique_ptr_eea1::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn =
                        __hash_node_base___hash_node_isize_void_ptr_ptr::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_07b3::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base___hash_node_isize_void_ptr_ptr::__ptr(unique_ptr_07b3::get(
                        &raw const h,
                    )
                        as *mut __hash_node_base___hash_node_isize_void_ptr_ptr);
                    // fix up __bucket_list_
                    *unique_ptr_eea1::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_07b3::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_eea1::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base___hash_node_isize_void_ptr_ptr::__hash(
                                    (*unique_ptr_07b3::op_arrow(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) =
                            __hash_node_base___hash_node_isize_void_ptr_ptr::__ptr(unique_ptr_07b3::get(&raw const h)
                                as *mut __hash_node_base___hash_node_isize_void_ptr_ptr);
                    }
                } else {
                    (*unique_ptr_07b3::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        unique_ptr_07b3::get(&raw const h) as *mut __hash_node_base___hash_node_isize_void_ptr_ptr;
                }
                nd = unique_ptr_07b3::release(&raw mut h) as *mut __hash_node_base___hash_node_isize_void_ptr_ptr;
                // increment size
                let p_2 = __hash_table_isize_hash_isize_63fe::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_13e6::new_f7c5(__hash_iterator___hash_node_isize_void_ptr_ptr::new(nd), inserted)
    }
}

impl __hash_table_u32_hash_u32_9f31___emplace_unique_u32_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const u32, __args2: *const u32) -> pair_c2a6 {
        let hash: usize =
            (*(__hash_table_u32_hash_u32_9f31::hash_function((*this).this_) as *const __hash_impl_u32)).call(*__key);
        let mut bc = __hash_table_u32_hash_u32_9f31::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base___hash_node_u32_void_ptr_ptr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_3c63::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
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
                            && (*__hash_table_u32_hash_u32_9f31::key_eq((*this).this_)).call(
                                *__hash_node_u32_void_ptr::__get_value(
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
                let mut h =
                    __hash_table_u32_hash_u32_9f31::__construct_node_hash_u32_ref((*this).this_, hash, *__args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_u32_hash_u32_9f31::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_u32_hash_u32_9f31::max_load_factor((*this).this_)
                {
                    __hash_table_u32_hash_u32_9f31::__rehash_unique(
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
                let mut pn = *unique_ptr_3c63::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base___hash_node_u32_void_ptr_ptr::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_2781::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base___hash_node_u32_void_ptr_ptr::__ptr(unique_ptr_2781::get(
                        &raw const h,
                    )
                        as *mut __hash_node_base___hash_node_u32_void_ptr_ptr);
                    // fix up __bucket_list_
                    *unique_ptr_3c63::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_2781::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_3c63::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base___hash_node_u32_void_ptr_ptr::__hash(
                                    (*unique_ptr_2781::op_arrow(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) =
                            __hash_node_base___hash_node_u32_void_ptr_ptr::__ptr(unique_ptr_2781::get(&raw const h)
                                as *mut __hash_node_base___hash_node_u32_void_ptr_ptr);
                    }
                } else {
                    (*unique_ptr_2781::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        unique_ptr_2781::get(&raw const h) as *mut __hash_node_base___hash_node_u32_void_ptr_ptr;
                }
                nd = unique_ptr_2781::release(&raw mut h) as *mut __hash_node_base___hash_node_u32_void_ptr_ptr;
                // increment size
                let p_2 = __hash_table_u32_hash_u32_9f31::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_c2a6::new_e079(__hash_iterator___hash_node_u32_void_ptr_ptr::new(nd), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_u32_hash_u32_9f31___emplace_unique_u32_ref_Lambda_841 {
    pub this_: *mut __hash_table_u32_hash_u32_9f31,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_isize_hash_isize_63fe___emplace_unique_isize_Lambda_841 {
    pub this_: *mut __hash_table_isize_hash_isize_63fe,
}

impl __hash_table_isize_hash_isize_63fe {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }

    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_85a1::size_const(unique_ptr_eea1::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }

    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_isize_void_ptr) {
        let alloc_: *mut allocator___hash_node_isize_void_ptr = Self::__node_alloc(this);
        allocator_traits_2de4::deallocate(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list(
        this: *mut Self,
        mut __np: *mut __hash_node_base___hash_node_isize_void_ptr_ptr,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base___hash_node_isize_void_ptr_ptr::__upcast(__np));
            __np = next;
        }
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __bucket_list_: unique_ptr_eea1::new_efa1(),
            __first_node_: __hash_node_base___hash_node_isize_void_ptr_ptr::new(),
            __size_: 0,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_71fe {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_6245::new_8bad(),
            __first_node_: __hash_node_base_fbd4::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_string_d1f4::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_string_7a50::new();
        this
    }
}

impl __hash_table_isize_hash_isize_63fe {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_eea1::dtor(&raw mut (*this).__bucket_list_);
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
        let ptr_alloc: *mut allocator_843a =
            __bucket_list_deallocator_85a1::__alloc(unique_ptr_eea1::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_eea1::reset_c6e9(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_f14f::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base___hash_node_isize_void_ptr_ptr>()
            },
        );
        *__bucket_list_deallocator_85a1::size(unique_ptr_eea1::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_eea1::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base___hash_node_isize_void_ptr_ptr>();
        }
        let mut pp = __hash_node_base___hash_node_isize_void_ptr_ptr::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(
            __hash_node_base___hash_node_isize_void_ptr_ptr::__hash(cp),
            __bucket_count,
        );
        *unique_ptr_eea1::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(
                __hash_node_base___hash_node_isize_void_ptr_ptr::__hash(cp),
                __bucket_count,
            );
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_eea1::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_eea1::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_eea1::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_eea1::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }

    pub unsafe fn __construct_node_hash_isize(this: *mut Self, __hash: usize, __args: isize) -> unique_ptr_07b3 {
        let na: *mut allocator___hash_node_isize_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_07b3::new_8b03(
            allocator_traits_2de4::allocate(na, 1),
            __hash_node_destructor_2ef3::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_b6ee(
            unique_ptr_07b3::op_deref___hash_node_isize_void_ptr_ptr_0(&raw const h),
            __hash,
            *na,
            __args,
        );
        (*unique_ptr_07b3::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_u32_hash_u32_9f31 {
    pub unsafe fn __construct_node_hash_u32_ref(this: *mut Self, __hash: usize, __args: u32) -> unique_ptr_2781 {
        let na: *mut allocator___hash_node_u32_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_2781::new_f564(
            allocator_traits_0b94::allocate(na, 1),
            __hash_node_destructor_8782::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_4954(
            unique_ptr_2781::op_deref___hash_node_u32_void_ptr_ptr_0(&raw const h),
            __hash,
            *na,
            __args,
        );
        (*unique_ptr_2781::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    #[inline]
    pub unsafe fn __count_unique_u32(this: *const Self, __k: *const u32) -> usize {
        op_ne___hash_const_iterator___hash_node_u32_void_ptr_ptr_ref(Self::find_u32(this, __k), Self::end(this))
            as usize
    }
}
