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
};
use crate::lib::__math::rounding_functions::__math_ceil_f32_c1fa4;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::tuple::tuple;
use crate::src::roots::roots::RootIndex;
use crate::src::snapshot::copies::lib::__memory::allocator::{allocator_3dc3, allocator_bd55};
use crate::src::snapshot::copies::lib::__memory::allocator_traits::{allocator_traits_368e, allocator_traits_82d6};
use crate::src::snapshot::copies::lib::__memory::construct_at::{__construct_at_967d, __destroy_at_79e6};
use crate::src::snapshot::copies::lib::__memory::pointer_traits::{
    __to_address_1f69, pointer_traits_99fc, pointer_traits_pair_const_RootIndex_string_ptr,
};
use crate::src::snapshot::copies::lib::__memory::unique_ptr::{unique_ptr_2362, unique_ptr_8042};
use crate::src::snapshot::copies::lib::__utility::pair::{pair_7272, pair_const_RootIndex_string};
use crate::src::snapshot::copies::lib::__utility::try_key_extraction::__try_key_extraction_RootIndex_Lambda_70d3;
use crate::src::snapshot::copies::lib::tuple::tuple_RootIndex_ref;
use crate::src::snapshot::copies::lib::unordered_map::{
    __unordered_map_equal_RootIndex_e97c, __unordered_map_hasher_RootIndex_4534,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_9c0e {
    pub __next_: *mut __hash_node_base_9c0e,
}

impl __hash_node_base_9c0e {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_99fc::pointer_to(this) }

    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_e202 {
        pointer_traits_99fc::pointer_to(this) as *mut __hash_node_e202
    }

    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_e202)).__hash_ }

    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }

    #[inline]
    pub unsafe fn new___hash_node_base_9c0e_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_e202 {
    pub base: __hash_node_base_9c0e,
    pub __hash_: usize,
    pub __value_: pair_const_RootIndex_string,
}

impl __hash_node_e202 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_RootIndex_string { &raw mut (*this).__value_ }

    #[inline]
    pub unsafe fn ctor_34e3(
        this: *mut Self,
        __hash: usize,
        __na: allocator_3dc3,
        __args: piecewise_construct_t,
        __args_4: tuple_RootIndex_ref,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_9c0e) =
            __hash_node_base_9c0e::new___hash_node_base_9c0e_ptr(std::ptr::null_mut::<__hash_node_base_9c0e>());
        (*this).__hash_ = __hash;
        allocator_traits_368e::construct_d272(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_a1c9 {
    pub __node_: *mut __hash_node_base_9c0e,
}

impl __hash_iterator_a1c9 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_RootIndex_string {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_e202::__get_value(__hash_node_base_9c0e::__upcast(self.__node_))
    }

    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_RootIndex_string {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_pair_const_RootIndex_string_ptr::pointer_to(__hash_node_e202::__get_value(
            __hash_node_base_9c0e::__upcast(self.__node_),
        ))
    }
}

#[inline]
pub unsafe fn op_eq(__x: __hash_iterator_a1c9, __y: __hash_iterator_a1c9) -> bool { __x.__node_ == __y.__node_ }

impl __hash_iterator_a1c9 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_9c0e) -> Self { Self { __node_: __node } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_7561 {
    pub __size_: usize,
}

impl __bucket_list_deallocator_7561 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }

    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }

    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }

    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_bd55 { this as *mut allocator_bd55 }

    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_9c0e) {
        allocator_traits_82d6::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_c977 {
    pub __na_: *mut allocator_3dc3,
    pub __value_constructed: bool,
}

impl __hash_node_destructor_c977 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_3dc3, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_e202) {
        if (*this).__value_constructed {
            allocator_traits_368e::destroy_pair_const_RootIndex_string_0(
                *(*this).__na_,
                __hash_node_e202::__get_value(__p),
            );
            __destroy_at_79e6(__p);
        }
        if !__p.is_null() {
            allocator_traits_368e::deallocate((*this).__na_, __p, 1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_fc11 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_2362,
    pub __first_node_: __hash_node_base_9c0e,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl __hash_table_fc11 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }

    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_RootIndex_4534 {
        this as *mut __unordered_map_hasher_RootIndex_4534
    }

    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }

    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_RootIndex_e97c {
        this as *mut __unordered_map_equal_RootIndex_e97c
    }

    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_3dc3 { this as *mut allocator_3dc3 }

    #[inline]
    pub unsafe fn __emplace_unique_a9ff(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_RootIndex_ref,
        __args_3: *mut tuple,
    ) -> pair_7272 {
        __try_key_extraction_RootIndex_Lambda_70d3(
            __hash_table_fc11___emplace_unique_a9ff_Lambda_792 { this_: this },
            __hash_table_fc11___emplace_unique_a9ff_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_fc11___emplace_unique_a9ff_Lambda_792 {
    pub this_: *mut __hash_table_fc11,
}

impl __hash_table_fc11___emplace_unique_a9ff_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const RootIndex,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_RootIndex_ref,
        __args2_4: *mut tuple,
    ) -> pair_7272 {
        let hash: usize = (*__hash_table_fc11::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_fc11::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_9c0e>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_2362::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_9c0e::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_9c0e::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_9c0e::__hash(nd) == hash
                            && (*__hash_table_fc11::key_eq((*this).this_))
                                .call(__hash_node_e202::__get_value(__hash_node_base_9c0e::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_fc11::__construct_node_hash_4568((*this).this_, hash, __args2, __args2_3, __args2_4);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_fc11::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_fc11::max_load_factor((*this).this_)
                {
                    __hash_table_fc11::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_fc11::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_fc11::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_fc11::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_2362::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_9c0e::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_8042::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_9c0e::__ptr(unique_ptr_8042::get(&raw const h) as *mut __hash_node_base_9c0e);
                    // fix up __bucket_list_
                    *unique_ptr_2362::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_8042::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_2362::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_9c0e::__hash((*unique_ptr_8042::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_9c0e::__ptr(
                            unique_ptr_8042::get(&raw const h) as *mut __hash_node_base_9c0e
                        );
                    }
                } else {
                    (*unique_ptr_8042::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_8042::get(&raw const h) as *mut __hash_node_base_9c0e;
                }
                nd = unique_ptr_8042::release(&raw mut h) as *mut __hash_node_base_9c0e;
                // increment size
                let p_2 = __hash_table_fc11::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_7272::new_7e16(__hash_iterator_a1c9::new(nd), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_fc11___emplace_unique_a9ff_Lambda_841 {
    pub this_: *mut __hash_table_fc11,
}

impl __hash_table_fc11 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }

    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_7561::size_const(unique_ptr_2362::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }

    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_e202) {
        let alloc_: *mut allocator_3dc3 = Self::__node_alloc(this);
        allocator_traits_368e::destroy_pair_const_RootIndex_string_0(*alloc_, __hash_node_e202::__get_value(__nd));
        __destroy_at_79e6(__to_address_1f69(__nd));
        allocator_traits_368e::deallocate(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_9c0e) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_9c0e::__upcast(__np));
            __np = next;
        }
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_2362::new_aa9b(),
            __first_node_: __hash_node_base_9c0e::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_RootIndex_4534::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_RootIndex_e97c::new();
        this
    }

    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_2362::dtor(&raw mut (*this).__bucket_list_);
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_a1c9 {
        __hash_iterator_a1c9::new(std::ptr::null_mut::<__hash_node_base_9c0e>())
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
        let ptr_alloc: *mut allocator_bd55 =
            __bucket_list_deallocator_7561::__alloc(unique_ptr_2362::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_2362::reset_cfd5(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_82d6::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_9c0e>()
            },
        );
        *__bucket_list_deallocator_7561::size(unique_ptr_2362::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_2362::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_9c0e>();
        }
        let mut pp = __hash_node_base_9c0e::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_9c0e::__hash(cp), __bucket_count);
        *unique_ptr_2362::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_9c0e::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_2362::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_2362::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_2362::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_2362::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }

    pub unsafe fn find_RootIndex(this: *mut Self, __k: *const RootIndex) -> __hash_iterator_a1c9 {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_2362::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_9c0e::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_9c0e::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_9c0e::__hash(nd) == hash
                        && (*Self::key_eq(this))
                            .call(__hash_node_e202::__get_value(__hash_node_base_9c0e::__upcast(nd)), *__k)
                    {
                        return __hash_iterator_a1c9::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __construct_node_hash_4568(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut tuple_RootIndex_ref,
        __args_4: *mut tuple,
    ) -> unique_ptr_8042 {
        let na: *mut allocator_3dc3 = Self::__node_alloc(this);
        let mut h = unique_ptr_8042::new_8d46(
            allocator_traits_368e::allocate(na, 1),
            __hash_node_destructor_c977::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_967d(unique_ptr_8042::op_deref_ec0b(&raw const h), __hash, *na, *__args, *__args_3, *__args_4);
        (*unique_ptr_8042::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}
