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
use crate::lib::__bit::countl::{__Cr___countl_zero_usize_usize_26_0ce46, __Cr___countl_zero_usize_usize_26_b0cf0};
use crate::lib::__functional::hash::{__hash_impl_usize, hash_usize};
use crate::lib::__functional::operations::equal_to_usize;
use crate::lib::__math::rounding_functions::__math_ceil_f32_c1fa4;
use crate::lib::__memory::allocator::{
    allocator_0e5e, allocator_13de, allocator_2c4f, allocator_3095, allocator_689d,
    allocator___hash_node_string_void_ptr, allocator___hash_node_usize_void_ptr, allocator_a829,
};
use crate::lib::__memory::allocator_traits::{
    allocator_traits_30de, allocator_traits_3d58, allocator_traits_5957, allocator_traits_70da, allocator_traits_a3ca,
    allocator_traits_a8ed, allocator_traits_b7ad, allocator_traits_c77b,
};
use crate::lib::__memory::construct_at::{
    __construct_at_0ffb, __construct_at_b7e9, __construct_at_ccc1, __destroy_at_5fbd,
    __destroy_at___hash_node_string_void_ptr,
};
use crate::lib::__memory::pointer_traits::{
    __to_address_5b81, __to_address___hash_node_string_void_ptr, pointer_traits_264a, pointer_traits_6e68,
    pointer_traits_abd4, pointer_traits_f678,
};
use crate::lib::__memory::unique_ptr::{
    unique_ptr_4f2c, unique_ptr_8e8c, unique_ptr_ab0b, unique_ptr_d3c8, unique_ptr_f517, unique_ptr_fd02,
    unique_ptr_ff13,
};
use crate::lib::__utility::pair::{
    pair_0f5f, pair_const_string_string, pair_const_string_usize, pair_const_usize_usize, pair_e9ac,
};
use crate::lib::__utility::try_key_extraction::{
    __Cr___try_key_extraction_usize_Lambda_Lambda_usize_ref_Lambda_Lambda_usize_ref_106_36040,
    __Cr___try_key_extraction_usize_Lambda_Lambda_usize_ref_Lambda_Lambda_usize_ref_106_72534,
    __try_key_extraction_usize_Lambda_89cc,
};
use crate::lib::string::string;
use crate::lib::unordered_map::{__unordered_map_equal_usize_b1d6, __unordered_map_hasher_usize_4400};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_db03 {
    pub __next_: *mut __hash_node_base_db03,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_5e66 {
    pub __next_: *mut __hash_node_base_5e66,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_9383 {
    pub __next_: *mut __hash_node_base_9383,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base___hash_node_string_void_ptr_ptr {
    pub __next_: *mut __hash_node_base___hash_node_string_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base___hash_node_usize_void_ptr_ptr {
    pub __next_: *mut __hash_node_base___hash_node_usize_void_ptr_ptr,
}

impl __hash_node_base_9383 {
    #[inline]
    pub unsafe fn __Cr___ptr_f4abb(this: *mut Self) -> *mut Self {
        pointer_traits_abd4::__Cr_pointer_to___hash_node_base_9383_ref_560f4(this)
    }
}

impl __hash_node_base___hash_node_usize_void_ptr_ptr {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_6e68::pointer_to(this) }
}

impl __hash_node_base_db03 {
    #[inline]
    pub unsafe fn __Cr___upcast_0e025(this: *mut Self) -> *mut __hash_node_459f {
        pointer_traits_264a::__Cr_pointer_to___hash_node_base_db03_ref_665cf(this) as *mut __hash_node_459f
    }
}

impl __hash_node_base_9383 {
    #[inline]
    pub unsafe fn __Cr___upcast_56562(this: *mut Self) -> *mut __hash_node_9506 {
        pointer_traits_abd4::__Cr_pointer_to___hash_node_base_9383_ref_560f4(this) as *mut __hash_node_9506
    }

    #[inline]
    pub unsafe fn __Cr___upcast_3763e(this: *mut Self) -> *mut __hash_node_9506 {
        pointer_traits_abd4::__Cr_pointer_to___hash_node_base_9383_ref_b80be(this) as *mut __hash_node_9506
    }
}

impl __hash_node_base___hash_node_string_void_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr___upcast_7abf0(this: *mut Self) -> *mut __hash_node_string_void_ptr {
        pointer_traits_f678::__Cr_pointer_to___hash_node_base___hash_node_string_void_ptr_pt_8bfd2(this)
            as *mut __hash_node_string_void_ptr
    }
}

impl __hash_node_base___hash_node_usize_void_ptr_ptr {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_usize_void_ptr {
        pointer_traits_6e68::pointer_to(this) as *mut __hash_node_usize_void_ptr
    }
}

impl __hash_node_base_9383 {
    #[inline]
    pub unsafe fn __Cr___hash_const_1f6ee(this: *const Self) -> usize { (*(this as *const __hash_node_9506)).__hash_ }
}

impl __hash_node_base___hash_node_usize_void_ptr_ptr {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_usize_void_ptr)).__hash_ }
}

impl __hash_node_base_9383 {
    #[inline]
    pub unsafe fn __Cr_new_270bc() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base___hash_node_usize_void_ptr_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_9383 {
    #[inline]
    pub unsafe fn __Cr_new___hash_node_base_9383_ptr_b0b66(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base___hash_node_usize_void_ptr_ptr {
    #[inline]
    pub unsafe fn new___hash_node_base___hash_node_usize_void_ptr_ptr_ptr(__next: *mut Self) -> Self {
        Self { __next_: __next }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_459f {
    pub base: __hash_node_base_db03,
    pub __hash_: usize,
    pub __value_: pair_const_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_5ff8 {
    pub base: __hash_node_base_5e66,
    pub __hash_: usize,
    pub __value_: pair_const_string_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_9506 {
    pub base: __hash_node_base_9383,
    pub __hash_: usize,
    pub __value_: pair_const_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_string_void_ptr {
    pub base: __hash_node_base___hash_node_string_void_ptr_ptr,
    pub __hash_: usize,
    pub __value_: string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_usize_void_ptr {
    pub base: __hash_node_base___hash_node_usize_void_ptr_ptr,
    pub __hash_: usize,
    pub __value_: usize,
}

impl __hash_node_459f {
    #[inline]
    pub unsafe fn __Cr___get_value_fb96a(this: *mut Self) -> *mut pair_const_string_string { &raw mut (*this).__value_ }
}

impl __hash_node_9506 {
    #[inline]
    pub unsafe fn __Cr___get_value_e0dc9(this: *mut Self) -> *mut pair_const_usize_usize { &raw mut (*this).__value_ }
}

impl __hash_node_string_void_ptr {
    #[inline]
    pub unsafe fn __Cr___get_value_0152b(this: *mut Self) -> *mut string { &raw mut (*this).__value_ }
}

impl __hash_node_usize_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut usize { &raw mut (*this).__value_ }
}

impl __hash_node_9506 {
    #[inline]
    pub unsafe fn ctor_06ed(this: *mut Self, __hash: usize, __na: allocator_13de, __args: pair_const_usize_usize) {
        *(this as *mut __hash_node_base_9383) = __hash_node_base_9383::__Cr_new___hash_node_base_9383_ptr_b0b66(
            std::ptr::null_mut::<__hash_node_base_9383>(),
        );
        (*this).__hash_ = __hash;
        allocator_traits_70da::construct_3ef0(__na, Self::__Cr___get_value_e0dc9(this), __args);
    }
}

impl __hash_node_usize_void_ptr {
    #[inline]
    pub unsafe fn ctor_99c1(this: *mut Self, __hash: usize, __na: allocator___hash_node_usize_void_ptr, __args: usize) {
        *(this as *mut __hash_node_base___hash_node_usize_void_ptr_ptr) =
            __hash_node_base___hash_node_usize_void_ptr_ptr::new___hash_node_base___hash_node_usize_void_ptr_ptr_ptr(
                std::ptr::null_mut::<__hash_node_base___hash_node_usize_void_ptr_ptr>(),
            );
        (*this).__hash_ = __hash;
        allocator_traits_a3ca::__Cr_construct_usize_usize_ref_0_allocator___hash_node_usize_void_ptr_ref_usize__0fa2f(
            __na,
            Self::__get_value(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn ctor_ed50(this: *mut Self, __hash: usize, __na: allocator___hash_node_usize_void_ptr, __args: usize) {
        *(this as *mut __hash_node_base___hash_node_usize_void_ptr_ptr) =
            __hash_node_base___hash_node_usize_void_ptr_ptr::new___hash_node_base___hash_node_usize_void_ptr_ptr_ptr(
                std::ptr::null_mut::<__hash_node_base___hash_node_usize_void_ptr_ptr>(),
            );
        (*this).__hash_ = __hash;
        allocator_traits_a3ca::__Cr_construct_usize_usize_ref_0_allocator___hash_node_usize_void_ptr_ref_usize__b7572(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl __hash_node_459f {
    #[inline]
    pub unsafe fn __Cr_dtor_8a3fc(this: *mut Self) {}
}

impl __hash_node_string_void_ptr {
    #[inline]
    pub unsafe fn __Cr_dtor_e17bc(this: *mut Self) {}
}

#[inline]
pub unsafe fn __Cr___is_hash_power2_usize_9e0d9(__bc: usize) -> bool { __bc > 2 && (__bc & __bc.wrapping_sub(1)) == 0 }

#[inline]
pub unsafe fn __Cr___is_hash_power2_usize_fbbcd(__bc: usize) -> bool { __bc > 2 && (__bc & __bc.wrapping_sub(1)) == 0 }

#[inline]
pub unsafe fn __Cr___constrain_hash_usize_usize_50bfb(__h: usize, __bc: usize) -> usize {
    if (__bc & __bc.wrapping_sub(1)) == 0 {
        __h & __bc.wrapping_sub(1)
    } else if __h < __bc {
        __h
    } else {
        rt::rem(__h, __bc)
    }
}

#[inline]
pub unsafe fn __Cr___constrain_hash_usize_usize_de357(__h: usize, __bc: usize) -> usize {
    if (__bc & __bc.wrapping_sub(1)) == 0 {
        __h & __bc.wrapping_sub(1)
    } else if __h < __bc {
        __h
    } else {
        rt::rem(__h, __bc)
    }
}

#[inline]
pub unsafe fn __Cr___next_hash_pow2_usize_06013(__n: usize) -> usize {
    if __n < 2 {
        __n
    } else {
        1usize.wrapping_shl(64i32.wrapping_sub(__Cr___countl_zero_usize_usize_26_0ce46(__n.wrapping_sub(1))) as u32)
    }
}

#[inline]
pub unsafe fn __Cr___next_hash_pow2_usize_6a6e2(__n: usize) -> usize {
    if __n < 2 {
        __n
    } else {
        1usize.wrapping_shl(64i32.wrapping_sub(__Cr___countl_zero_usize_usize_26_b0cf0(__n.wrapping_sub(1))) as u32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_0c20 {
    pub __node_: *mut __hash_node_base_db03,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_3a45 {
    pub __node_: *mut __hash_node_base_9383,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator___hash_node_string_void_ptr_ptr {
    pub __node_: *mut __hash_node_base___hash_node_string_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator___hash_node_usize_void_ptr_ptr {
    pub __node_: *mut __hash_node_base___hash_node_usize_void_ptr_ptr,
}

impl __hash_iterator_3a45 {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_763de(self) -> *mut pair_const_usize_usize {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_9506::__Cr___get_value_e0dc9(__hash_node_base_9383::__Cr___upcast_56562(self.__node_))
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:258: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

#[inline]
pub unsafe fn op_eq(__x: __hash_iterator_3a45, __y: __hash_iterator_3a45) -> bool { __x.__node_ == __y.__node_ }

impl __hash_iterator_3a45 {
    #[inline]
    pub unsafe fn __Cr_new___hash_node_base_9383_ptr_254d1(__node: *mut __hash_node_base_9383) -> Self {
        Self { __node_: __node }
    }
}

impl __hash_iterator___hash_node_usize_void_ptr_ptr {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base___hash_node_usize_void_ptr_ptr) -> Self { Self { __node_: __node } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_d6d5 {
    pub __node_: *mut __hash_node_base_9383,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator___hash_node_string_void_ptr_ptr {
    pub __node_: *mut __hash_node_base___hash_node_string_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator___hash_node_usize_void_ptr_ptr {
    pub __node_: *mut __hash_node_base___hash_node_usize_void_ptr_ptr,
}

impl __hash_const_iterator_d6d5 {
    #[inline]
    pub unsafe fn __Cr_new___hash_iterator_3a45_ref_75cd9(__x: __hash_iterator_3a45) -> Self {
        Self { __node_: __x.__node_ }
    }
}

impl __hash_const_iterator___hash_node_usize_void_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator___hash_node_usize_void_ptr_ptr) -> Self { Self { __node_: __x.__node_ } }

    #[inline]
    pub unsafe fn op_deref(self) -> *const usize {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:315: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container const_iterator\n".as_ptr()));
        __hash_node_usize_void_ptr::__get_value(__hash_node_base___hash_node_usize_void_ptr_ptr::__upcast(self.__node_))
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:326: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container const_iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_d6d5_ref(
    __x: __hash_const_iterator_d6d5,
    __y: __hash_const_iterator_d6d5,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator___hash_node_usize_void_ptr_ptr_ref(
    __x: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
    __y: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_ne(__x: __hash_const_iterator_d6d5, __y: __hash_const_iterator_d6d5) -> bool {
    !op_eq___hash_const_iterator_d6d5_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___hash_const_iterator___hash_node_usize_void_ptr_ptr_ref(
    __x: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
    __y: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
) -> bool {
    !op_eq___hash_const_iterator___hash_node_usize_void_ptr_ptr_ref(__x, __y)
}

impl __hash_const_iterator___hash_node_usize_void_ptr_ptr {
    #[inline]
    pub unsafe fn new___hash_node_base___hash_node_usize_void_ptr_ptr_ptr(
        __node: *mut __hash_node_base___hash_node_usize_void_ptr_ptr,
    ) -> Self {
        Self { __node_: __node }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_fb24 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_b6cf {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_6f60 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_0095 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_5add {
    pub __size_: usize,
}

impl __bucket_list_deallocator_6f60 {
    #[inline]
    pub unsafe fn __Cr_new_0783b() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_5add {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_fb24 {
    #[inline]
    pub unsafe fn __Cr_size_d772c(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_6f60 {
    #[inline]
    pub unsafe fn __Cr_size_6fa29(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }

    #[inline]
    pub unsafe fn __Cr_size_80ddc(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_0095 {
    #[inline]
    pub unsafe fn __Cr_size_66655(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_5add {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_6f60 {
    #[inline]
    pub unsafe fn __Cr_size_const_9370c(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_5add {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_fb24 {
    #[inline]
    pub unsafe fn __Cr___alloc_5c5fe(this: *mut Self) -> *mut allocator_2c4f { this as *mut allocator_2c4f }
}

impl __bucket_list_deallocator_6f60 {
    #[inline]
    pub unsafe fn __Cr___alloc_e485c(this: *mut Self) -> *mut allocator_a829 { this as *mut allocator_a829 }

    #[inline]
    pub unsafe fn __Cr___alloc_14b87(this: *mut Self) -> *mut allocator_a829 { this as *mut allocator_a829 }
}

impl __bucket_list_deallocator_0095 {
    #[inline]
    pub unsafe fn __Cr___alloc_3bc81(this: *mut Self) -> *mut allocator_3095 { this as *mut allocator_3095 }
}

impl __bucket_list_deallocator_5add {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_689d { this as *mut allocator_689d }
}

impl __bucket_list_deallocator_fb24 {
    #[inline]
    pub unsafe fn __Cr_call___hash_node_base_db03_ptr_ptr_6c04b(this: *mut Self, __p: *mut *mut __hash_node_base_db03) {
        allocator_traits_30de::__Cr_deallocate_allocator_2c4f_ref___hash_node_base_db03_ptr_pt_3a7ec(
            Self::__Cr___alloc_5c5fe(this),
            __p,
            *Self::__Cr_size_d772c(this),
        );
    }
}

impl __bucket_list_deallocator_6f60 {
    #[inline]
    pub unsafe fn __Cr_call___hash_node_base_9383_ptr_ptr_ae64c(this: *mut Self, __p: *mut *mut __hash_node_base_9383) {
        allocator_traits_a8ed::__Cr_deallocate_allocator_a829_ref___hash_node_base_9383_ptr_pt_54aca(
            Self::__Cr___alloc_14b87(this),
            __p,
            *Self::__Cr_size_6fa29(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_call___hash_node_base_9383_ptr_ptr_d6905(this: *mut Self, __p: *mut *mut __hash_node_base_9383) {
        allocator_traits_a8ed::__Cr_deallocate_allocator_a829_ref___hash_node_base_9383_ptr_pt_dc38d(
            Self::__Cr___alloc_e485c(this),
            __p,
            *Self::__Cr_size_80ddc(this),
        );
    }
}

impl __bucket_list_deallocator_0095 {
    #[inline]
    pub unsafe fn __Cr_call___hash_node_base___hash_node_string_void_ptr_pt_5d552(
        this: *mut Self,
        __p: *mut *mut __hash_node_base___hash_node_string_void_ptr_ptr,
    ) {
        allocator_traits_3d58::__Cr_deallocate_allocator_3095_ref___hash_node_base___hash_node_a3b8f(
            Self::__Cr___alloc_3bc81(this),
            __p,
            *Self::__Cr_size_66655(this),
        );
    }
}

impl __bucket_list_deallocator_5add {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base___hash_node_usize_void_ptr_ptr) {
        allocator_traits_c77b::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_a84b {
    pub __na_: *mut allocator_0e5e,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_73da {
    pub __na_: *mut allocator_13de,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_3557 {
    pub __na_: *mut allocator___hash_node_string_void_ptr,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_1372 {
    pub __na_: *mut allocator___hash_node_usize_void_ptr,
    pub __value_constructed: bool,
}

impl __hash_node_destructor_73da {
    #[inline]
    pub unsafe fn __Cr_new_allocator_13de_ref_bool_a4681(__na: *mut allocator_13de, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_1372 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator___hash_node_usize_void_ptr, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_a84b {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_459f) {
        if (*this).__value_constructed {
            allocator_traits_b7ad::__Cr_destroy_pair_const_string_string_0_allocator_0e5e_ref_pair_const_string_string_ptr_e765c(*(*this).__na_, __hash_node_459f::__Cr___get_value_fb96a(__p));
            __destroy_at_5fbd(__p);
        }
        if !__p.is_null() {
            allocator_traits_b7ad::__Cr_deallocate_allocator_0e5e_ref___hash_node_459f_ptr_usize_f4ff0(
                (*this).__na_,
                __p,
                1,
            );
        }
    }
}

impl __hash_node_destructor_73da {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_9506) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_70da::__Cr_deallocate_allocator_13de_ref___hash_node_9506_ptr_usize_7a9cb(
                (*this).__na_,
                __p,
                1,
            );
        }
    }
}

impl __hash_node_destructor_3557 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_string_void_ptr) {
        if (*this).__value_constructed {
            allocator_traits_5957::__Cr_destroy_string_0_allocator___hash_node_string_void_ptr_ref_strin_24e49(
                *(*this).__na_,
                __hash_node_string_void_ptr::__Cr___get_value_0152b(__p),
            );
            __destroy_at___hash_node_string_void_ptr(__p);
        }
        if !__p.is_null() {
            allocator_traits_5957::__Cr_deallocate_allocator___hash_node_string_void_ptr_ref___has_f9af2(
                (*this).__na_,
                __p,
                1,
            );
        }
    }
}

impl __hash_node_destructor_1372 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_usize_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_a3ca::deallocate((*this).__na_, __p, 1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_67aa {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_d3c8,
    pub __first_node_: __hash_node_base_db03,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_9907 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_ff13,
    pub __first_node_: __hash_node_base_5e66,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_c4d3 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_4f2c,
    pub __first_node_: __hash_node_base_9383,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_string_e946 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_f517,
    pub __first_node_: __hash_node_base___hash_node_string_void_ptr_ptr,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_usize_hash_usize_091a {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_fd02,
    pub __first_node_: __hash_node_base___hash_node_usize_void_ptr_ptr,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __Cr_size_b3a1d(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_usize_hash_usize_091a {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }

    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __Cr_hash_function_bb4b6(this: *mut Self) -> *mut __unordered_map_hasher_usize_4400 {
        this as *mut __unordered_map_hasher_usize_4400
    }
}

impl __hash_table_usize_hash_usize_091a {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut hash_usize { this as *mut hash_usize }

    #[inline]
    pub unsafe fn hash_function_const(this: *const Self) -> *const hash_usize { this as *const hash_usize }
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __Cr_max_load_factor_9f9f1(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_usize_hash_usize_091a {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __Cr_key_eq_57b95(this: *mut Self) -> *mut __unordered_map_equal_usize_b1d6 {
        this as *mut __unordered_map_equal_usize_b1d6
    }
}

impl __hash_table_usize_hash_usize_091a {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut equal_to_usize { this as *mut equal_to_usize }

    #[inline]
    pub unsafe fn key_eq_const(this: *const Self) -> *const equal_to_usize { this as *const equal_to_usize }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __Cr___node_alloc_91f43(this: *mut Self) -> *mut allocator_0e5e { this as *mut allocator_0e5e }
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __Cr___node_alloc_5b41c(this: *mut Self) -> *mut allocator_13de { this as *mut allocator_13de }

    #[inline]
    pub unsafe fn __Cr___node_alloc_73e52(this: *mut Self) -> *mut allocator_13de { this as *mut allocator_13de }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __Cr___node_alloc_7b9e8(this: *mut Self) -> *mut allocator___hash_node_string_void_ptr {
        this as *mut allocator___hash_node_string_void_ptr
    }
}

impl __hash_table_usize_hash_usize_091a {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___hash_node_usize_void_ptr {
        this as *mut allocator___hash_node_usize_void_ptr
    }
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __emplace_unique_pair_const_usize_usize(
        this: *mut Self,
        __args: *mut pair_const_usize_usize,
    ) -> pair_e9ac {
        __try_key_extraction_usize_Lambda_89cc(
            __hash_table_c4d3___emplace_unique_pair_const_usize_usize_Lambda_792 { this_: this },
            __hash_table_c4d3___emplace_unique_pair_const_usize_usize_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_usize_hash_usize_091a {
    #[inline]
    pub unsafe fn __Cr___emplace_unique_usize_ref_usize_ref_790_322a0(
        this: *mut Self,
        __args: *const usize,
    ) -> pair_0f5f {
        __Cr___try_key_extraction_usize_Lambda_Lambda_usize_ref_Lambda_Lambda_usize_ref_106_72534(
            __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_792_d170b { this_: this },
            __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_841_3a039 { this_: this },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __Cr___emplace_unique_usize_ref_usize_ref_790_686ce(
        this: *mut Self,
        __args: *mut usize,
    ) -> pair_0f5f {
        __Cr___try_key_extraction_usize_Lambda_Lambda_usize_ref_Lambda_Lambda_usize_ref_106_36040(
            __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_792_69687 { this_: this },
            __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_841_3da17 { this_: this },
            __args,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_792_d170b {
    pub this_: *mut __hash_table_usize_hash_usize_091a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_792_69687 {
    pub this_: *mut __hash_table_usize_hash_usize_091a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_c4d3___emplace_unique_pair_const_usize_usize_Lambda_792 {
    pub this_: *mut __hash_table_c4d3,
}

impl __hash_table_c4d3___emplace_unique_pair_const_usize_usize_Lambda_792 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const usize, __args2: *mut pair_const_usize_usize) -> pair_e9ac {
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
                let mut h =
                    __hash_table_c4d3::__construct_node_hash_pair_const_usize_usize((*this).this_, hash, __args2);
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

impl __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_792_d170b {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const usize, __args2: *const usize) -> pair_0f5f {
        let hash: usize = (*(__hash_table_usize_hash_usize_091a::hash_function((*this).this_)
            as *const __hash_impl_usize))
            .__Cr_call_usize_const_9a2ca(*__key);
        let mut bc = __hash_table_usize_hash_usize_091a::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base___hash_node_usize_void_ptr_ptr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_fd02::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base___hash_node_usize_void_ptr_ptr::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base___hash_node_usize_void_ptr_ptr::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base___hash_node_usize_void_ptr_ptr::__hash(nd) == hash
                            && (*__hash_table_usize_hash_usize_091a::key_eq((*this).this_))
                                .__Cr_call_usize_ref_usize_ref_const_38365(
                                    *__hash_node_usize_void_ptr::__get_value(
                                        __hash_node_base___hash_node_usize_void_ptr_ptr::__upcast(nd),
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
                    __hash_table_usize_hash_usize_091a::__Cr___construct_node_hash_usize_ref_usize_usize_ref_1855_4513b(
                        (*this).this_,
                        hash,
                        __args2,
                    );
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_usize_hash_usize_091a::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_usize_hash_usize_091a::max_load_factor((*this).this_)
                {
                    __hash_table_usize_hash_usize_091a::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_usize_hash_usize_091a::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_usize_hash_usize_091a::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_usize_hash_usize_091a::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_fd02::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn =
                        __hash_node_base___hash_node_usize_void_ptr_ptr::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_8e8c::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base___hash_node_usize_void_ptr_ptr::__ptr(unique_ptr_8e8c::get(
                        &raw const h,
                    )
                        as *mut __hash_node_base___hash_node_usize_void_ptr_ptr);
                    // fix up __bucket_list_
                    *unique_ptr_fd02::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_8e8c::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_fd02::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base___hash_node_usize_void_ptr_ptr::__hash(
                                    (*unique_ptr_8e8c::op_arrow(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) =
                            __hash_node_base___hash_node_usize_void_ptr_ptr::__ptr(unique_ptr_8e8c::get(&raw const h)
                                as *mut __hash_node_base___hash_node_usize_void_ptr_ptr);
                    }
                } else {
                    (*unique_ptr_8e8c::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        unique_ptr_8e8c::get(&raw const h) as *mut __hash_node_base___hash_node_usize_void_ptr_ptr;
                }
                nd = unique_ptr_8e8c::release(&raw mut h) as *mut __hash_node_base___hash_node_usize_void_ptr_ptr;
                // increment size
                let p_2 = __hash_table_usize_hash_usize_091a::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_0f5f::new_bdae(__hash_iterator___hash_node_usize_void_ptr_ptr::new(nd), inserted)
    }
}

impl __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_792_69687 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const usize, __args2: *mut usize) -> pair_0f5f {
        let hash: usize = (*(__hash_table_usize_hash_usize_091a::hash_function((*this).this_)
            as *const __hash_impl_usize))
            .__Cr_call_usize_const_9a2ca(*__key);
        let mut bc = __hash_table_usize_hash_usize_091a::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base___hash_node_usize_void_ptr_ptr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_fd02::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base___hash_node_usize_void_ptr_ptr::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base___hash_node_usize_void_ptr_ptr::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base___hash_node_usize_void_ptr_ptr::__hash(nd) == hash
                            && (*__hash_table_usize_hash_usize_091a::key_eq((*this).this_))
                                .__Cr_call_usize_ref_usize_ref_const_38365(
                                    *__hash_node_usize_void_ptr::__get_value(
                                        __hash_node_base___hash_node_usize_void_ptr_ptr::__upcast(nd),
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
                    __hash_table_usize_hash_usize_091a::__Cr___construct_node_hash_usize_ref_usize_usize_ref_1855_f4ed6(
                        (*this).this_,
                        hash,
                        __args2,
                    );
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_usize_hash_usize_091a::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_usize_hash_usize_091a::max_load_factor((*this).this_)
                {
                    __hash_table_usize_hash_usize_091a::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_usize_hash_usize_091a::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_usize_hash_usize_091a::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_usize_hash_usize_091a::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_fd02::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn =
                        __hash_node_base___hash_node_usize_void_ptr_ptr::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_8e8c::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base___hash_node_usize_void_ptr_ptr::__ptr(unique_ptr_8e8c::get(
                        &raw const h,
                    )
                        as *mut __hash_node_base___hash_node_usize_void_ptr_ptr);
                    // fix up __bucket_list_
                    *unique_ptr_fd02::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_8e8c::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_fd02::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base___hash_node_usize_void_ptr_ptr::__hash(
                                    (*unique_ptr_8e8c::op_arrow(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) =
                            __hash_node_base___hash_node_usize_void_ptr_ptr::__ptr(unique_ptr_8e8c::get(&raw const h)
                                as *mut __hash_node_base___hash_node_usize_void_ptr_ptr);
                    }
                } else {
                    (*unique_ptr_8e8c::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        unique_ptr_8e8c::get(&raw const h) as *mut __hash_node_base___hash_node_usize_void_ptr_ptr;
                }
                nd = unique_ptr_8e8c::release(&raw mut h) as *mut __hash_node_base___hash_node_usize_void_ptr_ptr;
                // increment size
                let p_2 = __hash_table_usize_hash_usize_091a::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_0f5f::new_bdae(__hash_iterator___hash_node_usize_void_ptr_ptr::new(nd), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_841_3a039 {
    pub this_: *mut __hash_table_usize_hash_usize_091a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_841_3da17 {
    pub this_: *mut __hash_table_usize_hash_usize_091a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_c4d3___emplace_unique_pair_const_usize_usize_Lambda_841 {
    pub this_: *mut __hash_table_c4d3,
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __Cr___rehash_unique_usize_61c84(this: *mut Self, __n: usize) {
        Self::__Cr___rehash_1_usize_1725_0cee0(this, __n);
    }
}

impl __hash_table_usize_hash_usize_091a {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __Cr_bucket_count_const_7c676(this: *const Self) -> usize {
        __bucket_list_deallocator_6f60::__Cr_size_const_9370c(unique_ptr_4f2c::__Cr_get_deleter_const_e8595(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_usize_hash_usize_091a {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_5add::size_const(unique_ptr_fd02::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __Cr___deallocate_node___hash_node_459f_ptr_ed648(this: *mut Self, __nd: *mut __hash_node_459f) {
        let alloc_: *mut allocator_0e5e = Self::__Cr___node_alloc_91f43(this);
        allocator_traits_b7ad::__Cr_destroy_pair_const_string_string_0_allocator_0e5e_ref_pair_const_string_string_ptr_e765c(*alloc_, __hash_node_459f::__Cr___get_value_fb96a(__nd));
        __destroy_at_5fbd(__to_address_5b81(__nd));
        allocator_traits_b7ad::__Cr_deallocate_allocator_0e5e_ref___hash_node_459f_ptr_usize_f4ff0(alloc_, __nd, 1);
    }
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __Cr___deallocate_node___hash_node_9506_ptr_3eb5c(this: *mut Self, __nd: *mut __hash_node_9506) {
        let alloc_: *mut allocator_13de = Self::__Cr___node_alloc_5b41c(this);
        allocator_traits_70da::__Cr_deallocate_allocator_13de_ref___hash_node_9506_ptr_usize_f5d87(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __Cr___deallocate_node___hash_node_9506_ptr_8d523(this: *mut Self, __nd: *mut __hash_node_9506) {
        let alloc_: *mut allocator_13de = Self::__Cr___node_alloc_73e52(this);
        allocator_traits_70da::__Cr_deallocate_allocator_13de_ref___hash_node_9506_ptr_usize_7a9cb(alloc_, __nd, 1);
    }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __Cr___deallocate_node___hash_node_string_void_ptr_ptr_48d0c(
        this: *mut Self,
        __nd: *mut __hash_node_string_void_ptr,
    ) {
        let alloc_: *mut allocator___hash_node_string_void_ptr = Self::__Cr___node_alloc_7b9e8(this);
        allocator_traits_5957::__Cr_destroy_string_0_allocator___hash_node_string_void_ptr_ref_strin_24e49(
            *alloc_,
            __hash_node_string_void_ptr::__Cr___get_value_0152b(__nd),
        );
        __destroy_at___hash_node_string_void_ptr(__to_address___hash_node_string_void_ptr(__nd));
        allocator_traits_5957::__Cr_deallocate_allocator___hash_node_string_void_ptr_ref___has_f9af2(alloc_, __nd, 1);
    }
}

impl __hash_table_usize_hash_usize_091a {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_usize_void_ptr) {
        let alloc_: *mut allocator___hash_node_usize_void_ptr = Self::__node_alloc(this);
        allocator_traits_a3ca::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_67aa {
    #[inline]
    pub unsafe fn __Cr___deallocate_node_list___hash_node_base_db03_ptr_d2be6(
        this: *mut Self,
        mut __np: *mut __hash_node_base_db03,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__Cr___deallocate_node___hash_node_459f_ptr_ed648(
                this,
                __hash_node_base_db03::__Cr___upcast_0e025(__np),
            );
            __np = next;
        }
    }
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __Cr___deallocate_node_list___hash_node_base_9383_ptr_181f8(
        this: *mut Self,
        mut __np: *mut __hash_node_base_9383,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__Cr___deallocate_node___hash_node_9506_ptr_3eb5c(
                this,
                __hash_node_base_9383::__Cr___upcast_56562(__np),
            );
            __np = next;
        }
    }

    #[inline]
    pub unsafe fn __Cr___deallocate_node_list___hash_node_base_9383_ptr_c2a6d(
        this: *mut Self,
        mut __np: *mut __hash_node_base_9383,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__Cr___deallocate_node___hash_node_9506_ptr_8d523(
                this,
                __hash_node_base_9383::__Cr___upcast_3763e(__np),
            );
            __np = next;
        }
    }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __Cr___deallocate_node_list___hash_node_base___hash_node_string_void_ptr_pt_292c2(
        this: *mut Self,
        mut __np: *mut __hash_node_base___hash_node_string_void_ptr_ptr,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__Cr___deallocate_node___hash_node_string_void_ptr_ptr_48d0c(
                this,
                __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___upcast_7abf0(__np),
            );
            __np = next;
        }
    }
}

impl __hash_table_usize_hash_usize_091a {
    #[inline]
    pub unsafe fn __deallocate_node_list(
        this: *mut Self,
        mut __np: *mut __hash_node_base___hash_node_usize_void_ptr_ptr,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base___hash_node_usize_void_ptr_ptr::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __Cr_new_3fdf3() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_4f2c::new_23e5(),
            __first_node_: __hash_node_base_9383::__Cr_new_270bc(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_usize_4400::__Cr_new_bca92();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_usize_b1d6::__Cr_new_966de();
        this
    }
}

impl __hash_table_usize_hash_usize_091a {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __bucket_list_: unique_ptr_fd02::new_8501(),
            __first_node_: __hash_node_base___hash_node_usize_void_ptr_ptr::new(),
            __size_: 0,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_67aa {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__Cr___deallocate_node_list___hash_node_base_db03_ptr_d2be6(this, (*this).__first_node_.__next_);
        unique_ptr_d3c8::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_c4d3 {
    pub unsafe fn __Cr_dtor_1c522(this: *mut Self) {
        Self::__Cr___deallocate_node_list___hash_node_base_9383_ptr_181f8(this, (*this).__first_node_.__next_);
        unique_ptr_4f2c::__Cr_dtor_4f6bf(&raw mut (*this).__bucket_list_);
    }

    pub unsafe fn __Cr_dtor_3b488(this: *mut Self) {
        Self::__Cr___deallocate_node_list___hash_node_base_9383_ptr_c2a6d(this, (*this).__first_node_.__next_);
        unique_ptr_4f2c::__Cr_dtor_e41bf(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_string_e946 {
    pub unsafe fn __Cr_dtor_4b3ed(this: *mut Self) {
        Self::__Cr___deallocate_node_list___hash_node_base___hash_node_string_void_ptr_pt_292c2(
            this,
            (*this).__first_node_.__next_,
        );
        unique_ptr_f517::__Cr_dtor_3ef55(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_usize_hash_usize_091a {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_fd02::dtor(&raw mut (*this).__bucket_list_);
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_iterator___hash_node_usize_void_ptr_ptr {
        __hash_iterator___hash_node_usize_void_ptr_ptr::new((*this).__first_node_.__next_)
    }
}

impl __hash_table_c4d3 {
    #[inline]
    pub unsafe fn __Cr_end_b6bb2(this: *mut Self) -> __hash_iterator_3a45 {
        __hash_iterator_3a45::__Cr_new___hash_node_base_9383_ptr_254d1(std::ptr::null_mut::<__hash_node_base_9383>())
    }
}

impl __hash_table_usize_hash_usize_091a {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator___hash_node_usize_void_ptr_ptr {
        __hash_iterator___hash_node_usize_void_ptr_ptr::new(std::ptr::null_mut::<
            __hash_node_base___hash_node_usize_void_ptr_ptr,
        >())
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_const_iterator___hash_node_usize_void_ptr_ptr {
        __hash_const_iterator___hash_node_usize_void_ptr_ptr::new___hash_node_base___hash_node_usize_void_ptr_ptr_ptr(
            std::ptr::null_mut::<__hash_node_base___hash_node_usize_void_ptr_ptr>(),
        )
    }
}

impl __hash_table_c4d3 {
    pub unsafe fn __Cr___rehash_1_usize_1725_0cee0(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::__Cr_bucket_count_const_7c676(this);
        if __n > bc {
            Self::__Cr___do_rehash_1_usize_1745_61dfb(this, __n);
        } else if __n < bc {
            __n = __n.max(if __Cr___is_hash_power2_usize_fbbcd(bc) {
                __Cr___next_hash_pow2_usize_6a6e2(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::__Cr_size_b3a1d(this) as f32 / *Self::__Cr_max_load_factor_9f9f1(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(__math_ceil_f32_c1fa4(
                    *Self::__Cr_size_b3a1d(this) as f32 / *Self::__Cr_max_load_factor_9f9f1(this),
                )))
            });
            if __n < bc {
                Self::__Cr___do_rehash_1_usize_1745_61dfb(this, __n);
            }
        }
    }
}

impl __hash_table_usize_hash_usize_091a {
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
}

impl __hash_table_c4d3 {
    pub unsafe fn __Cr___do_rehash_1_usize_1745_61dfb(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_a829 = __bucket_list_deallocator_6f60::__Cr___alloc_14b87(
            unique_ptr_4f2c::__Cr_get_deleter_f11d7(&raw mut (*this).__bucket_list_),
        );
        unique_ptr_4f2c::reset_1e7b(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_a8ed::__Cr_allocate_allocator_a829_ref_usize_d065c(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_9383>()
            },
        );
        *__bucket_list_deallocator_6f60::__Cr_size_6fa29(unique_ptr_4f2c::__Cr_get_deleter_f11d7(
            &raw mut (*this).__bucket_list_,
        )) = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_4f2c::__Cr_op_index_usize_const_9336c(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_9383>();
        }
        let mut pp = __hash_node_base_9383::__Cr___ptr_f4abb(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash =
            __Cr___constrain_hash_usize_usize_de357(__hash_node_base_9383::__Cr___hash_const_1f6ee(cp), __bucket_count);
        *unique_ptr_4f2c::__Cr_op_index_usize_const_9336c(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(
                __hash_node_base_9383::__Cr___hash_const_1f6ee(cp),
                __bucket_count,
            );
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_4f2c::__Cr_op_index_usize_const_9336c(&raw const (*this).__bucket_list_, chash))
                .is_null()
            {
                *unique_ptr_4f2c::__Cr_op_index_usize_const_9336c(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ =
                    (**unique_ptr_4f2c::__Cr_op_index_usize_const_9336c(&raw const (*this).__bucket_list_, chash))
                        .__next_;
                (**unique_ptr_4f2c::__Cr_op_index_usize_const_9336c(&raw const (*this).__bucket_list_, chash))
                    .__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_usize_hash_usize_091a {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_689d =
            __bucket_list_deallocator_5add::__alloc(unique_ptr_fd02::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_fd02::reset_08d5(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_c77b::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base___hash_node_usize_void_ptr_ptr>()
            },
        );
        *__bucket_list_deallocator_5add::size(unique_ptr_fd02::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_fd02::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base___hash_node_usize_void_ptr_ptr>();
        }
        let mut pp = __hash_node_base___hash_node_usize_void_ptr_ptr::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(
            __hash_node_base___hash_node_usize_void_ptr_ptr::__hash(cp),
            __bucket_count,
        );
        *unique_ptr_fd02::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(
                __hash_node_base___hash_node_usize_void_ptr_ptr::__hash(cp),
                __bucket_count,
            );
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_fd02::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_fd02::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_fd02::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_fd02::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_c4d3 {
    pub unsafe fn __Cr_find_usize_usize_ref_1792_300df(this: *mut Self, __k: *const usize) -> __hash_iterator_3a45 {
        let bc = Self::__Cr_bucket_count_const_7c676(this);
        if bc != 0 && *Self::__Cr_size_b3a1d(this) != 0 {
            let hash: usize = (*Self::__Cr_hash_function_bb4b6(this)).__Cr_call_usize_ref_const_cc655(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_4f2c::__Cr_op_index_usize_const_9336c(&raw const (*this).__bucket_list_, chash);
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
                        && (*Self::__Cr_key_eq_57b95(this)).__Cr_call_pair_const_usize_usize_ref_usize_ref_const_91d0d(
                            *__hash_node_9506::__Cr___get_value_e0dc9(__hash_node_base_9383::__Cr___upcast_56562(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator_3a45::__Cr_new___hash_node_base_9383_ptr_254d1(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::__Cr_end_b6bb2(this)
    }
}

impl __hash_table_usize_hash_usize_091a {
    pub unsafe fn find_usize_const(
        this: *const Self,
        __k: *const usize,
    ) -> __hash_const_iterator___hash_node_usize_void_ptr_ptr {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash: usize =
                (*(Self::hash_function_const(this) as *const __hash_impl_usize)).__Cr_call_usize_const_9a2ca(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_fd02::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (hash == __hash_node_base___hash_node_usize_void_ptr_ptr::__hash(nd)
                        || __Cr___constrain_hash_usize_usize_de357(
                            __hash_node_base___hash_node_usize_void_ptr_ptr::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base___hash_node_usize_void_ptr_ptr::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).__Cr_call_usize_ref_usize_ref_const_38365(
                            *__hash_node_usize_void_ptr::__get_value(
                                __hash_node_base___hash_node_usize_void_ptr_ptr::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return __hash_const_iterator___hash_node_usize_void_ptr_ptr::new___hash_node_base___hash_node_usize_void_ptr_ptr_ptr(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end_const(this)
    }
}

impl __hash_table_c4d3 {
    pub unsafe fn __construct_node_hash_pair_const_usize_usize(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair_const_usize_usize,
    ) -> unique_ptr_ab0b {
        let na: *mut allocator_13de = Self::__Cr___node_alloc_5b41c(this);
        let mut h = unique_ptr_ab0b::new_78ce(
            allocator_traits_70da::__Cr_allocate_allocator_13de_ref_usize_9cfec(na, 1),
            __hash_node_destructor_73da::__Cr_new_allocator_13de_ref_bool_a4681(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_0ffb(unique_ptr_ab0b::op_deref_2c22(&raw const h), __hash, *na, *__args);
        (*unique_ptr_ab0b::__Cr_get_deleter_7e84a(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_usize_hash_usize_091a {
    pub unsafe fn __Cr___construct_node_hash_usize_ref_usize_usize_ref_1855_4513b(
        this: *mut Self,
        __hash: usize,
        __args: *const usize,
    ) -> unique_ptr_8e8c {
        let na: *mut allocator___hash_node_usize_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_8e8c::new_7399(
            allocator_traits_a3ca::allocate(na, 1),
            __hash_node_destructor_1372::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_ccc1(
            unique_ptr_8e8c::op_deref___hash_node_usize_void_ptr_ptr_0(&raw const h),
            __hash,
            *na,
            *__args,
        );
        (*unique_ptr_8e8c::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __Cr___construct_node_hash_usize_ref_usize_usize_ref_1855_f4ed6(
        this: *mut Self,
        __hash: usize,
        __args: *mut usize,
    ) -> unique_ptr_8e8c {
        let na: *mut allocator___hash_node_usize_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_8e8c::new_7399(
            allocator_traits_a3ca::allocate(na, 1),
            __hash_node_destructor_1372::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_b7e9(
            unique_ptr_8e8c::op_deref___hash_node_usize_void_ptr_ptr_0(&raw const h),
            __hash,
            *na,
            *__args,
        );
        (*unique_ptr_8e8c::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_c4d3 {
    pub unsafe fn erase(this: *mut Self, __p: __hash_const_iterator_d6d5) -> __hash_iterator_3a45 {
        let np = __p.__node_;
        rt::check!(op_ne(__p, __hash_const_iterator_d6d5::__Cr_new___hash_iterator_3a45_ref_75cd9(Self::__Cr_end_b6bb2(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let mut r = __hash_iterator_3a45::__Cr_new___hash_node_base_9383_ptr_254d1(np);
        __hash_iterator_3a45::op_inc(&raw mut r);
        &mut rt::scoped(Self::remove(this, __p)).0 as *mut unique_ptr_ab0b;
        r
    }

    pub unsafe fn remove(this: *mut Self, __p: __hash_const_iterator_d6d5) -> unique_ptr_ab0b {
        // current node
        let cn = __p.__node_;
        let bc = Self::__Cr_bucket_count_const_7c676(this);
        let chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_9383::__Cr___hash_const_1f6ee(cn), bc);
        // find previous node
        let mut pn = *unique_ptr_4f2c::__Cr_op_index_usize_const_9336c(&raw const (*this).__bucket_list_, chash);
        while (*pn).__next_ != cn {
            pn = (*pn).__next_;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == __hash_node_base_9383::__Cr___ptr_f4abb(&raw mut (*this).__first_node_)
            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_9383::__Cr___hash_const_1f6ee(pn), bc) != chash
        {
            if (*cn).__next_.is_null()
                || __Cr___constrain_hash_usize_usize_de357(
                    __hash_node_base_9383::__Cr___hash_const_1f6ee((*cn).__next_),
                    bc,
                ) != chash
            {
                *unique_ptr_4f2c::__Cr_op_index_usize_const_9336c(&raw const (*this).__bucket_list_, chash) =
                    std::ptr::null_mut::<__hash_node_base_9383>();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !(*cn).__next_.is_null() {
            let nhash = __Cr___constrain_hash_usize_usize_de357(
                __hash_node_base_9383::__Cr___hash_const_1f6ee((*cn).__next_),
                bc,
            );
            if nhash != chash {
                *unique_ptr_4f2c::__Cr_op_index_usize_const_9336c(&raw const (*this).__bucket_list_, nhash) = pn;
            }
        }
        // remove __cn
        (*pn).__next_ = (*cn).__next_;
        (*cn).__next_ = std::ptr::null_mut::<__hash_node_base_9383>();
        let p_1 = Self::__Cr_size_b3a1d(this);
        *p_1 = (*p_1).wrapping_sub(1);
        unique_ptr_ab0b::new_78ce(
            __hash_node_base_9383::__Cr___upcast_56562(cn),
            __hash_node_destructor_73da::__Cr_new_allocator_13de_ref_bool_a4681(
                Self::__Cr___node_alloc_5b41c(this),
                true,
            ),
        )
    }
}

impl __hash_table_usize_hash_usize_091a {
    #[inline]
    pub unsafe fn __count_unique_usize(this: *const Self, __k: *const usize) -> usize {
        op_ne___hash_const_iterator___hash_node_usize_void_ptr_ptr_ref(
            Self::find_usize_const(this, __k),
            Self::end_const(this),
        ) as usize
    }
}
