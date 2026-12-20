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
use crate::lib::__functional::operations::equal_to_string;
use crate::lib::__hash_table::{
    __Cr___constrain_hash_usize_usize_de357, __Cr___is_hash_power2_usize_fbbcd, __Cr___next_hash_pow2_usize_6a6e2,
    __bucket_list_deallocator_0095, __bucket_list_deallocator_b6cf,
    __hash_const_iterator___hash_node_string_void_ptr_ptr, __hash_iterator___hash_node_string_void_ptr_ptr,
    __hash_node_5ff8, __hash_node_base_5e66, __hash_node_base___hash_node_string_void_ptr_ptr,
    __hash_node_destructor_3557, __hash_node_string_void_ptr, __hash_table_9907, __hash_table_string_e946,
};
use crate::lib::__math::rounding_functions::__math_ceil_f32_c1fa4;
use crate::lib::__memory::allocator::{allocator_9476, allocator___hash_node_string_void_ptr, allocator_adf1};
use crate::lib::__memory::allocator_traits::{allocator_traits_5957, allocator_traits_7034, allocator_traits_77e5};
use crate::lib::__memory::pointer_traits::pointer_traits_69d0;
use crate::lib::__memory::unique_ptr::{unique_ptr_3daf, unique_ptr_f517, unique_ptr_ff13};
use crate::lib::__type_traits::integral_constant::true_type;
use crate::lib::__utility::pair::{pair_737e, pair_const_string_usize};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::{__string_hash_i8_allocator_i8, hash_string, string};
use crate::lib::tuple::{tuple, tuple_usize_ref};
use crate::lib::unordered_map::{__unordered_map_equal_string_e87e, __unordered_map_hasher_string_3c4e};
use crate::src::copies::lib::tuple::__Cr_tuple_usize_ref_70780;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::common::copies::lib::__memory::allocator::{
    allocator_14c0, allocator_467f, allocator_628b, allocator_634c, allocator_9645, allocator_dd98,
};
use crate::test_::common::copies::lib::__memory::allocator_traits::{
    allocator_traits_64ec, allocator_traits_6506, allocator_traits_760f, allocator_traits_874a, allocator_traits_b487,
    allocator_traits_e249,
};
use crate::test_::common::copies::lib::__memory::construct_at::{
    __construct_at_1838, __construct_at_7f3a, __construct_at_8d50, __construct_at_a56d, __construct_at_b51a,
    __destroy_at___hash_node_string_void_ptr, __destroy_at_ad8a, __destroy_at_f3df,
};
use crate::test_::common::copies::lib::__memory::pointer_traits::{
    pointer_traits_362a, pointer_traits_59e4, pointer_traits_b663, pointer_traits_f08e,
    pointer_traits_pair_const_WasmOpcode_Entry_ptr,
};
use crate::test_::common::copies::lib::__memory::unique_ptr::{
    unique_ptr_4823, unique_ptr_657a, unique_ptr_9164, unique_ptr_b8b8, unique_ptr_c59f, unique_ptr_cfe2,
};
use crate::test_::common::copies::lib::__utility::pair::{
    pair_31c7, pair_43f2, pair_8b05, pair_const_WasmOpcode_Entry, pair_const_string_TestSuite_ptr,
    pair_const_usize_CallReaction,
};
use crate::test_::common::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_WasmOpcode_9c9b, __try_key_extraction_string_Lambda_78e4,
    __try_key_extraction_string_Lambda_Lambda_string, __try_key_extraction_usize_Lambda_7697,
    __try_key_extraction_usize_Lambda_cec8,
};
use crate::test_::common::copies::lib::tuple::tuple_WasmOpcode_ref;
use crate::test_::common::copies::lib::unordered_map::{
    __unordered_map_equal_WasmOpcode_6b85, __unordered_map_equal_string_3159, __unordered_map_equal_usize_9a7e,
    __unordered_map_hasher_WasmOpcode_dee7, __unordered_map_hasher_string_3dee, __unordered_map_hasher_usize_dac9,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSuite;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_1805 {
    pub __next_: *mut __hash_node_base_1805,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_0a3e {
    pub __next_: *mut __hash_node_base_0a3e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_d262 {
    pub __next_: *mut __hash_node_base_d262,
}

impl __hash_node_base_1805 {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_f08e::pointer_to(this) }
}

impl __hash_node_base_0a3e {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_362a::pointer_to(this) }
}

impl __hash_node_base_d262 {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_b663::pointer_to(this) }
}

impl __hash_node_base_1805 {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_b3e6 {
        pointer_traits_f08e::pointer_to(this) as *mut __hash_node_b3e6
    }
}

impl __hash_node_base_5e66 {
    #[inline]
    pub unsafe fn __Cr___upcast_e5722(this: *mut Self) -> *mut __hash_node_5ff8 {
        pointer_traits_69d0::__Cr_pointer_to___hash_node_base_5e66_ref_dba6c(this) as *mut __hash_node_5ff8
    }
}

impl __hash_node_base_0a3e {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_e3c2 {
        pointer_traits_362a::pointer_to(this) as *mut __hash_node_e3c2
    }
}

impl __hash_node_base_d262 {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_06fd {
        pointer_traits_b663::pointer_to(this) as *mut __hash_node_06fd
    }
}

impl __hash_node_base_1805 {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_b3e6)).__hash_ }
}

impl __hash_node_base_0a3e {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_e3c2)).__hash_ }
}

impl __hash_node_base_d262 {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_06fd)).__hash_ }
}

impl __hash_node_base_1805 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_5e66 {
    #[inline]
    pub unsafe fn __Cr_new_99514() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_0a3e {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_d262 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_1805 {
    #[inline]
    pub unsafe fn new___hash_node_base_1805_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_0a3e {
    #[inline]
    pub unsafe fn new___hash_node_base_0a3e_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_d262 {
    #[inline]
    pub unsafe fn new___hash_node_base_d262_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_b3e6 {
    pub base: __hash_node_base_1805,
    pub __hash_: usize,
    pub __value_: pair_const_string_TestSuite_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_e3c2 {
    pub base: __hash_node_base_0a3e,
    pub __hash_: usize,
    pub __value_: pair_const_usize_CallReaction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_06fd {
    pub base: __hash_node_base_d262,
    pub __hash_: usize,
    pub __value_: pair_const_WasmOpcode_Entry,
}

impl __hash_node_b3e6 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_TestSuite_ptr { &raw mut (*this).__value_ }
}

impl __hash_node_5ff8 {
    #[inline]
    pub unsafe fn __Cr___get_value_901be(this: *mut Self) -> *mut pair_const_string_usize { &raw mut (*this).__value_ }
}

impl __hash_node_e3c2 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_usize_CallReaction { &raw mut (*this).__value_ }
}

impl __hash_node_06fd {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_WasmOpcode_Entry { &raw mut (*this).__value_ }
}

impl __hash_node_b3e6 {
    #[inline]
    pub unsafe fn ctor_1d65(
        this: *mut Self,
        __hash: usize,
        __na: allocator_9645,
        __args: *const string,
        __args_4: *const *mut TestSuite,
    ) {
        *(this as *mut __hash_node_base_1805) =
            __hash_node_base_1805::new___hash_node_base_1805_ptr(std::ptr::null_mut::<__hash_node_base_1805>());
        (*this).__hash_ = __hash;
        allocator_traits_874a::construct_5647(__na, Self::__get_value(this), __args, __args_4);
    }
}

impl __hash_node_e3c2 {
    #[inline]
    pub unsafe fn ctor_a211(
        this: *mut Self,
        __hash: usize,
        __na: allocator_634c,
        __args: piecewise_construct_t,
        __args_4: tuple_usize_ref,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_0a3e) =
            __hash_node_base_0a3e::new___hash_node_base_0a3e_ptr(std::ptr::null_mut::<__hash_node_base_0a3e>());
        (*this).__hash_ = __hash;
        allocator_traits_760f::construct_895e(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn ctor_4a99(
        this: *mut Self,
        __hash: usize,
        __na: allocator_634c,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_usize_ref_70780,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_0a3e) =
            __hash_node_base_0a3e::new___hash_node_base_0a3e_ptr(std::ptr::null_mut::<__hash_node_base_0a3e>());
        (*this).__hash_ = __hash;
        allocator_traits_760f::construct_77bb(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_06fd {
    #[inline]
    pub unsafe fn ctor_8259(
        this: *mut Self,
        __hash: usize,
        __na: allocator_14c0,
        __args: piecewise_construct_t,
        __args_4: tuple_WasmOpcode_ref,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_d262) =
            __hash_node_base_d262::new___hash_node_base_d262_ptr(std::ptr::null_mut::<__hash_node_base_d262>());
        (*this).__hash_ = __hash;
        allocator_traits_6506::construct_8ab4(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_string_void_ptr {
    #[inline]
    pub unsafe fn ctor_d884(
        this: *mut Self,
        __hash: usize,
        __na: allocator___hash_node_string_void_ptr,
        __args: *mut string,
    ) {
        *(this as *mut __hash_node_base___hash_node_string_void_ptr_ptr) = __hash_node_base___hash_node_string_void_ptr_ptr::__Cr_new___hash_node_base___hash_node_string_void_ptr_pt_abf0c(std::ptr::null_mut::<__hash_node_base___hash_node_string_void_ptr_ptr>());
        (*this).__hash_ = __hash;
        allocator_traits_5957::construct_string_string_0(__na, Self::__Cr___get_value_06011(this), __args);
    }
}

impl __hash_node_b3e6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __hash_node_5ff8 {
    #[inline]
    pub unsafe fn __Cr_dtor_0a83c(this: *mut Self) {}
}

impl __hash_node_string_void_ptr {
    #[inline]
    pub unsafe fn __Cr_dtor_4d598(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_56b9 {
    pub __node_: *mut __hash_node_base_1805,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_fa63 {
    pub __node_: *mut __hash_node_base_0a3e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_59ea {
    pub __node_: *mut __hash_node_base_d262,
}

impl __hash_iterator_56b9 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_string_TestSuite_ptr {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_b3e6::__get_value(__hash_node_base_1805::__upcast(self.__node_))
    }
}

impl __hash_iterator_59ea {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_WasmOpcode_Entry {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_06fd::__get_value(__hash_node_base_d262::__upcast(self.__node_))
    }
}

impl __hash_iterator_fa63 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_usize_CallReaction {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_59e4::pointer_to(__hash_node_e3c2::__get_value(__hash_node_base_0a3e::__upcast(self.__node_)))
    }
}

impl __hash_iterator_59ea {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_WasmOpcode_Entry {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_pair_const_WasmOpcode_Entry_ptr::pointer_to(__hash_node_06fd::__get_value(
            __hash_node_base_d262::__upcast(self.__node_),
        ))
    }
}

impl __hash_iterator_fa63 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:258: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

impl __hash_iterator_59ea {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:258: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

#[inline]
pub unsafe fn op_eq(__x: __hash_iterator_56b9, __y: __hash_iterator_56b9) -> bool { __x.__node_ == __y.__node_ }

#[inline]
pub unsafe fn op_eq___hash_iterator_fa63_ref(__x: __hash_iterator_fa63, __y: __hash_iterator_fa63) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_iterator_59ea_ref(__x: __hash_iterator_59ea, __y: __hash_iterator_59ea) -> bool {
    __x.__node_ == __y.__node_
}

impl __hash_iterator_56b9 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_1805) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_fa63 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_0a3e) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_59ea {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_d262) -> Self { Self { __node_: __node } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_4aac {
    pub __node_: *mut __hash_node_base_0a3e,
}

impl __hash_const_iterator_4aac {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_fa63) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator___hash_node_string_void_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:326: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container const_iterator\n".as_ptr()));
        (*this).__node_ = (*(*this).__node_).__next_;
        this
    }
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_4aac_ref(
    __x: __hash_const_iterator_4aac,
    __y: __hash_const_iterator_4aac,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator___hash_node_string_void_ptr_ptr_ref(
    __x: __hash_const_iterator___hash_node_string_void_ptr_ptr,
    __y: __hash_const_iterator___hash_node_string_void_ptr_ptr,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_ne(__x: __hash_const_iterator_4aac, __y: __hash_const_iterator_4aac) -> bool {
    !op_eq___hash_const_iterator_4aac_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___hash_const_iterator___hash_node_string_void_ptr_ptr_ref(
    __x: __hash_const_iterator___hash_node_string_void_ptr_ptr,
    __y: __hash_const_iterator___hash_node_string_void_ptr_ptr,
) -> bool {
    !op_eq___hash_const_iterator___hash_node_string_void_ptr_ptr_ref(__x, __y)
}

impl __hash_const_iterator_4aac {
    #[inline]
    pub unsafe fn new___hash_node_base_0a3e_ptr(__node: *mut __hash_node_base_0a3e) -> Self { Self { __node_: __node } }
}

impl __hash_const_iterator___hash_node_string_void_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_new___hash_node_base___hash_node_string_void_ptr_pt_51f7f(
        __node: *mut __hash_node_base___hash_node_string_void_ptr_ptr,
    ) -> Self {
        Self { __node_: __node }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_c657 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_c1eb {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_021f {
    pub __size_: usize,
}

impl __bucket_list_deallocator_c657 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_b6cf {
    #[inline]
    pub unsafe fn __Cr_new_c2039() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_c1eb {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_021f {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_c657 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_b6cf {
    #[inline]
    pub unsafe fn __Cr_size_3ba80(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_c1eb {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_021f {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_c657 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_c1eb {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_021f {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_c657 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_dd98 { this as *mut allocator_dd98 }
}

impl __bucket_list_deallocator_b6cf {
    #[inline]
    pub unsafe fn __Cr___alloc_1854a(this: *mut Self) -> *mut allocator_adf1 { this as *mut allocator_adf1 }
}

impl __bucket_list_deallocator_c1eb {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_467f { this as *mut allocator_467f }
}

impl __bucket_list_deallocator_021f {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_628b { this as *mut allocator_628b }
}

impl __bucket_list_deallocator_c657 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_1805) {
        allocator_traits_64ec::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_b6cf {
    #[inline]
    pub unsafe fn __Cr_call___hash_node_base_5e66_ptr_ptr_02191(this: *mut Self, __p: *mut *mut __hash_node_base_5e66) {
        allocator_traits_7034::__Cr_deallocate_allocator_adf1_ref___hash_node_base_5e66_ptr_pt_8389f(
            Self::__Cr___alloc_1854a(this),
            __p,
            *Self::__Cr_size_3ba80(this),
        );
    }
}

impl __bucket_list_deallocator_c1eb {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_0a3e) {
        allocator_traits_e249::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_021f {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_d262) {
        allocator_traits_b487::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_1982 {
    pub __na_: *mut allocator_9645,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_ccc3 {
    pub __na_: *mut allocator_634c,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_0ad2 {
    pub __na_: *mut allocator_14c0,
    pub __value_constructed: bool,
}

impl __hash_node_destructor_1982 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_9645, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_ccc3 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_634c, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_0ad2 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_14c0, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_1982 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_b3e6) {
        if (*this).__value_constructed {
            allocator_traits_874a::destroy_58c4(*(*this).__na_, __hash_node_b3e6::__get_value(__p));
            __destroy_at_f3df(__p);
        }
        if !__p.is_null() {
            allocator_traits_874a::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_ccc3 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_e3c2) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_760f::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_0ad2 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_06fd) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_6506::deallocate((*this).__na_, __p, 1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_9931 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_cfe2,
    pub __first_node_: __hash_node_base_1805,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_495f {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_b8b8,
    pub __first_node_: __hash_node_base_0a3e,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_bcf4 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_657a,
    pub __first_node_: __hash_node_base_d262,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl __hash_table_9931 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_495f {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_bcf4 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_495f {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __hash_table_bcf4 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __Cr_size_const_f994e(this: *const Self) -> usize { (*this).__size_ }
}

impl __hash_table_9931 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_string_3dee {
        this as *mut __unordered_map_hasher_string_3dee
    }
}

impl __hash_table_495f {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_usize_dac9 {
        this as *mut __unordered_map_hasher_usize_dac9
    }
}

impl __hash_table_bcf4 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_WasmOpcode_dee7 {
        this as *mut __unordered_map_hasher_WasmOpcode_dee7
    }
}

impl __hash_table_495f {
    #[inline]
    pub unsafe fn hash_function_const(this: *const Self) -> *const __unordered_map_hasher_usize_dac9 {
        this as *const __unordered_map_hasher_usize_dac9
    }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __Cr_hash_function_const_0c94f(this: *const Self) -> *const hash_string { this as *const hash_string }
}

impl __hash_table_9931 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_495f {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_bcf4 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_9931 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_string_3159 {
        this as *mut __unordered_map_equal_string_3159
    }
}

impl __hash_table_495f {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_usize_9a7e {
        this as *mut __unordered_map_equal_usize_9a7e
    }
}

impl __hash_table_bcf4 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_WasmOpcode_6b85 {
        this as *mut __unordered_map_equal_WasmOpcode_6b85
    }
}

impl __hash_table_495f {
    #[inline]
    pub unsafe fn key_eq_const(this: *const Self) -> *const __unordered_map_equal_usize_9a7e {
        this as *const __unordered_map_equal_usize_9a7e
    }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __Cr_key_eq_const_9f9c1(this: *const Self) -> *const equal_to_string {
        this as *const equal_to_string
    }
}

impl __hash_table_9931 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_9645 { this as *mut allocator_9645 }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __Cr___node_alloc_1d223(this: *mut Self) -> *mut allocator_9476 { this as *mut allocator_9476 }
}

impl __hash_table_495f {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_634c { this as *mut allocator_634c }
}

impl __hash_table_bcf4 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_14c0 { this as *mut allocator_14c0 }
}

impl __hash_table_9931 {
    #[inline]
    pub unsafe fn __emplace_unique_string_ref_TestSuite_ptr_ref(
        this: *mut Self,
        __args: *const string,
        __args_2: *const *mut TestSuite,
    ) -> pair_8b05 {
        __try_key_extraction_string_Lambda_78e4(
            __hash_table_9931___emplace_unique_string_ref_TestSuite_ptr_ref_Lambda_792 { this_: this },
            __hash_table_9931___emplace_unique_string_ref_TestSuite_ptr_ref_Lambda_841 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __hash_table_495f {
    #[inline]
    pub unsafe fn __emplace_unique_03e4(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_usize_ref,
        __args_3: *mut tuple,
    ) -> pair_31c7 {
        __try_key_extraction_usize_Lambda_cec8(
            __hash_table_495f___emplace_unique_03e4_Lambda_792 { this_: this },
            __hash_table_495f___emplace_unique_03e4_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_d094(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_usize_ref_70780,
        __args_3: *mut tuple,
    ) -> pair_31c7 {
        __try_key_extraction_usize_Lambda_7697(
            __hash_table_495f___emplace_unique_d094_Lambda_792 { this_: this },
            __hash_table_495f___emplace_unique_d094_Lambda_841 { this_: this },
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
        __args_2: *mut tuple_WasmOpcode_ref,
        __args_3: *mut tuple,
    ) -> pair_43f2 {
        __try_key_extraction_WasmOpcode_9c9b(
            __hash_table_bcf4___emplace_unique_69ec_Lambda_792 { this_: this },
            __hash_table_bcf4___emplace_unique_69ec_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __emplace_unique_string(this: *mut Self, __args: *mut string) -> pair_737e {
        __try_key_extraction_string_Lambda_Lambda_string(
            __hash_table_string_e946___emplace_unique_string_Lambda_792 { this_: this },
            __hash_table_string_e946___emplace_unique_string_Lambda_841 { this_: this },
            __args,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_string_e946___emplace_unique_string_Lambda_792 {
    pub this_: *mut __hash_table_string_e946,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_bcf4___emplace_unique_69ec_Lambda_792 {
    pub this_: *mut __hash_table_bcf4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_495f___emplace_unique_d094_Lambda_792 {
    pub this_: *mut __hash_table_495f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_495f___emplace_unique_03e4_Lambda_792 {
    pub this_: *mut __hash_table_495f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_9931___emplace_unique_string_ref_TestSuite_ptr_ref_Lambda_792 {
    pub this_: *mut __hash_table_9931,
}

impl __hash_table_9931___emplace_unique_string_ref_TestSuite_ptr_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const string,
        __args2_3: *const *mut TestSuite,
    ) -> pair_8b05 {
        let hash: usize = (*__hash_table_9931::hash_function((*this).this_)).call(__key);
        let mut bc = __hash_table_9931::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_1805>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_cfe2::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_1805::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_1805::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_1805::__hash(nd) == hash
                            && (*__hash_table_9931::key_eq((*this).this_))
                                .call(__hash_node_b3e6::__get_value(__hash_node_base_1805::__upcast(nd)), __key)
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
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_9931::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_9931::max_load_factor((*this).this_)
                {
                    __hash_table_9931::__rehash_unique(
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
                let mut pn = *unique_ptr_cfe2::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_1805::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_4823::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_1805::__ptr(unique_ptr_4823::get(&raw const h) as *mut __hash_node_base_1805);
                    // fix up __bucket_list_
                    *unique_ptr_cfe2::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_4823::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_cfe2::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_1805::__hash((*unique_ptr_4823::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_1805::__ptr(
                            unique_ptr_4823::get(&raw const h) as *mut __hash_node_base_1805
                        );
                    }
                } else {
                    (*unique_ptr_4823::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_4823::get(&raw const h) as *mut __hash_node_base_1805;
                }
                nd = unique_ptr_4823::release(&raw mut h) as *mut __hash_node_base_1805;
                // increment size
                let p_1 = __hash_table_9931::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_8b05::new_2360(__hash_iterator_56b9::new(nd), inserted)
    }
}

impl __hash_table_495f___emplace_unique_03e4_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const usize,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_usize_ref,
        __args2_4: *mut tuple,
    ) -> pair_31c7 {
        let hash: usize = (*__hash_table_495f::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_495f::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_0a3e>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_b8b8::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_0a3e::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0a3e::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_0a3e::__hash(nd) == hash
                            && (*__hash_table_495f::key_eq((*this).this_))
                                .call(*__hash_node_e3c2::__get_value(__hash_node_base_0a3e::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h = __hash_table_495f::__construct_node_hash_4fe6(
                    (*this).this_,
                    hash,
                    *__args2,
                    *__args2_3,
                    *__args2_4,
                );
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_495f::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_495f::max_load_factor((*this).this_)
                {
                    __hash_table_495f::__rehash_unique(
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
                let mut pn = *unique_ptr_b8b8::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_0a3e::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_c59f::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_0a3e::__ptr(unique_ptr_c59f::get(&raw const h) as *mut __hash_node_base_0a3e);
                    // fix up __bucket_list_
                    *unique_ptr_b8b8::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_c59f::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_b8b8::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_0a3e::__hash((*unique_ptr_c59f::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_0a3e::__ptr(
                            unique_ptr_c59f::get(&raw const h) as *mut __hash_node_base_0a3e
                        );
                    }
                } else {
                    (*unique_ptr_c59f::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_c59f::get(&raw const h) as *mut __hash_node_base_0a3e;
                }
                nd = unique_ptr_c59f::release(&raw mut h) as *mut __hash_node_base_0a3e;
                // increment size
                let p_2 = __hash_table_495f::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_31c7::new_ac86(__hash_iterator_fa63::new(nd), inserted)
    }
}

impl __hash_table_495f___emplace_unique_d094_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const usize,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_usize_ref_70780,
        __args2_4: *mut tuple,
    ) -> pair_31c7 {
        let hash: usize = (*__hash_table_495f::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_495f::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_0a3e>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_b8b8::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_0a3e::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0a3e::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_0a3e::__hash(nd) == hash
                            && (*__hash_table_495f::key_eq((*this).this_))
                                .call(*__hash_node_e3c2::__get_value(__hash_node_base_0a3e::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h = __hash_table_495f::__construct_node_hash_dbb2(
                    (*this).this_,
                    hash,
                    *__args2,
                    *__args2_3,
                    *__args2_4,
                );
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_495f::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_495f::max_load_factor((*this).this_)
                {
                    __hash_table_495f::__rehash_unique(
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
                let mut pn = *unique_ptr_b8b8::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_0a3e::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_c59f::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_0a3e::__ptr(unique_ptr_c59f::get(&raw const h) as *mut __hash_node_base_0a3e);
                    // fix up __bucket_list_
                    *unique_ptr_b8b8::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_c59f::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_b8b8::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_0a3e::__hash((*unique_ptr_c59f::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_0a3e::__ptr(
                            unique_ptr_c59f::get(&raw const h) as *mut __hash_node_base_0a3e
                        );
                    }
                } else {
                    (*unique_ptr_c59f::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_c59f::get(&raw const h) as *mut __hash_node_base_0a3e;
                }
                nd = unique_ptr_c59f::release(&raw mut h) as *mut __hash_node_base_0a3e;
                // increment size
                let p_2 = __hash_table_495f::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_31c7::new_ac86(__hash_iterator_fa63::new(nd), inserted)
    }
}

impl __hash_table_bcf4___emplace_unique_69ec_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const WasmOpcode,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_WasmOpcode_ref,
        __args2_4: *mut tuple,
    ) -> pair_43f2 {
        let hash: usize = (*__hash_table_bcf4::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_bcf4::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_d262>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_657a::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_d262::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_d262::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_d262::__hash(nd) == hash
                            && (*__hash_table_bcf4::key_eq((*this).this_))
                                .call(*__hash_node_06fd::__get_value(__hash_node_base_d262::__upcast(nd)), *__key)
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
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_bcf4::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_bcf4::max_load_factor((*this).this_)
                {
                    __hash_table_bcf4::__rehash_unique(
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
                let mut pn = *unique_ptr_657a::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_d262::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_9164::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_d262::__ptr(unique_ptr_9164::get(&raw const h) as *mut __hash_node_base_d262);
                    // fix up __bucket_list_
                    *unique_ptr_657a::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_9164::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_657a::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_d262::__hash((*unique_ptr_9164::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_d262::__ptr(
                            unique_ptr_9164::get(&raw const h) as *mut __hash_node_base_d262
                        );
                    }
                } else {
                    (*unique_ptr_9164::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_9164::get(&raw const h) as *mut __hash_node_base_d262;
                }
                nd = unique_ptr_9164::release(&raw mut h) as *mut __hash_node_base_d262;
                // increment size
                let p_2 = __hash_table_bcf4::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_43f2::new_7048(__hash_iterator_59ea::new(nd), inserted)
    }
}

impl __hash_table_string_e946___emplace_unique_string_Lambda_792 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const string, __args2: *mut string) -> pair_737e {
        let hash: usize = (*(__hash_table_string_e946::__Cr_hash_function_26b69((*this).this_)
            as *const __string_hash_i8_allocator_i8))
            .call(__key);
        let mut bc = __hash_table_string_e946::__Cr_bucket_count_const_fdf37((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base___hash_node_string_void_ptr_ptr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_f517::__Cr_op_index_usize_const_a0eac(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_fea3b(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_fea3b(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_fea3b(nd) == hash
                            && (*__hash_table_string_e946::__Cr_key_eq_e71ea((*this).this_))
                                .__Cr_call_string_ref_string_ref_const_d583a(
                                    __hash_node_string_void_ptr::__Cr___get_value_06011(
                                        __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___upcast_0c189(nd),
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
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_string_e946::__Cr_size_cc5b6((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_string_e946::__Cr_max_load_factor_5eabb((*this).this_)
                {
                    __hash_table_string_e946::__Cr___rehash_unique_usize_51eae(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_string_e946::__Cr_size_cc5b6((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_string_e946::__Cr_max_load_factor_5eabb((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_string_e946::__Cr_bucket_count_const_fdf37((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_f517::__Cr_op_index_usize_const_a0eac(
                    &raw const (*(*this).this_).__bucket_list_,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___ptr_ca114(
                        &raw mut (*(*this).this_).__first_node_,
                    );
                    (*unique_ptr_3daf::__Cr_op_arrow_const_8e5f4(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___ptr_ca114(
                        unique_ptr_3daf::__Cr_get_const_b43c2(&raw const h)
                            as *mut __hash_node_base___hash_node_string_void_ptr_ptr,
                    );
                    // fix up __bucket_list_
                    *unique_ptr_f517::__Cr_op_index_usize_const_a0eac(
                        &raw const (*(*this).this_).__bucket_list_,
                        chash,
                    ) = pn;
                    if !(*unique_ptr_3daf::__Cr_op_arrow_const_8e5f4(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_f517::__Cr_op_index_usize_const_a0eac(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_fea3b(
                                    (*unique_ptr_3daf::__Cr_op_arrow_const_8e5f4(&raw const h)).base.__next_,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___ptr_ca114(
                            unique_ptr_3daf::__Cr_get_const_b43c2(&raw const h)
                                as *mut __hash_node_base___hash_node_string_void_ptr_ptr,
                        );
                    }
                } else {
                    (*unique_ptr_3daf::__Cr_op_arrow_const_8e5f4(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_3daf::__Cr_get_const_b43c2(&raw const h)
                        as *mut __hash_node_base___hash_node_string_void_ptr_ptr;
                }
                nd = unique_ptr_3daf::__Cr_release_c8ad1(&raw mut h)
                    as *mut __hash_node_base___hash_node_string_void_ptr_ptr;
                // increment size
                let p_1 = __hash_table_string_e946::__Cr_size_cc5b6((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_737e::new_83f7(__hash_iterator___hash_node_string_void_ptr_ptr::__Cr_new___hash_node_base___hash_node_string_void_ptr_pt_250cc(nd), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_string_e946___emplace_unique_string_Lambda_841 {
    pub this_: *mut __hash_table_string_e946,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_bcf4___emplace_unique_69ec_Lambda_841 {
    pub this_: *mut __hash_table_bcf4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_495f___emplace_unique_d094_Lambda_841 {
    pub this_: *mut __hash_table_495f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_495f___emplace_unique_03e4_Lambda_841 {
    pub this_: *mut __hash_table_495f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_9931___emplace_unique_string_ref_TestSuite_ptr_ref_Lambda_841 {
    pub this_: *mut __hash_table_9931,
}

impl __hash_table_9931 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_495f {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_bcf4 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_9931 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_c657::size_const(unique_ptr_cfe2::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_495f {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_c1eb::size_const(unique_ptr_b8b8::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_bcf4 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_021f::size_const(unique_ptr_657a::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __u: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __u, rt::zeroed!(true_type));
    }

    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __u: *mut Self, p2: true_type) {}
}

impl __hash_table_9931 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_b3e6) {
        let alloc_: *mut allocator_9645 = Self::__node_alloc(this);
        allocator_traits_874a::destroy_58c4(*alloc_, __hash_node_b3e6::__get_value(__nd));
        __destroy_at_f3df(__nd);
        allocator_traits_874a::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __Cr___deallocate_node___hash_node_5ff8_ptr_5f10a(this: *mut Self, __nd: *mut __hash_node_5ff8) {
        let alloc_: *mut allocator_9476 = Self::__Cr___node_alloc_1d223(this);
        allocator_traits_77e5::__Cr_destroy_pair_const_string_usize_0_allocator_9476_ref_pair_const_string_usize_ptr__8604c(*alloc_, __hash_node_5ff8::__Cr___get_value_901be(__nd));
        __destroy_at_ad8a(__nd);
        allocator_traits_77e5::__Cr_deallocate_allocator_9476_ref___hash_node_5ff8_ptr_usize_1756b(alloc_, __nd, 1);
    }
}

impl __hash_table_bcf4 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_06fd) {
        let alloc_: *mut allocator_14c0 = Self::__node_alloc(this);
        allocator_traits_6506::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __Cr___deallocate_node___hash_node_string_void_ptr_ptr_37e29(
        this: *mut Self,
        __nd: *mut __hash_node_string_void_ptr,
    ) {
        let alloc_: *mut allocator___hash_node_string_void_ptr = Self::__Cr___node_alloc_63fb2(this);
        allocator_traits_5957::__Cr_destroy_string_0_allocator___hash_node_string_void_ptr_ref_strin_87192(
            *alloc_,
            __hash_node_string_void_ptr::__Cr___get_value_06011(__nd),
        );
        __destroy_at___hash_node_string_void_ptr(__nd);
        allocator_traits_5957::__Cr_deallocate_allocator___hash_node_string_void_ptr_ref___has_366ce(alloc_, __nd, 1);
    }
}

impl __hash_table_9931 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_1805) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_1805::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn __Cr___deallocate_node_list___hash_node_base_5e66_ptr_c5601(
        this: *mut Self,
        mut __np: *mut __hash_node_base_5e66,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__Cr___deallocate_node___hash_node_5ff8_ptr_5f10a(
                this,
                __hash_node_base_5e66::__Cr___upcast_e5722(__np),
            );
            __np = next;
        }
    }
}

impl __hash_table_bcf4 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_d262) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_d262::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __Cr___deallocate_node_list___hash_node_base___hash_node_string_void_ptr_pt_a610c(
        this: *mut Self,
        mut __np: *mut __hash_node_base___hash_node_string_void_ptr_ptr,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__Cr___deallocate_node___hash_node_string_void_ptr_ptr_37e29(
                this,
                __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___upcast_0c189(__np),
            );
            __np = next;
        }
    }
}

impl __hash_table_9931 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_cfe2::new_e40d(),
            __first_node_: __hash_node_base_1805::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_string_3dee::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_string_3159::new();
        this
    }
}

impl __hash_table_9907 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_ff13::new_4fa3(),
            __first_node_: __hash_node_base_5e66::__Cr_new_99514(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_string_3c4e::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_string_e87e::new();
        this
    }
}

impl __hash_table_495f {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_b8b8::new_efc9(),
            __first_node_: __hash_node_base_0a3e::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_usize_dac9::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_usize_9a7e::new();
        this
    }
}

impl __hash_table_bcf4 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_657a::new_1f52(),
            __first_node_: __hash_node_base_d262::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_WasmOpcode_dee7::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_WasmOpcode_6b85::new();
        this
    }
}

impl __hash_table_9931 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_cfe2::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_9907 {
    pub unsafe fn __Cr_dtor_f5991(this: *mut Self) {
        Self::__Cr___deallocate_node_list___hash_node_base_5e66_ptr_c5601(this, (*this).__first_node_.__next_);
        unique_ptr_ff13::__Cr_dtor_6025a(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_bcf4 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_657a::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_string_e946 {
    pub unsafe fn __Cr_dtor_03512(this: *mut Self) {
        Self::__Cr___deallocate_node_list___hash_node_base___hash_node_string_void_ptr_pt_a610c(
            this,
            (*this).__first_node_.__next_,
        );
        unique_ptr_f517::__Cr_dtor_ff424(&raw mut (*this).__bucket_list_);
    }

    pub unsafe fn __move_assign(this: *mut Self, __u: *mut Self, p2: true_type) {
        Self::clear(this);
        unique_ptr_f517::reset_781b(
            &raw mut (*this).__bucket_list_,
            unique_ptr_f517::release(&raw mut (*__u).__bucket_list_),
        );
        *__bucket_list_deallocator_0095::__Cr_size_70040(unique_ptr_f517::__Cr_get_deleter_93ee3(
            &raw mut (*this).__bucket_list_,
        )) = *__bucket_list_deallocator_0095::__Cr_size_70040(unique_ptr_f517::__Cr_get_deleter_93ee3(
            &raw mut (*__u).__bucket_list_,
        ));
        *__bucket_list_deallocator_0095::__Cr_size_70040(unique_ptr_f517::__Cr_get_deleter_93ee3(
            &raw mut (*__u).__bucket_list_,
        )) = 0;
        Self::__move_assign_alloc(this, __u);
        *Self::__Cr_size_cc5b6(this) = *Self::__Cr_size_cc5b6(__u);
        hash_string::op_assign(Self::__Cr_hash_function_26b69(this), *Self::__Cr_hash_function_26b69(__u));
        *Self::__Cr_max_load_factor_5eabb(this) = *Self::__Cr_max_load_factor_5eabb(__u);
        equal_to_string::op_assign(Self::__Cr_key_eq_e71ea(this), *Self::__Cr_key_eq_e71ea(__u));
        (*this).__first_node_.__next_ = (*__u).__first_node_.__next_;
        if *Self::__Cr_size_cc5b6(this) > 0 {
            *unique_ptr_f517::__Cr_op_index_usize_const_a0eac(
                &raw const (*this).__bucket_list_,
                __Cr___constrain_hash_usize_usize_de357(
                    __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_fea3b(
                        (*this).__first_node_.__next_,
                    ),
                    Self::__Cr_bucket_count_const_fdf37(this),
                ),
            ) = __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___ptr_ca114(&raw mut (*this).__first_node_);
            (*__u).__first_node_.__next_ = std::ptr::null_mut::<__hash_node_base___hash_node_string_void_ptr_ptr>();
            *Self::__Cr_size_cc5b6(__u) = 0;
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::__move_assign(this, __u, rt::zeroed!(true_type));
        this
    }
}

impl __hash_table_bcf4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_iterator_59ea {
        __hash_iterator_59ea::new((*this).__first_node_.__next_)
    }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_iterator___hash_node_string_void_ptr_ptr {
        __hash_iterator___hash_node_string_void_ptr_ptr::__Cr_new___hash_node_base___hash_node_string_void_ptr_pt_250cc(
            (*this).__first_node_.__next_,
        )
    }
}

impl __hash_table_9931 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_56b9 {
        __hash_iterator_56b9::new(std::ptr::null_mut::<__hash_node_base_1805>())
    }
}

impl __hash_table_495f {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_fa63 {
        __hash_iterator_fa63::new(std::ptr::null_mut::<__hash_node_base_0a3e>())
    }
}

impl __hash_table_bcf4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_59ea {
        __hash_iterator_59ea::new(std::ptr::null_mut::<__hash_node_base_d262>())
    }
}

impl __hash_table_495f {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_const_iterator_4aac {
        __hash_const_iterator_4aac::new___hash_node_base_0a3e_ptr(std::ptr::null_mut::<__hash_node_base_0a3e>())
    }
}

impl __hash_table_string_e946 {
    #[inline]
    pub unsafe fn __Cr_end_const_32f98(this: *const Self) -> __hash_const_iterator___hash_node_string_void_ptr_ptr {
        __hash_const_iterator___hash_node_string_void_ptr_ptr::__Cr_new___hash_node_base___hash_node_string_void_ptr_pt_51f7f(std::ptr::null_mut::<__hash_node_base___hash_node_string_void_ptr_ptr>())
    }

    pub unsafe fn clear(this: *mut Self) {
        if *Self::__Cr_size_cc5b6(this) > 0 {
            Self::__Cr___deallocate_node_list___hash_node_base___hash_node_string_void_ptr_pt_a610c(
                this,
                (*this).__first_node_.__next_,
            );
            (*this).__first_node_.__next_ = std::ptr::null_mut::<__hash_node_base___hash_node_string_void_ptr_ptr>();
            let bc = Self::__Cr_bucket_count_const_fdf37(this);
            for __i in 0..bc {
                *unique_ptr_f517::__Cr_op_index_usize_const_a0eac(&raw const (*this).__bucket_list_, __i) =
                    std::ptr::null_mut::<__hash_node_base___hash_node_string_void_ptr_ptr>();
            }
            *Self::__Cr_size_cc5b6(this) = 0;
        }
    }
}

impl __hash_table_9931 {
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

impl __hash_table_495f {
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

impl __hash_table_bcf4 {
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

impl __hash_table_9931 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_dd98 =
            __bucket_list_deallocator_c657::__alloc(unique_ptr_cfe2::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_cfe2::reset_faf6(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_64ec::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_1805>()
            },
        );
        *__bucket_list_deallocator_c657::size(unique_ptr_cfe2::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_cfe2::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_1805>();
        }
        let mut pp = __hash_node_base_1805::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_1805::__hash(cp), __bucket_count);
        *unique_ptr_cfe2::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_1805::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_cfe2::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_cfe2::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_cfe2::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_cfe2::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_495f {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_467f =
            __bucket_list_deallocator_c1eb::__alloc(unique_ptr_b8b8::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_b8b8::reset_0b95(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_e249::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_0a3e>()
            },
        );
        *__bucket_list_deallocator_c1eb::size(unique_ptr_b8b8::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_b8b8::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_0a3e>();
        }
        let mut pp = __hash_node_base_0a3e::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0a3e::__hash(cp), __bucket_count);
        *unique_ptr_b8b8::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0a3e::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_b8b8::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_b8b8::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_b8b8::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_b8b8::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_bcf4 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_628b =
            __bucket_list_deallocator_021f::__alloc(unique_ptr_657a::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_657a::reset_7fdf(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_b487::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_d262>()
            },
        );
        *__bucket_list_deallocator_021f::size(unique_ptr_657a::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_657a::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_d262>();
        }
        let mut pp = __hash_node_base_d262::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_d262::__hash(cp), __bucket_count);
        *unique_ptr_657a::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_d262::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_657a::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_657a::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_657a::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_657a::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_9931 {
    pub unsafe fn find_string(this: *mut Self, __k: *const string) -> __hash_iterator_56b9 {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_cfe2::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_1805::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_1805::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_1805::__hash(nd) == hash
                        && (*Self::key_eq(this))
                            .call(__hash_node_b3e6::__get_value(__hash_node_base_1805::__upcast(nd)), __k)
                    {
                        return __hash_iterator_56b9::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_495f {
    pub unsafe fn find_usize(this: *mut Self, __k: *const usize) -> __hash_iterator_fa63 {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_b8b8::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_0a3e::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0a3e::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_0a3e::__hash(nd) == hash
                        && (*Self::key_eq(this))
                            .call(*__hash_node_e3c2::__get_value(__hash_node_base_0a3e::__upcast(nd)), *__k)
                    {
                        return __hash_iterator_fa63::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn find_usize_const(this: *const Self, __k: *const usize) -> __hash_const_iterator_4aac {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash: usize = (*Self::hash_function_const(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_b8b8::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (hash == __hash_node_base_0a3e::__hash(nd)
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0a3e::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_0a3e::__hash(nd) == hash
                        && (*Self::key_eq_const(this))
                            .call(*__hash_node_e3c2::__get_value(__hash_node_base_0a3e::__upcast(nd)), *__k)
                    {
                        return __hash_const_iterator_4aac::new___hash_node_base_0a3e_ptr(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end_const(this)
    }
}

impl __hash_table_string_e946 {
    pub unsafe fn __Cr_find_string_string_ref_const_1813_216f4(
        this: *const Self,
        __k: *const string,
    ) -> __hash_const_iterator___hash_node_string_void_ptr_ptr {
        let bc = Self::__Cr_bucket_count_const_fdf37(this);
        if bc != 0 && Self::__Cr_size_const_f994e(this) != 0 {
            let hash: usize =
                (*(Self::__Cr_hash_function_const_0c94f(this) as *const __string_hash_i8_allocator_i8)).call(__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_f517::__Cr_op_index_usize_const_a0eac(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (hash == __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_fea3b(nd)
                        || __Cr___constrain_hash_usize_usize_de357(
                            __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_fea3b(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___hash_const_fea3b(nd) == hash
                        && (*Self::__Cr_key_eq_const_9f9c1(this)).__Cr_call_string_ref_string_ref_const_d583a(
                            __hash_node_string_void_ptr::__Cr___get_value_06011(
                                __hash_node_base___hash_node_string_void_ptr_ptr::__Cr___upcast_0c189(nd),
                            ),
                            __k,
                        )
                    {
                        return __hash_const_iterator___hash_node_string_void_ptr_ptr::__Cr_new___hash_node_base___hash_node_string_void_ptr_pt_51f7f(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::__Cr_end_const_32f98(this)
    }
}

impl __hash_table_9931 {
    pub unsafe fn __construct_node_hash_string_ref_TestSuite_ptr_ref(
        this: *mut Self,
        __hash: usize,
        __args: *const string,
        __args_3: *const *mut TestSuite,
    ) -> unique_ptr_4823 {
        let na: *mut allocator_9645 = Self::__node_alloc(this);
        let mut h = unique_ptr_4823::new_42eb(
            allocator_traits_874a::allocate(na, 1),
            __hash_node_destructor_1982::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_8d50(unique_ptr_4823::op_deref_cc41(&raw const h), __hash, *na, __args, __args_3);
        (*unique_ptr_4823::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_495f {
    pub unsafe fn __construct_node_hash_4fe6(
        this: *mut Self,
        __hash: usize,
        __args: piecewise_construct_t,
        __args_3: tuple_usize_ref,
        __args_4: tuple,
    ) -> unique_ptr_c59f {
        let na: *mut allocator_634c = Self::__node_alloc(this);
        let mut h = unique_ptr_c59f::new_1eaa(
            allocator_traits_760f::allocate(na, 1),
            __hash_node_destructor_ccc3::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_a56d(unique_ptr_c59f::op_deref_6094(&raw const h), __hash, *na, __args, __args_3, __args_4);
        (*unique_ptr_c59f::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_hash_dbb2(
        this: *mut Self,
        __hash: usize,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_usize_ref_70780,
        __args_4: tuple,
    ) -> unique_ptr_c59f {
        let na: *mut allocator_634c = Self::__node_alloc(this);
        let mut h = unique_ptr_c59f::new_1eaa(
            allocator_traits_760f::allocate(na, 1),
            __hash_node_destructor_ccc3::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_1838(unique_ptr_c59f::op_deref_6094(&raw const h), __hash, *na, __args, __args_3, __args_4);
        (*unique_ptr_c59f::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_bcf4 {
    pub unsafe fn __construct_node_hash_801b(
        this: *mut Self,
        __hash: usize,
        __args: piecewise_construct_t,
        __args_3: tuple_WasmOpcode_ref,
        __args_4: tuple,
    ) -> unique_ptr_9164 {
        let na: *mut allocator_14c0 = Self::__node_alloc(this);
        let mut h = unique_ptr_9164::new_6374(
            allocator_traits_6506::allocate(na, 1),
            __hash_node_destructor_0ad2::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_7f3a(unique_ptr_9164::op_deref_cd6e(&raw const h), __hash, *na, __args, __args_3, __args_4);
        (*unique_ptr_9164::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_string_e946 {
    pub unsafe fn __construct_node_hash_string(this: *mut Self, __hash: usize, __args: *mut string) -> unique_ptr_3daf {
        let na: *mut allocator___hash_node_string_void_ptr = Self::__Cr___node_alloc_63fb2(this);
        let mut h = unique_ptr_3daf::new_71e1(
            allocator_traits_5957::__Cr_allocate_allocator___hash_node_string_void_ptr_ref_usize_abc1b(na, 1),
            __hash_node_destructor_3557::__Cr_new_allocator___hash_node_string_void_ptr_ref_bool_05df8(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_b51a(unique_ptr_3daf::op_deref_8da0(&raw const h), __hash, *na, __args);
        (*unique_ptr_3daf::__Cr_get_deleter_53f2f(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_495f {
    pub unsafe fn erase(this: *mut Self, __p: __hash_const_iterator_4aac) -> __hash_iterator_fa63 {
        let np = __p.__node_;
        rt::check!(op_ne(__p, __hash_const_iterator_4aac::new(Self::end(this))), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let mut r = __hash_iterator_fa63::new(np);
        __hash_iterator_fa63::op_inc(&raw mut r);
        &mut rt::scoped(Self::remove(this, __p)).0 as *mut unique_ptr_c59f;
        r
    }

    pub unsafe fn __erase_unique_usize(this: *mut Self, __k: *const usize) -> usize {
        let i = Self::find_usize(this, __k);
        if op_eq___hash_iterator_fa63_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __hash_const_iterator_4aac::new(i));
        1
    }

    pub unsafe fn remove(this: *mut Self, __p: __hash_const_iterator_4aac) -> unique_ptr_c59f {
        // current node
        let cn = __p.__node_;
        let bc = Self::bucket_count(this);
        let chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0a3e::__hash(cn), bc);
        // find previous node
        let mut pn = *unique_ptr_b8b8::op_index(&raw const (*this).__bucket_list_, chash);
        while (*pn).__next_ != cn {
            pn = (*pn).__next_;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == __hash_node_base_0a3e::__ptr(&raw mut (*this).__first_node_)
            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0a3e::__hash(pn), bc) != chash
        {
            if (*cn).__next_.is_null()
                || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0a3e::__hash((*cn).__next_), bc) != chash
            {
                *unique_ptr_b8b8::op_index(&raw const (*this).__bucket_list_, chash) =
                    std::ptr::null_mut::<__hash_node_base_0a3e>();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !(*cn).__next_.is_null() {
            let nhash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_0a3e::__hash((*cn).__next_), bc);
            if nhash != chash {
                *unique_ptr_b8b8::op_index(&raw const (*this).__bucket_list_, nhash) = pn;
            }
        }
        // remove __cn
        (*pn).__next_ = (*cn).__next_;
        (*cn).__next_ = std::ptr::null_mut::<__hash_node_base_0a3e>();
        let p_1 = Self::size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        unique_ptr_c59f::new_1eaa(
            __hash_node_base_0a3e::__upcast(cn),
            __hash_node_destructor_ccc3::new(Self::__node_alloc(this), true),
        )
    }

    #[inline]
    pub unsafe fn __count_unique_usize(this: *const Self, __k: *const usize) -> usize {
        op_ne(Self::find_usize_const(this, __k), Self::end_const(this)) as usize
    }
}
